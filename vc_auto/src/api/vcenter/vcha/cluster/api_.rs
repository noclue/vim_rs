// Auto-generated API structs

/// The Vcenter.Vcha.Cluster.Active resource provides operations to get information related to the active vCenter High Availability (VCHA) node.
///
/// This resource was added in __vSphere API 6.7.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Active<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Active<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves information about the active node of a VCHA cluster.
    ///
    /// This operation was added in __vSphere API 6.7.1__.
    ///
    /// `POST /api/vcenter/vcha/cluster/active?action=get`
    ///
    /// Operation ID: `Vcenter.Vcha.Cluster.Active_get`
    ///
    /// ## Returns:
    ///
    /// Info Information about the VCHA network and placement of the active node.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If the credentials provided for authentincating with the active node's management vCenter server are invalid.
    ///
    /// ***Vapi.Std.Errors.UnverifiedPeer*** If the SSL certificate of the management vCenter server cannot be validated.   
    ///  The value of the data property of *Vapi.Std.Errors.Error* will be a schema that contains all the properties defined in *Vcenter.Vcha.CertificateInfo*.
    ///
    /// ***Vapi.Std.Errors.InvalidElementConfiguration*** If the active node is on more than one datastore.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user has insufficient privilege to perform the operation. 
    ///    -  If partial is false or unset, then the operation execution requires the Global.VCServer privilege.
    ///    -  If partial is true, then the operation execution requires the System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the active virtual machine is not managed by the specified vCenter server for the active node.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If the management interface IP address assignment is not static.
    ///
    /// If any other error occurs.
    pub fn get(&self, options: &crate::api::vcenter::vcha::cluster::active::GetOptions) -> C::Output<crate::api::vcenter::vcha::cluster::active::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vcha/cluster/active?action=get")
                .field("vc_spec", &options.vc_spec)
                .field("partial", &options.partial)
                .json(),
        )
    }
}

/// The DeploymentType resource provides operations to get the deployment type of a vCenter High Availability Cluster (VCHA Cluster).
///
/// This resource was added in __vSphere API 6.7.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct DeploymentType<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> DeploymentType<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves the deployment type of a VCHA cluster.
    ///
    /// This operation was added in __vSphere API 6.7.1__.
    ///
    /// `GET /api/vcenter/vcha/cluster/deployment-type`
    ///
    /// Operation ID: `Vcenter.Vcha.Cluster.DeploymentType_get`
    ///
    /// ## Returns:
    ///
    /// Info structure containing the deployment type information of the the VCHA cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user has insufficient privilege to perform the operation. Operation execution requires the System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If any other error occurs.
    pub fn get(&self) -> C::Output<crate::api::vcenter::vcha::cluster::deployment_type::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vcha/cluster/deployment-type")
                .json(),
        )
    }
}

/// The Mode resource provides operations to manage the operating mode of a vCenter High Availability Cluster (VCHA Cluster).
///
/// This resource was added in __vSphere API 6.7.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Mode<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Mode<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves the current mode of a VCHA cluster.
    ///
    /// This operation was added in __vSphere API 6.7.1__.
    ///
    /// `GET /api/vcenter/vcha/cluster/mode`
    ///
    /// Operation ID: `Vcenter.Vcha.Cluster.Mode_get`
    ///
    /// ## Returns:
    ///
    /// Info structure containing the mode of the VCHA cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: If the VCHA cluster is not configured.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user has insufficient privilege to perform the operation. Operation execution requires the System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If any other error occurs.
    pub fn get(&self) -> C::Output<crate::api::vcenter::vcha::cluster::mode::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vcha/cluster/mode")
                .json(),
        )
    }

    /// Manipulates the mode of a VCHA Cluster. Following mode transitions are allowed:  
    ///  enabled -> disabled - Allowed only in healthy and degraded states.  
    ///  enabled -> maintenance - Allowed only in healthy state.  
    ///  disabled -> enabled - Allowed only in healthy state.  
    ///  maintenance -> enabled - Allowed only in healthy state with all nodes are running the same version.  
    ///  maintenance -> disabled - Allowed only in healthy state with all nodes are running the same version.  
    ///  All other transitions are not allowed. 
    ///
    ///  VCHA Cluster configuration remains intact in any of the cluster modes.
    ///
    /// This operation was added in __vSphere API 6.7.1__.
    ///
    /// `PUT /api/vcenter/vcha/cluster/mode?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.Vcha.Cluster.Mode_set$Task`
    ///
    /// ## Parameters:
    ///
    /// ### mode
    /// Clustermode to change the VCHA cluster mode to.
    ///
    /// Possible values:
    ///   - `ENABLED`: VCHA Cluster is enabled. State replication between the Active and Passive node is enabled and automatic failover is allowed.
    ///   - `DISABLED`: VCHA Cluster is disabled. State replication between the Active and Passive node is disabled and automatic failover is not allowed.
    ///   - `MAINTENANCE`: VCHA Cluster is in maintenance mode. State replication between the and Passive node is enabled but automatic failover is not allowed.
    ///
    ///
    /// For more information see: *Vcenter.Vcha.Cluster.Mode.ClusterMode*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user has insufficient privilege to perform the operation. Operation execution requires the Global.VCServer privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If any other error occurs.
    pub fn set_task(
        &self,
        mode: &crate::api::vcenter::vcha::cluster::mode::ClusterMode,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/vcha/cluster/mode?vmw-task=true")
                .field("mode", &mode)
                .json(),
        )
    }
}

/// The Vcenter.Vcha.Cluster.Passive resource provides operations to validate a passive's placement configuration and redeploy the passive node in a vCenter High Availability (VCHA) cluster.
///
/// This resource was added in __vSphere API 6.7.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Passive<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Passive<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Validates the specified passive node's placement configuration.
    ///
    /// This operation was added in __vSphere API 6.7.1__.
    ///
    /// `POST /api/vcenter/vcha/cluster/passive?action=check`
    ///
    /// Operation ID: `Vcenter.Vcha.Cluster.Passive_check`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Contains the passive node's placement specification.
    ///
    ///
    /// ## Returns:
    ///
    /// CheckResult structure containing errors and warnings.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***:
    /// - If the credentials provided for authentincating with the active node's management vCenter server are invalid.
    /// - If the specified resource spec is deemed invalid for the clone operation.
    ///
    /// ***Vapi.Std.Errors.UnverifiedPeer*** If the SSL certificate of the management vCenter server cannot be validated.  
    ///  The value of the data property of *Vapi.Std.Errors.Error* will be a schema that contains all the properties defined in *Vcenter.Vcha.CertificateInfo*.
    ///
    /// ***Vapi.Std.Errors.InvalidElementConfiguration*** If the active node is on more than one datastore.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** If the clone operation is not allowed in the current state of the system.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user has insufficient privilege to perform the operation. Operation execution requires the Global.VCServer privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the active virtual machine is not managed by the specified vCenter server for the active node.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If any other error occurs.
    pub fn check(
        &self,
        body: &crate::api::vcenter::vcha::cluster::passive::CheckSpec,
    ) -> C::Output<crate::api::vcenter::vcha::cluster::passive::CheckResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vcha/cluster/passive?action=check")
                .body(&body)
                .json(),
        )
    }

    /// Creates the passive node in a degraded cluster with node location information and pre-existing VCHA cluster configuration from the active node.
    ///
    /// This operation was added in __vSphere API 6.7.1__.
    ///
    /// `POST /api/vcenter/vcha/cluster/passive?action=redeploy&vmw-task=true`
    ///
    /// Operation ID: `Vcenter.Vcha.Cluster.Passive_redeploy$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Contains the passive node's redeploy specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If the credentials provided for authentincating with the active node's management vCenter server are invalid.
    ///
    /// ***Vapi.Std.Errors.UnverifiedPeer*** If the SSL certificate of the management vCenter server cannot be validated.  
    ///  The value of the data property of *Vapi.Std.Errors.Error* will be a schema that contains all the properties defined in *Vcenter.Vcha.CertificateInfo*.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user has insufficient privilege to perform the operation. Operation execution requires the Global.VCServer privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If any other error occurs.
    pub fn redeploy_task(
        &self,
        body: &crate::api::vcenter::vcha::cluster::passive::RedeploySpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vcha/cluster/passive?action=redeploy&vmw-task=true")
                .body(&body)
                .json(),
        )
    }
}

/// The Vcenter.Vcha.Cluster.Witness resource provides operations to validate a witness's placement configuration and redeploy the witness node in a vCenter High Availability (VCHA) cluster.
///
/// This resource was added in __vSphere API 6.7.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Witness<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Witness<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Validates the specified witness node's placement configuration.
    ///
    /// This operation was added in __vSphere API 6.7.1__.
    ///
    /// `POST /api/vcenter/vcha/cluster/witness?action=check`
    ///
    /// Operation ID: `Vcenter.Vcha.Cluster.Witness_check`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Contains the witness node's placement specification.
    ///
    ///
    /// ## Returns:
    ///
    /// CheckResult structure containing errors and warnings.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***:
    /// - If the credentials provided for authentincating with the active node's management vCenter server are invalid.
    /// - If the specified resource spec is deemed invalid for the clone operation.
    ///
    /// ***Vapi.Std.Errors.UnverifiedPeer*** If the SSL certificate of the management vCenter server cannot be validated.  
    ///  The value of the data property of *Vapi.Std.Errors.Error* will be a schema that contains all the properties defined in *Vcenter.Vcha.CertificateInfo*.
    ///
    /// ***Vapi.Std.Errors.InvalidElementConfiguration*** If the active node is on more than one datastore.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** If the clone operation is not allowed in the current state of the system.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user has insufficient privilege to perform the operation. Operation execution requires the Global.VCServer privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the active virtual machine is not managed by the specified vCenter server for the active node.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If any other error occurs.
    pub fn check(
        &self,
        body: &crate::api::vcenter::vcha::cluster::witness::CheckSpec,
    ) -> C::Output<crate::api::vcenter::vcha::cluster::witness::CheckResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vcha/cluster/witness?action=check")
                .body(&body)
                .json(),
        )
    }

    /// Creates the witness node in a degraded cluster with node location information and pre-existing VCHA cluster configuration from the active node.
    ///
    /// This operation was added in __vSphere API 6.7.1__.
    ///
    /// `POST /api/vcenter/vcha/cluster/witness?action=redeploy&vmw-task=true`
    ///
    /// Operation ID: `Vcenter.Vcha.Cluster.Witness_redeploy$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Contains the witness node's redeploy specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If the credentials provided for authentincating with the active node's management vCenter server are invalid.
    ///
    /// ***Vapi.Std.Errors.UnverifiedPeer*** If the SSL certificate of the management vCenter server cannot be validated.  
    ///  The value of the data property of *Vapi.Std.Errors.Error* will be a schema that contains all the properties defined in *Vcenter.Vcha.CertificateInfo*.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user has insufficient privilege to perform the operation. Operation execution requires the Global.VCServer privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If any other error occurs.
    pub fn redeploy_task(
        &self,
        body: &crate::api::vcenter::vcha::cluster::witness::RedeploySpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vcha/cluster/witness?action=redeploy&vmw-task=true")
                .body(&body)
                .json(),
        )
    }
}

