// Auto-generated API structs

/// The Vcenter.Compute.Policies.Capabilities resource provides operations to manage compute policy capabilities. The description of the capability provides information about the intent of a policy based on this capability. A capability provides a type to create a policy (see *POST /vcenter/compute/policies*). A capability also provides a type that describes the information returned when retrieving information about a policy (see *GET /vcenter/compute/policies/{policy}*).
///
/// This resource was added in __vSphere API 7.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Capabilities<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Capabilities<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information about a specific compute policy capability.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/compute/policies/capabilities/{capability}`
    ///
    /// Operation ID: `Vcenter.Compute.Policies.Capabilities_get`
    ///
    /// ## Parameters:
    ///
    /// ### capability
    /// Identifier of the capability for which information should be retrieved.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.compute.policies.Capability`.
    ///
    ///
    /// ## Returns:
    ///
    /// Detailed information about the capability.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a capability with this identifier does not exist.
    pub fn get(&self, capability: &str) -> C::Output<crate::api::vcenter::compute::policies::capabilities::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/compute/policies/capabilities/{capability}")
                .path(&capability)
                .json(),
        )
    }

    /// Returns information about the compute policy capabilities available in this vCenter server.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/compute/policies/capabilities`
    ///
    /// Operation ID: `Vcenter.Compute.Policies.Capabilities_list`
    ///
    /// ## Returns:
    ///
    /// The list of compute policy capabilities available on this vCenter server.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    pub fn list(&self) -> C::Output<Vec<crate::api::vcenter::compute::policies::capabilities::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/compute/policies/capabilities")
                .json(),
        )
    }
}

/// The Vcenter.Compute.Policies.TagUsage resource provides operations to query which tags are used by policies.
///
/// This resource was added in __vSphere API 7.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct TagUsage<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> TagUsage<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information about the tags used by policies available in this vCenter server matching the *Vcenter.Compute.Policies.TagUsage.FilterSpec*.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/compute/policies/tag-usage`
    ///
    /// Operation ID: `Vcenter.Compute.Policies.TagUsage_list`
    ///
    /// ## Returns:
    ///
    /// The list of tags used by policies available on this vCenter server matching the *Vcenter.Compute.Policies.TagUsage.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    pub fn list(&self, options: &crate::api::vcenter::compute::policies::tag_usage::ListOptions) -> C::Output<Vec<crate::api::vcenter::compute::policies::tag_usage::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/compute/policies/tag-usage")
                .query("policies", &options.policies)
                .query("tags", &options.tags)
                .query("tag_types", &options.tag_types)
                .query("policy_names", &options.policy_names)
                .query("capabilities", &options.capabilities)
                .json(),
        )
    }
}

