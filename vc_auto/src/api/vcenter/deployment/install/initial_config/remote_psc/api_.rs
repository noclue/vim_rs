// Auto-generated API structs

/// This resource is deprecated as of __vSphere API 9.0.0.0__.
///
/// The Vcenter.Deployment.Install.InitialConfig.RemotePsc.Thumbprint resource provides operations to get the thumbprint of the remote PSC.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Thumbprint<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Thumbprint<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 9.0.0.0__.
    ///
    /// Gets the SHA1 thumbprint of the remote PSC.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/vcenter/deployment/install/initial-config/remote-psc/thumbprint`
    ///
    /// Operation ID: `Vcenter.Deployment.Install.InitialConfig.RemotePsc.Thumbprint_get`
    ///
    /// ## Parameters:
    ///
    /// ### spec
    /// Information used to connect to the remote PSC.
    ///
    ///
    /// ## Returns:
    ///
    /// The thumbprint of the specified remote PSC
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: on exception.
    #[deprecated]
    pub fn get(
        &self,
        spec: &crate::api::vcenter::deployment::install::initial_config::remote_psc::thumbprint::RemoteSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/deployment/install/initial-config/remote-psc/thumbprint")
                .query("spec", &spec)
                .json(),
        )
    }
}

