// Auto-generated API structs

/// The Cis.Tagging.Category resource provides operations to create, read, update, delete, and enumerate categories.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Category<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Category<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Adds the usedByEntity to the *Cis.Tagging.CategoryModel.used_by* subscribers set for the specified category. If the usedByEntity is already in the set, then this becomes an idempotent no-op. To invoke this operation, you need the modify *Cis.Tagging.CategoryModel.used_by* privilege on the category.
    ///
    /// `POST /api/cis/tagging/category/{categoryId}?action=add-to-used-by`
    ///
    /// Operation ID: `Cis.Tagging.Category_addToUsedBy`
    ///
    /// ## Parameters:
    ///
    /// ### category_id
    /// The identifier of the input category.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.cis.tagging.Category`.
    ///
    /// ### used_by_entity
    /// The name of the user to be added to the *Cis.Tagging.CategoryModel.used_by* set.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the privilege to add an entity to the *Cis.Tagging.CategoryModel.used_by* field.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the category for the given categoryId does not exist in the system.
    pub fn add_to_used_by(
        &self,
        category_id: &str,
        used_by_entity: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/category/{categoryId}?action=add-to-used-by")
                .path(&category_id)
                .field("used_by_entity", &used_by_entity)
                .empty(),
        )
    }

    /// Creates a category. To invoke this operation, you need the create category privilege.
    ///
    /// `POST /api/cis/tagging/category`
    ///
    /// Operation ID: `Cis.Tagging.Category_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification for the new category to be created.
    ///
    ///
    /// ## Returns:
    ///
    /// The identifier of the created category.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.cis.tagging.Category`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists***  if the *Cis.Tagging.Category.CreateSpec.name* provided in the createSpec is the name of an already existing category.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument***  if any of the information in the createSpec is invalid.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the privilege to create a category.
    pub fn create(
        &self,
        body: &crate::api::cis::tagging::category::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/category")
                .body(&body)
                .json(),
        )
    }

    /// Deletes an existing category. To invoke this operation, you need the delete privilege on the category.
    ///
    /// `DELETE /api/cis/tagging/category/{categoryId}`
    ///
    /// Operation ID: `Cis.Tagging.Category_delete`
    ///
    /// ## Parameters:
    ///
    /// ### category_id
    /// The identifier of category to be deleted.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.cis.tagging.Category`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the privilege to delete the category.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the category for the given categoryId does not exist in the system.
    pub fn delete(&self, category_id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/cis/tagging/category/{categoryId}")
                .path(&category_id)
                .empty(),
        )
    }

    /// Fetches the category information for the given category identifier. In order to view the category information, you need the read privilege on the category.
    ///
    /// `GET /api/cis/tagging/category/{categoryId}`
    ///
    /// Operation ID: `Cis.Tagging.Category_get`
    ///
    /// ## Parameters:
    ///
    /// ### category_id
    /// The identifier of the input category.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.cis.tagging.Category`.
    ///
    ///
    /// ## Returns:
    ///
    /// The *Cis.Tagging.CategoryModel* that corresponds to categoryId.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the privilege to read the category.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the category for the given categoryId does not exist in the system.
    pub fn get(&self, category_id: &str) -> C::Output<crate::api::cis::tagging::CategoryModel> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/cis/tagging/category/{categoryId}")
                .path(&category_id)
                .json(),
        )
    }

    /// Enumerates the categories in the system. To invoke this operation, you need the read privilege on the individual categories. The list will only contain those categories for which you have read privileges.
    ///
    /// `GET /api/cis/tagging/category`
    ///
    /// Operation ID: `Cis.Tagging.Category_list`
    ///
    /// ## Returns:
    ///
    /// The list of resource identifiers for the categories in the system.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.cis.tagging.Category`.
    pub fn list(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/cis/tagging/category")
                .json(),
        )
    }

    /// Enumerates all categories for which the usedByEntity is part of the *Cis.Tagging.CategoryModel.used_by* subscribers set. To invoke this operation, you need the read privilege on the individual categories.
    ///
    /// `POST /api/cis/tagging/category?action=list-used-categories`
    ///
    /// Operation ID: `Cis.Tagging.Category_listUsedCategories`
    ///
    /// ## Parameters:
    ///
    /// ### used_by_entity
    /// The field on which the results will be filtered.
    ///
    ///
    /// ## Returns:
    ///
    /// The list of resource identifiers for the categories in the system that are used by usedByEntity.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.cis.tagging.Category`.
    pub fn list_used_categories(&self, used_by_entity: &str) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/category?action=list-used-categories")
                .field("used_by_entity", &used_by_entity)
                .json(),
        )
    }

    /// Removes the usedByEntity from the *Cis.Tagging.CategoryModel.used_by* subscribers set. If the usedByEntity is not using this category, then this becomes a no-op. To invoke this operation, you need the modify *Cis.Tagging.CategoryModel.used_by* privilege on the category.
    ///
    /// `POST /api/cis/tagging/category/{categoryId}?action=remove-from-used-by`
    ///
    /// Operation ID: `Cis.Tagging.Category_removeFromUsedBy`
    ///
    /// ## Parameters:
    ///
    /// ### category_id
    /// The identifier of the input category.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.cis.tagging.Category`.
    ///
    /// ### used_by_entity
    /// The name of the user to be removed from the *Cis.Tagging.CategoryModel.used_by* set.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the privilege to remove an entity from the *Cis.Tagging.CategoryModel.used_by* field.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the category for the given categoryId does not exist in the system.
    pub fn remove_from_used_by(
        &self,
        category_id: &str,
        used_by_entity: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/category/{categoryId}?action=remove-from-used-by")
                .path(&category_id)
                .field("used_by_entity", &used_by_entity)
                .empty(),
        )
    }

    /// Revokes all propagating permissions on the given category. You should then attach a direct permission with tagging privileges on the given category. To invoke this operation, you need category related privileges (direct or propagating) on the concerned category.
    ///
    /// `POST /api/cis/tagging/category/{categoryId}?action=revoke-propagating-permissions`
    ///
    /// Operation ID: `Cis.Tagging.Category_revokePropagatingPermissions`
    ///
    /// ## Parameters:
    ///
    /// ### category_id
    /// The identifier of the input category.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.cis.tagging.Category`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the privilege to revoke propagating permissions on the category.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the category for the given categoryId does not exist in the system.
    pub fn revoke_propagating_permissions(&self, category_id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/category/{categoryId}?action=revoke-propagating-permissions")
                .path(&category_id)
                .empty(),
        )
    }

    /// Updates an existing category. To invoke this operation, you need the edit privilege on the category.
    ///
    /// `PATCH /api/cis/tagging/category/{categoryId}`
    ///
    /// Operation ID: `Cis.Tagging.Category_update`
    ///
    /// ## Parameters:
    ///
    /// ### category_id
    /// The identifier of the category to be updated.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.cis.tagging.Category`.
    ///
    /// ### body
    /// Specification to update the category.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists***  if the *Cis.Tagging.Category.UpdateSpec.name* provided in the updateSpec is the name of an already existing category.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument***  if any of the information in the updateSpec is invalid.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the privilege to update the category.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the category for the given categoryId does not exist in the system.
    pub fn update(
        &self,
        category_id: &str,
        body: &crate::api::cis::tagging::category::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/cis/tagging/category/{categoryId}")
                .path(&category_id)
                .body(&body)
                .empty(),
        )
    }
}

/// The Cis.Tagging.Tag resource provides operations to create, read, update, delete, and enumerate tags.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Tag<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Tag<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Adds the usedByEntity to the *Cis.Tagging.TagModel.used_by* subscribers set. If the usedByEntity is already in the set, then this becomes a no-op. To invoke this operation, you need the modify *Cis.Tagging.TagModel.used_by* privilege on the tag.
    ///
    /// `POST /api/cis/tagging/tag/{tagId}?action=add-to-used-by`
    ///
    /// Operation ID: `Cis.Tagging.Tag_addToUsedBy`
    ///
    /// ## Parameters:
    ///
    /// ### tag_id
    /// The identifier of the input tag.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.cis.tagging.Tag`.
    ///
    /// ### used_by_entity
    /// The name of the user to be added to the *Cis.Tagging.TagModel.used_by* set.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the privilege to add an entity to the *Cis.Tagging.TagModel.used_by* field.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the tag for the given tagId does not exist in the system.
    pub fn add_to_used_by(
        &self,
        tag_id: &str,
        used_by_entity: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/tag/{tagId}?action=add-to-used-by")
                .path(&tag_id)
                .field("used_by_entity", &used_by_entity)
                .empty(),
        )
    }

    /// Creates a tag. To invoke this operation, you need the create tag privilege on the input category.
    ///
    /// `POST /api/cis/tagging/tag`
    ///
    /// Operation ID: `Cis.Tagging.Tag_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification for the new tag to be created.
    ///
    ///
    /// ## Returns:
    ///
    /// The identifier of the created tag.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.cis.tagging.Tag`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists***  if the *Cis.Tagging.Tag.CreateSpec.name* provided in the createSpec is the name of an already existing tag in the input category.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument***  if any of the input information in the createSpec is invalid.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the privilege to create tag.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the category for in the given createSpec does not exist in the system.
    pub fn create(
        &self,
        body: &crate::api::cis::tagging::tag::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/tag")
                .body(&body)
                .json(),
        )
    }

    /// Deletes an existing tag. To invoke this operation, you need the delete privilege on the tag.
    ///
    /// `DELETE /api/cis/tagging/tag/{tagId}`
    ///
    /// Operation ID: `Cis.Tagging.Tag_delete`
    ///
    /// ## Parameters:
    ///
    /// ### tag_id
    /// The identifier of the input tag.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.cis.tagging.Tag`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the privilege to delete the tag.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the tag for the given tagId does not exist in the system.
    pub fn delete(&self, tag_id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/cis/tagging/tag/{tagId}")
                .path(&tag_id)
                .empty(),
        )
    }

    /// Fetches the tag information for the given tag identifier. To invoke this operation, you need the read privilege on the tag in order to view the tag info.
    ///
    /// `GET /api/cis/tagging/tag/{tagId}`
    ///
    /// Operation ID: `Cis.Tagging.Tag_get`
    ///
    /// ## Parameters:
    ///
    /// ### tag_id
    /// The identifier of the input tag.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.cis.tagging.Tag`.
    ///
    ///
    /// ## Returns:
    ///
    /// The *Cis.Tagging.TagModel* that corresponds to tagId.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the privilege to read the tag.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the tag for the given tagId does not exist in the system.
    pub fn get(&self, tag_id: &str) -> C::Output<crate::api::cis::tagging::TagModel> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/cis/tagging/tag/{tagId}")
                .path(&tag_id)
                .json(),
        )
    }

    /// Enumerates the tags in the system. To invoke this operation, you need read privilege on the individual tags. The list will only contain tags for which you have read privileges.
    ///
    /// `GET /api/cis/tagging/tag`
    ///
    /// Operation ID: `Cis.Tagging.Tag_list`
    ///
    /// ## Returns:
    ///
    /// The list of resource identifiers for the tags in the system.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.cis.tagging.Tag`.
    pub fn list(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/cis/tagging/tag")
                .json(),
        )
    }

    /// Enumerates all tags for the given category. To invoke this operation, you need the read privilege on the given category and the individual tags in that category.
    ///
    /// `POST /api/cis/tagging/tag?action=list-tags-for-category`
    ///
    /// Operation ID: `Cis.Tagging.Tag_listTagsForCategory`
    ///
    /// ## Parameters:
    ///
    /// ### category_id
    /// The identifier of the input category.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.cis.tagging.Category`.
    ///
    ///
    /// ## Returns:
    ///
    /// The list of resource identifiers for the tags in the given input category.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.cis.tagging.Tag`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the privilege to read the category.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the category for the given categoryId does not exist in the system.
    pub fn list_tags_for_category(&self, category_id: &str) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/tag?action=list-tags-for-category")
                .field("category_id", &category_id)
                .json(),
        )
    }

    /// Enumerates all tags for which the usedByEntity is part of the *Cis.Tagging.TagModel.used_by* subscribers set. To invoke this operation, you need the read privilege on the individual tags.
    ///
    /// `POST /api/cis/tagging/tag?action=list-used-tags`
    ///
    /// Operation ID: `Cis.Tagging.Tag_listUsedTags`
    ///
    /// ## Parameters:
    ///
    /// ### used_by_entity
    /// The field on which the results will be filtered.
    ///
    ///
    /// ## Returns:
    ///
    /// The list of resource identifiers for the tags in the system that are used by usedByEntity.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.cis.tagging.Tag`.
    pub fn list_used_tags(&self, used_by_entity: &str) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/tag?action=list-used-tags")
                .field("used_by_entity", &used_by_entity)
                .json(),
        )
    }

    /// Removes the usedByEntity from the *Cis.Tagging.TagModel.used_by* subscribers set. If the usedByEntity is not using this tag, then this becomes a no-op. To invoke this operation, you need modify *Cis.Tagging.TagModel.used_by* privilege on the tag.
    ///
    /// `POST /api/cis/tagging/tag/{tagId}?action=remove-from-used-by`
    ///
    /// Operation ID: `Cis.Tagging.Tag_removeFromUsedBy`
    ///
    /// ## Parameters:
    ///
    /// ### tag_id
    /// The identifier of the input tag.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.cis.tagging.Tag`.
    ///
    /// ### used_by_entity
    /// The name of the user to be removed from the *Cis.Tagging.TagModel.used_by* set.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the privilege to remove an entity from the *Cis.Tagging.TagModel.used_by* field.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the tag for the given tagId does not exist in the system.
    pub fn remove_from_used_by(
        &self,
        tag_id: &str,
        used_by_entity: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/tag/{tagId}?action=remove-from-used-by")
                .path(&tag_id)
                .field("used_by_entity", &used_by_entity)
                .empty(),
        )
    }

    /// Revokes all propagating permissions on the given tag. You should then attach a direct permission with tagging privileges on the given tag. To invoke this operation, you need tag related privileges (direct or propagating) on the concerned tag.
    ///
    /// `POST /api/cis/tagging/tag/{tagId}?action=revoke-propagating-permissions`
    ///
    /// Operation ID: `Cis.Tagging.Tag_revokePropagatingPermissions`
    ///
    /// ## Parameters:
    ///
    /// ### tag_id
    /// The identifier of the input tag.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.cis.tagging.Tag`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the privilege to revoke propagating permissions on the tag.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the tag for the given tagId does not exist in the system.
    pub fn revoke_propagating_permissions(&self, tag_id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/tag/{tagId}?action=revoke-propagating-permissions")
                .path(&tag_id)
                .empty(),
        )
    }

    /// Updates an existing tag. To invoke this operation, you need the edit privilege on the tag.
    ///
    /// `PATCH /api/cis/tagging/tag/{tagId}`
    ///
    /// Operation ID: `Cis.Tagging.Tag_update`
    ///
    /// ## Parameters:
    ///
    /// ### tag_id
    /// The identifier of the input tag.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.cis.tagging.Tag`.
    ///
    /// ### body
    /// Specification to update the tag.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists***  if the *Cis.Tagging.Tag.UpdateSpec.name* provided in the updateSpec is the name of an already existing tag in the same category.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument***  if any of the input information in the updateSpec is invalid.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the privilege to update the tag.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the tag for the given tagId does not exist in the system.
    pub fn update(
        &self,
        tag_id: &str,
        body: &crate::api::cis::tagging::tag::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/cis/tagging/tag/{tagId}")
                .path(&tag_id)
                .body(&body)
                .empty(),
        )
    }
}

/// The Cis.Tagging.TagAssociation resource provides operations to attach, detach, and query tags.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct TagAssociation<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> TagAssociation<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Attaches the given tag to the input object. The tag needs to meet the cardinality (*Cis.Tagging.CategoryModel.cardinality*) and associability (*Cis.Tagging.CategoryModel.associable_types*) criteria in order to be eligible for attachment. If the tag is already attached to the object, then this operation is a no-op and an error will not be thrown. To invoke this operation, you need the attach tag privilege on the tag and the read privilege on the object.
    ///
    /// `POST /api/cis/tagging/tag-association/{tagId}?action=attach`
    ///
    /// Operation ID: `Cis.Tagging.TagAssociation_attach`
    ///
    /// ## Parameters:
    ///
    /// ### tag_id
    /// The identifier of the input tag.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.cis.tagging.Tag`.
    ///
    /// ### object_id
    /// The Vapi.Std.DynamicID schema represents an identifier for a resource of an arbitrary type.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the input tag is not eligible to be attached to this object or if the objectId is not valid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the privilege to attach the tag or do not have the privilege to read the object.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the tag for the given tagId does not exist in the system.
    pub fn attach(
        &self,
        tag_id: &str,
        object_id: &crate::api::vapi::std::DynamicId,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/tag-association/{tagId}?action=attach")
                .path(&tag_id)
                .field("object_id", &object_id)
                .empty(),
        )
    }

    /// Attaches the given tags to the input object. If a tag is already attached to the object, then the individual operation is a no-op and an error will not be added to *Cis.Tagging.TagAssociation.BatchResult.error_messages*. To invoke this operation, you need the read privilege on the object and the attach tag privilege on each tag.
    ///
    /// This operation was added in __vSphere API 6.5__.
    ///
    /// `POST /api/cis/tagging/tag-association?action=attach-multiple-tags-to-object`
    ///
    /// Operation ID: `Cis.Tagging.TagAssociation_attachMultipleTagsToObject`
    ///
    /// ## Parameters:
    ///
    /// ### object_id
    /// The Vapi.Std.DynamicID schema represents an identifier for a resource of an arbitrary type.
    ///
    /// ### tag_ids
    /// The identifiers of the input tags.
    ///
    /// The parameter must contain identifiers for the resource type: `com.vmware.cis.tagging.Tag`.
    ///
    ///
    /// ## Returns:
    ///
    /// The outcome of the batch operation and the list of error messages (*Cis.Tagging.TagAssociation.BatchResult.error_messages*) describing attachment failures.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the privilege to read the object.
    pub fn attach_multiple_tags_to_object(
        &self,
        object_id: &crate::api::vapi::std::DynamicId,
        tag_ids: &[String],
    ) -> C::Output<crate::api::cis::tagging::tag_association::BatchResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/tag-association?action=attach-multiple-tags-to-object")
                .field("object_id", &object_id)
                .field("tag_ids", &tag_ids)
                .json(),
        )
    }

    /// Attaches the given tag to the input objects. If a tag is already attached to the object, then the individual operation is a no-op and an error will not be added to *Cis.Tagging.TagAssociation.BatchResult.error_messages*. To invoke this operation, you need the attach tag privilege on the tag and the read privilege on each object.
    ///
    /// This operation was added in __vSphere API 6.5__.
    ///
    /// `POST /api/cis/tagging/tag-association/{tagId}?action=attach-tag-to-multiple-objects`
    ///
    /// Operation ID: `Cis.Tagging.TagAssociation_attachTagToMultipleObjects`
    ///
    /// ## Parameters:
    ///
    /// ### tag_id
    /// The identifier of the input tag.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.cis.tagging.Tag`.
    ///
    /// ### object_ids
    /// The identifiers of the input objects.
    ///
    ///
    /// ## Returns:
    ///
    /// The outcome of the batch operation and the list of error messages (*Cis.Tagging.TagAssociation.BatchResult.error_messages*) describing attachment failures.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the attach tag privilege on the tag.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the tag for the given tagId does not exist in the system.
    pub fn attach_tag_to_multiple_objects(
        &self,
        tag_id: &str,
        object_ids: &[crate::api::vapi::std::DynamicId],
    ) -> C::Output<crate::api::cis::tagging::tag_association::BatchResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/tag-association/{tagId}?action=attach-tag-to-multiple-objects")
                .path(&tag_id)
                .field("object_ids", &object_ids)
                .json(),
        )
    }

    /// Detaches the tag from the given object. If the tag is already removed from the object, then this operation is a no-op and an error will not be thrown. To invoke this operation, you need the attach tag privilege on the tag and the read privilege on the object.
    ///
    /// `POST /api/cis/tagging/tag-association/{tagId}?action=detach`
    ///
    /// Operation ID: `Cis.Tagging.TagAssociation_detach`
    ///
    /// ## Parameters:
    ///
    /// ### tag_id
    /// The identifier of the input tag.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.cis.tagging.Tag`.
    ///
    /// ### object_id
    /// The Vapi.Std.DynamicID schema represents an identifier for a resource of an arbitrary type.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the privilege to detach the tag or do not have the privilege to read the given object.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the tag for the given tagId does not exist in the system.
    pub fn detach(
        &self,
        tag_id: &str,
        object_id: &crate::api::vapi::std::DynamicId,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/tag-association/{tagId}?action=detach")
                .path(&tag_id)
                .field("object_id", &object_id)
                .empty(),
        )
    }

    /// Detaches the given tags from the input object. If a tag is already removed from the object, then the individual operation is a no-op and an error will not be added to *Cis.Tagging.TagAssociation.BatchResult.error_messages*. To invoke this operation, you need the read privilege on the object and the attach tag privilege each tag.
    ///
    /// This operation was added in __vSphere API 6.5__.
    ///
    /// `POST /api/cis/tagging/tag-association?action=detach-multiple-tags-from-object`
    ///
    /// Operation ID: `Cis.Tagging.TagAssociation_detachMultipleTagsFromObject`
    ///
    /// ## Parameters:
    ///
    /// ### object_id
    /// The Vapi.Std.DynamicID schema represents an identifier for a resource of an arbitrary type.
    ///
    /// ### tag_ids
    /// The identifiers of the input tags.
    ///
    /// The parameter must contain identifiers for the resource type: `com.vmware.cis.tagging.Tag`.
    ///
    ///
    /// ## Returns:
    ///
    /// The outcome of the batch operation and the list of error messages (*Cis.Tagging.TagAssociation.BatchResult.error_messages*) describing detachment failures.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the privilege to read the object.
    pub fn detach_multiple_tags_from_object(
        &self,
        object_id: &crate::api::vapi::std::DynamicId,
        tag_ids: &[String],
    ) -> C::Output<crate::api::cis::tagging::tag_association::BatchResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/tag-association?action=detach-multiple-tags-from-object")
                .field("object_id", &object_id)
                .field("tag_ids", &tag_ids)
                .json(),
        )
    }

    /// Detaches the given tag from the input objects. If a tag is already removed from the object, then the individual operation is a no-op and an error will not be added to *Cis.Tagging.TagAssociation.BatchResult.error_messages*. To invoke this operation, you need the attach tag privilege on the tag and the read privilege on each object.
    ///
    /// This operation was added in __vSphere API 6.5__.
    ///
    /// `POST /api/cis/tagging/tag-association/{tagId}?action=detach-tag-from-multiple-objects`
    ///
    /// Operation ID: `Cis.Tagging.TagAssociation_detachTagFromMultipleObjects`
    ///
    /// ## Parameters:
    ///
    /// ### tag_id
    /// The identifier of the input tag.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.cis.tagging.Tag`.
    ///
    /// ### object_ids
    /// The identifiers of the input objects.
    ///
    ///
    /// ## Returns:
    ///
    /// The outcome of the batch operation and the list of error messages (*Cis.Tagging.TagAssociation.BatchResult.error_messages*) describing detachment failures.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the attach tag privilege on the tag.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the tag for the given tag does not exist in the system.
    pub fn detach_tag_from_multiple_objects(
        &self,
        tag_id: &str,
        object_ids: &[crate::api::vapi::std::DynamicId],
    ) -> C::Output<crate::api::cis::tagging::tag_association::BatchResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/tag-association/{tagId}?action=detach-tag-from-multiple-objects")
                .path(&tag_id)
                .field("object_ids", &object_ids)
                .json(),
        )
    }

    /// Fetches the list of attachable tags for the given object, omitting the tags that have already been attached. Criteria for attachability is calculated based on tagging cardinality (*Cis.Tagging.CategoryModel.cardinality*) and associability (*Cis.Tagging.CategoryModel.associable_types*) constructs. To invoke this operation, you need the read privilege on the input object. The list will only contain those tags for which you have read privileges.
    ///
    /// `POST /api/cis/tagging/tag-association?action=list-attachable-tags`
    ///
    /// Operation ID: `Cis.Tagging.TagAssociation_listAttachableTags`
    ///
    /// ## Parameters:
    ///
    /// ### object_id
    /// The Vapi.Std.DynamicID schema represents an identifier for a resource of an arbitrary type.
    ///
    ///
    /// ## Returns:
    ///
    /// The list of tag identifiers that are eligible to be attached to the given object.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.cis.tagging.Tag`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the privilege to read the object.
    pub fn list_attachable_tags(&self, object_id: &crate::api::vapi::std::DynamicId) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/tag-association?action=list-attachable-tags")
                .field("object_id", &object_id)
                .json(),
        )
    }

    /// Fetches the list of attached objects for the given tag. To invoke this operation, you need the read privilege on the input tag. Only those objects for which you have the read privilege will be returned.
    ///
    /// `POST /api/cis/tagging/tag-association/{tagId}?action=list-attached-objects`
    ///
    /// Operation ID: `Cis.Tagging.TagAssociation_listAttachedObjects`
    ///
    /// ## Parameters:
    ///
    /// ### tag_id
    /// The identifier of the input tag.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.cis.tagging.Tag`.
    ///
    ///
    /// ## Returns:
    ///
    /// The list of attached object identifiers.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the privilege to read the tag.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the tag for the given tagId does not exist in the system.
    pub fn list_attached_objects(&self, tag_id: &str) -> C::Output<Vec<crate::api::vapi::std::DynamicId>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/tag-association/{tagId}?action=list-attached-objects")
                .path(&tag_id)
                .json(),
        )
    }

    /// Fetches the list of *Cis.Tagging.TagAssociation.TagToObjects* describing the input tag identifiers and the objects they are attached to. To invoke this operation, you need the read privilege on each input tag. The *Cis.Tagging.TagAssociation.TagToObjects.object_ids* will only contain those objects for which you have the read privilege.
    ///
    /// This operation was added in __vSphere API 6.5__.
    ///
    /// `POST /api/cis/tagging/tag-association?action=list-attached-objects-on-tags`
    ///
    /// Operation ID: `Cis.Tagging.TagAssociation_listAttachedObjectsOnTags`
    ///
    /// ## Parameters:
    ///
    /// ### tag_ids
    /// The identifiers of the input tags.
    ///
    /// The parameter must contain identifiers for the resource type: `com.vmware.cis.tagging.Tag`.
    ///
    ///
    /// ## Returns:
    ///
    /// The list of the tag identifiers to all object identifiers that each tag is attached to.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    pub fn list_attached_objects_on_tags(&self, tag_ids: &[String]) -> C::Output<Vec<crate::api::cis::tagging::tag_association::TagToObjects>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/tag-association?action=list-attached-objects-on-tags")
                .field("tag_ids", &tag_ids)
                .json(),
        )
    }

    /// Fetches the list of tags attached to the given object. To invoke this operation, you need the read privilege on the input object. The list will only contain those tags for which you have the read privileges.
    ///
    /// `POST /api/cis/tagging/tag-association?action=list-attached-tags`
    ///
    /// Operation ID: `Cis.Tagging.TagAssociation_listAttachedTags`
    ///
    /// ## Parameters:
    ///
    /// ### object_id
    /// The Vapi.Std.DynamicID schema represents an identifier for a resource of an arbitrary type.
    ///
    ///
    /// ## Returns:
    ///
    /// The list of all tag identifiers that correspond to the tags attached to the given object.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.cis.tagging.Tag`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have the privilege to read the object.
    pub fn list_attached_tags(&self, object_id: &crate::api::vapi::std::DynamicId) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/tag-association?action=list-attached-tags")
                .field("object_id", &object_id)
                .json(),
        )
    }

    /// Fetches the list of *Cis.Tagging.TagAssociation.ObjectToTags* describing the input object identifiers and the tags attached to each object. To invoke this operation, you need the read privilege on each input object. The *Cis.Tagging.TagAssociation.ObjectToTags.tag_ids* will only contain those tags for which you have the read privilege.
    ///
    /// This operation was added in __vSphere API 6.5__.
    ///
    /// `POST /api/cis/tagging/tag-association?action=list-attached-tags-on-objects`
    ///
    /// Operation ID: `Cis.Tagging.TagAssociation_listAttachedTagsOnObjects`
    ///
    /// ## Parameters:
    ///
    /// ### object_ids
    /// The identifiers of the input objects.
    ///
    ///
    /// ## Returns:
    ///
    /// The list of the object identifiers to all tag identifiers that are attached to that object.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    pub fn list_attached_tags_on_objects(&self, object_ids: &[crate::api::vapi::std::DynamicId]) -> C::Output<Vec<crate::api::cis::tagging::tag_association::ObjectToTags>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tagging/tag-association?action=list-attached-tags-on-objects")
                .field("object_ids", &object_ids)
                .json(),
        )
    }
}

