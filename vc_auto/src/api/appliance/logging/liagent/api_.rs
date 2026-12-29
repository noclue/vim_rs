// Auto-generated API structs

/// The Appliance.Logging.Liagent.LogCollection resource provides operations to manage streaming of log messages to loginsight server via liagent.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct LogCollection<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> LogCollection<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the loginsight agent configurations.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// `GET /api/appliance/logging/liagent/log-collection`
    ///
    /// Operation ID: `Appliance.Logging.Liagent.LogCollection_get`
    ///
    /// ## Returns:
    ///
    /// Information about the configuration used by loginsight agent to stream the logs to the loginsight server. If not configured, it will return an empty object.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is not authorized.
    ///
    /// ***500 Appliance.Logging.Liagent.LogCollection.ServerError***: if there is any internal error during the execution of the operation.
    pub fn get(&self) -> C::Output<crate::api::appliance::logging::liagent::log_collection::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/logging/liagent/log-collection")
                .json(),
        )
    }

    /// Sets the configurations for loginsight agent to forward log messages to loginsight server.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// `PUT /api/appliance/logging/liagent/log-collection`
    ///
    /// Operation ID: `Appliance.Logging.Liagent.LogCollection_set`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The configurations is a list of Config structure that contains the loginsight agent configuration including the list of files or directories that will be streamed to the given hostname with mentioned protocol and port.
    ///
    ///
    /// ## Returns:
    ///
    /// Information on status of the log insight configuration that was applied.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Appliance.Logging.Liagent.LogCollection.ClientError***: if an invalid configuration is provided.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is not authorized.
    ///
    /// ***500 Appliance.Logging.Liagent.LogCollection.ServerError***: if there is any internal error during the execution of the operation.
    pub fn set(
        &self,
        body: &crate::api::appliance::logging::liagent::log_collection::SetSpec,
    ) -> C::Output<crate::api::appliance::logging::liagent::log_collection::SetResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/logging/liagent/log-collection")
                .body(&body)
                .json(),
        )
    }
}

