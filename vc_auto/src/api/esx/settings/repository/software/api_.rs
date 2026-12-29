// Auto-generated API structs

/// The Esx.Settings.Repository.Software.Drafts resource provides operations to manage working copy of software specification in the repository.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Drafts<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Drafts<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Commits the specified draft as the software specification in the repository. The result of this operation can be queried by calling the cis/tasks/{task-id} where the task-id is the response of this operation.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `POST /api/esx/settings/repository/software/drafts/{draft}?action=commit&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Repository.Software.Drafts_commit$Task`
    ///
    /// ## Parameters:
    ///
    /// ### draft
    /// Identifier of the working copy of the document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### body
    /// The spec to be used to create the commit.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the commit.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.esx.settings.commit`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If validation of the software document fails. The value of the data property of *Vapi.Std.Errors.Error* will be a schema that contains all the properties defined in *Esx.Settings.Repository.Software.Drafts.ValidateResult*.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no draft associated with draft in the repository.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn commit_task(
        &self,
        draft: &str,
        body: &crate::api::esx::settings::repository::software::drafts::CommitSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/repository/software/drafts/{draft}?action=commit&vmw-task=true")
                .path(&draft)
                .body(&body)
                .json(),
        )
    }

    /// Creates a draft of a new software spec in the repository. It will be deleted, when the draft is committed successfully. This operation will create an empty draft.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `POST /api/esx/settings/repository/software/drafts`
    ///
    /// Operation ID: `Esx.Settings.Repository.Software.Drafts_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The spec to be used to create the draft.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the working copy of the document.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.AlreadyExists***: If there is already a draft created by this user.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn create(
        &self,
        body: &crate::api::esx::settings::repository::software::drafts::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/repository/software/drafts")
                .body(&body)
                .json(),
        )
    }

    /// Deletes the software draft.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `DELETE /api/esx/settings/repository/software/drafts/{draft}`
    ///
    /// Operation ID: `Esx.Settings.Repository.Software.Drafts_delete`
    ///
    /// ## Parameters:
    ///
    /// ### draft
    /// Identifier of the working copy of the document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no draft associated with draft in the repository.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn delete(&self, draft: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/esx/settings/repository/software/drafts/{draft}")
                .path(&draft)
                .empty(),
        )
    }

    /// Returns the information about given software draft.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/repository/software/drafts/{draft}`
    ///
    /// Operation ID: `Esx.Settings.Repository.Software.Drafts_get`
    ///
    /// ## Parameters:
    ///
    /// ### draft
    /// Identifier of the software draft.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the Software Draft.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no draft associated with draft in the repository.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, draft: &str) -> C::Output<crate::api::esx::settings::repository::software::drafts::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/repository/software/drafts/{draft}")
                .path(&draft)
                .json(),
        )
    }

    /// Imports the desired software specification as a new draft.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `POST /api/esx/settings/repository/software/drafts?action=import-software-spec`
    ///
    /// Operation ID: `Esx.Settings.Repository.Software.Drafts_importSoftwareSpec`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification to import desired software specification.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the software draft.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn import_software_spec(
        &self,
        body: &crate::api::esx::settings::repository::software::drafts::ImportSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/repository/software/drafts?action=import-software-spec")
                .body(&body)
                .json(),
        )
    }

    /// Returns information about the software drafts for the specified cluster that match the *Esx.Settings.Repository.Software.Drafts.FilterSpec*.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/repository/software/drafts`
    ///
    /// Operation ID: `Esx.Settings.Repository.Software.Drafts_list`
    ///
    /// ## Returns:
    ///
    /// Map of software drafts in the repository keyed by their identifiers that match the *Esx.Settings.Repository.Software.Drafts.FilterSpec*.
    ///
    /// The key in the response map will be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn list(&self, options: &crate::api::esx::settings::repository::software::drafts::ListOptions) -> C::Output<::std::collections::BTreeMap<String, crate::api::esx::settings::repository::software::drafts::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/repository/software/drafts")
                .query("software_spec_ids", &options.software_spec_ids)
                .query("owners", &options.owners)
                .json(),
        )
    }

    /// Validate the software draft. The result of this operation can be queried by calling the cis/tasks/{task-id} where the task-id is the response of this operation.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `POST /api/esx/settings/repository/software/drafts/{draft}?action=validate&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Repository.Software.Drafts_validate$Task`
    ///
    /// ## Parameters:
    ///
    /// ### draft
    /// Identifier of the software draft.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Returns:
    ///
    /// Result of validation.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no draft associated with draft in the repository.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn validate_task(&self, draft: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/repository/software/drafts/{draft}?action=validate&vmw-task=true")
                .path(&draft)
                .json(),
        )
    }
}

/// The Esx.Settings.Repository.Software.EffectiveComponents resource provides operations to get effective list of components.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct EffectiveComponents<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> EffectiveComponents<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the components that comprise the desired software state.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/repository/software/{softwareSpec}/effective-components`
    ///
    /// Operation ID: `Esx.Settings.Repository.Software.EffectiveComponents_list`
    ///
    /// ## Parameters:
    ///
    /// ### software_spec
    /// The identifier of the software specification in the repository.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.repository.software_spec`.
    ///
    ///
    /// ## Returns:
    ///
    /// Map of effective components keyed by their identifier.
    ///
    /// The key in the response map will be an identifier for the resource type: `com.vmware.esx.settings.component`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller is not authorized.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no software specification associated with softwareSpec in the repository.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn list(
        &self,
        software_spec: &str,
        options: &crate::api::esx::settings::repository::software::effective_components::ListOptions,
    ) -> C::Output<::std::collections::BTreeMap<String, crate::api::esx::settings::EffectiveComponentInfo>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/repository/software/{softwareSpec}/effective-components")
                .path(&software_spec)
                .query("spec", &options.spec)
                .json(),
        )
    }
}

