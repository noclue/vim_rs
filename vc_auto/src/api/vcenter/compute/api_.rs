// Auto-generated API structs

/// The Vcenter.Compute.Policies resource provides operations to manage compute policies. 
///
///  A compute policy defines the intended behavior for a collection of vSphere objects identified by a tag. A compute policy is an instance of a capability. It is created by providing a value for the creation type specified by the capability. See *Vcenter.Compute.Policies.Capabilities.Info.create_spec_type*.
///
/// This resource was added in __vSphere API 7.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Policies<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Policies<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a new compute policy.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `ComputePolicy.Manage`.
    ///
    /// `POST /api/vcenter/compute/policies`
    ///
    /// Operation ID: `Vcenter.Compute.Policies_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification for the new policy to be created. The new policy will be an instance of the capability that has the creation type (see *Vcenter.Compute.Policies.Capabilities.Info.create_spec_type*) equal to the type of the specified value (see spec).
    ///
    /// The parameter must contain all the properties defined in *Vcenter.Compute.Policies.CreateSpec*.
    ///
    ///
    /// ## Returns:
    ///
    /// The identifier of the newly created policy. Use this identifier to get or destroy the policy.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.compute.Policy`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a policy with the same name is already present on this vCenter server.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if a parameter passed in the spec is invalid.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***500 Vapi.Std.Errors.UnableToAllocateResource***: if more than 100 policies are created.
    pub fn create(
        &self,
        body: &crate::api::vcenter::compute::policies::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/compute/policies")
                .body(&body)
                .json(),
        )
    }

    /// Creates multiple compute policies in a single operation. 
    ///
    ///  This is a batch operation where individual policy creations can succeed or fail independently. The *Vcenter.Compute.Policies.CreateResult* will contain both successfully created policies and any failures with their associated errors. 
    ///
    ///  If a policy specification uses a *Vcenter.Compute.Policies.TagSpec* with a *Vcenter.Compute.Policies.TagSpec.tag_name_spec*, and the specified tag does not already exist, it will be automatically created on behalf of the user.
    ///
    /// This operation was added in __vSphere API 9.1.1.0__.
    ///
    /// `POST /api/vcenter/compute/policies?action=create-tags-and-policies`
    ///
    /// Operation ID: `Vcenter.Compute.Policies_createTagsAndPolicies`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification containing the list of policies to be created. Each policy will be an instance of the capability that has the creation type equal to the type of the specified value. Capability-specific fields will be validated based on the capability type.
    ///
    ///
    /// ## Returns:
    ///
    /// Result containing a map of successfully created policies and a map of policies that failed to be created with their errors.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    pub fn create_tags_and_policies(
        &self,
        body: &crate::api::vcenter::compute::policies::CreateTagsAndPoliciesSpec,
    ) -> C::Output<crate::api::vcenter::compute::policies::CreateResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/compute/policies?action=create-tags-and-policies")
                .body(&body)
                .json(),
        )
    }

    /// Deletes a specific compute policy.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `ComputePolicy.Manage`.
    ///
    /// `DELETE /api/vcenter/compute/policies/{policy}`
    ///
    /// Operation ID: `Vcenter.Compute.Policies_delete`
    ///
    /// ## Parameters:
    ///
    /// ### policy
    /// Identifier of the policy to be deleted.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.compute.Policy`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a policy with this identifier does not exist.
    pub fn delete(&self, policy: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/compute/policies/{policy}")
                .path(&policy)
                .empty(),
        )
    }

    /// Deletes multiple compute policies in a single batch operation. The *Vcenter.Compute.Policies.DeleteResult* will contain errors for any policies that failed to be deleted. 
    ///
    ///  For policies created via *POST /vcenter/compute/policies?action=create-tags-and-policies* using a *Vcenter.Compute.Policies.TagSpec.tag_name_spec*, any tags that were automatically created on behalf of the user will also be deleted, provided no other policy still references them.
    ///
    /// This operation was added in __vSphere API 9.1.1.0__.
    ///
    /// `POST /api/vcenter/compute/policies?action=delete-tags-and-policies`
    ///
    /// Operation ID: `Vcenter.Compute.Policies_deleteTagsAndPolicies`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification containing the set of policy identifiers to be deleted.
    ///
    ///
    /// ## Returns:
    ///
    /// *Vcenter.Compute.Policies.DeleteResult* containing a map of policy identifiers that failed to be deleted along with their error details. If all policies are successfully deleted, the errors map will be missing or `null`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    pub fn delete_tags_and_policies(
        &self,
        body: &crate::api::vcenter::compute::policies::DeleteTagsAndPoliciesSpec,
    ) -> C::Output<crate::api::vcenter::compute::policies::DeleteResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/compute/policies?action=delete-tags-and-policies")
                .body(&body)
                .json(),
        )
    }

    /// Returns information about a specific compute policy.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/compute/policies/{policy}`
    ///
    /// Operation ID: `Vcenter.Compute.Policies_get`
    ///
    /// ## Parameters:
    ///
    /// ### policy
    /// Identifier of the policy for which information should be retrieved.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.compute.Policy`.
    ///
    ///
    /// ## Returns:
    ///
    /// Detailed information about the specified compute policy. The returned value can be converted to the information type of the capability that this policy is based on. See *Vcenter.Compute.Policies.Capabilities.Info.info_type*.
    ///
    /// The response will contain all the properties defined in *Vcenter.Compute.Policies.Info*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a policy with this identifier does not exist.
    pub fn get(&self, policy: &str) -> C::Output<crate::api::vcenter::compute::policies::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/compute/policies/{policy}")
                .path(&policy)
                .json(),
        )
    }

    /// Returns information about the compute policies available in this vCenter server.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/compute/policies`
    ///
    /// Operation ID: `Vcenter.Compute.Policies_list`
    ///
    /// ## Returns:
    ///
    /// The list of compute policies available on this vCenter server.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    pub fn list(&self) -> C::Output<Vec<crate::api::vcenter::compute::policies::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/compute/policies")
                .json(),
        )
    }

    /// Updates an existing compute policy. 
    ///
    ///  This operation allows modification of a compute policy.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `ComputePolicy.Manage`.
    ///
    /// `PATCH /api/vcenter/compute/policies/{policy}`
    ///
    /// Operation ID: `Vcenter.Compute.Policies_update`
    ///
    /// ## Parameters:
    ///
    /// ### policy
    /// Identifier of the policy to be updated.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.compute.Policy`.
    ///
    /// ### body
    /// The specification of changes to apply.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if a parameter passed in the spec is invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have ComputePolicy.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a policy with this identifier does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system encounters an unexpected error.
    pub fn update(
        &self,
        policy: &str,
        body: &crate::api::vcenter::compute::policies::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/compute/policies/{policy}")
                .path(&policy)
                .body(&body)
                .empty(),
        )
    }
}

