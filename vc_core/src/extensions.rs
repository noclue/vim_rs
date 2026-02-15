//! Thread-safe extensions for storing typed data.
//!
//! This module provides a thread-safe `Extensions` type that can store
//! arbitrary data indexed by type. It's designed for caching scenarios with
//! infrequent writes and frequent reads.
//!
//! # Use Cases
//!
//! - **Lazy initialization**: Cache expensive-to-compute values that are read
//!   frequently
//! - **Type-safe global state**: Store different types without complex enums
//! - **Client extensions**: Add capabilities to a client without modifying its
//!   core structure
//!
//! # Limitations
//!
//! ⚠️ **Recursive initialization deadlock**: Do not call `get_or_init()` for the
//! same type from within its initializer closure. `OnceLock` is not re-entrant,
//! so a recursive initialization attempt will deadlock waiting on itself.
//! It is safe to call `get_or_init()` for *different* types from within an
//! initializer closure.
//!
//! # Performance
//!
//! - **Reads**: O(1) with read lock contention
//! - **First write per type**: O(1) with write lock (serialized across all
//!   types)
//! - **Concurrent initialization**: Multiple threads may execute the
//!   initializer, but only one result is stored (via `OnceLock`)
//!
//! # Alternatives
//!
//! - `Arc<RwLock<HashMap<TypeId, Arc<T>>>>` - More flexible but requires
//!   manual type erasure
//! - `DashMap<TypeId, Arc<dyn Any>>` - Lower contention but no lifetime
//!   guarantees
//! - `thread_local!` - For single-threaded scenarios

use std::{
    any::{Any, TypeId},
    collections::HashMap,
    fmt,
    sync::{Arc, OnceLock, PoisonError, RwLock},
};

/// Error type for Extensions operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtensionsError {
    /// The internal lock was poisoned (a thread panicked while holding the lock).
    Poisoned,
    /// The requested type was already initialized.
    AlreadyInitialized,
    /// An internal error occurred (e.g., type mismatch during downcast).
    InternalError,
}

impl fmt::Display for ExtensionsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExtensionsError::Poisoned => write!(f, "Extensions lock was poisoned"),
            ExtensionsError::AlreadyInitialized => write!(f, "Extension already initialized"),
            ExtensionsError::InternalError => write!(f, "Internal error in Extensions"),
        }
    }
}

impl std::error::Error for ExtensionsError {}

impl<T> From<PoisonError<T>> for ExtensionsError {
    fn from(_: PoisonError<T>) -> Self {
        ExtensionsError::Poisoned
    }
}

/// A thread-safe type map for storing arbitrary data indexed by type.
///
/// `Extensions` allows storing and retrieving values of different types
/// in a single container, with each type serving as its own key.
/// This implementation is optimized for infrequent writes and reads,
/// making it ideal for caching scenarios.
///
/// # Safety and Lifetime Guarantees
///
/// This implementation provides direct references with the lifetime of the `Extensions`
/// instance itself, rather than RAII guards. This is safe because:
///
/// 1. **Insert-once guarantee**: The `insert` method only allows inserting a value once.
///    Any attempt to insert a value for a type that already exists returns an error.
///    
/// 2. **Stable storage**: Values are stored in `Box<dyn Any>` on the heap, so they have
///    stable addresses that don't change even if the HashMap reallocates.
///    
/// 3. **No removal**: There is no method to remove values from Extensions, so once inserted,
///    values remain valid for the lifetime of the Extensions instance.
///
/// The combination of these guarantees means that once a value is inserted, it will remain
/// at a stable memory location for the entire lifetime of the Extensions instance. Therefore,
/// we can safely extend the lifetime of references from the temporary lock guard lifetime
/// to the lifetime of the Extensions instance itself.
///
/// # Unsafe Code
///
/// The `get` and `get_or_init` methods use `unsafe` code to transmute the lifetime of
/// references from the RwLock guard to the Extensions instance. This is sound due to
/// the guarantees described above.
/// 
/// For usability, the code returns a raw reference and not a guard. This enables the caller
/// to be an object that aggregates the Extensions instance and to return raw references itself,
/// not a guard.
///
/// # Examples
///
/// ```rust
/// # use vc_core::Extensions;
/// let extensions = Extensions::new();
/// 
/// // Initialize values of different types using get_or_init
/// extensions.get_or_init(|| 42i32).unwrap();
/// extensions.get_or_init(|| "hello".to_string()).unwrap();
/// 
/// // Second call returns the existing value (init closure not called)
/// assert_eq!(*extensions.get_or_init(|| 99i32).unwrap().unwrap(), 42);
/// 
/// // Retrieve values by type - returns direct references
/// assert_eq!(extensions.get::<i32>(), Ok(Some(&42)));
/// assert_eq!(extensions.get::<String>(), Ok(Some(&"hello".to_string())));
/// ```
#[derive(Default)]
pub struct Extensions {
    map: RwLock<HashMap<TypeId, Arc<OnceLock<Box<dyn Any + Send + Sync>>>>>,
}

impl Extensions {
    /// Create a new empty `Extensions`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use vc_core::Extensions;
    /// let extensions = Extensions::new();
    /// ```
    pub fn new() -> Self {
        Self {
            map: RwLock::new(HashMap::new()),
        }
    }

    /// SAFETY: This function extends the lifetime of a reference from a temporary
    /// scope to the lifetime of `self`.
    ///
    /// This is safe when:
    /// 1. The value is stored in a `Box` on the heap (stable address)
    /// 2. The value cannot be removed from the Extensions instance
    /// 3. The value can only be inserted once (no replacement)
    ///
    /// The caller must ensure these invariants are upheld.
    #[inline]
    unsafe fn extend_lifetime<'short, 'long, T>(reference: &'short T) -> &'long T {
        // SAFETY: Caller guarantees the reference is valid for 'long lifetime
        unsafe { &*(reference as *const T) }
    }

    /// Insert a value of type `T` exactly once.
    ///
    /// Returns a direct reference with the lifetime of the `Extensions` instance.
    ///
    /// # Errors
    ///
    /// Returns `ExtensionsError::Poisoned` if the internal lock is poisoned.
    /// Returns `ExtensionsError::AlreadyInitialized` if the type already exists.
    pub fn insert<T: Send + Sync + 'static>(&self, value: T) -> Result<&T, ExtensionsError> {
        let type_id = TypeId::of::<T>();

        let once_lock = {
            let mut map = self.map.write()?;
            if map.contains_key(&type_id) {
                return Err(ExtensionsError::AlreadyInitialized);
            }
            let once_lock = Arc::new(OnceLock::new());
            map.insert(type_id, Arc::clone(&once_lock));
            once_lock
        };

        let set_result = once_lock.set(Box::new(value));
        if set_result.is_err() {
            return Err(ExtensionsError::AlreadyInitialized);
        }

        let boxed_any = once_lock.get().ok_or(ExtensionsError::InternalError)?;
        let value_ref = boxed_any
            .downcast_ref::<T>()
            .ok_or(ExtensionsError::InternalError)?;

        // SAFETY: Safe because values are stored in Box on heap with stable addresses,
        // can only be inserted once, and cannot be removed. See extend_lifetime() for details.
        Ok(unsafe { Self::extend_lifetime(value_ref) })
    }


    /// Get a reference to a value of type `T` previously inserted.
    ///
    /// Returns a direct reference with the lifetime of the `Extensions` instance.
    /// This is safe because values can only be inserted once and cannot be removed.
    ///
    /// # Errors
    ///
    /// Returns `ExtensionsError::Poisoned` if the internal lock is poisoned.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use vc_core::{Extensions, ExtensionsError};
    /// let extensions = Extensions::new();
    /// assert_eq!(extensions.get::<i32>().unwrap(), None);
    /// 
    /// extensions.get_or_init(|| 5i32).unwrap();
    /// assert_eq!(extensions.get::<i32>().unwrap().unwrap(), &5i32);
    /// ```
    pub fn get<T: Send + Sync + 'static>(&self) -> Result<Option<&T>, ExtensionsError> {
        let once_lock = {
            let map = self.map.read()?;
            let Some(once_lock) = map.get(&TypeId::of::<T>()) else {
                return Ok(None);
            };
            Arc::clone(once_lock)
        };

        let Some(boxed_any) = once_lock.get() else {
            return Ok(None);
        };
        let value_ref = boxed_any.downcast_ref::<T>()
            .ok_or(ExtensionsError::InternalError)?;

        // SAFETY: Safe because values are stored in Box on heap with stable addresses,
        // can only be inserted once, and cannot be removed. See extend_lifetime() for details.
        Ok(Some(unsafe { Self::extend_lifetime(value_ref) }))
    }

    /// Get a value of type `T` with lazy initialization.
    ///
    /// This method provides lazy initialization with concurrent access. The initializer
    /// function may be called multiple times in rare race conditions, but the final
    /// result will be correct. Returns a direct reference with the lifetime of the
    /// `Extensions` instance.
    ///
    /// # Safety and Performance
    ///
    /// - The `init` function should be **idempotent** (safe to call multiple times)
    /// - Initialization occurs without holding the map lock to avoid lock contention
    /// - If `init` panics, the `OnceLock` remains uninitialized and subsequent calls will retry
    /// - Read locks are not poisoned by panics in `init`
    ///
    /// # Errors
    ///
    /// Returns `ExtensionsError::Poisoned` if the internal lock is poisoned.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use vc_core::Extensions;
    /// let extensions = Extensions::new();
    ///
    /// // The init function should be idempotent (safe to call multiple times)
    /// let value_ref = extensions.get_or_init::<i32, _>(|| {
    ///     println!("Initializing expensive resource (may be called multiple times)");
    ///     42i32
    /// }).unwrap().unwrap();
    /// assert_eq!(*value_ref, 42);
    ///
    /// // Subsequent calls return the same value without calling the initializer again
    /// let value_ref2 = extensions.get_or_init::<i32, _>(|| {
    ///     println!("This should not print - already initialized");
    ///     99i32
    /// }).unwrap().unwrap();
    /// assert_eq!(*value_ref2, 42); // Still 42, not 99
    /// ```
    pub fn get_or_init<T: Send + Sync + 'static, I>(&self, init: I) -> Result<Option<&T>, ExtensionsError>
    where
        I: FnOnce() -> T,
    {
        let type_id = TypeId::of::<T>();

        let existing_once_lock = {
            let map = self.map.read()?;
            map.get(&type_id).map(Arc::clone)
        };

        let once_lock = if let Some(once_lock) = existing_once_lock {
            once_lock
        } else {
            let mut map = self.map.write()?;
            let entry = map
                .entry(type_id)
                .or_insert_with(|| Arc::new(OnceLock::new()));
            Arc::clone(entry)
        };

        let boxed_any = once_lock.get_or_init(|| Box::new(init()));
        let value_ref = boxed_any.downcast_ref::<T>()
            .ok_or(ExtensionsError::InternalError)?;

        // SAFETY: Safe because values are stored in Box on heap with stable addresses,
        // can only be inserted once, and cannot be removed. See extend_lifetime() for details.
        Ok(Some(unsafe { Self::extend_lifetime(value_ref) }))
    }

    /// Get the number of extensions.
    ///
    /// Returns 0 if the internal lock is poisoned (a thread panicked while
    /// holding the lock).
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use vc_core::Extensions;
    /// let extensions = Extensions::new();
    /// assert_eq!(extensions.len(), 0);
    /// extensions.get_or_init(|| 5i32).unwrap();
    /// assert_eq!(extensions.len(), 1);
    /// ```
    pub fn len(&self) -> usize {
        match self.map.read()
        {
            Ok(map) => map.len(),
            Err(_) => 0,
        }
    }

    /// Check if the extensions are empty.
    ///
    /// Returns true if the internal lock is poisoned (a thread panicked while
    /// holding the lock).
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use vc_core::Extensions;
    /// let extensions = Extensions::new();
    /// assert!(extensions.is_empty());
    /// extensions.get_or_init(|| 5i32).unwrap();
    /// assert!(!extensions.is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        match self.map.read()
        {
            Ok(map) => map.is_empty(),
            Err(_) => true,
        }
    }
}

impl fmt::Debug for Extensions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let len = self.len();
        f.debug_struct("Extensions")
            .field("len", &len)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn test_get_or_init_and_get() {
        let extensions = Extensions::new();
        let value_ref = extensions.get_or_init(|| 42i32).unwrap().unwrap();
        assert_eq!(*value_ref, 42);
        let value_ref2 = extensions.get::<i32>().unwrap().unwrap();
        assert_eq!(*value_ref2, 42);
    }

    #[test]
    fn test_basic_operations() {
        let extensions = Extensions::new();
        
        // Test empty
        assert!(extensions.is_empty());
        assert_eq!(extensions.len(), 0);
        
        // Test insert
        assert!(extensions.get_or_init(|| 42i32).is_ok());
        assert!(!extensions.is_empty());
        assert_eq!(extensions.len(), 1);
        
        // Test get for existing and non-existing types
        assert_eq!(extensions.get::<i32>().unwrap(), Some(&42));
        assert_eq!(extensions.get::<String>().unwrap(), None);
        
        // Test simple retrieval
        let value_ref = extensions.get::<i32>().unwrap().unwrap();
        assert_eq!(*value_ref, 42);
        println!("Got reference successfully: {}", value_ref);
        
        // Test that second insert fails
        assert!(extensions.get_or_init(|| {
            panic!("Should not be called");
            #[allow(unreachable_code)]
            99i32
        }).is_ok());
        
        // Value should still be the original
        let value_ref = extensions.get::<i32>().unwrap().unwrap();
        assert_eq!(*value_ref, 42);
    }

    #[test]
    fn test_multiple_types() {
        let extensions = Extensions::new();
        
        extensions.get_or_init(|| 42i32).unwrap();
        extensions.get_or_init(|| "hello".to_string()).unwrap();
        extensions.get_or_init(|| 3.14f64).unwrap();
        
        assert_eq!(extensions.len(), 3);
        
        let int_ref = extensions.get::<i32>().unwrap().unwrap();
        assert_eq!(*int_ref, 42);
        
        let string_ref = extensions.get::<String>().unwrap().unwrap();
        assert_eq!(*string_ref, "hello");
        
        let float_ref = extensions.get::<f64>().unwrap().unwrap();
        assert_eq!(*float_ref, 3.14);
    }

    #[test]
    fn test_get_or_init() {
        let extensions = Extensions::new();
        let call_count = Arc::new(AtomicUsize::new(0));
        let call_count_clone = Arc::clone(&call_count);
        
        // First call should initialize
        let value_ref = extensions.get_or_init(|| {
            call_count_clone.fetch_add(1, Ordering::SeqCst);
            42i32
        }).unwrap();
        assert_eq!(*value_ref.unwrap(), 42);
        assert_eq!(call_count.load(Ordering::SeqCst), 1);
        
        // Second call should return the same value without calling init again
        let call_count_clone2 = Arc::clone(&call_count);
        let value_ref2 = extensions.get_or_init(|| {
            call_count_clone2.fetch_add(1, Ordering::SeqCst);
            100i32 // Different value, but should not be used
        }).unwrap();
        assert_eq!(*value_ref2.unwrap(), 42); // Same as first call
        assert_eq!(call_count.load(Ordering::SeqCst), 1); // No additional calls
    }

    #[test]
    fn test_get_nonexistent() {
        let extensions = Extensions::new();
        
        assert_eq!(extensions.get::<i32>().unwrap(), None);
        assert_eq!(extensions.get::<String>().unwrap(), None);
    }

    #[test]
    fn test_no_second_init() {
        let extensions = Extensions::new();
        
        // First insert succeeds
        assert!(extensions.get_or_init(|| 42i32).is_ok());
        
        let result = extensions.get_or_init(|| {
            panic!("Should not be called");
            #[allow(unreachable_code)]
            100i32
        });
        assert!(result.is_ok());
        
        // Original value is preserved
        assert_eq!(extensions.get::<i32>().unwrap(), Some(&42));
    }

    #[test]
    fn test_concurrent_get_or_init() {
        let extensions = Arc::new(Extensions::new());
        let num_threads = 10;
        let call_count = Arc::new(AtomicUsize::new(0));
        
        let handles: Vec<_> = (0..num_threads)
            .map(|_| {
                let extensions = Arc::clone(&extensions);
                let call_count = Arc::clone(&call_count);
                thread::spawn(move || {
                    let value_ref = extensions.get_or_init(|| {
                        call_count.fetch_add(1, Ordering::SeqCst);
                        thread::sleep(Duration::from_millis(10)); // Simulate expensive operation
                        42i32
                    }).unwrap();
                    *value_ref.unwrap()
                })
            })
            .collect();
        
        let results: Vec<i32> = handles.into_iter().map(|h| h.join().unwrap()).collect();
        
        // All threads should get the same value
        assert!(results.iter().all(|&x| x == 42));
        
        // The initializer may be called multiple times due to race conditions,
        // but OnceLock ensures only one value is stored
        assert!(call_count.load(Ordering::SeqCst) >= 1);
    }

    #[test]
    fn test_concurrent_access() {
        let extensions = Arc::new(Extensions::new());
        let num_threads = 5;
        let operations_per_thread = 10;
        
        // Pre-populate with some values
        extensions.get_or_init(|| "shared_string".to_string()).unwrap();
        extensions.get_or_init(|| 100i32).unwrap();
        
        let handles: Vec<_> = (0..num_threads)
            .map(|thread_id| {
                let extensions = Arc::clone(&extensions);
                thread::spawn(move || {
                    for i in 0..operations_per_thread {
                        // Read operations
                        if let Ok(string_ref) = extensions.get::<String>() {
                            assert_eq!(*string_ref.unwrap(), "shared_string");
                        }
                        
                        if let Ok(int_ref) = extensions.get::<i32>() {
                            assert_eq!(*int_ref.unwrap(), 100);
                        }
                        
                        // Lazy initialization (should only happen once per type)
                        // Use Vec<String> to avoid conflict with the String type
                        let computed_ref = extensions.get_or_init(|| {
                            thread::sleep(Duration::from_millis(1));
                            vec![format!("computed_value_{}", thread_id * operations_per_thread + i)]
                        }).unwrap();
                        
                        // All threads should get the same computed value
                        assert!(computed_ref.unwrap()[0].starts_with("computed_value_"));
                        
                        thread::sleep(Duration::from_nanos(100));
                    }
                })
            })
            .collect();
        
        for handle in handles {
            handle.join().unwrap();
        }
        
        // Should have original values plus the computed Vec<String>
        assert!(extensions.len() >= 3);
        assert!(extensions.get::<String>().is_ok());
        assert!(extensions.get::<i32>().is_ok());
        assert!(extensions.get::<Vec<String>>().is_ok());
    }

    #[test]
    fn test_service_content_use_case() {
        // Simulate the ServiceContent use case
        #[derive(Debug, PartialEq)]
        struct ServiceContent {
            session_manager: String,
            property_collector: String,
            root_folder: String,
        }
        
        let extensions = Extensions::new();
        
        // Simulate first access - should initialize
        let service_content = extensions.get_or_init(|| {
            println!("Initializing ServiceContent (expensive operation)");
            ServiceContent {
                session_manager: "SessionManager-123".to_string(),
                property_collector: "PropertyCollector-456".to_string(),
                root_folder: "RootFolder-789".to_string(),
            }
        }).unwrap();
        
        assert_eq!(service_content.unwrap().session_manager, "SessionManager-123");
        
        // Simulate second access - should reuse existing
        let service_content2 = extensions.get_or_init(|| -> ServiceContent {
            panic!("Should not be called on second access")
        }).unwrap();
        
        assert_eq!(service_content2.unwrap().session_manager, "SessionManager-123");
        
        // Both references should point to the same data
        assert_eq!(service_content.unwrap().property_collector, service_content2.unwrap().property_collector);
    }

    #[test]
    fn test_internal_error_variant() {
        // Test that InternalError variant exists and can be displayed
        let error = ExtensionsError::InternalError;
        let error_message = format!("{}", error);
        assert_eq!(error_message, "Internal error in Extensions");

        // Test that InternalError implements Debug
        let debug_message = format!("{:?}", error);
        assert!(debug_message.contains("InternalError"));

        // Test that InternalError implements PartialEq
        assert_eq!(error, ExtensionsError::InternalError);
    }

    #[test]
    fn test_concurrent_len_is_empty() {
        let extensions = Arc::new(Extensions::new());
        let num_threads = 10;
        let operations_per_thread = 100;

        // Pre-populate with some values
        extensions.get_or_init(|| 42i32).unwrap();
        extensions.get_or_init(|| "test".to_string()).unwrap();

        let handles: Vec<_> = (0..num_threads)
            .map(|_| {
                let extensions = Arc::clone(&extensions);
                thread::spawn(move || {
                    for _ in 0..operations_per_thread {
                        // Test len() concurrently
                        let len = extensions.len();
                        assert!(len >= 2);

                        // Test is_empty() concurrently
                        let is_empty = extensions.is_empty();
                        assert!(!is_empty);

                        thread::sleep(Duration::from_nanos(10));
                    }
                })
            })
            .collect();

        for handle in handles {
            handle.join().unwrap();
        }

        // Final check
        assert_eq!(extensions.len(), 2);
        assert!(!extensions.is_empty());
    }

    #[test]
    fn test_init_panic_recovery() {
        let extensions = Extensions::new();

        // First call should panic during initialization
        let result = std::panic::catch_unwind(|| {
            extensions.get_or_init::<i32, _>(|| {
                panic!("Simulated panic in init");
                #[allow(unreachable_code)]
                54i32
            })
        });

        // Should have panicked
        assert!(result.is_err());

        // Check that NotFound error is returned even though OnceCell is likely
        // in existence but empty
        assert_eq!(extensions.get::<i32>(), Ok(None));

        // Second call should succeed because OnceLock should retry
        let value_ref = extensions.get_or_init::<i32, _>(|| {
            42i32
        }).unwrap().unwrap();

        assert_eq!(*value_ref, 42);
    }

    #[test]
    fn test_very_high_contention() {
        let extensions = Arc::new(Extensions::new());
        let num_threads = 50;
        let operations_per_thread = 20;

        let handles: Vec<_> = (0..num_threads)
            .map(|thread_id| {
                let extensions = Arc::clone(&extensions);
                thread::spawn(move || {
                    for i in 0..operations_per_thread {
                        // Mix of different operations to create high contention
                        match thread_id as usize % 3 {
                            0 => {
                                // Try to get or initialize
                                let _ = extensions.get_or_init::<String, _>(|| {
                                    thread::sleep(Duration::from_nanos(1));
                                    format!("computed_{}_{}", thread_id, i)
                                });
                            }
                            1 => {
                                // Check length
                                let _ = extensions.len();
                            }
                            2 => {
                                // Check if empty
                                let _ = extensions.is_empty();
                            }
                            _ => unreachable!(), // This should never happen
                        }

                        // Small delay to increase contention
                        thread::sleep(Duration::from_micros(10));
                    }
                })
            })
            .collect();

        // Wait for all threads to complete
        for handle in handles {
            handle.join().unwrap();
        }

        // Should have at least some items
        let final_len = extensions.len();
        assert!(final_len > 0);

        // All operations should have completed without deadlocks
        println!("Final extensions length: {}", final_len);
    }

    #[test]
    fn test_poisoned_lock() {
        // Test that operations handle poisoned locks correctly
        let extensions = Arc::new(Extensions::new());
        let extensions_clone = Arc::clone(&extensions);

        let result = std::panic::catch_unwind(|| {
            let mut guard = extensions_clone.map.write().unwrap();
            guard.insert(TypeId::of::<i32>(), OnceLock::new().into());
            panic!("Panic during write"); // This actually poisons
        });

        assert!(result.is_err());

        // get() and get_or_init() return Poisoned error
        assert_eq!(extensions.get::<i32>(), Err(ExtensionsError::Poisoned));
        assert_eq!(extensions.get_or_init::<i32, _>(|| {
            panic!("Should not be called");
            #[allow(unreachable_code)]
            42i32
        }), Err(ExtensionsError::Poisoned));

        // len() and is_empty() behave as if empty on poisoned lock
        assert_eq!(extensions.len(), 0);
        assert_eq!(extensions.is_empty(), true);
    }

    #[test]
    fn test_no_deadlock_on_recursive_access_pre_populated() {
        let extensions = Arc::new(Extensions::new());
        let extensions2 = Arc::clone(&extensions);
        extensions.get_or_init(|| "hello".to_string()).unwrap();
        
        let ultimate_answer = extensions.get_or_init(|| {
            extensions2.get::<String>().unwrap();
            42i32
        }).unwrap().unwrap();
        assert_eq!(*ultimate_answer, 42);
    }
    // Deadlock on recursive initialization for the same type:
    // OnceLock is not re-entrant. If an initializer tries to call get_or_init
    // for the same type, it will wait on itself and deadlock.
    // #[test]
    // fn test_no_deadlock_on_recursive_access() {
    //     let extensions = Arc::new(Extensions::new());
    //     let extensions2 = Arc::clone(&extensions);
        
    //     let ultimate_answer = extensions.get_or_init(|| {
    //         extensions2.get_or_init(|| {
    //             "hello".to_string()
    //         })
    //         .unwrap();
    //         42i32
    //     }).unwrap();
    //     assert_eq!(*ultimate_answer, 42);
    // }

    #[test]
    fn test_reference_lifetime_independence() {
        // Test that references returned by get() are independent of lock guards
        let extensions = Extensions::new();
        extensions.get_or_init(|| 42i32).unwrap();
        
        // Get multiple references - should all be valid simultaneously
        let ref1 = extensions.get::<i32>().unwrap().unwrap();
        let ref2 = extensions.get::<i32>().unwrap().unwrap();
        let ref3 = extensions.get_or_init::<i32, _>(|| {
            panic!("Should not be called");
            #[allow(unreachable_code)]
            0
        }).unwrap().unwrap();
        
        // All references should be valid and point to the same value
        assert_eq!(*ref1, 42);
        assert_eq!(*ref2, 42);
        assert_eq!(*ref3, 42);
        assert_eq!(*ref1 + *ref2 + *ref3, 126);
    }

    #[test]
    fn test_concurrent_different_types() {
        // Test that concurrent initialization of different types doesn't cause issues
        let extensions = Arc::new(Extensions::new());
        let num_threads = 10;

        let handles: Vec<_> = (0..num_threads)
            .map(|thread_id| {
                let extensions = Arc::clone(&extensions);
                thread::spawn(move || {
                    // Each thread initializes a unique type based on its ID
                    match thread_id % 5 {
                        0 => {
                            extensions.get_or_init(|| 42i32).unwrap();
                            extensions.get::<i32>().unwrap();
                        }
                        1 => {
                            extensions.get_or_init(|| "thread_string".to_string()).unwrap();
                            extensions.get::<String>().unwrap();
                        }
                        2 => {
                            extensions.get_or_init(|| 3.14f64).unwrap();
                            extensions.get::<f64>().unwrap();
                        }
                        3 => {
                            extensions.get_or_init(|| true).unwrap();
                            extensions.get::<bool>().unwrap();
                        }
                        4 => {
                            extensions.get_or_init(|| vec![1, 2, 3]).unwrap();
                            extensions.get::<Vec<i32>>().unwrap();
                        }
                        _ => unreachable!(),
                    }
                })
            })
            .collect();

        for handle in handles {
            handle.join().unwrap();
        }

        // All types should be present
        assert_eq!(extensions.len(), 5);
        assert_eq!(*extensions.get::<i32>().unwrap().unwrap(), 42);
        assert_eq!(*extensions.get::<String>().unwrap().unwrap(), "thread_string");
        assert_eq!(*extensions.get::<f64>().unwrap().unwrap(), 3.14);
        assert_eq!(*extensions.get::<bool>().unwrap().unwrap(), true);
        assert_eq!(*extensions.get::<Vec<i32>>().unwrap().unwrap(), vec![1, 2, 3]);
    }
}

#[cfg(loom)]
mod loom_tests {
    use super::Extensions;
    use loom::sync::Arc;
    use loom::thread;
    
    /// Test concurrent initialization of the same type.
    /// Two threads race to initialize an i32, but OnceLock ensures only one value is stored.
    #[test]
    fn test_concurrent_init_same_type() {
        loom::model(|| {
            let extensions = Arc::new(Extensions::new());
            let e1 = extensions.clone();
            let e2 = extensions.clone();
            
            let h1 = thread::spawn(move || {
                *e1.get_or_init(|| 42i32).unwrap().unwrap()
            });
            
            let h2 = thread::spawn(move || {
                *e2.get_or_init(|| 43i32).unwrap().unwrap()
            });
            
            let r1 = h1.join().unwrap();
            let r2 = h2.join().unwrap();
            
            // Both should get the same value
            assert_eq!(r1, r2);
        });
    }
    
    /// Test concurrent initialization of different types.
    /// This exercises the HashMap insertion path and ensures no races in the slow path.
    #[test]
    fn test_concurrent_init_different_types() {
        loom::model(|| {
            let extensions = Arc::new(Extensions::new());
            let e1 = extensions.clone();
            let e2 = extensions.clone();
            
            let h1 = thread::spawn(move || {
                *e1.get_or_init(|| 42i32).unwrap().unwrap()
            });
            
            let h2 = thread::spawn(move || {
                *e2.get_or_init(|| true).unwrap().unwrap()
            });
            
            let r1 = h1.join().unwrap();
            let r2 = h2.join().unwrap();
            
            assert_eq!(r1, 42);
            assert_eq!(r2, true);
        });
    }
    
    /// Test reading with get() while another thread is initializing.
    /// This ensures the fast path (read lock) doesn't interfere with initialization.
    #[test]
    fn test_get_while_initializing() {
        loom::model(|| {
            let extensions = Arc::new(Extensions::new());
            let e1 = extensions.clone();
            let e2 = extensions.clone();
            
            let h1 = thread::spawn(move || {
                e1.get_or_init(|| 42i32).unwrap().map(|v| *v)
            });
            
            let h2 = thread::spawn(move || {
                e2.get::<i32>().unwrap().map(|v| *v)
            });
            
            let r1 = h1.join().unwrap();
            let r2 = h2.join().unwrap();
            
            // r1 should always succeed
            assert_eq!(r1.unwrap(), 42);
            
            // r2 might be None (if it ran before initialization) or Some(42)
            if let Some(val) = r2 {
                assert_eq!(val, 42);
            }
        });
    }
    
    /// Test the double-check pattern with three threads racing to initialize.
    /// This is critical for testing the slow path where multiple threads might
    /// race to create the OnceLock entry in the HashMap.
    #[test]
    fn test_double_check_pattern() {
        loom::model(|| {
            let extensions = Arc::new(Extensions::new());
            let e1 = extensions.clone();
            let e2 = extensions.clone();
            let e3 = extensions.clone();
            
            let h1 = thread::spawn(move || {
                *e1.get_or_init(|| 100i32).unwrap().unwrap()
            });
            
            let h2 = thread::spawn(move || {
                *e2.get_or_init(|| 200i32).unwrap().unwrap()
            });
            
            let h3 = thread::spawn(move || {
                *e3.get_or_init(|| 300i32).unwrap().unwrap()
            });
            
            let r1 = h1.join().unwrap();
            let r2 = h2.join().unwrap();
            let r3 = h3.join().unwrap();
            
            // All threads should get the same value (whichever initialized first)
            assert_eq!(r1, r2);
            assert_eq!(r2, r3);
            assert!(r1 == 100 || r1 == 200 || r1 == 300);
        });
    }
    
    /// Test that multiple concurrent reads are safe and return consistent values.
    #[test]
    fn test_concurrent_reads() {
        loom::model(|| {
            let extensions = Arc::new(Extensions::new());
            
            // Pre-initialize
            extensions.get_or_init(|| 42i32).unwrap();
            
            let e1 = extensions.clone();
            let e2 = extensions.clone();
            
            let h1 = thread::spawn(move || {
                *e1.get::<i32>().unwrap().unwrap()
            });
            
            let h2 = thread::spawn(move || {
                *e2.get::<i32>().unwrap().unwrap()
            });
            
            let r1 = h1.join().unwrap();
            let r2 = h2.join().unwrap();
            
            assert_eq!(r1, 42);
            assert_eq!(r2, 42);
        });
    }
}