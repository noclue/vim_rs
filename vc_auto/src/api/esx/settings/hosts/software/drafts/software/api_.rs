// Auto-generated API structs

/// The Esx.Settings.Hosts.Software.Drafts.Software.AddOn resource provides operations to manage the OEM add-on specification in a software draft.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct AddOn<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> AddOn<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Deletes the desired OEM add-on specification in the software draft.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `DELETE /api/esx/settings/hosts/{host}/software/drafts/{draft}/software/add-on`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software.Drafts.Software.AddOn_delete`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn delete(
        &self,
        host: &str,
        draft: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/esx/settings/hosts/{host}/software/drafts/{draft}/software/add-on")
                .path(&host)
                .path(&draft)
                .empty(),
        )
    }

    /// Returns the OEM add-on specification in a software draft.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/hosts/{host}/software/drafts/{draft}/software/add-on`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software.Drafts.Software.AddOn_get`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Returns:
    ///
    /// OEM add-on specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host or no draft associated with draft in the system or no add-on specification is set.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        host: &str,
        draft: &str,
    ) -> C::Output<crate::api::esx::settings::AddOnInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/hosts/{host}/software/drafts/{draft}/software/add-on")
                .path(&host)
                .path(&draft)
                .json(),
        )
    }

    /// Sets a new desired OEM add-on specification in the software draft. It will overwrite the existing desired OEM add-on specification if one already exists.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `PUT /api/esx/settings/hosts/{host}/software/drafts/{draft}/software/add-on`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software.Drafts.Software.AddOn_set`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### body
    /// AddOn specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn set(
        &self,
        host: &str,
        draft: &str,
        body: &crate::api::esx::settings::AddOnSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/esx/settings/hosts/{host}/software/drafts/{draft}/software/add-on")
                .path(&host)
                .path(&draft)
                .body(&body)
                .empty(),
        )
    }
}

/// The Esx.Settings.Hosts.Software.Drafts.Software.BaseImage resource provides operations to manage the base-image specification in a software draft.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct BaseImage<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> BaseImage<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the base-image specification in a software draft.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/hosts/{host}/software/drafts/{draft}/software/base-image`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software.Drafts.Software.BaseImage_get`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Returns:
    ///
    /// Base-image specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        host: &str,
        draft: &str,
    ) -> C::Output<crate::api::esx::settings::BaseImageInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/hosts/{host}/software/drafts/{draft}/software/base-image")
                .path(&host)
                .path(&draft)
                .json(),
        )
    }

    /// Sets a new desired base-image specification in the software draft. It will overwrite the existing desired base-image specification if one already exists.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `PUT /api/esx/settings/hosts/{host}/software/drafts/{draft}/software/base-image`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software.Drafts.Software.BaseImage_set`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### body
    /// Base-image specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn set(
        &self,
        host: &str,
        draft: &str,
        body: &crate::api::esx::settings::BaseImageSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/esx/settings/hosts/{host}/software/drafts/{draft}/software/base-image")
                .path(&host)
                .path(&draft)
                .body(&body)
                .empty(),
        )
    }
}

/// The Esx.Settings.Hosts.Software.Drafts.Software.Components resource provides operations to manage component specification in a software draft.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Components<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Components<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Deletes the given component from the software draft.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `DELETE /api/esx/settings/hosts/{host}/software/drafts/{draft}/software/components/{component}`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software.Drafts.Software.Components_delete`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### component
    /// Identifier of the component.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.component`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host or no draft associated with draft or no component associated with component in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn delete(
        &self,
        host: &str,
        draft: &str,
        component: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/esx/settings/hosts/{host}/software/drafts/{draft}/software/components/{component}")
                .path(&host)
                .path(&draft)
                .path(&component)
                .empty(),
        )
    }

    /// Returns the component version for the given component in the software draft.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/hosts/{host}/software/drafts/{draft}/software/components/{component}`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software.Drafts.Software.Components_get`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### component
    /// Identifier of the component.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.component`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about component version.
    ///
    /// If missing or `null` then version will be chosen based on the constraints in the system.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host or no draft associated with draft or no component associated with component in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        host: &str,
        draft: &str,
        component: &str,
    ) -> C::Output<Option<crate::api::esx::settings::ComponentInfo>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/hosts/{host}/software/drafts/{draft}/software/components/{component}")
                .path(&host)
                .path(&draft)
                .path(&component)
                .json(),
        )
    }

    /// Returns the components that comprise the software draft.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/hosts/{host}/software/drafts/{draft}/software/components`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software.Drafts.Software.Components_list`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Returns:
    ///
    /// Map of component version information keyed by the component identifier.
    ///
    /// The key in the response map will be an identifier for the resource type: `com.vmware.esx.settings.component`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn list(
        &self,
        host: &str,
        draft: &str,
    ) -> C::Output<::std::collections::BTreeMap<String, Option<crate::api::esx::settings::ComponentInfo>>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/hosts/{host}/software/drafts/{draft}/software/components")
                .path(&host)
                .path(&draft)
                .json(),
        )
    }

    /// Set the component version for a given component in the software draft. This will overwrite any existing version for the given component.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `PUT /api/esx/settings/hosts/{host}/software/drafts/{draft}/software/components/{component}`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software.Drafts.Software.Components_set`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### component
    /// Identifier of the component.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.component`.
    ///
    /// ### body
    /// Component version.
    ///
    /// This property is currently required. In the future,if this property is missing or `null` then version is chosen based on the constraints in the system.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn set(
        &self,
        host: &str,
        draft: &str,
        component: &str,
        body: Option<&str>,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/esx/settings/hosts/{host}/software/drafts/{draft}/software/components/{component}")
                .path(&host)
                .path(&draft)
                .path(&component)
                .body(&body)
                .empty(),
        )
    }

    /// Updates the list of components in a given draft. This allows set and/or delete of multiple components in a batch operation.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `PATCH /api/esx/settings/hosts/{host}/software/drafts/{draft}/software/components`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software.Drafts.Software.Components_update`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### body
    /// Update specification containing list of components to add and/or delete.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn update(
        &self,
        host: &str,
        draft: &str,
        body: &crate::api::esx::settings::hosts::software::drafts::software::components::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/esx/settings/hosts/{host}/software/drafts/{draft}/software/components")
                .path(&host)
                .path(&draft)
                .body(&body)
                .empty(),
        )
    }
}

/// The Esx.Settings.Hosts.Software.Drafts.Software.EffectiveComponents resource provides operations to manage effective list of components.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct EffectiveComponents<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> EffectiveComponents<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the components that comprise the desired software state of the host.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/hosts/{host}/software/drafts/{draft}/software/effective-components`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software.Drafts.Software.EffectiveComponents_list`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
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
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn list(
        &self,
        host: &str,
        draft: &str,
    ) -> C::Output<::std::collections::BTreeMap<String, crate::api::esx::settings::EffectiveComponentInfo>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/hosts/{host}/software/drafts/{draft}/software/effective-components")
                .path(&host)
                .path(&draft)
                .json(),
        )
    }

    /// Returns the list of all the effective components. Pass the param "with-removed-components" to get even the removed components.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/hosts/{host}/software/drafts/{draft}/software/effective-components?with-removed-components`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software.Drafts.Software.EffectiveComponents_listWithRemovedComponents`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### draft
    /// Identifier of the draft.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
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
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn list_with_removed_components(
        &self,
        host: &str,
        draft: &str,
    ) -> C::Output<::std::collections::BTreeMap<String, crate::api::esx::settings::EffectiveComponentInfo>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/hosts/{host}/software/drafts/{draft}/software/effective-components?with-removed-components")
                .path(&host)
                .path(&draft)
                .json(),
        )
    }
}

/// The Esx.Settings.Hosts.Software.Drafts.Software.RemovedComponents resource provides operations to manage removal of components in a software draft.
///
/// This resource was added in __vSphere API 8.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct RemovedComponents<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> RemovedComponents<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Deletes the given component from the removed component section of the software draft.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `DELETE /api/esx/settings/hosts/{host}/software/drafts/{draft}/software/removed-components/{component}`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software.Drafts.Software.RemovedComponents_delete`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the standalone host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### component
    /// Identifier of the component.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.component`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host. Unsupported type added in 9.0, previous releases may show InternalServerError.
    ///
    /// This error was added in __vSphere API 9.0.0.0__.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn delete(
        &self,
        host: &str,
        draft: &str,
        component: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/esx/settings/hosts/{host}/software/drafts/{draft}/software/removed-components/{component}")
                .path(&host)
                .path(&draft)
                .path(&component)
                .empty(),
        )
    }

    /// Returns the component information for the given removed component in the software draft.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/hosts/{host}/software/drafts/{draft}/software/removed-components/{component}`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software.Drafts.Software.RemovedComponents_get`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the standalone host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### component
    /// Identifier of the component.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.component`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about component version.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host. Unsupported type added in 9.0, previous releases may show InternalServerError.
    ///
    /// This error was added in __vSphere API 9.0.0.0__.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no such host host or no draft associated with draft or no component associated with component in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        host: &str,
        draft: &str,
        component: &str,
    ) -> C::Output<Option<crate::api::esx::settings::ComponentInfo>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/hosts/{host}/software/drafts/{draft}/software/removed-components/{component}")
                .path(&host)
                .path(&draft)
                .path(&component)
                .json(),
        )
    }

    /// Returns the map of removed components that comprise the software draft.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/hosts/{host}/software/drafts/{draft}/software/removed-components`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software.Drafts.Software.RemovedComponents_list`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the standalone host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Returns:
    ///
    /// Map of component information keyed by the component identifier.
    ///
    /// The key in the response map will be an identifier for the resource type: `com.vmware.esx.settings.component`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host. Unsupported type added in 9.0, previous releases may show InternalServerError.
    ///
    /// This error was added in __vSphere API 9.0.0.0__.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host host or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn list(
        &self,
        host: &str,
        draft: &str,
    ) -> C::Output<::std::collections::BTreeMap<String, Option<crate::api::esx::settings::ComponentInfo>>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/hosts/{host}/software/drafts/{draft}/software/removed-components")
                .path(&host)
                .path(&draft)
                .json(),
        )
    }

    /// Set the component to be removed in the software draft.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `PUT /api/esx/settings/hosts/{host}/software/drafts/{draft}/software/removed-components/{component}`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software.Drafts.Software.RemovedComponents_set`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the standalone host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### component
    /// Identifier of the component.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.component`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host. Unsupported type added in 9.0, previous releases may show InternalServerError.
    ///
    /// This error was added in __vSphere API 9.0.0.0__.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host host or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn set(
        &self,
        host: &str,
        draft: &str,
        component: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/esx/settings/hosts/{host}/software/drafts/{draft}/software/removed-components/{component}")
                .path(&host)
                .path(&draft)
                .path(&component)
                .empty(),
        )
    }
}

