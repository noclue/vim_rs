// Auto-generated API structs

/// The Cis.Session resource allows API clients to manage session tokens including creating, deleting and obtaining information about sessions. 
///
///
///    - The *POST /session* operation creates session token in exchange for another authentication token.
///    - The *DELETE /session* operation invalidates a session token.
///    - The *GET /session* retrieves information about a session token.
///
///
///  The call to the *POST /session* operation is part of the overall authentication process for API clients. For example, the sequence of steps for establishing a session with SAML token is: 
///    - Connect to lookup service.
///    - Discover the secure token service (STS) endpoint URL.
///    - Connect to the secure token service to obtain a SAML token.
///    - Authenticate to the lookup service using the obtained SAML token.
///    - Discover the API endpoint URL from lookup service.
///    - Call the *POST /session* operation. The *POST /session* call must include the SAML token.
///
///
///  See the programming guide and samples for additional information about establishing API sessions. 
///
///  __Execution Context and Security Context__ 
///
///  To use session based authentication a client should supply the session token obtained through the *POST /session* operation. The client should add the session token in the security context when using SDK classes. Clients using the REST API should supply the session token using the `vmware-api-session-id` HTTP header field. 
///
///  __Session Lifetime__ 
///
///  A session begins with call to the *POST /session* operation to exchange a SAML token for a API session token. A session ends under the following circumstances: 
///    - Call to the *DELETE /session* operation. 
///    - The session expires. Session expiration may be caused by one of the following situations: 
///   - Client inactivity - For a particular session identified by client requests that specify the associated session ID, the lapsed time since the last request exceeds the maximum interval between requests.
///   - Unconditional or absolute session expiration time: At the beginning of the session, the session logic uses the SAML token and the system configuration to calculate absolute expiration time.
///
///
///
///  When a session ends, the authentication logic will reject any subsequent client requests that specify that session. Any operations in progress will continue to completion. 
///
///  __Error Handling__ 
///
///  The *Cis.Session* returns the following errors: 
///    - *Vapi.Std.Errors.Unauthenticated* error for any errors related to the request.
///    - *Vapi.Std.Errors.ServiceUnavailable* error for all errors caused by internal service failure.
///
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Session<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Session<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a session with the API. This is the equivalent of login. This operation exchanges user credentials supplied in the security context for a session token that is to be used for authenticating subsequent calls. 
    ///
    /// To authenticate subsequent calls clients are expected to include the session token. For REST API calls the HTTP `vmware-api-session-id` header field should be used for this.
    ///
    /// `POST /api/session`
    ///
    /// Operation ID: `Cis.Session_create`
    ///
    /// ## Returns:
    ///
    /// Newly created session token to be used for authenticating further requests.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the session creation fails due to request specific issues. Due to the security nature of the API the details of the error are not disclosed. 
    ///
    ///  Please check the following preconditions if using a SAML token to authenticate: 
    ///    - the supplied token is delegate-able.
    ///    - the time of client and server system are synchronized.
    ///    - the token supplied is valid.
    ///    - if bearer tokens are used check that system configuration allows the API endpoint to accept such tokens.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if session creation fails due to server specific issues, for example connection to a back end component is failing. Due to the security nature of this API further details will not be disclosed in the error. Please refer to component health information, administrative logs and product specific documentation for possible causes.
    pub fn create(&self) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/session")
                .json(),
        )
    }

    /// Terminates the validity of a session token. This is the equivalent of log out. 
    ///
    ///  A session token is expected as part of the request.
    ///
    /// `DELETE /api/session`
    ///
    /// Operation ID: `Cis.Session_delete`
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the session id is missing from the request or the corresponding session object cannot be found.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if session deletion fails due to server specific issues, for example connection to a back end component is failing. Due to the security nature of this API further details will not be disclosed in the error. Please refer to component health information, administrative logs and product specific documentation for possible causes.
    pub fn delete(&self) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/session")
                .empty(),
        )
    }

    /// Returns information about the current session. This operation expects a valid session token to be supplied. 
    ///
    ///  A side effect of invoking this operation may be a change to the session's last accessed time to the current time if this is supported by the session implementation. Invoking any other operation in the API will also update the session's last accessed time. 
    ///
    ///  This API is meant to serve the needs of various front end projects that may want to display the name of the user. Examples of this include various web based user interfaces and logging facilities.
    ///
    /// `GET /api/session`
    ///
    /// Operation ID: `Cis.Session_get`
    ///
    /// ## Returns:
    ///
    /// Information about the session.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the session id is missing from the request or the corresponding session object cannot be found.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if session retrieval fails due to server specific issues e.g. connection to back end component is failing. Due to the security nature of this API further details will not be disclosed in the error. Please refer to component health information, administrative logs and product specific documentation for possible causes.
    pub fn get(&self) -> C::Output<crate::api::cis::session::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/session")
                .json(),
        )
    }
}

/// The Cis.Tasks resource provides operations for managing the task related to a long running operation.
///
/// This resource was added in __vSphere API 6.7.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Tasks<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Tasks<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Cancel a running operation associated with the task. This is the best effort attempt. Operation may not be cancelled anymore once it reaches certain stage.
    ///
    /// This operation was added in __vSphere API 6.7.1__.
    ///
    /// `POST /api/cis/tasks/{task}?action=cancel`
    ///
    /// Operation ID: `Cis.Tasks_cancel`
    ///
    /// ## Parameters:
    ///
    /// ### task
    /// Task identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.cis.task`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the task is already canceled or completed.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the task is not cancelable.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the task is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the task's state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn cancel(&self, task: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tasks/{task}?action=cancel")
                .path(&task)
                .empty(),
        )
    }

    /// Returns information about a task.
    ///
    /// This operation was added in __vSphere API 6.7.1__.
    ///
    /// `GET /api/cis/tasks/{task}`
    ///
    /// Operation ID: `Cis.Tasks_get`
    ///
    /// ## Parameters:
    ///
    /// ### task
    /// Task identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.cis.task`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the specified task.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the task is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the task's state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(
        &self,
        task: &str,
        options: &crate::api::cis::tasks::GetOptions,
    ) -> C::Output<crate::api::cis::task::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/cis/tasks/{task}")
                .path(&task)
                .query("spec", &options.spec)
                .json(),
        )
    }

    /// Returns information about at most 1000 visible (subject to permission checks) tasks matching the *Cis.Tasks.FilterSpec*. All tasks must be in the same provider.
    ///
    /// This operation was added in __vSphere API 6.7.1__.
    ///
    /// `POST /api/cis/tasks?action=list`
    ///
    /// Operation ID: `Cis.Tasks_list`
    ///
    /// ## Returns:
    ///
    /// Map of task identifier to information about the task.
    ///
    /// The key in the response map will be an identifier for the resource type: `com.vmware.cis.task`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if any of the specified parameters are invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***500 Vapi.Std.Errors.ResourceInaccessible***: if a task's state cannot be accessed or over 1000 tasks matching the *Cis.Tasks.FilterSpec*.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn list(&self, options: &crate::api::cis::tasks::ListOptions) -> C::Output<::std::collections::BTreeMap<String, crate::api::cis::task::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/cis/tasks?action=list")
                .field("filter_spec", &options.filter_spec)
                .field("result_spec", &options.result_spec)
                .json(),
        )
    }
}

