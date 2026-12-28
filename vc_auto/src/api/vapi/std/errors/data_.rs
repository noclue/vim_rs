// Auto-generated data structures

/// The Vapi.Std.Errors.AlreadyExists error indicates that an attempt was made to create an entity but the entity already exists. Typically the entity has a name or identifier that is required to be unique in some context, but there is already an entity with that name or identifier in that context. 
///
///  Examples: 
///    - Trying to create a new tag category when a tag category with the specified name already exists.
///    - Trying to create a new tag in tag category when a tag with the specified name already exists the tag category.
///    - Trying to create a LUN with a specific UUID on a node (for replication purposes) when a LUN with that UUID already exists on the node.
///    - Trying to create a file in a directory or move or copy a file to a directory when a file with that name already exists in the directory. 
///
#[derive(Debug)]
pub struct AlreadyExists {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for AlreadyExists {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<AlreadyExists> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<AlreadyExists>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(AlreadyExists {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b AlreadyExists,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for AlreadyExists {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl AlreadyExists {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `ALREADY_EXISTS`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.AlreadyInDesiredState error indicates that an attempt to change the state of a resource or service had no effect because the resource or service is already in the desired state. 
///
///  Examples: 
///    - Trying to power on a virtual machine that is already powered on.
///
#[derive(Debug)]
pub struct AlreadyInDesiredState {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for AlreadyInDesiredState {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<AlreadyInDesiredState> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<AlreadyInDesiredState>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(AlreadyInDesiredState {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b AlreadyInDesiredState,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for AlreadyInDesiredState {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl AlreadyInDesiredState {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `ALREADY_IN_DESIRED_STATE`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.ArgumentLocations schema describes which part(s) of the input to the operation caused the error. 
///
///  Some types of errors are caused by the value of one of the inputs to the operation, possibly due to an interaction with other inputs to the operation. 
///
///  This schema is intended to be used as the payload to identify those inputs when the operation reports errors like *Vapi.Std.Errors.InvalidArgument* or *Vapi.Std.Errors.NotFound*. See *Vapi.Std.Errors.Error.data*.
#[derive(Debug)]
pub struct ArgumentLocations {
    /// String describing the location of the input that triggered the error.
    pub primary: String,
    /// List (possibly empty) of strings describing the locations of other inputs that caused the the primary input to trigger the error.
    pub secondary: Vec<String>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ArgumentLocations {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ArgumentLocations> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    primary: ::core::option::Option::None,
                    secondary: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ArgumentLocations>,
        primary: ::core::option::Option<String>,
        secondary: ::core::option::Option<Vec<String>>,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "primary" if self.primary.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.primary),
                    )
                }
                "primary" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "secondary" if self.secondary.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.secondary),
                    )
                }
                "secondary" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(ArgumentLocations {
                primary: self.primary.take().ok_or(::midiserde::protocol::Error)?,
                secondary: self.secondary.take().ok_or(::midiserde::protocol::Error)?,
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["primary", "secondary"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ArgumentLocations,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            ::core::matches!(midiserde_index, 0usize..= 1usize)
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("primary"),
                        &self.midiserde_data.primary,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("secondary"),
                        &self.midiserde_data.secondary,
                    ))
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 2usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for ArgumentLocations {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl ArgumentLocations {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(primary: impl Into<String>, secondary: Vec<String>) -> Self {
        Self {
            primary: primary.into(),
            secondary,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.Canceled error indicates that the operation canceled itself in response to an explicit request to do so. Operations being "canceled" for other reasons (for example the client connection was closed, a time out occured, or due to excessive resource consumption) should not report this error. 
///
///  Examples: 
///    - A user is monitoring the progress of the operation in a GUI and sees that it is likely to take longer than he is willing to wait and clicks the cancel button. 
///    - A user invokes the operation using a command-line tool and decides that she didn't really want to invoke that operation, and presses CTRL-c. 
///
///
///  Counterexamples: 
///    - The client's connection to the server was closed. Reporting an error is pointless since the client will not receive the error response because the connection has been closed. 
///    - The request is taking longer than some amount of time. The *Vapi.Std.Errors.TimedOut* error would be reported if the time was specified as part of the input or is documented in the API contract. 
///
#[derive(Debug)]
pub struct Canceled {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for Canceled {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<Canceled> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Canceled>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(Canceled {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b Canceled,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for Canceled {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl Canceled {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `CANCELED`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.ConcurrentChange error indicates that a data structure, entity, or resource has been modified since some earlier point in time. Typically this happens when the client is doing the *write* portion of a read-modify-write sequence and indicates that it wants the server to notify it if the data in the server has changed after it did the *read*, so that it can avoid overwriting that change inadvertantly.
#[derive(Debug)]
pub struct ConcurrentChange {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ConcurrentChange {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ConcurrentChange> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ConcurrentChange>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(ConcurrentChange {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ConcurrentChange,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for ConcurrentChange {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl ConcurrentChange {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `CONCURRENT_CHANGE`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.Error error describes theproperties common to all standard errors. 
///
///  This error serves two purposes: 
///    1. It is the error that clients in many programming languages can catch to handle all standard errors. Typically those clients will display one or more of the localizable messages from *Vapi.Std.Errors.Error.messages* to a human. 
///    2. It is the error that operations can report when they need to report some error, but the error doesn't fit into any other standard error, and in fact the only reasonable way for a client to react to the error is to display the message(s) to a human. 
///
///
/// Discriminator field `error_type` identifies the concrete type. Decode this base first, then convert after checking the tag.
#[derive(Debug)]
pub struct Error {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for Error {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<Error> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Error>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(Error {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b Error,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for Error {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl Error {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `ERROR`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.FeatureInUse error indicates that an action cannot be completed because a feature is in use. 
///
///  Examples: 
///    - Trying to disable snapshots on a virtual machine which has a snapshot. 
///    - Trying to downgrade a license that has licensed features that are in use. 
///
#[derive(Debug)]
pub struct FeatureInUse {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for FeatureInUse {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<FeatureInUse> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<FeatureInUse>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(FeatureInUse {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b FeatureInUse,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for FeatureInUse {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl FeatureInUse {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `FEATURE_IN_USE`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.FileLocations schema identifies the file(s) that caused the operation to report the error. 
///
///  Some types of errors are caused by a problem with one or more files. This schema is intended to be used as the payload to identify those files when the operation reports errors like *Vapi.Std.Errors.NotFound*. See *Vapi.Std.Errors.Error.data*.
#[derive(Debug)]
pub struct FileLocations {
    /// String identifying the file that triggered the error.
    pub primary: String,
    /// List (possibly empty) of strings identifying other files that caused the primary file to trigger the error.
    pub secondary: Vec<String>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for FileLocations {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<FileLocations> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    primary: ::core::option::Option::None,
                    secondary: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<FileLocations>,
        primary: ::core::option::Option<String>,
        secondary: ::core::option::Option<Vec<String>>,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "primary" if self.primary.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.primary),
                    )
                }
                "primary" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "secondary" if self.secondary.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.secondary),
                    )
                }
                "secondary" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(FileLocations {
                primary: self.primary.take().ok_or(::midiserde::protocol::Error)?,
                secondary: self.secondary.take().ok_or(::midiserde::protocol::Error)?,
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["primary", "secondary"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b FileLocations,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            ::core::matches!(midiserde_index, 0usize..= 1usize)
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("primary"),
                        &self.midiserde_data.primary,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("secondary"),
                        &self.midiserde_data.secondary,
                    ))
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 2usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for FileLocations {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl FileLocations {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(primary: impl Into<String>, secondary: Vec<String>) -> Self {
        Self {
            primary: primary.into(),
            secondary,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.InternalServerError error indicates that the server encounters an unexpected condition that prevented it from fulfilling the request. 
///
///  This error is reported by the API infrastructure, so it could occur in response to the invocation of any operation. 
///
///  Examples: 
///    - The operation returns a value whose type doesn't match the type type the operation says it should return.
///    - The operation reports an error that is not included in the list of errors the operation says that it can report.
///
#[derive(Debug)]
pub struct InternalServerError {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for InternalServerError {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<InternalServerError> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<InternalServerError>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(InternalServerError {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b InternalServerError,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for InternalServerError {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl InternalServerError {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `INTERNAL_SERVER_ERROR`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.InvalidArgument error indicates that the values received for one or more parameters are not acceptable. 
///
///  This error is reported by the API infrastructure, so it could occur in response to the invocation of any operation. It may also be reported as the result of operation-specific validation. 
///
///  Examples: 
///    - A parameter has a value that is not of the expected type. 
///    - A parameter has a value that is not in the required range. 
///    - A parameter has a value that is not one of the specifically allowed strings. 
///    - One property of a schema is the tag for a tagged union, and has a specific value but another property of the schema that is required to be specified when the tag has that value is not specified, or another property of the schema that is required to be unspecified when the tag has that value is specified. 
///
///
///  Counterexamples: 
///    - Trying to create a new tag in tag category when a tag with the specified name already exists the tag category. The *Vapi.Std.Errors.AlreadyExists* error would be used instead. 
///    - Invoke the operation to retrieve information about a virtual machine, passing an id that does not identify an existing virtual machine. The *Vapi.Std.Errors.NotFound* error would be used instead. 
///    - Attempt to put a virtual machine into a folder that can only contain hosts. The *Vapi.Std.Errors.InvalidElementType* error would be used instead. 
///    - Attempt to attach a SCSI virtual disk to an IDE port. The *Vapi.Std.Errors.InvalidElementType* error would be used instead. 
///
#[derive(Debug)]
pub struct InvalidArgument {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for InvalidArgument {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<InvalidArgument> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<InvalidArgument>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(InvalidArgument {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b InvalidArgument,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for InvalidArgument {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl InvalidArgument {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `INVALID_ARGUMENT`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.InvalidElementConfiguration error indicates that an attempt to modify the configuration of an element or a group containing the element failed due to the configuraton of the element. 
///
///  A typical case is when the operation is am attempt to change the group membership of the element fails, in which case a configuration change on the element may allow the group membership change to succeed. 
///
///  Examples: 
///    - Attempt to move a host with a fault tolerant virtual machine out of a cluster (i.e. make the host a standalone host). 
///    - Attempt to remove a host from a DRS cluster without putting the host into maintenance mode. 
///
#[derive(Debug)]
pub struct InvalidElementConfiguration {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for InvalidElementConfiguration {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor
    for MidiserdePlace<InvalidElementConfiguration> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<
            InvalidElementConfiguration,
        >,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(InvalidElementConfiguration {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b InvalidElementConfiguration,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for InvalidElementConfiguration {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl InvalidElementConfiguration {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `INVALID_ELEMENT_CONFIGURATION`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.InvalidElementType error indicates that the server was unable to fulfil the request because an element of a specific type cannot be a member of particular group. 
///
///  This error could be reported, for example, if an attempt is made to put an element into the wrong type of container. 
///
///  Examples: 
///    - Attempt to put a virtual machine into a folder that can only contain hosts. 
///    - Attempt to attach a SCSI virtual disk to an IDE port. 
///   Counterexamples: 
///    - A parameter has a value that is not of the expected type. The *Vapi.Std.Errors.InvalidArgument* error would be used instead. 
///
#[derive(Debug)]
pub struct InvalidElementType {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for InvalidElementType {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<InvalidElementType> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<InvalidElementType>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(InvalidElementType {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b InvalidElementType,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for InvalidElementType {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl InvalidElementType {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `INVALID_ELEMENT_TYPE`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.InvalidRequest error indicates that the request is malformed in such a way that the server is unable to process it. 
///
///  Examples: 
///    - The XML in a SOAP request is not well-formed so the server cannot parse the request. 
///    - The XML in a SOAP request is well-formed but does not match the structure required by the SOAP specification. 
///    - A JSON-RPC request is not valid JSON. 
///    - The JSON sent in a JSON-RPC request is not a valid JSON-RPC Request object. 
///    - The Request object from a JSON-RPC request does not match the structure required by the API infrastructure. 
///
///
///  Counterexamples: 
///    - The parameter has a value that is not with the required range. The *Vapi.Std.Errors.InvalidArgument* error would be used instead. 
///    - The name of the operation specified in the request doesn't not match any known operation. The *Vapi.Std.Errors.NotFound* error would be used instead. 
///
///
///  Some transport protocols (for example JSON-RPC) include their own mechanism for reporting these kinds of errors, and the API infrastructure for a programming language may expose the errors using a language specific mechanism, so this error might not be used.
#[derive(Debug)]
pub struct InvalidRequest {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for InvalidRequest {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<InvalidRequest> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<InvalidRequest>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(InvalidRequest {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b InvalidRequest,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for InvalidRequest {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl InvalidRequest {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `INVALID_REQUEST`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.NotAllowedInCurrentState error indicates that the requested operation is not allowed with a resource or service in its current state. This could be because the operation is performing a configuration change that is not allowed in the current state or because operation itself is not allowed in the current state. 
///
///  Examples: 
///    - Trying to add a virtual device that cannot be hot plugged to a running virtual machine. 
///    - Trying to upgrade the virtual hardware version for a suspended virtual machine. 
///    - Trying to power off, reset, or suspend a virtual machine that is not powered on. 
///
///
///  Counterexamples: 
///    - Trying to power off a virtual machine that is in the process of being powered on. The *Vapi.Std.Errors.ResourceBusy* error would be used instead. 
///
#[derive(Debug)]
pub struct NotAllowedInCurrentState {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for NotAllowedInCurrentState {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor
    for MidiserdePlace<NotAllowedInCurrentState> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<
            NotAllowedInCurrentState,
        >,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(NotAllowedInCurrentState {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b NotAllowedInCurrentState,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for NotAllowedInCurrentState {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl NotAllowedInCurrentState {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `NOT_ALLOWED_IN_CURRENT_STATE`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.NotFound error indicates that a specified element could not be found. 
///
///  Examples: 
///    - Invoke the operation to retrieve information about a virtual machine, passing an id that does not identify an existing virtual machine. 
///    - Invoke the operation to modify the configuration of a virtual nic, passing an id that does not identify an existing virtual nic in the specified virtual machine. 
///    - Invoke the operation to remove a vswitch, passing an id that does not identify an existing vswitch. 
///
#[derive(Debug)]
pub struct NotFound {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for NotFound {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<NotFound> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<NotFound>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(NotFound {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b NotFound,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for NotFound {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl NotFound {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `NOT_FOUND`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.OperationNotFound error indicates that the operation specified in the request could not be found. 
///
///  Every API request specifies a service identifier and an operation identifier along with the parameters. If the API infrastructure is unable to find the requested resource or operation it reports this error. 
///
///  This error can be reported by the API infrastructure for any operation, but it is specific to the API infrastructure, and should never be reported by the implementation of any operation. 
///
///  Examples: 
///    - A client provides an invalid service or operation identifier when invoking the operation using a dynamic interface (for example REST). 
///    - A client invokes the operation from a resource, but that resource has not been installed. 
///
///
///  Counterexamples: 
///    - A client invokes a task scheduling operation, but provides an invalid service identifier or operation identifier. The *Vapi.Std.Errors.NotFound* error would be used instead. 
///
#[derive(Debug)]
pub struct OperationNotFound {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for OperationNotFound {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<OperationNotFound> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<OperationNotFound>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(OperationNotFound {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b OperationNotFound,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for OperationNotFound {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl OperationNotFound {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `OPERATION_NOT_FOUND`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.ResourceBusy error indicates that the operation could not be completed because a resource it needs is busy. 
///
///  Examples: 
///    - Trying to power off a virtual machine that is in the process of being powered on. 
///
///
///  Counterexamples: 
///    - Trying to remove a VMFS datastore when there is a virtual machine registered on any host attached to the datastore. The *Vapi.Std.Errors.ResourceInUse* error would be used instead. 
///
#[derive(Debug)]
pub struct ResourceBusy {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ResourceBusy {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ResourceBusy> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ResourceBusy>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(ResourceBusy {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ResourceBusy,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for ResourceBusy {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl ResourceBusy {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `RESOURCE_BUSY`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.ResourceInUse error indicates that the operation could not be completed because a resource is in use. 
///
///  Examples: 
///    - Trying to remove a VMFS datastore when the is a virtual machine registered on any host attached to the datastore. 
///    - Trying to add a virtual switch if the physical network adapter being bridged is already in use. 
///
///
///  Counterexamples: 
///    - Trying to power off a virtual machine that is in the process of being powered on. The *Vapi.Std.Errors.ResourceBusy* error would be used instead. 
///
#[derive(Debug)]
pub struct ResourceInUse {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ResourceInUse {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ResourceInUse> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ResourceInUse>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(ResourceInUse {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ResourceInUse,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for ResourceInUse {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl ResourceInUse {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `RESOURCE_IN_USE`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.ResourceInaccessible error indicates that the operation could not be completed because an entity is not accessible. 
///
///  Examples: 
///    - Attempt to invoke some operation on a virtual machine when the virtual machine's configuration file is not accessible (for example due to a storage APD condition). 
///
///
///  Counterexamples: 
///    - Attempt to invoke some operation when the server is too busy. The *Vapi.Std.Errors.ServiceUnavailable* error would be used instead. 
///    - Attempt to invoke some operation when the server is undergoing maintenance. The *Vapi.Std.Errors.ServiceUnavailable* error would be used instead. 
///    - Some operation fails to contact VMware Tools running inside the virtual machine. The *Vapi.Std.Errors.ServiceUnavailable* error would be used instead. 
///
#[derive(Debug)]
pub struct ResourceInaccessible {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ResourceInaccessible {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ResourceInaccessible> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ResourceInaccessible>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(ResourceInaccessible {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ResourceInaccessible,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for ResourceInaccessible {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl ResourceInaccessible {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `RESOURCE_INACCESSIBLE`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.ServiceUnavailable error indicates that the resource is unavailable. 
///
///  Examples: 
///    - Attempt to invoke a operation when the server is too busy. 
///    - Attempt to invoke a operation when the server is undergoing maintenance. 
///    - An operation fails to contact VMware Tools running inside the virtual machine. 
///
///
///  Counterexamples: 
///    - A client provides an invalid service or operation identifier when invoking the operation using a dynamic interface (for example REST). The *Vapi.Std.Errors.OperationNotFound* error would be used instead. 
///    - A client invokes the operation from the resource, but that resource has not been installed. The *Vapi.Std.Errors.OperationNotFound* error would be used instead. 
///
#[derive(Debug)]
pub struct ServiceUnavailable {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ServiceUnavailable {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ServiceUnavailable> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ServiceUnavailable>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(ServiceUnavailable {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ServiceUnavailable,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for ServiceUnavailable {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl ServiceUnavailable {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `SERVICE_UNAVAILABLE`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.TimedOut error indicates that the operation did not complete within the allowed amount of time. The allowed amount of time might be: 
///    - provided by the client as an input parameter. 
///    - a fixed limit of the resource implementation that is a documented part of the contract of the resource. 
///    - a configurable limit used by the implementation of the resource. 
///    - a dynamic limit computed by the implementation of the resource. 
///   The operation may or may not complete after the Vapi.Std.Errors.TimedOut error was reported. 
///
///  Examples: 
///    - The operation was unable to complete within the timeout duration specified by a parameter of the operation. 
///
///
///  Counterexamples: 
///    - A server implementation that puts requests into a queue before dispatching them might delete a request from the queue if it doesn't get dispatched within *n* minutes. The *Vapi.Std.Errors.ServiceUnavailable* error would be used instead. 
///
#[derive(Debug)]
pub struct TimedOut {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for TimedOut {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<TimedOut> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<TimedOut>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(TimedOut {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b TimedOut,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for TimedOut {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl TimedOut {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `TIMED_OUT`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.TransientIndication schema indicates whether or not the error is transient. 
///
///  Some types of errors are transient in certain situtations and not transient in other situtations. This error payload can be used to indicate to clients whether a particular error is transient. See *Vapi.Std.Errors.Error.data*.
#[derive(Debug)]
pub struct TransientIndication {
    /// Indicates that the error this schema is attached to is transient.
    pub is_transient: bool,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for TransientIndication {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<TransientIndication> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    is_transient: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<TransientIndication>,
        is_transient: ::core::option::Option<bool>,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "is_transient" if self.is_transient.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.is_transient),
                    )
                }
                "is_transient" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(TransientIndication {
                is_transient: self
                    .is_transient
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["is_transient"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b TransientIndication,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            ::core::matches!(midiserde_index, 0usize)
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("is_transient"),
                        &self.midiserde_data.is_transient,
                    ))
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 1usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for TransientIndication {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl TransientIndication {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(is_transient: bool) -> Self {
        Self {
            is_transient,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.UnableToAllocateResource error indicates that the operation failed because it was unable to allocate or acquire a required resource. 
///
///  Examples: 
///    - Trying to power on a virtual machine when there are not enough licenses to do so. 
///    - Trying to power on a virtual machine that would violate a resource usage policy. 
///
///
///  Counterexamples: 
///    - Trying to power off a virtual machine that is in the process of being powered on. A *Vapi.Std.Errors.ResourceBusy* error would be used instead. 
///    - Trying to remove a VMFS datastore when the is a virtual machine registered on any host attached to the datastore. The *Vapi.Std.Errors.ResourceInUse* error would be used instead. 
///    - Trying to add a virtual switch if the physical network adapter being bridged is already in use. The *Vapi.Std.Errors.ResourceInUse* error would be used instead. 
///    - Attempt to invoke some operation on a virtual machine when the virtual machine's configuration file is not accessible (for example due to a storage APD condition). The *Vapi.Std.Errors.ResourceInaccessible* error would be used instead. 
///
#[derive(Debug)]
pub struct UnableToAllocateResource {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for UnableToAllocateResource {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor
    for MidiserdePlace<UnableToAllocateResource> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<
            UnableToAllocateResource,
        >,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(UnableToAllocateResource {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b UnableToAllocateResource,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for UnableToAllocateResource {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl UnableToAllocateResource {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `UNABLE_TO_ALLOCATE_RESOURCE`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.Unauthenticated error indicates that the operation requires authentication and the user is not authenticated. 
///
///  API requests may include a security context containing user credentials. For example, the user credentials could be a SAML token, a user name and password, or the session identifier for a previously established session. 
///
///  Examples: 
///    - The SAML token in the request's security context has expired. 
///    - The user name and password in the request's security context are invalid. 
///    - The session identifier in the request's security context identifies a session that has expired. 
///   Counterexamples: 
///    -  The user is authenticated but isn't authorized to perform the requested operation. The *Vapi.Std.Errors.Unauthorized* error would be used instead. 
///
///
///  For security reasons, the *Vapi.Std.Errors.Error.data* property in this error is missing or `null`, and the *Vapi.Std.Errors.Error.messages* property in this error does not disclose which part of the security context is correct or incorrect. For example the messages would not disclose whether a username or a password is valid or invalid, but only that a combination of username and password is invalid.
#[derive(Debug)]
pub struct Unauthenticated {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Indicates the authentication challenges applicable to the target API provider. It can be used by a client to discover the correct authentication scheme to use. The exact syntax of the value is defined by the specific provider, the protocol and authentication schemes used. 
    ///
    ///  For example, a provider using REST may adhere to the WWW-Authenticate HTTP header specification, RFC7235, section 4.1. In this case an example challenge value may be: SIGN realm="27da1358-2ba4-11e9-b210-d663bd873d93",sts="http://vcenter/sso?vsphere.local", Basic realm="vCenter"
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// This property is optional because it was added in a newer version than its parent node.
    pub challenge: Option<String>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for Unauthenticated {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<Unauthenticated> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    challenge: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Unauthenticated>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        challenge: ::core::option::Option<::core::option::Option<String>>,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "challenge" if self.challenge.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.challenge),
                    )
                }
                "challenge" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(Unauthenticated {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                challenge: self.challenge.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &[
            "challenge",
            "data",
            "error_type",
            "messages",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b Unauthenticated,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                3usize => self.midiserde_data.challenge.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value5) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value5,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value6) = self
                        .midiserde_data
                        .challenge
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("challenge"),
                            midiserde_value6,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 4usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for Unauthenticated {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl Unauthenticated {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `UNAUTHENTICATED`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            challenge: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.Unauthorized error indicates that the user is not authorized to perform the operation. 
///
///  API requests may include a security context containing user credentials. For example, the user credentials could be a SAML token, a user name and password, or the session identifier for a previously established session. Invoking the operation may require that the user identified by those credentials has particular privileges on the operation or on one or more resource identifiers passed to the operation. 
///
///  Examples: 
///    - The operation requires that the user have one or more privileges on the operation, but the user identified by the credentials in the security context does not have the required privileges. 
///    - The operation requires that the user have one or more privileges on a resource identifier passed to the operation, but the user identified by the credentials in the security context does not have the required privileges. 
///
///
///
///
///  Counterexamples: 
///    - The SAML token in the request's security context has expired. A *Vapi.Std.Errors.Unauthenticated* error would be used instead. 
///    - The user name and password in the request's security context are invalid. The *Vapi.Std.Errors.Unauthenticated* error would be used instead. 
///    - The session identifier in the request's security context identifies a session that has expired. The *Vapi.Std.Errors.Unauthenticated* error would be used instead. 
///
///
///  For security reasons, the *Vapi.Std.Errors.Error.data* property in this error is missing or `null`, and the *Vapi.Std.Errors.Error.messages* property in this error does not disclose why the user is not authorized to perform the operation. For example the messages would not disclose which privilege the user did not have or which resource identifier the user did not have the required privilege to access. The API documentation should indicate what privileges are required.
#[derive(Debug)]
pub struct Unauthorized {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Indicates the authentication challenges applicable to the target API provider. It can be used by a client to discover the correct authentication scheme to use. The exact syntax of the value is defined by the specific provider, the protocol and authentication schemes used. 
    ///
    ///  For example, a provider using REST may adhere to the WWW-Authenticate HTTP header specification, RFC7235, section 4.1. In this case an example challenge value may be: SIGN realm="27da158-2ba4-11e9-b",sts="http://vcenter/sso?vsphere.local", Basic realm="vCenter"
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is optional because it was added in a newer version than its parent node.
    pub challenge: Option<String>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for Unauthorized {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<Unauthorized> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    challenge: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Unauthorized>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        challenge: ::core::option::Option<::core::option::Option<String>>,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "challenge" if self.challenge.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.challenge),
                    )
                }
                "challenge" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(Unauthorized {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                challenge: self.challenge.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &[
            "challenge",
            "data",
            "error_type",
            "messages",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b Unauthorized,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                3usize => self.midiserde_data.challenge.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value5) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value5,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value6) = self
                        .midiserde_data
                        .challenge
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("challenge"),
                            midiserde_value6,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 4usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for Unauthorized {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl Unauthorized {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `UNAUTHORIZED`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            challenge: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.UnexpectedInput error indicates that the request contained a parameter or property whose name is not known by the server. 
///
///  Every operation expects parameters with known names. Some of those parameters may be (or contain) schemas, and the operation expects those schemas to contain properties with known names. If the operation receives parameters or properties with names that is does not expect, this error may be reported. 
///
///  This error can be reported by the API infrastructure for any operation, but it is specific to the API infrastructure, and should never be reported by the implementation of any operation. 
///
///  Examples: 
///    - A client using stubs generated from the interface specification for version2 of a resource invokes the operation passing one or more parameters that were added in version2, but they are communicating with a server that only supports version1 of the resource. 
///    - A client provides an unexpected parameter or property name when invoking the operation using a dynamic interface (for example REST). 
///
#[derive(Debug)]
pub struct UnexpectedInput {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for UnexpectedInput {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<UnexpectedInput> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<UnexpectedInput>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(UnexpectedInput {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b UnexpectedInput,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for UnexpectedInput {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl UnexpectedInput {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `UNEXPECTED_INPUT`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.Unsupported error indicates that the operation is not supported by the resource. 
///
///  Examples: 
///    - Trying to hot-plug a CPU when the current configuration of the VM does not support hot-plugging of CPUs. 
///    - Trying to change the memory size to a value that is not within the acceptable guest memory bounds supported by the virtual machine's host. 
///
#[derive(Debug)]
pub struct Unsupported {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for Unsupported {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<Unsupported> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Unsupported>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(Unsupported {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b Unsupported,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for Unsupported {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl Unsupported {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `UNSUPPORTED`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vapi.Std.Errors.UnverifiedPeer error indicates that an attempt to connect to an unknown or not-yet-trusted endpoint failed because the system was unable to verify the identity of the endpoint. 
///
///  Typically the *Vapi.Std.Errors.Error.data* property of this error will contain information that can be presented to a human to allow them to decide whether to trust the endpoint. If they decide to trust the endpoint, the request can be resubmitted with an indication that the endpoint should be trusted. 
///
///  Examples: 
///    - The client provides an IP address or URL of an endpoint the system should communicate with using an SSL connection, but the endpoint's SSL certificate is self-signed, expired, or otherwise not trustworthy. 
///    - The client provides an IP address of a host the system should communicate with using ssh, but ssh doesn't recognize the public key of the host
///
///
///
///
/// This schema was added in __vSphere API 6.7.1__.
#[derive(Debug)]
pub struct UnverifiedPeer {
    /// Stack of one or more localizable messages for human error consumers. 
    ///
    ///  The message at the top of the stack (first in the list) describes the error from the perspective of the operation the client invoked. 
    ///
    ///  Each subsequent message in the stack describes the "cause" of the prior message.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Data to facilitate clients responding to the operation reporting a standard error to indicating that it was unable to complete successfully. 
    ///
    ///  Operations may provide data that clients can use when responding to errors. Since the data that clients need may be specific to the context of the operation reporting the error, different operations that report the same error may provide different data in the error. The documentation for each each operation will describe what, if any, data it provides for each error it reports. 
    ///
    ///  The *Vapi.Std.Errors.ArgumentLocations*, *Vapi.Std.Errors.FileLocations*, and *Vapi.Std.Errors.TransientIndication* schemas are intended as possible values for this property. *Vapi.Std.DynamicID* may also be useful as a value for this property (although that is not its primary purpose). Some resources may provide their own specific schemas for use as the value of this property when reporting errors from their operations.
    ///
    /// Some operations will not set this property when reporting errors.
    pub data: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Discriminator field to help API consumers identify the structure type.
    ///
    /// Possible values:
    ///   - `ERROR`: Discriminator for the *Vapi.Std.Errors.Error* type.
    ///   - `ALREADY_EXISTS`: Discriminator for the *Vapi.Std.Errors.AlreadyExists* type.
    ///   - `ALREADY_IN_DESIRED_STATE`: Discriminator for the *Vapi.Std.Errors.AlreadyInDesiredState* type.
    ///   - `CANCELED`: Discriminator for the *Vapi.Std.Errors.Canceled* type.
    ///   - `CONCURRENT_CHANGE`: Discriminator for the *Vapi.Std.Errors.ConcurrentChange* type.
    ///   - `FEATURE_IN_USE`: Discriminator for the *Vapi.Std.Errors.FeatureInUse* type.
    ///   - `INTERNAL_SERVER_ERROR`: Discriminator for the *Vapi.Std.Errors.InternalServerError* type.
    ///   - `INVALID_ARGUMENT`: Discriminator for the *Vapi.Std.Errors.InvalidArgument* type.
    ///   - `INVALID_ELEMENT_CONFIGURATION`: Discriminator for the *Vapi.Std.Errors.InvalidElementConfiguration* type.
    ///   - `INVALID_ELEMENT_TYPE`: Discriminator for the *Vapi.Std.Errors.InvalidElementType* type.
    ///   - `INVALID_REQUEST`: Discriminator for the *Vapi.Std.Errors.InvalidRequest* type.
    ///   - `NOT_ALLOWED_IN_CURRENT_STATE`: Discriminator for the *Vapi.Std.Errors.NotAllowedInCurrentState* type.
    ///   - `NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.NotFound* type.
    ///   - `OPERATION_NOT_FOUND`: Discriminator for the *Vapi.Std.Errors.OperationNotFound* type.
    ///   - `RESOURCE_BUSY`: Discriminator for the *Vapi.Std.Errors.ResourceBusy* type.
    ///   - `RESOURCE_IN_USE`: Discriminator for the *Vapi.Std.Errors.ResourceInUse* type.
    ///   - `RESOURCE_INACCESSIBLE`: Discriminator for the *Vapi.Std.Errors.ResourceInaccessible* type.
    ///   - `SERVICE_UNAVAILABLE`: Discriminator for the *Vapi.Std.Errors.ServiceUnavailable* type.
    ///   - `TIMED_OUT`: Discriminator for the *Vapi.Std.Errors.TimedOut* type.
    ///   - `UNABLE_TO_ALLOCATE_RESOURCE`: Discriminator for the *Vapi.Std.Errors.UnableToAllocateResource* type.
    ///   - `UNAUTHENTICATED`: Discriminator for the *Vapi.Std.Errors.Unauthenticated* type.
    ///   - `UNAUTHORIZED`: Discriminator for the *Vapi.Std.Errors.Unauthorized* type.
    ///   - `UNEXPECTED_INPUT`: Discriminator for the *Vapi.Std.Errors.UnexpectedInput* type.
    ///   - `UNSUPPORTED`: Discriminator for the *Vapi.Std.Errors.Unsupported* type.
    ///   - `UNVERIFIED_PEER`: Discriminator for the *Vapi.Std.Errors.UnverifiedPeer* type.
    ///
    ///
    /// For more information see: *Vapi.Std.Errors.Error.Type*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// Can be missing or `null` for compatibility with preceding implementations.
    pub error_type: Option<crate::api::vapi::std::errors::error::Type>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for UnverifiedPeer {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<UnverifiedPeer> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    messages: ::core::option::Option::None,
                    data: ::core::option::Option::None,
                    error_type: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<UnverifiedPeer>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        data: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        error_type: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::errors::error::Type>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "data" if self.data.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data),
                    )
                }
                "data" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error_type" if self.error_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error_type),
                    )
                }
                "error_type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(UnverifiedPeer {
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
                data: self.data.take().flatten(),
                error_type: self.error_type.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["data", "error_type", "messages"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b UnverifiedPeer,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => self.midiserde_data.data.is_some(),
                2usize => self.midiserde_data.error_type.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("data"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .error_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error_type"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for UnverifiedPeer {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl UnverifiedPeer {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `error_type` is `UNVERIFIED_PEER`.
    pub fn new(messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            messages,
            data: None,
            error_type: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

