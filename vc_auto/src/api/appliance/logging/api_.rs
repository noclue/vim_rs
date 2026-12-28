// Auto-generated API structs

/// The Appliance.Logging.Forwarding resource provides operations to manage forwarding of log messages to remote logging servers.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Forwarding<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Forwarding<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the configuration for forwarding log messages to remote logging servers.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/logging/forwarding`
    ///
    /// Operation ID: `Appliance.Logging.Forwarding_get`
    ///
    /// ## Returns:
    ///
    /// Information about the configuration for forwarding log messages to remote logging servers.
    pub fn get(&self) -> C::Output<Vec<crate::api::appliance::logging::forwarding::Config>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/logging/forwarding")
                .json(),
        )
    }

    /// Sets the configuration for forwarding log messages to remote log servers.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `PUT /api/appliance/logging/forwarding`
    ///
    /// Operation ID: `Appliance.Logging.Forwarding_set`
    ///
    /// ## Parameters:
    ///
    /// ### cfg_list
    /// The cfgList is a list of Config structure that contains the log message forwarding rules in terms of the host, port, protocol of the log message.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if an invalid configuration is provided.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.UnableToAllocateResource*** if the number of configurations exceeds the maximum number of supported configurations.
    ///
    /// ***Vapi.Std.Errors.Error*** if there is any internal error during the execution of the operation.
    pub fn set(
        &self,
        cfg_list: &[crate::api::appliance::logging::forwarding::Config],
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/logging/forwarding")
                .field("cfg_list", &cfg_list)
                .empty(),
        )
    }

    /// Validates the current log forwarding configuration by checking the liveness of the remote machine and optionally sending a test diagnostic log message from the appliance to all configured logging servers to allow manual end-to-end validation. The message that is sent is: "This is a diagnostic log test message from vCenter Server."
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/logging/forwarding?action=test`
    ///
    /// Operation ID: `Appliance.Logging.Forwarding_test`
    ///
    /// ## Returns:
    ///
    /// Information about the status of the connection to each of the remote logging servers.
    pub fn test(&self, options: &crate::api::appliance::logging::forwarding::TestOptions) -> C::Output<Vec<crate::api::appliance::logging::forwarding::ConnectionStatus>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/logging/forwarding?action=test")
                .field("send_test_message", &options.send_test_message)
                .json(),
        )
    }
}

