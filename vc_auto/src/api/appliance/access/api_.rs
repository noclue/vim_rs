// Auto-generated API structs

/// Appliance.Access.Consolecli resource provides operations Get/Set enabled state of CLI.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Consolecli<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Consolecli<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get enabled state of the console-based controlled CLI (TTY1).
    ///
    /// `GET /api/appliance/access/consolecli`
    ///
    /// Operation ID: `Appliance.Access.Consolecli_get`
    ///
    /// ## Returns:
    ///
    /// Console-based controlled CLI is enabled.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<bool> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/access/consolecli")
                .json(),
        )
    }

    /// Set enabled state of the console-based controlled CLI (TTY1).
    ///
    /// `PUT /api/appliance/access/consolecli`
    ///
    /// Operation ID: `Appliance.Access.Consolecli_set`
    ///
    /// ## Parameters:
    ///
    /// ### enabled
    /// Console-based controlled CLI is enabled.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn set(&self, enabled: bool) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/access/consolecli")
                .field("enabled", &enabled)
                .empty(),
        )
    }
}

/// Appliance.Access.Dcui resource provides operations Get/Set enabled state of DCUI.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Dcui<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Dcui<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get enabled state of Direct Console User Interface (DCUI TTY2).
    ///
    /// `GET /api/appliance/access/dcui`
    ///
    /// Operation ID: `Appliance.Access.Dcui_get`
    ///
    /// ## Returns:
    ///
    /// DCUI is enabled.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<bool> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/access/dcui")
                .json(),
        )
    }

    /// Set enabled state of Direct Console User Interface (DCUI TTY2).
    ///
    /// `PUT /api/appliance/access/dcui`
    ///
    /// Operation ID: `Appliance.Access.Dcui_set`
    ///
    /// ## Parameters:
    ///
    /// ### enabled
    /// DCUI is enabled.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn set(&self, enabled: bool) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/access/dcui")
                .field("enabled", &enabled)
                .empty(),
        )
    }
}

/// Appliance.Access.Shell resource provides operations Get/Set enabled state of BASH.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Shell<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Shell<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get enabled state of BASH, that is, access to BASH from within the controlled CLI.
    ///
    /// `GET /api/appliance/access/shell`
    ///
    /// Operation ID: `Appliance.Access.Shell_get`
    ///
    /// ## Returns:
    ///
    /// Current shell configuration.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::appliance::access::shell::ShellConfig> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/access/shell")
                .json(),
        )
    }

    /// Set enabled state of BASH, that is, access to BASH from within the controlled CLI.
    ///
    /// `PUT /api/appliance/access/shell`
    ///
    /// Operation ID: `Appliance.Access.Shell_set`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Shell configuration
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn set(
        &self,
        body: &crate::api::appliance::access::shell::ShellConfig,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/access/shell")
                .body(&body)
                .empty(),
        )
    }
}

/// Appliance.Access.Ssh resource provides operations Get/Set enabled state of SSH-based controlled CLI.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Ssh<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Ssh<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get enabled state of the SSH-based controlled CLI.
    ///
    /// `GET /api/appliance/access/ssh`
    ///
    /// Operation ID: `Appliance.Access.Ssh_get`
    ///
    /// ## Returns:
    ///
    /// SSH-based controlled CLI is enabled.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<bool> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/access/ssh")
                .json(),
        )
    }

    /// Set enabled state of the SSH-based controlled CLI.
    ///
    /// `PUT /api/appliance/access/ssh`
    ///
    /// Operation ID: `Appliance.Access.Ssh_set`
    ///
    /// ## Parameters:
    ///
    /// ### enabled
    /// SSH-based controlled CLI is enabled.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn set(&self, enabled: bool) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/access/ssh")
                .field("enabled", &enabled)
                .empty(),
        )
    }
}

