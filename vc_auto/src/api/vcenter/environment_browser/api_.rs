// Auto-generated API structs

/// The Vcenter.EnvironmentBrowser.ConfigOptionDescriptors resource provides access to the keys used to query for available configuration options on certain hardware via the *GET /vcenter/environment-browser/config-option-descriptors* operation.
///
/// This resource was added in __vSphere API 8.0.2.00300__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ConfigOptionDescriptors<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ConfigOptionDescriptors<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the list of ConfigOptionDescriptors available for the specified filter.
    ///
    /// This operation was added in __vSphere API 8.0.2.00300__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the property *Vcenter.EnvironmentBrowser.ConfigOptionDescriptors.ListParams.clusters* requires `System.View`.
    ///
    /// `GET /api/vcenter/environment-browser/config-option-descriptors`
    ///
    /// Operation ID: `Vcenter.EnvironmentBrowser.ConfigOptionDescriptors_list`
    ///
    /// ## Returns:
    ///
    /// a list of config option keys in *Vcenter.EnvironmentBrowser.ConfigOptionDescriptors.Summary* objects.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if an invalid filter is supplied.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges for all the specified clusters.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if object identifiers in the spec cannot be matched.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system encounters an unexpected error while responding to the request.
    pub fn list(&self, options: &crate::api::vcenter::environment_browser::config_option_descriptors::ListOptions) -> C::Output<crate::api::vcenter::environment_browser::config_option_descriptors::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/environment-browser/config-option-descriptors")
                .query("clusters", &options.clusters)
                .json(),
        )
    }
}

/// The Vcenter.EnvironmentBrowser.ConfigOptions resource provides access to virtual machine configuration options. The *GET /vcenter/environment-browser/config-options* provides the keys for various config options available on certain hardware. Further the results of *GET /vcenter/environment-browser/config-options* describe the supported execution environment for a virtual machine on a particular set of hardware.
///
/// This resource was added in __vSphere API 8.0.2.00300__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ConfigOptions<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ConfigOptions<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Query for the `vim.vm.ConfigOption` from the hosts in the specified clusters. The filter spec may be optionally used to narrow the result to a specific config option by the key returned from *GET /vcenter/environment-browser/config-option-descriptors* as well as one or more guest OS identifier(s). If the config option key is not specified, then the default config option for the specified cluster(s) is returned. 
    ///
    ///  This operation requires additional `api_release` request parameter which must be used to guarantee compatibility with future releases of the API. Consult the vSphere Automation SDKs Programming Guide for more information. 
    ///
    /// This operation was added in __vSphere API 8.0.2.00300__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the property *Vcenter.EnvironmentBrowser.ConfigOptions.GetParams.clusters* requires `System.View`.
    ///
    /// `GET /api/vcenter/environment-browser/config-options`
    ///
    /// Operation ID: `Vcenter.EnvironmentBrowser.ConfigOptions_get`
    ///
    /// ## Parameters:
    ///
    /// ### params
    /// The query specification used to provide key, guest OS identifier(s), clusters.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if invalid input is passed like invalid key, OS or cluster.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges for all the specified clusters.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if at least one of the specified clusters cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// Requires a client with an API release: see `Client::with_api_release`.
    /// The operation fails with `INVALID_ARGUMENT` without one.
    pub fn get(
        &self,
        params: &crate::api::vcenter::environment_browser::config_options::GetParams,
        options: &crate::api::vcenter::environment_browser::config_options::GetOptions,
    ) -> C::Output<crate::api::vcenter::environment_browser::config_options::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/environment-browser/config-options")
                .query("params", &params)
                .query("clusters", &options.clusters)
                .query("guest_ids", &options.guest_ids)
                .json(),
        )
    }
}

/// The Vcenter.EnvironmentBrowser.ConfigTargets resource allows one to enumerate the hardware capabilities / device backings for particular set of clusters.
///
/// This resource was added in __vSphere API 8.0.2.00300__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ConfigTargets<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ConfigTargets<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Queries for information about a specific target, a "physical" device that can be used to back virtual devices. 
    ///
    ///  The returned vim.vm.ConfigTarget specifies the set of values that can be used for device backings to connect the virtual machine to physical, or logical, host devices.  
    ///
    ///  This operation requires additional `api_release` request parameter which must be used to guarantee compatibility with future releases of the API. Consult the vSphere Automation SDKs Programming Guide for more information. 
    ///
    /// This operation was added in __vSphere API 8.0.2.00300__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the property *Vcenter.EnvironmentBrowser.ConfigTargets.GetParams.clusters* requires `System.View`.
    ///
    /// `GET /api/vcenter/environment-browser/config-targets`
    ///
    /// Operation ID: `Vcenter.EnvironmentBrowser.ConfigTargets_get`
    ///
    /// ## Returns:
    ///
    /// The VI/JSON representation of `ConfigTarget` (`vim.vm.ConfigTarget`) with the devices from the specified clusters.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if invalid search criteria or filter is provided
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges for all the specified clusters.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if one or more of the specified clusters cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// Requires a client with an API release: see `Client::with_api_release`.
    /// The operation fails with `INVALID_ARGUMENT` without one.
    pub fn get(&self, options: &crate::api::vcenter::environment_browser::config_targets::GetOptions) -> C::Output<crate::api::vcenter::environment_browser::config_targets::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/environment-browser/config-targets")
                .query("clusters", &options.clusters)
                .query("filter", &options.filter)
                .json(),
        )
    }
}

