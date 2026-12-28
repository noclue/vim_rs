// Auto-generated API structs

/// The Vcenter.Lcm.Interop.InteropBundle resource provides operations to upload the VMware Verification Service (VVS) interop bundle in airgap scenario for computation of interop report.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct InteropBundle<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> InteropBundle<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Upload VVS interop data bundle. 
    ///
    ///  The status of this operation can be queried by calling the com.vmware.cis.Tasks#get operation where task is the response of this operation.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.View`.
    ///
    /// `PUT /api/vcenter/lcm/interop/bundle?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.Lcm.Interop.InteropBundle_set$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// provides the interoperability data.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the spec data is invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn set_task(
        &self,
        body: &crate::api::vcenter::lcm::interop::interop_bundle::SetSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/lcm/interop/bundle?vmw-task=true")
                .body(&body)
                .json(),
        )
    }
}

