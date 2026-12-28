// Auto-generated API structs

/// The Esx.Settings.Repository.Software resource provides operations to manage desired state software specifications in the repository.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Software<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Software<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Check if the provided software specification or name already exists in the repository. If any of the properties provided in spec by the user matches exactly with a software specification in the repository, the software specification is said to already exist. If the software specification exists in the repository, this operation will return a summary of the software specification.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `POST /api/esx/settings/repository/software?action=check-repository`
    ///
    /// Operation ID: `Esx.Settings.Repository.Software_checkRepository`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The specification that describes what data needs to be checked in the repository.
    ///
    ///
    /// ## Returns:
    ///
    /// Complete summary of all the matching software specifications in the repository along with the type of match.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If spec is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn check_repository(
        &self,
        body: &crate::api::esx::settings::repository::software::CheckSpec,
    ) -> C::Output<crate::api::esx::settings::repository::software::CheckResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/repository/software?action=check-repository")
                .body(&body)
                .json(),
        )
    }

    /// Create a draft based on an existing software specification in the repository. A new global draft is created if one doesn't exist already. The draft is populated with the details of the existing software specification. The draft will have the name and spec of the existing software specification. The user should modify these before validating and saving the draft. Validating or saving the draft will fail if the name and spec are not modified. Upon a successful commit of this draft a new software specification in the repository will be created and this draft will be deleted.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `POST /api/esx/settings/repository/software/{softwareSpec}?action=copy`
    ///
    /// Operation ID: `Esx.Settings.Repository.Software_copy`
    ///
    /// ## Parameters:
    ///
    /// ### software_spec
    /// Identifier of the software specification in the repository.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.repository.software_spec`.
    ///
    /// ### body
    /// The spec to be used to create a draft based on existing software specification in the repository.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the working copy of the software.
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
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no software specification associated with softwareSpec in the repository.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn copy(
        &self,
        software_spec: &str,
        body: &crate::api::esx::settings::repository::software::CopySpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/repository/software/{softwareSpec}?action=copy")
                .path(&software_spec)
                .body(&body)
                .json(),
        )
    }

    /// Delete the software specification in the repository.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `DELETE /api/esx/settings/repository/software/{softwareSpec}`
    ///
    /// Operation ID: `Esx.Settings.Repository.Software_delete`
    ///
    /// ## Parameters:
    ///
    /// ### software_spec
    /// The identifier of the software specification in the repository.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.repository.software_spec`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.ResourceInUse***: If the software specification associated with softwareSpec is assigned to one or more entities.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no software specification associated with softwareSpec in the repository.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn delete(&self, software_spec: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/esx/settings/repository/software/{softwareSpec}")
                .path(&software_spec)
                .empty(),
        )
    }

    /// Edit the software specification in the repository. This operation will create a draft of the given software spec if it doesn't exist already. Upon a successful commit of this draft the existing software specification in the repository will be updated and this draft will be deleted.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `POST /api/esx/settings/repository/software/{softwareSpec}?action=edit`
    ///
    /// Operation ID: `Esx.Settings.Repository.Software_edit`
    ///
    /// ## Parameters:
    ///
    /// ### software_spec
    /// Identifier of the software specification in the repository.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.repository.software_spec`.
    ///
    /// ### body
    /// The spec to be used to edit the software specification in the repository.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the working copy of the software.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** If there is already a draft created by this user.
    ///
    /// ***Vapi.Std.Errors.ResourceInUse*** If the software associated with softwareSpec has inventory entities assigned to it.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no software specification associated with softwareSpec in the repository.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn edit(
        &self,
        software_spec: &str,
        body: &crate::api::esx::settings::repository::software::EditSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/repository/software/{softwareSpec}?action=edit")
                .path(&software_spec)
                .body(&body)
                .json(),
        )
    }

    /// Exports the software specification document and/or the image.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `POST /api/esx/settings/repository/software/{softwareSpec}?action=export`
    ///
    /// Operation ID: `Esx.Settings.Repository.Software_export`
    ///
    /// ## Parameters:
    ///
    /// ### software_spec
    /// Identifier of the software specification in the repository.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.repository.software_spec`.
    ///
    /// ### body
    /// The export specification to specify data types to be exported.
    ///
    ///
    /// ## Returns:
    ///
    /// A map from export type to URL of the exported data for that type.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no software specification associated with softwareSpec in the repository.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn export(
        &self,
        software_spec: &str,
        body: &crate::api::esx::settings::repository::software::ExportSpec,
    ) -> C::Output<::std::collections::BTreeMap<String, String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/repository/software/{softwareSpec}?action=export")
                .path(&software_spec)
                .body(&body)
                .json(),
        )
    }

    /// Returns the details of a software specification in the repository.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/repository/software/{softwareSpec}`
    ///
    /// Operation ID: `Esx.Settings.Repository.Software_get`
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
    /// Information about the software specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no software specification associated with softwareSpec in the repository.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, software_spec: &str) -> C::Output<crate::api::esx::settings::repository::software::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/repository/software/{softwareSpec}")
                .path(&software_spec)
                .json(),
        )
    }

    /// Returns the list of software specification in the repository.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/repository/software`
    ///
    /// Operation ID: `Esx.Settings.Repository.Software_list`
    ///
    /// ## Returns:
    ///
    /// List of software specification in the repository matching the filter.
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
    pub fn list(&self, options: &crate::api::esx::settings::repository::software::ListOptions) -> C::Output<crate::api::esx::settings::repository::software::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/repository/software")
                .query("owners", &options.owners)
                .query("display_names", &options.display_names)
                .json(),
        )
    }

    /// Updates the software specification in the repository.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `PATCH /api/esx/settings/repository/software/{softwareSpec}`
    ///
    /// Operation ID: `Esx.Settings.Repository.Software_update`
    ///
    /// ## Parameters:
    ///
    /// ### software_spec
    /// Identifier of the software specification in the repository.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.repository.software_spec`.
    ///
    /// ### body
    /// The update specification. Fields set in the update spec are updated with the new value passed in the request. The fields that are not set (or empty) are ignored.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no software specification associated with softwareSpec in the repository.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn update(
        &self,
        software_spec: &str,
        body: &crate::api::esx::settings::repository::software::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/esx/settings/repository/software/{softwareSpec}")
                .path(&software_spec)
                .body(&body)
                .empty(),
        )
    }
}

