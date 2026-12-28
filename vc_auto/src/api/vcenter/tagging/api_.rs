// Auto-generated API structs

/// The Vcenter.Tagging.Associations resource provides operations to manage tag associations.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Associations<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Associations<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns tag associations that match the specified iteration spec.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// `GET /api/vcenter/tagging/associations`
    ///
    /// Operation ID: `Vcenter.Tagging.Associations_list`
    ///
    /// ## Returns:
    ///
    /// A page of the tag associations matching the iteration spec.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if *Vcenter.Tagging.Associations.IterationSpec.marker* is not a marker returned from an earlier invocation of this {@term operation).
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    pub fn list(&self, options: &crate::api::vcenter::tagging::associations::ListOptions) -> C::Output<crate::api::vcenter::tagging::associations::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/tagging/associations")
                .query("iterate", &options.iterate)
                .json(),
        )
    }

    /// Updates the association of an object to multiple vSphere tags based on the *Vcenter.Tagging.Associations.TagSpec.operation* specified. The *Vcenter.Tagging.Associations.TagSpec.operation* on tags will be atomic. Partial completion is not allowed; in case of failure, the partially applied operation will be rolled back. If there exist any *Cis.Tagging.Tag* or *Vcenter.Tagging.Associations.TagCategoryNameInfo* in *Vcenter.Tagging.Associations.TagSpec* which are not valid, the partially applied operation will be rolled back. If one or more *Vcenter.Tagging.Associations.TagSpec* in *Vcenter.Tagging.Associations.UpdateSpec.tag_spec_list* is invalid, the partially applied operation will be rolled back and invalid entries will be returned in *Vcenter.Tagging.Associations.UpdateResult.errors* with *Vcenter.Tagging.Associations.UpdateResult.success* set to `false`.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// `PATCH /api/vcenter/tagging/associations`
    ///
    /// Operation ID: `Vcenter.Tagging.Associations_update`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification of the tags to be associated with a resource object.
    ///
    ///
    /// ## Returns:
    ///
    /// Batch status
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the *Vcenter.Tagging.Associations.UpdateSpec* has empty list of *Vcenter.Tagging.Associations.TagSpec* or invalid/empty *Vcenter.Tagging.Associations.TagSpec.operation*, *Vcenter.Tagging.Associations.TagSpec.tag_id* and *Vcenter.Tagging.Associations.TagSpec.tag_category_name_info*
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have `InventoryService.Tagging.ObjectAttachable` on the *Vcenter.Tagging.Associations.UpdateSpec.object* and `InventoryService.Tagging.AttachTag` on the tags specified in the *Vcenter.Tagging.Associations.TagSpec*.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the resource object is not registered on the vCenter Server
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is generic error.
    pub fn update(
        &self,
        body: &crate::api::vcenter::tagging::associations::UpdateSpec,
    ) -> C::Output<crate::api::vcenter::tagging::associations::UpdateResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/tagging/associations")
                .body(&body)
                .json(),
        )
    }
}

/// The Vcenter.Tagging.Categories resource provides functionality to list categories.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Categories<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Categories<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns categories that match the specified filter and iteration.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `GET /api/vcenter/tagging/categories`
    ///
    /// Operation ID: `Vcenter.Tagging.Categories_list`
    ///
    /// ## Returns:
    ///
    /// A page of the categories matching the *Vcenter.Tagging.Categories.FilterSpec* and *Vcenter.Tagging.Categories.IterationSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If marker and filter are supplied together.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the supplied marker value is not valid. For example the marker value is too old or not returned from prior call to the API.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If the request cannot be completed. The message in the error will provide more details.
    pub fn list(&self, options: &crate::api::vcenter::tagging::categories::ListOptions) -> C::Output<crate::api::vcenter::tagging::categories::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/tagging/categories")
                .query("names", &options.names)
                .query("iterate", &options.iterate)
                .json(),
        )
    }
}

/// The @name Tags @term service provides functionality to list tags.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Tags<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Tags<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns tags that match the specified filter and iteration.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `GET /api/vcenter/tagging/tags`
    ///
    /// Operation ID: `Vcenter.Tagging.Tags_list`
    ///
    /// ## Returns:
    ///
    /// A page of the tags matching the *Vcenter.Tagging.Tags.FilterSpec* and *Vcenter.Tagging.Tags.IterationSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If marker and filter are supplied together.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the supplied marker value is not valid. For example the marker value is too old or not returned from prior call to the API.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If the request cannot be completed. The message in the error will provide more details.
    pub fn list(&self, options: &crate::api::vcenter::tagging::tags::ListOptions) -> C::Output<crate::api::vcenter::tagging::tags::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/tagging/tags")
                .query("names", &options.names)
                .query("iterate", &options.iterate)
                .json(),
        )
    }
}

