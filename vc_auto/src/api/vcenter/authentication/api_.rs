// Auto-generated API structs

/// The Vcenter.Authentication.Token interface provides operations for obtaining an access token.
///
/// This resource was added in __vSphere API 7.0.2.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Token<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Token<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Provides a token endpoint as defined in [RFC 6749](https://tools.ietf.org/html/rfc6749#section-3.2). 
    ///
    /// Supported grant types: 
    ///    -  [ urn:ietf:params:oauth:grant-type:token-exchange](https://tools.ietf.org/html/rfc8693#section-2.1) - Exchanges incoming token based on the spec and current client authorization data. 
    ///
    ///
    /// This operation supersedes `com.vmware.vcenter.tokenservice.TokenExchange#exchange`. The REST rendering of the newer operation matches RFC8693's definition for both input and output of the operation.
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// `POST /api/vcenter/authentication/token`
    ///
    /// Operation ID: `Vcenter.Authentication.Token_issue`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Vcenter.Authentication.Token.IssueSpec schema containing arguments that define the exchange process.
    ///
    ///
    /// ## Returns:
    ///
    /// *Oauth2.TokenInfo* schema that contains a newly issued token.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Oauth2.Errors.Error***: ***Oauth2.Errors.InvalidRequest***  if *Vcenter.Authentication.Token.IssueSpec* is missing a required property, includes an unsupported property value (other than *Vcenter.Authentication.Token.IssueSpec.grant_type*).
    ///
    /// ***Oauth2.Errors.InvalidGrant***  provided authorization grant (e.g., authorization code, resource owner credentials) or refresh token is invalid, expired, revoked, does not match the redirection URI used in the authorization request, or was issued to another client.
    ///
    /// ***Oauth2.Errors.InvalidScope***  If the server is unwilling or unable to issue a token for all the target services indicated by the *Vcenter.Authentication.Token.IssueSpec.resource* or *Vcenter.Authentication.Token.IssueSpec.audience* properties.
    pub fn issue(
        &self,
        body: &crate::api::vcenter::authentication::token::IssueSpec,
    ) -> C::Output<crate::api::oauth_2::TokenInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/authentication/token")
                .form(body)
                .json(),
        )
    }
}

