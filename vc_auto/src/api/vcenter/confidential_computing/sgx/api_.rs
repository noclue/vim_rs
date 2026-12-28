// Auto-generated API structs

/// The Vcenter.ConfidentialComputing.Sgx.Hosts resources provides operations to register Intel Software Guard Extensions (SGX) for the hosts.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Hosts<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Hosts<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Register host by stored SGX configuration.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Host.Sgx.Register`.
    ///
    /// `POST /api/vcenter/confidential-computing/sgx/hosts?action=register&vmw-task=true`
    ///
    /// Operation ID: `Vcenter.ConfidentialComputing.Sgx.Hosts_register$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Described the host that need to be registered.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if the system does not support SGX Registration.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the host ID is not valid.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** for any other error.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if register for same host is already in progress.
    pub fn register_task(
        &self,
        body: &crate::api::vcenter::confidential_computing::sgx::hosts::RegisterSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/confidential-computing/sgx/hosts?action=register&vmw-task=true")
                .body(&body)
                .json(),
        )
    }
}

