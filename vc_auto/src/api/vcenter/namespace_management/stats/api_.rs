// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Stats.TimeSeries resource provides operations to gather statistical values for clusters, namespaces and pods.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct TimeSeries<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> TimeSeries<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Gather statistical values for a cluster, namespace, or pod.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/stats/time-series`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Stats.TimeSeries_get`
    ///
    /// ## Parameters:
    ///
    /// ### spec
    /// Specification of the statistical values that should be returned.
    ///
    ///
    /// ## Returns:
    ///
    /// A list of TimeSeries values for each counter specified in the request.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the start time in *Vcenter.NamespaceManagement.Stats.TimeSeries.Spec.start* is invalid, or the end time in *Vcenter.NamespaceManagement.Stats.TimeSeries.Spec.end* is invalid.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the specified cluster in *Vcenter.NamespaceManagement.Stats.TimeSeries.Spec.cluster* is not enabled for Namespaces.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified cluster in *Vcenter.NamespaceManagement.Stats.TimeSeries.Spec.cluster* or the namespace in *Vcenter.NamespaceManagement.Stats.TimeSeries.Spec.namespace* or *Vcenter.NamespaceManagement.Stats.TimeSeries.Spec.pod* does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(
        &self,
        spec: &crate::api::vcenter::namespace_management::stats::time_series::Spec,
        options: &crate::api::vcenter::namespace_management::stats::time_series::GetOptions,
    ) -> C::Output<Vec<crate::api::vcenter::namespace_management::stats::time_series::TimeSeries>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/stats/time-series")
                .query("spec", &spec)
                .query("pod-namespace", &options.pod_namespace)
                .query("pod_name", &options.pod_name)
                .json(),
        )
    }
}

