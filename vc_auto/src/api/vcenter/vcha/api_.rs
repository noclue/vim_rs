// Auto-generated API structs

/// The Vcenter.Vcha.Cluster resource provides operations to deploy and undeploy a vCenter High Availability (VCHA) cluster, failover from the active VCHA node to the passive VCHA node, and retrieve the status of the VCHA cluster.
///
/// This resource was added in __vSphere API 6.7.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Cluster<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Cluster<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Prepares, clones, and configures a VCHA cluster.
    ///
    /// This operation was added in __vSphere API 6.7.1__.
    ///
    /// `POST /api/vcenter/vcha/cluster?action=deploy&vmw-task=true`
    ///
    /// Operation ID: `Vcenter.Vcha.Cluster_deploy$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Contains the deploy specification for all three nodes of a VCHA cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If the credentials provided for authenticating with the active node's management vCenter server are invalid.
    ///
    /// ***Vapi.Std.Errors.UnverifiedPeer*** If the SSL certificate of the management vCenter server cannot be validated.  
    ///  The value of the data property of *Vapi.Std.Errors.Error* will be a schema that contains all the properties defined in *Vcenter.Vcha.CertificateInfo*.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user has insufficient privilege to perform the operation. Operation execution requires the Global.VCServer privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If any other error occurs.
    pub fn deploy_task(
        &self,
        body: &crate::api::vcenter::vcha::cluster::DeploySpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vcha/cluster?action=deploy&vmw-task=true")
                .body(&body)
                .json(),
        )
    }

    /// Initiates failover from the active vCenter node to the passive node. 
    ///
    ///  For forced failover, Active node immediately initiates a failover. This may result into a data loss after failover. 
    ///
    ///  For planned failover, Active node flushes all the state to the Passive node, waits for the flush to complete before causing a failover. After the failover, Passive node starts without any data loss. 
    ///
    ///  A failover is allowed only in the following cases: 
    ///    1.  Cluster's mode is enabled and all cluster members are present.
    ///    2.  Cluster's mode is maintenance and all cluster members are present.
    ///
    ///
    /// This operation was added in __vSphere API 6.7.1__.
    ///
    /// `POST /api/vcenter/vcha/cluster?action=failover&vmw-task=true`
    ///
    /// Operation ID: `Vcenter.Vcha.Cluster_failover$Task`
    ///
    /// ## Parameters:
    ///
    /// ### planned
    /// If false, a failover is initiated immediately and may result in data loss.  
    ///  If true, a failover is initiated after the Active node flushes its state to Passive and there is no data loss.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user has insufficient privilege to perform the operation. Operation execution requires the Global.VCServer privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If any other error occurs.
    pub fn failover_task(&self, planned: bool) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vcha/cluster?action=failover&vmw-task=true")
                .field("planned", &planned)
                .json(),
        )
    }

    /// Retrieves the status of a VCHA cluster.
    ///
    /// This operation was added in __vSphere API 6.7.1__.
    ///
    /// `POST /api/vcenter/vcha/cluster?action=get`
    ///
    /// Operation ID: `Vcenter.Vcha.Cluster_get`
    ///
    /// ## Returns:
    ///
    /// Info structure containing the VCHA configuration and health information.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If the credentials provided for authenticating with the active node's management vCenter server are invalid.
    ///
    /// ***Vapi.Std.Errors.UnverifiedPeer*** If the SSL certificate of the management vCenter server cannot be validated.  
    ///  The value of the data property of *Vapi.Std.Errors.Error* will be a schema that contains all the properties defined in *Vcenter.Vcha.CertificateInfo*.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user has insufficient privilege to perform the operation. 
    ///    -  If partial is false or unset, then the operation execution requires the Global.VCServer privilege.
    ///    -  If partial is true, then the operation execution requires the System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If any other error occurs.
    pub fn get(&self, options: &crate::api::vcenter::vcha::cluster::GetOptions) -> C::Output<crate::api::vcenter::vcha::cluster::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vcha/cluster?action=get")
                .field("vc_spec", &options.vc_spec)
                .field("partial", &options.partial)
                .json(),
        )
    }

    /// Destroys the VCHA cluster and removes all VCHA specific information from the VCVA appliance. Optionally, the passive and witness node virtual machines will be deleted only if VCHA was deployed using automatic deployment. The active node in the cluster continues to run as a standalone VCVA appliance after the destroy operation has been performed. 
    ///
    ///  If the VCHA cluster is in a transition state and not configured, then the VCHA cluster specific information is removed.
    ///
    /// This operation was added in __vSphere API 6.7.1__.
    ///
    /// `POST /api/vcenter/vcha/cluster?action=undeploy&vmw-task=true`
    ///
    /// Operation ID: `Vcenter.Vcha.Cluster_undeploy$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Contains the undeploy specification for a VCHA cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If the credentials provided for authenticating with the active node's management vCenter server are invalid.
    ///
    /// ***Vapi.Std.Errors.UnverifiedPeer*** If the SSL certificate of the management vCenter server cannot be validated.  
    ///  The value of the data property of *Vapi.Std.Errors.Error* will be a schema that contains all the properties defined in *Vcenter.Vcha.CertificateInfo*.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user has insufficient privilege to perform the operation. Operation execution requires the Global.VCServer privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the passive virtual machine is not managed by the specified vCenter server.
    ///
    /// If the witness virtual machine is not managed by the specified vCenter server.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If any other error occurs.
    pub fn undeploy_task(
        &self,
        body: &crate::api::vcenter::vcha::cluster::UndeploySpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vcha/cluster?action=undeploy&vmw-task=true")
                .body(&body)
                .json(),
        )
    }
}

/// The Vcenter.Vcha.Operations resource provides operations to figure out the currently active operations and currently disabled operations in a vCenter High Availability (VCHA) cluster.
///
/// This resource was added in __vSphere API 6.7.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Operations<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Operations<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves the current active and disabled operations of a VCHA cluster.
    ///
    /// This operation was added in __vSphere API 6.7.1__.
    ///
    /// `GET /api/vcenter/vcha/operations`
    ///
    /// Operation ID: `Vcenter.Vcha.Operations_get`
    ///
    /// ## Returns:
    ///
    /// Info structure containing the current running and disabled operations of a VCHA cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user has insufficient privilege to perform the operation. Operation execution requires the System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If any other error occurs.
    pub fn get(&self) -> C::Output<crate::api::vcenter::vcha::operations::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vcha/operations")
                .json(),
        )
    }
}

