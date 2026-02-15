//! Bindings for the vCenter API necessary to bootstrap the client.
//! The necessary APIs include:
//! - Automation vCenter System Hello to get the API release
//! - VIM ServiceInstance.Content to get the MoRef to the SessionManager
//! - VIM SessionManager.Login to login to the vCenter system
//! - VIM SessionManager.Logout to logout from the vCenter system


use crate::{structs::LoginRequestType, TransportError};
use crate::structs::{HelloSpec, HelloResult, UserSession};
use bytes::Bytes;
use reqwest::{Client, RequestBuilder, Response};
use reqwest::header::USER_AGENT;

const SERVICE_INSTANCE_MOID: &str = "ServiceInstance";
const AUTHN_HEADER: &str = "vmware-api-session-id";

type Result<T> = std::result::Result<T, TransportError>;



pub (crate) fn vim_path(server_address: &str, api_release: &str) -> String {
    format!("https://{server_address}/sdk/vim25/{api_release}")
}

pub (crate) async fn hello<'a>(client: &Client, server_address: &str, user_agent: &str, spec: &'a HelloSpec<'a>) -> Result<HelloResult> {
    let path = format!("https://{}/api/vcenter/system?action=hello", server_address);
    let req = client.post(&path)
                                .json(spec)
                                .header(USER_AGENT, user_agent);
    let res = send(req).await?;
    let result = res.json().await?;
    Ok(result)
}

/// The properties of the ServiceInstance managed object.
/// 
/// The content property
/// is identical to the return value from the
/// *ServiceInstance.RetrieveServiceContent* method.
/// 
/// Use the content property with the *PropertyCollector*
/// to perform inventory traversal that includes the ServiceInstance.
/// (In the absence of a content property, a traversal that encounters
/// the *ServiceInstance* would require calling
/// the *ServiceInstance.RetrieveServiceContent* method,
/// and then invoking a second traversal to continue.)
/// 
/// ***Required privileges:*** System.Anonymous
/// 
/// Get the raw bytes of the ServiceInstance.Content response.
pub (crate) async fn content_bytes(client: &Client, vim_path: &str) -> Result<Bytes> {
    let path = format!("{vim_path}/ServiceInstance/{SERVICE_INSTANCE_MOID}/content");
    let req = client.get(&path);
    let res = send(req).await?;
    let result = res.bytes().await?;
    Ok(result)
}


/// Log on to the server.
/// 
/// This method fails if the user name and password are
/// incorrect, or if the user is valid but has no permissions granted.
/// 
/// ***Required privileges:*** System.Anonymous
///
/// ## Parameters:
///
/// ### user_name
/// The *ID*
/// of the user who is logging on to the server.
///
/// ### password
/// The *HostAccountSpec.password*
/// of the user who is logging on to the server.
///
/// ### locale
/// A two-character ISO-639 language ID (like "en")
/// optionally followed by an
/// underscore and a two-character ISO 3166 country ID (like "US").
/// 
/// Examples are "de", "fr\_CA", "zh", "zh\_CN", and "zh\_TW".
/// Note: The method uses the server default locale when
/// a locale is not provided. This default can be configured in the
/// server configuration file. If unspecified, it defaults to the
/// locale of the server environment or English ("en") if unsupported.
///
/// ## Returns:
///
/// The UserSession object.
/// 
/// As of vSphere API 5.1 for VirtualCenter login use SSO style
/// *SessionManager.LoginByToken*
///
/// ## Errors:
///
/// ***InvalidLogin***: if the user and password combination is invalid.
/// 
/// ***NoPermission***: if the user is valid, but has no access granted.
/// 
/// ***InvalidLocale***: if the locale is invalid or unknown to the server.
pub (crate) async fn login<'a>(client: &Client, vim_path: &str, user_agent: &str, mo_id: &str, login_request: &'a LoginRequestType<'a>) -> Result<(UserSession, String)> {
    let path = format!("{vim_path}/SessionManager/{mo_id}/Login");
    let req = client.post(&path).json(login_request).header(USER_AGENT, user_agent);
    let res = send(req).await?;
    let session_id = res.headers()
        .get(AUTHN_HEADER)
        .ok_or_else(|| TransportError::Http {
            status: res.status().as_u16(),
            message: format!("Missing {} header in response", AUTHN_HEADER),
            body: None,
            headers: Some(res.headers().clone()),
        })?
        .to_str()
        .map_err(|e| TransportError::Http {
            status: res.status().as_u16(),
            message: format!("Invalid {} header value: {}", AUTHN_HEADER, e),
            body: None,
            headers: Some(res.headers().clone()),
        })?
        .to_string();
    let result = res.json().await?;
    Ok((result, session_id))
}

/// Log out and terminate the current session.
/// 
/// ***Required privileges:*** System.View
pub (crate) async fn logout(client: &Client, vim_path: &str, mo_id: &str, session_id: &str) -> Result<()> {
    let path = format!("{vim_path}/SessionManager/{mo_id}/Logout");
    let req = client.post(&path);
    let req = req.header(AUTHN_HEADER, session_id);
    let _res = send(req).await?;
    Ok(())
}

/// Send a request and return the response. This function handles reqwest and HTTP errors converting
/// them to TransportError.
async fn send(req: RequestBuilder) -> Result<Response> {
    let res = req.send().await?;
    if !res.status().is_success() {
        return Err(TransportError::Http {
            status: res.status().as_u16(),
            message: res.status().to_string(),
            headers: Some(res.headers().clone()),
            body: Some(res.bytes().await?),
        });
    }
    Ok(res)
}