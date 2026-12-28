// Auto-generated API structs

/// The Vcenter.Lcm.Discovery.AssociatedProducts resource provides options to list, add, modify, and delete VMware products associated with vCenter Server. Some products can be auto-detected by the system while others can be added manually.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct AssociatedProducts<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> AssociatedProducts<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Associates a VMware product with vCenter Server manually. The product must be taken from the product catalog API.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.View`.
    ///
    /// `POST /api/vcenter/lcm/discovery/associated-products`
    ///
    /// Operation ID: `Vcenter.Lcm.Discovery.AssociatedProducts_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Info creation specification.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the newly-added product.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.lcm.product`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if this version is already added
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the spec argument is not allowed
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    pub fn create(
        &self,
        body: &crate::api::vcenter::lcm::discovery::associated_products::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/lcm/discovery/associated-products")
                .body(&body)
                .json(),
        )
    }

    /// Deletes or dissociates a VMware product associated with vCenter Server which was added manually. Automatically discovered VMware products cannot be deleted or dissociated.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.View`.
    ///
    /// `DELETE /api/vcenter/lcm/discovery/associated-products/{product}`
    ///
    /// Operation ID: `Vcenter.Lcm.Discovery.AssociatedProducts_delete`
    ///
    /// ## Parameters:
    ///
    /// ### product
    /// An id of the product to be removed.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.lcm.product`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no record associated with product in the system database.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    pub fn delete(&self, product: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/lcm/discovery/associated-products/{product}")
                .path(&product)
                .empty(),
        )
    }

    /// Returns the detailed information of a product associated with vCenter Server.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.View`.
    ///
    /// `GET /api/vcenter/lcm/discovery/associated-products/{product}`
    ///
    /// Operation ID: `Vcenter.Lcm.Discovery.AssociatedProducts_get`
    ///
    /// ## Parameters:
    ///
    /// ### product
    /// An identifier of the product to be modified.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.lcm.product`.
    ///
    ///
    /// ## Returns:
    ///
    /// Product details.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no record associated with product in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    pub fn get(&self, product: &str) -> C::Output<crate::api::vcenter::lcm::discovery::Product> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/lcm/discovery/associated-products/{product}")
                .path(&product)
                .json(),
        )
    }

    /// Retrieves a list of all associated VMware product deployments with vCenter Server in the environment. The list contains both product deployments discovered automatically and deployments registered manually through the API.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.View`.
    ///
    /// `GET /api/vcenter/lcm/discovery/associated-products`
    ///
    /// Operation ID: `Vcenter.Lcm.Discovery.AssociatedProducts_list`
    ///
    /// ## Returns:
    ///
    /// List of all the registered products with vCenter.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    pub fn list(&self) -> C::Output<Vec<crate::api::vcenter::lcm::discovery::Product>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/lcm/discovery/associated-products")
                .json(),
        )
    }

    /// Modifies a VMware product associated with vCenter Server which was added manually. Automatically discovered VMware products cannot be modified.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.View`.
    ///
    /// `PATCH /api/vcenter/lcm/discovery/associated-products/{product}`
    ///
    /// Operation ID: `Vcenter.Lcm.Discovery.AssociatedProducts_update`
    ///
    /// ## Parameters:
    ///
    /// ### product
    /// An id of the product to be modified.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.lcm.product`.
    ///
    /// ### body
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the spec argument is not allowed
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no record associated with product in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    pub fn update(
        &self,
        product: &str,
        body: &crate::api::vcenter::lcm::discovery::associated_products::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/lcm/discovery/associated-products/{product}")
                .path(&product)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.Lcm.Discovery.InteropReport interface provides operations to report the interoperability between a vCenter Server release version and the other installed VMware products registered in the vCenter Server instance.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct InteropReport<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> InteropReport<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates interoperability report between a vCenter Server release version and all registered products with the vCenter Server instance. 
    ///
    ///  The result of this operation can be queried by calling the *GET /cis/tasks/{task}* operation where task is the response of this operation.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.View`.
    ///
    /// `POST /api/vcenter/lcm/discovery/interop-report?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.Lcm.Discovery.InteropReport_create$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specifies the target version against this interoperability check report will be generated. If missing or `null` the report will be generated for the currently installed version of the vCenter server.
    ///
    ///
    /// ## Returns:
    ///
    /// The interoperability report.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    pub fn create_task(
        &self,
        body: Option<&crate::api::vcenter::lcm::discovery::interop_report::Spec>,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/lcm/discovery/interop-report?vmw-task=true")
                .body(&body)
                .json(),
        )
    }
}

/// The Vcenter.Lcm.Discovery.ProductCatalog resource provides information which VMware products can be associated with vCenter Server.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ProductCatalog<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ProductCatalog<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves a list of all VMware products that can be associated with vCenter Server.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.View`.
    ///
    /// `GET /api/vcenter/lcm/discovery/product-catalog`
    ///
    /// Operation ID: `Vcenter.Lcm.Discovery.ProductCatalog_list`
    ///
    /// ## Returns:
    ///
    /// List of all the VMware products which can be associated with vCenter Server
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    pub fn list(&self) -> C::Output<Vec<crate::api::vcenter::lcm::discovery::product_catalog::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/lcm/discovery/product-catalog")
                .json(),
        )
    }
}

