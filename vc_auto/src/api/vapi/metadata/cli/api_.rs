// Auto-generated API structs

/// The Vapi.Metadata.Cli.Command resource provides operations to get information about command line interface (CLI) commands.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Command<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Command<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the aggregate fingerprint of all the command metadata from all the metadata sources. 
    ///
    ///  The fingerprint provides clients an efficient way to check if the metadata for commands has been modified on the server.
    ///
    /// `GET /api/vapi/metadata/cli/command/fingerprint`
    ///
    /// Operation ID: `Vapi.Metadata.Cli.Command_fingerprint`
    ///
    /// ## Returns:
    ///
    /// Fingerprint of all the command metadata present on the server.
    pub fn fingerprint(&self) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/cli/command/fingerprint")
                .json(),
        )
    }

    /// Retrieves information about a command including information about how to execute that command.
    ///
    /// `POST /api/vapi/metadata/cli/command?action=get`
    ///
    /// Operation ID: `Vapi.Metadata.Cli.Command_get`
    ///
    /// ## Parameters:
    ///
    /// ### identity
    /// The Vapi.Metadata.Cli.Command.Identity schema uniquely identifies a command in the CLI commands tree.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the command including information about how to execute that command.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a command corresponding to identity doesn't exist.
    pub fn get(
        &self,
        identity: &crate::api::vapi::metadata::cli::command::Identity,
    ) -> C::Output<crate::api::vapi::metadata::cli::command::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vapi/metadata/cli/command?action=get")
                .field("identity", &identity)
                .json(),
        )
    }

    /// Returns the identifiers of all commands, or commands in a specific namespace.
    ///
    /// `GET /api/vapi/metadata/cli/command`
    ///
    /// Operation ID: `Vapi.Metadata.Cli.Command_list`
    ///
    /// ## Returns:
    ///
    /// Identifiers of the requested commands.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a namespace corresponding to path doesn't exist.
    pub fn list(&self, options: &crate::api::vapi::metadata::cli::command::ListOptions) -> C::Output<Vec<crate::api::vapi::metadata::cli::command::Identity>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/cli/command")
                .query("path", &options.path)
                .json(),
        )
    }
}

/// The Vapi.Metadata.Cli.Namespace resource provides operations to get information about command line interface (CLI) namespaces.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Namespace<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Namespace<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the aggregate fingerprint of all the namespace metadata from all the metadata sources. 
    ///
    ///  The fingerprint provides clients an efficient way to check if the metadata for namespaces has been modified on the server.
    ///
    /// `GET /api/vapi/metadata/cli/namespace/fingerprint`
    ///
    /// Operation ID: `Vapi.Metadata.Cli.Namespace_fingerprint`
    ///
    /// ## Returns:
    ///
    /// Fingerprint of all the namespace metadata present on the server.
    pub fn fingerprint(&self) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/cli/namespace/fingerprint")
                .json(),
        )
    }

    /// Retreives information about a namespace including information about children of that namespace.
    ///
    /// `POST /api/vapi/metadata/cli/namespace?action=get`
    ///
    /// Operation ID: `Vapi.Metadata.Cli.Namespace_get`
    ///
    /// ## Parameters:
    ///
    /// ### identity
    /// The Vapi.Metadata.Cli.Namespace.Identity schema uniquely identifies a namespace in the CLI namespace tree.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the namespace including information about child of that namespace.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a namespace corresponding to identity doesn't exist.
    pub fn get(
        &self,
        identity: &crate::api::vapi::metadata::cli::namespace::Identity,
    ) -> C::Output<crate::api::vapi::metadata::cli::namespace::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vapi/metadata/cli/namespace?action=get")
                .field("identity", &identity)
                .json(),
        )
    }

    /// Returns the identifiers of all namespaces registered with the infrastructure.
    ///
    /// `GET /api/vapi/metadata/cli/namespace`
    ///
    /// Operation ID: `Vapi.Metadata.Cli.Namespace_list`
    ///
    /// ## Returns:
    ///
    /// Identifiers of all the namespaces.
    pub fn list(&self) -> C::Output<Vec<crate::api::vapi::metadata::cli::namespace::Identity>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/cli/namespace")
                .json(),
        )
    }
}

