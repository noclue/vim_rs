// Auto-generated API structs

/// Appliance.Recovery.Backup resource provides operations Performs backup restore operations
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Backup<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Backup<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Report the identity a backup server presents - its TLS certificate for FTPS and HTTPS, or its SSH host keys for SFTP - along with where that identity stands against what this appliance trusts for the location, so the administrator can confirm it out-of-band before verification is turned on and a client can describe a location that is already saved. This operation establishes no trust, and reports what the server presents whether or not the appliance can verify it. 
    ///
    /// A restore client calls this same operation. The identity belongs to the backup server, not to the backup or the restore, so there is one operation for both. 
    ///
    /// A server that cannot be reached, and a location whose protocol presents no identity, both fail rather than reporting UNVERIFIED: being unable to read an identity is not the same as reading one that nothing trusts.
    ///
    /// This operation was added in __vSphere API 9.1.2.0__.
    ///
    /// `POST /api/appliance/recovery/backup?action=get-server-identity`
    ///
    /// Operation ID: `Appliance.Recovery.Backup_getServerIdentity`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// ServerIdentitySpec Structure
    ///
    ///
    /// ## Returns:
    ///
    /// ServerIdentityInfo Structure
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get_server_identity(
        &self,
        body: &crate::api::appliance::recovery::backup::ServerIdentitySpec,
    ) -> C::Output<crate::api::appliance::recovery::backup::ServerIdentityInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/recovery/backup?action=get-server-identity")
                .body(&body)
                .json(),
        )
    }

    /// Check for backup errors without starting backup.
    ///
    /// `POST /api/appliance/recovery/backup?action=validate`
    ///
    /// Operation ID: `Appliance.Recovery.Backup_validate`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// BackupRequest Structure
    ///
    ///
    /// ## Returns:
    ///
    /// ReturnResult Structure
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.FeatureInUse*** A backup or restore is already in progress
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if server_identity is not a certificate or an SSH host key the appliance can read
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn validate(
        &self,
        body: &crate::api::appliance::recovery::backup::BackupRequest,
    ) -> C::Output<crate::api::appliance::recovery::backup::ReturnResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/recovery/backup?action=validate")
                .body(&body)
                .json(),
        )
    }
}

/// Appliance.Recovery.Restore resource provides operations Performs restore operations
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Restore<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Restore<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get metadata before restore
    ///
    /// `POST /api/appliance/recovery/restore?action=validate`
    ///
    /// Operation ID: `Appliance.Recovery.Restore_validate`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// RestoreRequest Structure
    ///
    ///
    /// ## Returns:
    ///
    /// Metadata Structure
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if RestoreRequest includes a part that isn't marked as standalone
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if RestoreRequest includes a part that isn't in the backup
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn validate(
        &self,
        body: &crate::api::appliance::recovery::restore::RestoreRequest,
    ) -> C::Output<crate::api::appliance::recovery::restore::Metadata> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/recovery/restore?action=validate")
                .body(&body)
                .json(),
        )
    }
}

