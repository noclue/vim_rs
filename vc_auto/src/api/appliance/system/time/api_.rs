// Auto-generated API structs

/// The Appliance.System.Time.Timezone resource provides operations to get and set the appliance timezone.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Timezone<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Timezone<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get time zone.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/system/time/timezone`
    ///
    /// Operation ID: `Appliance.System.Time.Timezone_get`
    ///
    /// ## Returns:
    ///
    /// Time zone name.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: if timezone cannot be read.
    pub fn get(&self) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/system/time/timezone")
                .json(),
        )
    }

    /// Set time zone.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `PUT /api/appliance/system/time/timezone`
    ///
    /// Operation ID: `Appliance.System.Time.Timezone_set`
    ///
    /// ## Parameters:
    ///
    /// ### name
    /// Time zone name.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if passed arguments are invalid.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn set(&self, name: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/system/time/timezone")
                .field("name", &name)
                .empty(),
        )
    }
}

