// Auto-generated API structs

/// The Appliance.Recovery.Backup.SystemName.Archive resource provides operations to get the backup information.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Archive<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Archive<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the information for backup corresponding to given backup location and system name.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/recovery/backup/system-name/{systemName}/archives/{archive}?action=get`
    ///
    /// Operation ID: `Appliance.Recovery.Backup.SystemName.Archive_get`
    ///
    /// ## Parameters:
    ///
    /// ### system_name
    /// System name identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.recovery.backup.system_name`.
    ///
    /// ### archive
    /// Archive identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.recovery.backup.system_name.archive`.
    ///
    /// ### body
    /// LocationSpec Structure.
    ///
    ///
    /// ## Returns:
    ///
    /// Info Structure.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if server_identity is not a certificate or an SSH host key the appliance can read.
    ///
    /// This error was added in __vSphere API 9.1.2.0__.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if backup does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn get(
        &self,
        system_name: &str,
        archive: &str,
        body: &crate::api::appliance::recovery::backup::LocationSpec,
    ) -> C::Output<crate::api::appliance::recovery::backup::system_name::archive::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/recovery/backup/system-name/{systemName}/archives/{archive}?action=get")
                .path(&system_name)
                .path(&archive)
                .body(&body)
                .json(),
        )
    }

    /// Returns information about backup archives corresponding to given backup location and system name, which match the *Appliance.Recovery.Backup.SystemName.Archive.FilterSpec*.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/recovery/backup/system-name/{systemName}/archives?action=list`
    ///
    /// Operation ID: `Appliance.Recovery.Backup.SystemName.Archive_list`
    ///
    /// ## Parameters:
    ///
    /// ### system_name
    /// System name identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.recovery.backup.system_name`.
    ///
    /// ### loc_spec
    /// The Appliance.Recovery.Backup.LocationSpec schema has fields to represent a location on the backup server.
    ///
    /// This schema was added in __vSphere API 6.7__.
    ///
    /// ### filter_spec
    /// The Appliance.Recovery.Backup.SystemName.Archive.FilterSpec schema contains properties used to filter the results when listing backup archives (see *POST /appliance/recovery/backup/system-name/{systemName}/archives?action=list*). If multiple properties are specified, only backup archives matching all of the properties match the filter.
    ///
    /// This schema was added in __vSphere API 6.7__.
    ///
    ///
    /// ## Returns:
    ///
    /// Commonly used information about the backup archives.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if server_identity is not a certificate or an SSH host key the appliance can read.
    ///
    /// This error was added in __vSphere API 9.1.2.0__.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if combination of locSpec and system name does not refer to an existing location on the backup server.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn list(
        &self,
        system_name: &str,
        loc_spec: &crate::api::appliance::recovery::backup::LocationSpec,
        filter_spec: &crate::api::appliance::recovery::backup::system_name::archive::FilterSpec,
    ) -> C::Output<Vec<crate::api::appliance::recovery::backup::system_name::archive::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/recovery/backup/system-name/{systemName}/archives?action=list")
                .path(&system_name)
                .field("loc_spec", &loc_spec)
                .field("filter_spec", &filter_spec)
                .json(),
        )
    }
}

