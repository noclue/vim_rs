// Auto-generated data structures

/// The Vcenter.NamespaceManagement.Supervisors.Identity.Providers.CreateSpec schema is used to register a new upstream identity provider for use with a Supervisor.
///
/// This schema was added in __vSphere API 8.0.0.1__.
pub struct CreateSpec {
    /// A name to be used for the given identity provider. This name will be displayed in the vCenter UI.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub display_name: String,
    /// The URL to the identity provider issuing tokens. The OIDC discovery URL will be derived from the issuer URL, according to [RFC8414](https://datatracker.ietf.org/doc/html/rfc8414): https://issuerURL/.well-known/openid-configuration. This must use HTTPS as the scheme.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub issuer_url: String,
    /// The claim from the upstream identity provider ID token or user info endpoint to inspect to obtain the username for the given user.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, the upstream issuer URL will be concatenated with the 'sub' claim to generate the username to be used with Kubernetes.
    pub username_claim: Option<String>,
    /// The claim from the upstream identity provider ID token or user info endpoint to inspect to obtain the groups for the given user.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, no groups will be used from the upstream identity provider.
    pub groups_claim: Option<String>,
    /// The clientID is the OAuth 2.0 client ID registered in the upstream identity provider and used by the Supervisor.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub client_id: String,
    /// The OAuth 2.0 client secret to be used by the Supervisor when authenticating to the upstream identity provider.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub client_secret: String,
    /// Certificate authority data to be used to establish HTTPS connections with the identity provider. This must be a PEM-encoded value.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, HTTPS connections with the upstream identity provider will rely on a default set of system trusted roots.
    pub certificate_authority_data: Option<String>,
    /// Additional scopes to be requested in tokens issued by this identity provider.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, no additional scopes will be requested.
    pub additional_scopes: Option<Vec<String>>,
    /// Any additional parameters to be sent to the upstream identity provider during the authorize request in the OAuth2 authorization code flow. One use case is to pass in a default tenant ID if you have a multi-tenant identity provider. For instance, with VMware's Cloud Services Platform, if your organization ID is 'long-form-org-id', the 'orgLink' parameter can be set to "/csp/gateway/am/api/orgs/long-form-org-id" to allow users logging in to leverage that organization.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, no additional parameters will be sent to the upstream identity provider.
    pub additional_authorize_parameters: Option<::std::collections::BTreeMap<String, String>>,
    /// Enables a client to exchange an identity provider issued ID token for an mTLS client certificate key pair using the Supervisor 'TokenCredentialRequest' API. Note: Supervisor only supports public OAuth 2.0 clients, which do not require client secrets.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// Defaults to ```false``` if missing or `null`.
    pub allow_credentials_exchange: Option<bool>,
    /// The prefix applied to the usernames and group names originating from the upstream identity provider to disambiguate the identities originating from various identity providers configured. The system automatically appends a colon (:) to the specified prefix. This prefix must be unique within a Supervisor.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null`, usernames and group names from the upstream identity provider will be used without a prefix.
    pub prefix: Option<String>,
    /// A list of claims from the upstream identity provider's ID token to propagate to the Kubernetes [UserInfo](https://kubernetes.io/docs/reference/generated/kubernetes-api/v1.30/#userinfo-v1-authentication-k8s-io) object upon successful authentication. 
    ///
    ///  For each claim name in this list, a corresponding entry will be added to the `UserInfo.Extra` map. The key will be formatted as `"vcf.vmware.com/<claim-name>"`, and the value will be the corresponding claim value from the ID token. 
    ///
    ///  Each claim name must consist of valid HTTP path characters as defined in [RFC3986](https://datatracker.ietf.org/doc/html/rfc3986). If a claim is not present in the ID token, it will not be included in the `UserInfo.Extra` map. 
    ///
    ///  This functionality is available only if the *GET /vcenter/namespace-management/supervisors/{supervisor}/capabilities* operation reports that the `supports_supervisor_privileged_labels` capability is enabled for the Supervisor.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null`, no extra claims will be propagated to the `UserInfo` object.
    pub extra_claims: Option<Vec<String>>,
    /// If set to true, enables direct JSON Web Token (JWT) authentication with the Supervisor API server. 
    ///
    ///  This allows clients, such as `kubectl`, to use ID tokens issued by the identity provider for direct authentication against the Supervisor API server. 
    ///
    ///  This functionality is available only if the *GET /vcenter/namespace-management/supervisors/{supervisor}/capabilities* operation reports that the `supports_supervisor_privileged_labels` capability is enabled for the Supervisor.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// Defaults to false if missing or `null`.
    pub enable_kubernetes_jwt_authentication: Option<bool>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

impl std::fmt::Debug for CreateSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CreateSpec")
            .field("display_name", &self.display_name)
            .field("issuer_url", &self.issuer_url)
            .field("username_claim", &self.username_claim)
            .field("groups_claim", &self.groups_claim)
            .field("client_id", &self.client_id)
            .field("client_secret", &"<redacted>")
            .field("certificate_authority_data", &self.certificate_authority_data)
            .field("additional_scopes", &self.additional_scopes)
            .field("additional_authorize_parameters", &self.additional_authorize_parameters)
            .field("allow_credentials_exchange", &self.allow_credentials_exchange)
            .field("prefix", &self.prefix)
            .field("extra_claims", &self.extra_claims)
            .field("enable_kubernetes_jwt_authentication", &self.enable_kubernetes_jwt_authentication)
            .finish_non_exhaustive()
    }
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for CreateSpec {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<CreateSpec> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    display_name: ::core::option::Option::None,
                    issuer_url: ::core::option::Option::None,
                    username_claim: ::core::option::Option::None,
                    groups_claim: ::core::option::Option::None,
                    client_id: ::core::option::Option::None,
                    client_secret: ::core::option::Option::None,
                    certificate_authority_data: ::core::option::Option::None,
                    additional_scopes: ::core::option::Option::None,
                    additional_authorize_parameters: ::core::option::Option::None,
                    allow_credentials_exchange: ::core::option::Option::None,
                    prefix: ::core::option::Option::None,
                    extra_claims: ::core::option::Option::None,
                    enable_kubernetes_jwt_authentication: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<CreateSpec>,
        display_name: ::core::option::Option<String>,
        issuer_url: ::core::option::Option<String>,
        username_claim: ::core::option::Option<::core::option::Option<String>>,
        groups_claim: ::core::option::Option<::core::option::Option<String>>,
        client_id: ::core::option::Option<String>,
        client_secret: ::core::option::Option<String>,
        certificate_authority_data: ::core::option::Option<
            ::core::option::Option<String>,
        >,
        additional_scopes: ::core::option::Option<::core::option::Option<Vec<String>>>,
        additional_authorize_parameters: ::core::option::Option<
            ::core::option::Option<::std::collections::BTreeMap<String, String>>,
        >,
        allow_credentials_exchange: ::core::option::Option<::core::option::Option<bool>>,
        prefix: ::core::option::Option<::core::option::Option<String>>,
        extra_claims: ::core::option::Option<::core::option::Option<Vec<String>>>,
        enable_kubernetes_jwt_authentication: ::core::option::Option<
            ::core::option::Option<bool>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_slot3(
            midiserde_key: &::core::primitive::str,
        ) -> ::core::option::Option<::core::primitive::usize> {
            const KEYS: &[(&::core::primitive::str, ::core::primitive::usize)] = &[
                ("additional_authorize_parameters", 8usize),
                ("additional_scopes", 7usize),
                ("allow_credentials_exchange", 9usize),
                ("certificate_authority_data", 6usize),
                ("client_ID", 4usize),
                ("client_secret", 5usize),
                ("display_name", 0usize),
                ("enable_kubernetes_JWT_authentication", 12usize),
                ("extra_claims", 11usize),
                ("groups_claim", 3usize),
                ("issuer_URL", 1usize),
                ("prefix", 10usize),
                ("username_claim", 2usize),
            ];
            match KEYS
                .binary_search_by(|midiserde_probe| ::core::cmp::Ord::cmp(
                    midiserde_probe.0,
                    midiserde_key,
                ))
            {
                ::core::result::Result::Ok(ref midiserde_at) => {
                    ::core::option::Option::Some(KEYS[*midiserde_at].1)
                }
                ::core::result::Result::Err(_) => ::core::option::Option::None,
            }
        }
        fn midiserde_keys1(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "display_name" if self.display_name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.display_name),
                    )
                }
                "display_name" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "issuer_URL" if self.issuer_url.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.issuer_url),
                    )
                }
                "issuer_URL" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "username_claim" if self.username_claim.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.username_claim),
                    )
                }
                "username_claim" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "groups_claim" if self.groups_claim.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.groups_claim),
                    )
                }
                "groups_claim" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "client_ID" if self.client_id.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.client_id),
                    )
                }
                "client_ID" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "client_secret" if self.client_secret.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.client_secret),
                    )
                }
                "client_secret" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
        fn midiserde_keys2(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "certificate_authority_data" if self
                    .certificate_authority_data
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.certificate_authority_data,
                        ),
                    )
                }
                "certificate_authority_data" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "additional_scopes" if self.additional_scopes.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.additional_scopes),
                    )
                }
                "additional_scopes" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "additional_authorize_parameters" if self
                    .additional_authorize_parameters
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.additional_authorize_parameters,
                        ),
                    )
                }
                "additional_authorize_parameters" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "allow_credentials_exchange" if self
                    .allow_credentials_exchange
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.allow_credentials_exchange,
                        ),
                    )
                }
                "allow_credentials_exchange" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "prefix" if self.prefix.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.prefix),
                    )
                }
                "prefix" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "extra_claims" if self.extra_claims.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.extra_claims),
                    )
                }
                "extra_claims" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
        fn midiserde_keys3(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "enable_kubernetes_JWT_authentication" if self
                    .enable_kubernetes_jwt_authentication
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.enable_kubernetes_jwt_authentication,
                        ),
                    )
                }
                "enable_kubernetes_JWT_authentication" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
        fn midiserde_keys4(
            &mut self,
            midiserde_slot4: ::core::primitive::usize,
            midiserde_key1: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            if midiserde_slot4 < 12usize {
                self.midiserde_keys2(midiserde_key1)
            } else {
                self.midiserde_keys3(midiserde_key1)
            }
        }
        fn midiserde_keys5(
            &mut self,
            midiserde_slot4: ::core::primitive::usize,
            midiserde_key2: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            if midiserde_slot4 < 6usize {
                self.midiserde_keys1(midiserde_key2)
            } else {
                self.midiserde_keys4(midiserde_slot4, midiserde_key2)
            }
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match Self::midiserde_slot3(midiserde_key) {
                ::core::option::Option::Some(ref midiserde_slot4) => {
                    self.midiserde_keys5(*midiserde_slot4, midiserde_key)
                }
                ::core::option::Option::None => {
                    let (_, midiserde_slot2) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot2),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(CreateSpec {
                display_name: self
                    .display_name
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                issuer_url: self.issuer_url.take().ok_or(::midiserde::protocol::Error)?,
                username_claim: self.username_claim.take().flatten(),
                groups_claim: self.groups_claim.take().flatten(),
                client_id: self.client_id.take().ok_or(::midiserde::protocol::Error)?,
                client_secret: self
                    .client_secret
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                certificate_authority_data: self
                    .certificate_authority_data
                    .take()
                    .flatten(),
                additional_scopes: self.additional_scopes.take().flatten(),
                additional_authorize_parameters: self
                    .additional_authorize_parameters
                    .take()
                    .flatten(),
                allow_credentials_exchange: self
                    .allow_credentials_exchange
                    .take()
                    .flatten(),
                prefix: self.prefix.take().flatten(),
                extra_claims: self.extra_claims.take().flatten(),
                enable_kubernetes_jwt_authentication: self
                    .enable_kubernetes_jwt_authentication
                    .take()
                    .flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key3: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &[
            "additional_authorize_parameters",
            "additional_scopes",
            "allow_credentials_exchange",
            "certificate_authority_data",
            "client_ID",
            "client_secret",
            "display_name",
            "enable_kubernetes_JWT_authentication",
            "extra_claims",
            "groups_claim",
            "issuer_URL",
            "prefix",
            "username_claim",
        ];
        KEYS.binary_search(&midiserde_key3).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b CreateSpec,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready1(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => true,
                2usize => self.midiserde_data.username_claim.is_some(),
                3usize => self.midiserde_data.groups_claim.is_some(),
                4usize => true,
                5usize => true,
                _ => false,
            }
        }
        fn midiserde_steps1(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("display_name"),
                        &self.midiserde_data.display_name,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("issuer_URL"),
                        &self.midiserde_data.issuer_url,
                    ))
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value13) = self
                        .midiserde_data
                        .username_claim
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("username_claim"),
                            midiserde_value13,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value14) = self
                        .midiserde_data
                        .groups_claim
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("groups_claim"),
                            midiserde_value14,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("client_ID"),
                        &self.midiserde_data.client_id,
                    ))
                }
                5usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("client_secret"),
                        &self.midiserde_data.client_secret,
                    ))
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready2(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                6usize => self.midiserde_data.certificate_authority_data.is_some(),
                7usize => self.midiserde_data.additional_scopes.is_some(),
                8usize => self.midiserde_data.additional_authorize_parameters.is_some(),
                9usize => self.midiserde_data.allow_credentials_exchange.is_some(),
                10usize => self.midiserde_data.prefix.is_some(),
                11usize => self.midiserde_data.extra_claims.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps2(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                6usize => {
                    if let ::core::option::Option::Some(ref midiserde_value15) = self
                        .midiserde_data
                        .certificate_authority_data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("certificate_authority_data"),
                            midiserde_value15,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                7usize => {
                    if let ::core::option::Option::Some(ref midiserde_value16) = self
                        .midiserde_data
                        .additional_scopes
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("additional_scopes"),
                            midiserde_value16,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                8usize => {
                    if let ::core::option::Option::Some(ref midiserde_value17) = self
                        .midiserde_data
                        .additional_authorize_parameters
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "additional_authorize_parameters",
                            ),
                            midiserde_value17,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                9usize => {
                    if let ::core::option::Option::Some(ref midiserde_value18) = self
                        .midiserde_data
                        .allow_credentials_exchange
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("allow_credentials_exchange"),
                            midiserde_value18,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                10usize => {
                    if let ::core::option::Option::Some(ref midiserde_value19) = self
                        .midiserde_data
                        .prefix
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("prefix"),
                            midiserde_value19,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                11usize => {
                    if let ::core::option::Option::Some(ref midiserde_value20) = self
                        .midiserde_data
                        .extra_claims
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("extra_claims"),
                            midiserde_value20,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready3(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                12usize => {
                    self.midiserde_data.enable_kubernetes_jwt_authentication.is_some()
                }
                _ => false,
            }
        }
        fn midiserde_steps3(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                12usize => {
                    if let ::core::option::Option::Some(ref midiserde_value21) = self
                        .midiserde_data
                        .enable_kubernetes_jwt_authentication
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "enable_kubernetes_JWT_authentication",
                            ),
                            midiserde_value21,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready4(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            if midiserde_index < 12usize {
                self.midiserde_ready2(midiserde_index)
            } else {
                self.midiserde_ready3(midiserde_index)
            }
        }
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            if midiserde_index < 6usize {
                self.midiserde_ready1(midiserde_index)
            } else {
                self.midiserde_ready4(midiserde_index)
            }
        }
        fn midiserde_steps4(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            if midiserde_index < 12usize {
                self.midiserde_steps2(midiserde_index)
            } else {
                self.midiserde_steps3(midiserde_index)
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            if midiserde_index < 6usize {
                self.midiserde_steps1(midiserde_index)
            } else {
                self.midiserde_steps4(midiserde_index)
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 13usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for CreateSpec {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl CreateSpec {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        display_name: impl Into<String>,
        issuer_url: impl Into<String>,
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
    ) -> Self {
        Self {
            display_name: display_name.into(),
            issuer_url: issuer_url.into(),
            username_claim: None,
            groups_claim: None,
            client_id: client_id.into(),
            client_secret: client_secret.into(),
            certificate_authority_data: None,
            additional_scopes: None,
            additional_authorize_parameters: None,
            allow_credentials_exchange: None,
            prefix: None,
            extra_claims: None,
            enable_kubernetes_jwt_authentication: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vcenter.NamespaceManagement.Supervisors.Identity.Providers.Info schema provides details about an identity provider configured with a Supervisor.
///
/// This schema was added in __vSphere API 8.0.0.1__.
#[derive(Debug)]
pub struct Info {
    /// The immutable identifier of an identity provider generated when an identity provider is registered for a Supervisor.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.identity.Provider`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.vcenter.namespace_management.identity.Provider`.
    pub provider: String,
    /// A name to be used for the given identity provider. This name will be displayed in the vCenter UI.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub display_name: String,
    /// The URL to the identity provider issuing tokens. The OIDC discovery URL will be derived from the issuer URL, according to [RFC8414](https://datatracker.ietf.org/doc/html/rfc8414): https://issuerURL/.well-known/openid-configuration. This must use HTTPS as the scheme.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub issuer_url: String,
    /// The claim from the upstream identity provider ID token or user info endpoint to inspect to obtain the username for the given user.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, the upstream issuer URL will be concatenated with the 'sub' claim to generate the username to be used with Kubernetes.
    pub username_claim: Option<String>,
    /// The claim from the upstream identity provider ID token or user info endpoint to inspect to obtain the groups for the given user.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, no groups will be used from the upstream identity provider.
    pub groups_claim: Option<String>,
    /// The clientID is the OAuth 2.0 client ID registered in the upstream identity provider and used by the Supervisor.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub client_id: String,
    /// The certificate authority data holds the trusted roots to be used to establish HTTPS connections with the identity provider.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, HTTPS connections with the upstream identity provider will rely on a default set of system trusted roots.
    pub certificate_authority_data: Option<String>,
    /// Additional scopes to be requested in tokens issued by this identity provider. The 'openid' scope will always be requested.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, no additional scopes will be requested.
    pub additional_scopes: Option<Vec<String>>,
    /// Any additional parameters to be sent to the upstream identity provider during the authorize request in the OAuth2 authorization code flow. One use case is to pass in a default tenant ID if you have a multi-tenant identity provider. For instance, with VMware's Cloud Services Platform, if your organization ID is 'long-form-org-id', the 'orgLink' parameter can be set to "/csp/gateway/am/api/orgs/long-form-org-id" to allow users logging in to leverage that organization.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, no additional parameters will be sent to the upstream identity provider.
    pub additional_authorize_parameters: Option<::std::collections::BTreeMap<String, String>>,
    /// Name of the 'JWTAuthenticator' Supervisor object created when *Vcenter.NamespaceManagement.Supervisors.Identity.Providers.Info.allow_credentials_exchange* is set to ```true```.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// if missing or `null`, no 'JWTAuthenticator' object created on the Supervisor.
    pub credentials_exchange_jwt_authenticator: Option<String>,
    /// If ```true``` client can exchange an identity provider issued ID token for an mTLS client certificate key pair by using the Supervisor 'TokenCredentialRequest' API.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// Defaults to ```false``` if missing or `null`.
    pub allow_credentials_exchange: Option<bool>,
    /// The prefix applied to the usernames and group names originating from the upstream identity provider to disambiguate the identities originating from various identity providers configured. The system automatically appends a colon (:) to the specified prefix. This prefix must be unique within a Supervisor.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null`, usernames and group names from the upstream identity provider will be used without a prefix.
    pub prefix: Option<String>,
    /// A list of claims from the upstream identity provider's ID token to propagate to the Kubernetes [UserInfo](https://kubernetes.io/docs/reference/generated/kubernetes-api/v1.30/#userinfo-v1-authentication-k8s-io) object upon successful authentication. 
    ///
    ///  For each claim name in this list, a corresponding entry will be added to the `UserInfo.Extra` map. The key will be formatted as `"vcf.vmware.com/<claim-name>"`, and the value will be the corresponding claim value from the ID token. 
    ///
    ///  Each claim name must consist of valid HTTP path characters as defined in [RFC3986](https://datatracker.ietf.org/doc/html/rfc3986). If a claim is not present in the ID token, it will not be included in the `UserInfo.Extra` map. 
    ///
    ///  This functionality is available only if the *GET /vcenter/namespace-management/supervisors/{supervisor}/capabilities* operation reports that the `supports_supervisor_privileged_labels` capability is enabled for the Supervisor.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null`, no extra claims will be propagated to the `UserInfo` object.
    pub extra_claims: Option<Vec<String>>,
    /// If set to true, enables direct JSON Web Token (JWT) authentication with the Supervisor API server. 
    ///
    ///  This allows clients, such as `kubectl`, to use ID tokens issued by the upstream identity provider for direct authentication against the Supervisor API server. 
    ///
    ///  This functionality is available only if the *GET /vcenter/namespace-management/supervisors/{supervisor}/capabilities* operation reports that the `supports_supervisor_privileged_labels` capability is enabled for the Supervisor.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// Defaults to false if missing or `null`.
    pub enable_kubernetes_jwt_authentication: Option<bool>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for Info {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<Info> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    provider: ::core::option::Option::None,
                    display_name: ::core::option::Option::None,
                    issuer_url: ::core::option::Option::None,
                    username_claim: ::core::option::Option::None,
                    groups_claim: ::core::option::Option::None,
                    client_id: ::core::option::Option::None,
                    certificate_authority_data: ::core::option::Option::None,
                    additional_scopes: ::core::option::Option::None,
                    additional_authorize_parameters: ::core::option::Option::None,
                    credentials_exchange_jwt_authenticator: ::core::option::Option::None,
                    allow_credentials_exchange: ::core::option::Option::None,
                    prefix: ::core::option::Option::None,
                    extra_claims: ::core::option::Option::None,
                    enable_kubernetes_jwt_authentication: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Info>,
        provider: ::core::option::Option<String>,
        display_name: ::core::option::Option<String>,
        issuer_url: ::core::option::Option<String>,
        username_claim: ::core::option::Option<::core::option::Option<String>>,
        groups_claim: ::core::option::Option<::core::option::Option<String>>,
        client_id: ::core::option::Option<String>,
        certificate_authority_data: ::core::option::Option<
            ::core::option::Option<String>,
        >,
        additional_scopes: ::core::option::Option<::core::option::Option<Vec<String>>>,
        additional_authorize_parameters: ::core::option::Option<
            ::core::option::Option<::std::collections::BTreeMap<String, String>>,
        >,
        credentials_exchange_jwt_authenticator: ::core::option::Option<
            ::core::option::Option<String>,
        >,
        allow_credentials_exchange: ::core::option::Option<::core::option::Option<bool>>,
        prefix: ::core::option::Option<::core::option::Option<String>>,
        extra_claims: ::core::option::Option<::core::option::Option<Vec<String>>>,
        enable_kubernetes_jwt_authentication: ::core::option::Option<
            ::core::option::Option<bool>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_slot3(
            midiserde_key: &::core::primitive::str,
        ) -> ::core::option::Option<::core::primitive::usize> {
            const KEYS: &[(&::core::primitive::str, ::core::primitive::usize)] = &[
                ("additional_authorize_parameters", 8usize),
                ("additional_scopes", 7usize),
                ("allow_credentials_exchange", 10usize),
                ("certificate_authority_data", 6usize),
                ("client_ID", 5usize),
                ("credentials_exchange_JWT_authenticator", 9usize),
                ("display_name", 1usize),
                ("enable_kubernetes_JWT_authentication", 13usize),
                ("extra_claims", 12usize),
                ("groups_claim", 4usize),
                ("issuer_URL", 2usize),
                ("prefix", 11usize),
                ("provider", 0usize),
                ("username_claim", 3usize),
            ];
            match KEYS
                .binary_search_by(|midiserde_probe| ::core::cmp::Ord::cmp(
                    midiserde_probe.0,
                    midiserde_key,
                ))
            {
                ::core::result::Result::Ok(ref midiserde_at) => {
                    ::core::option::Option::Some(KEYS[*midiserde_at].1)
                }
                ::core::result::Result::Err(_) => ::core::option::Option::None,
            }
        }
        fn midiserde_keys1(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "provider" if self.provider.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.provider),
                    )
                }
                "provider" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "display_name" if self.display_name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.display_name),
                    )
                }
                "display_name" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "issuer_URL" if self.issuer_url.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.issuer_url),
                    )
                }
                "issuer_URL" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "username_claim" if self.username_claim.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.username_claim),
                    )
                }
                "username_claim" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "groups_claim" if self.groups_claim.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.groups_claim),
                    )
                }
                "groups_claim" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "client_ID" if self.client_id.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.client_id),
                    )
                }
                "client_ID" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
        fn midiserde_keys2(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "certificate_authority_data" if self
                    .certificate_authority_data
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.certificate_authority_data,
                        ),
                    )
                }
                "certificate_authority_data" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "additional_scopes" if self.additional_scopes.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.additional_scopes),
                    )
                }
                "additional_scopes" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "additional_authorize_parameters" if self
                    .additional_authorize_parameters
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.additional_authorize_parameters,
                        ),
                    )
                }
                "additional_authorize_parameters" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "credentials_exchange_JWT_authenticator" if self
                    .credentials_exchange_jwt_authenticator
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.credentials_exchange_jwt_authenticator,
                        ),
                    )
                }
                "credentials_exchange_JWT_authenticator" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "allow_credentials_exchange" if self
                    .allow_credentials_exchange
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.allow_credentials_exchange,
                        ),
                    )
                }
                "allow_credentials_exchange" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "prefix" if self.prefix.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.prefix),
                    )
                }
                "prefix" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
        fn midiserde_keys3(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "extra_claims" if self.extra_claims.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.extra_claims),
                    )
                }
                "extra_claims" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "enable_kubernetes_JWT_authentication" if self
                    .enable_kubernetes_jwt_authentication
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.enable_kubernetes_jwt_authentication,
                        ),
                    )
                }
                "enable_kubernetes_JWT_authentication" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
        fn midiserde_keys4(
            &mut self,
            midiserde_slot4: ::core::primitive::usize,
            midiserde_key1: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            if midiserde_slot4 < 12usize {
                self.midiserde_keys2(midiserde_key1)
            } else {
                self.midiserde_keys3(midiserde_key1)
            }
        }
        fn midiserde_keys5(
            &mut self,
            midiserde_slot4: ::core::primitive::usize,
            midiserde_key2: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            if midiserde_slot4 < 6usize {
                self.midiserde_keys1(midiserde_key2)
            } else {
                self.midiserde_keys4(midiserde_slot4, midiserde_key2)
            }
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match Self::midiserde_slot3(midiserde_key) {
                ::core::option::Option::Some(ref midiserde_slot4) => {
                    self.midiserde_keys5(*midiserde_slot4, midiserde_key)
                }
                ::core::option::Option::None => {
                    let (_, midiserde_slot2) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot2),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(Info {
                provider: self.provider.take().ok_or(::midiserde::protocol::Error)?,
                display_name: self
                    .display_name
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                issuer_url: self.issuer_url.take().ok_or(::midiserde::protocol::Error)?,
                username_claim: self.username_claim.take().flatten(),
                groups_claim: self.groups_claim.take().flatten(),
                client_id: self.client_id.take().ok_or(::midiserde::protocol::Error)?,
                certificate_authority_data: self
                    .certificate_authority_data
                    .take()
                    .flatten(),
                additional_scopes: self.additional_scopes.take().flatten(),
                additional_authorize_parameters: self
                    .additional_authorize_parameters
                    .take()
                    .flatten(),
                credentials_exchange_jwt_authenticator: self
                    .credentials_exchange_jwt_authenticator
                    .take()
                    .flatten(),
                allow_credentials_exchange: self
                    .allow_credentials_exchange
                    .take()
                    .flatten(),
                prefix: self.prefix.take().flatten(),
                extra_claims: self.extra_claims.take().flatten(),
                enable_kubernetes_jwt_authentication: self
                    .enable_kubernetes_jwt_authentication
                    .take()
                    .flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key3: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &[
            "additional_authorize_parameters",
            "additional_scopes",
            "allow_credentials_exchange",
            "certificate_authority_data",
            "client_ID",
            "credentials_exchange_JWT_authenticator",
            "display_name",
            "enable_kubernetes_JWT_authentication",
            "extra_claims",
            "groups_claim",
            "issuer_URL",
            "prefix",
            "provider",
            "username_claim",
        ];
        KEYS.binary_search(&midiserde_key3).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b Info,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready1(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => true,
                2usize => true,
                3usize => self.midiserde_data.username_claim.is_some(),
                4usize => self.midiserde_data.groups_claim.is_some(),
                5usize => true,
                _ => false,
            }
        }
        fn midiserde_steps1(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("provider"),
                        &self.midiserde_data.provider,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("display_name"),
                        &self.midiserde_data.display_name,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("issuer_URL"),
                        &self.midiserde_data.issuer_url,
                    ))
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value14) = self
                        .midiserde_data
                        .username_claim
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("username_claim"),
                            midiserde_value14,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value15) = self
                        .midiserde_data
                        .groups_claim
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("groups_claim"),
                            midiserde_value15,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("client_ID"),
                        &self.midiserde_data.client_id,
                    ))
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready2(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                6usize => self.midiserde_data.certificate_authority_data.is_some(),
                7usize => self.midiserde_data.additional_scopes.is_some(),
                8usize => self.midiserde_data.additional_authorize_parameters.is_some(),
                9usize => {
                    self.midiserde_data.credentials_exchange_jwt_authenticator.is_some()
                }
                10usize => self.midiserde_data.allow_credentials_exchange.is_some(),
                11usize => self.midiserde_data.prefix.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps2(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                6usize => {
                    if let ::core::option::Option::Some(ref midiserde_value16) = self
                        .midiserde_data
                        .certificate_authority_data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("certificate_authority_data"),
                            midiserde_value16,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                7usize => {
                    if let ::core::option::Option::Some(ref midiserde_value17) = self
                        .midiserde_data
                        .additional_scopes
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("additional_scopes"),
                            midiserde_value17,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                8usize => {
                    if let ::core::option::Option::Some(ref midiserde_value18) = self
                        .midiserde_data
                        .additional_authorize_parameters
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "additional_authorize_parameters",
                            ),
                            midiserde_value18,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                9usize => {
                    if let ::core::option::Option::Some(ref midiserde_value19) = self
                        .midiserde_data
                        .credentials_exchange_jwt_authenticator
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "credentials_exchange_JWT_authenticator",
                            ),
                            midiserde_value19,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                10usize => {
                    if let ::core::option::Option::Some(ref midiserde_value20) = self
                        .midiserde_data
                        .allow_credentials_exchange
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("allow_credentials_exchange"),
                            midiserde_value20,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                11usize => {
                    if let ::core::option::Option::Some(ref midiserde_value21) = self
                        .midiserde_data
                        .prefix
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("prefix"),
                            midiserde_value21,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready3(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                12usize => self.midiserde_data.extra_claims.is_some(),
                13usize => {
                    self.midiserde_data.enable_kubernetes_jwt_authentication.is_some()
                }
                _ => false,
            }
        }
        fn midiserde_steps3(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                12usize => {
                    if let ::core::option::Option::Some(ref midiserde_value22) = self
                        .midiserde_data
                        .extra_claims
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("extra_claims"),
                            midiserde_value22,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                13usize => {
                    if let ::core::option::Option::Some(ref midiserde_value23) = self
                        .midiserde_data
                        .enable_kubernetes_jwt_authentication
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "enable_kubernetes_JWT_authentication",
                            ),
                            midiserde_value23,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready4(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            if midiserde_index < 12usize {
                self.midiserde_ready2(midiserde_index)
            } else {
                self.midiserde_ready3(midiserde_index)
            }
        }
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            if midiserde_index < 6usize {
                self.midiserde_ready1(midiserde_index)
            } else {
                self.midiserde_ready4(midiserde_index)
            }
        }
        fn midiserde_steps4(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            if midiserde_index < 12usize {
                self.midiserde_steps2(midiserde_index)
            } else {
                self.midiserde_steps3(midiserde_index)
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            if midiserde_index < 6usize {
                self.midiserde_steps1(midiserde_index)
            } else {
                self.midiserde_steps4(midiserde_index)
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 14usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for Info {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl Info {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        provider: impl Into<String>,
        display_name: impl Into<String>,
        issuer_url: impl Into<String>,
        client_id: impl Into<String>,
    ) -> Self {
        Self {
            provider: provider.into(),
            display_name: display_name.into(),
            issuer_url: issuer_url.into(),
            username_claim: None,
            groups_claim: None,
            client_id: client_id.into(),
            certificate_authority_data: None,
            additional_scopes: None,
            additional_authorize_parameters: None,
            credentials_exchange_jwt_authenticator: None,
            allow_credentials_exchange: None,
            prefix: None,
            extra_claims: None,
            enable_kubernetes_jwt_authentication: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vcenter.NamespaceManagement.Supervisors.Identity.Providers.SetSpec schema is used to fully replace the configuration of an upstream identity provider for use with a Supervisor.
///
/// This schema was added in __vSphere API 8.0.0.1__.
pub struct SetSpec {
    /// A name to be used for the given identity provider. This name will be displayed in the vCenter UI.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub display_name: String,
    /// The URL to the identity provider issuing tokens. The OIDC discovery URL will be derived from the issuer URL, according to [RFC8414](https://datatracker.ietf.org/doc/html/rfc8414): https://issuerURL/.well-known/openid-configuration. This must use HTTPS as the scheme.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub issuer_url: String,
    /// The claim from the upstream identity provider ID token or user info endpoint to inspect to obtain the username for the given user.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, the upstream issuer URL will be concatenated with the 'sub' claim to generate the username to be used with Kubernetes.
    pub username_claim: Option<String>,
    /// The claim from the upstream identity provider ID token or user info endpoint to inspect to obtain the groups for the given user.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, no groups will be used from the upstream identity provider.
    pub groups_claim: Option<String>,
    /// The clientID is the OAuth 2.0 client ID registered in the upstream identity provider and used by the Supervisor.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub client_id: String,
    /// The OAuth 2.0 client secret to be used by the Supervisor when authenticating to the upstream identity provider.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub client_secret: String,
    /// Certificate authority data to be used to establish HTTPS connections with the identity provider. This must be a PEM-encoded value.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, HTTPS connections with the upstream identity provider will rely on a default set of system trusted roots.
    pub certificate_authority_data: Option<String>,
    /// Additional scopes to be requested in tokens issued by this identity provider.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, no additional scopes will be requested.
    pub additional_scopes: Option<Vec<String>>,
    /// Any additional parameters to be sent to the upstream identity provider during the authorize request in the OAuth2 authorization code flow. One use case is to pass in a default tenant ID if you have a multi-tenant identity provider. For instance, with VMware's Cloud Services Platform, if your organization ID is 'long-form-org-id', the 'orgLink' parameter can be set to "/csp/gateway/am/api/orgs/long-form-org-id" to allow users logging in to leverage that organization.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, no additional parameters will be sent to the upstream identity provider.
    pub additional_authorize_parameters: Option<::std::collections::BTreeMap<String, String>>,
    /// Enables a client to exchange an identity provider issued ID token for an mTLS client certificate key pair using the Supervisor 'TokenCredentialRequest' API. Note: Supervisor only supports public OAuth 2.0 clients, which do not require client secrets.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// Defaults to ```false``` if missing or `null`.
    pub allow_credentials_exchange: Option<bool>,
    /// A list of claims from the upstream identity provider's ID token to propagate to the Kubernetes [UserInfo](https://kubernetes.io/docs/reference/generated/kubernetes-api/v1.30/#userinfo-v1-authentication-k8s-io) object upon successful authentication. 
    ///
    ///  For each claim name in this list, a corresponding entry will be added to the `UserInfo.Extra` map. The key will be formatted as `"vcf.vmware.com/<claim-name>"`, and the value will be the corresponding claim value from the ID token. 
    ///
    ///  Each claim name must consist of valid HTTP path characters as defined in [RFC3986](https://datatracker.ietf.org/doc/html/rfc3986). If a claim is not present in the ID token, it will not be included in the `UserInfo.Extra` map. 
    ///
    ///  This functionality is available only if the *GET /vcenter/namespace-management/supervisors/{supervisor}/capabilities* operation reports that the `supports_supervisor_privileged_labels` capability is enabled for the Supervisor.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null`, no extra claims will be propagated to the ```UserInfo``` object.
    pub extra_claims: Option<Vec<String>>,
    /// If set to true, enables direct JSON Web Token (JWT) authentication with the Supervisor API server. 
    ///
    ///  This allows clients, such as `kubectl`, to use ID tokens issued by the identity provider for direct authentication against the Supervisor API server. 
    ///
    ///  This functionality is available only if the *GET /vcenter/namespace-management/supervisors/{supervisor}/capabilities* operation reports that the `supports_supervisor_privileged_labels` capability is enabled for the Supervisor.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// Defaults to false if missing or `null`.
    pub enable_kubernetes_jwt_authentication: Option<bool>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

impl std::fmt::Debug for SetSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SetSpec")
            .field("display_name", &self.display_name)
            .field("issuer_url", &self.issuer_url)
            .field("username_claim", &self.username_claim)
            .field("groups_claim", &self.groups_claim)
            .field("client_id", &self.client_id)
            .field("client_secret", &"<redacted>")
            .field("certificate_authority_data", &self.certificate_authority_data)
            .field("additional_scopes", &self.additional_scopes)
            .field("additional_authorize_parameters", &self.additional_authorize_parameters)
            .field("allow_credentials_exchange", &self.allow_credentials_exchange)
            .field("extra_claims", &self.extra_claims)
            .field("enable_kubernetes_jwt_authentication", &self.enable_kubernetes_jwt_authentication)
            .finish_non_exhaustive()
    }
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for SetSpec {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<SetSpec> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    display_name: ::core::option::Option::None,
                    issuer_url: ::core::option::Option::None,
                    username_claim: ::core::option::Option::None,
                    groups_claim: ::core::option::Option::None,
                    client_id: ::core::option::Option::None,
                    client_secret: ::core::option::Option::None,
                    certificate_authority_data: ::core::option::Option::None,
                    additional_scopes: ::core::option::Option::None,
                    additional_authorize_parameters: ::core::option::Option::None,
                    allow_credentials_exchange: ::core::option::Option::None,
                    extra_claims: ::core::option::Option::None,
                    enable_kubernetes_jwt_authentication: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<SetSpec>,
        display_name: ::core::option::Option<String>,
        issuer_url: ::core::option::Option<String>,
        username_claim: ::core::option::Option<::core::option::Option<String>>,
        groups_claim: ::core::option::Option<::core::option::Option<String>>,
        client_id: ::core::option::Option<String>,
        client_secret: ::core::option::Option<String>,
        certificate_authority_data: ::core::option::Option<
            ::core::option::Option<String>,
        >,
        additional_scopes: ::core::option::Option<::core::option::Option<Vec<String>>>,
        additional_authorize_parameters: ::core::option::Option<
            ::core::option::Option<::std::collections::BTreeMap<String, String>>,
        >,
        allow_credentials_exchange: ::core::option::Option<::core::option::Option<bool>>,
        extra_claims: ::core::option::Option<::core::option::Option<Vec<String>>>,
        enable_kubernetes_jwt_authentication: ::core::option::Option<
            ::core::option::Option<bool>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_slot3(
            midiserde_key: &::core::primitive::str,
        ) -> ::core::option::Option<::core::primitive::usize> {
            const KEYS: &[(&::core::primitive::str, ::core::primitive::usize)] = &[
                ("additional_authorize_parameters", 8usize),
                ("additional_scopes", 7usize),
                ("allow_credentials_exchange", 9usize),
                ("certificate_authority_data", 6usize),
                ("client_ID", 4usize),
                ("client_secret", 5usize),
                ("display_name", 0usize),
                ("enable_kubernetes_JWT_authentication", 11usize),
                ("extra_claims", 10usize),
                ("groups_claim", 3usize),
                ("issuer_URL", 1usize),
                ("username_claim", 2usize),
            ];
            match KEYS
                .binary_search_by(|midiserde_probe| ::core::cmp::Ord::cmp(
                    midiserde_probe.0,
                    midiserde_key,
                ))
            {
                ::core::result::Result::Ok(ref midiserde_at) => {
                    ::core::option::Option::Some(KEYS[*midiserde_at].1)
                }
                ::core::result::Result::Err(_) => ::core::option::Option::None,
            }
        }
        fn midiserde_keys1(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "display_name" if self.display_name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.display_name),
                    )
                }
                "display_name" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "issuer_URL" if self.issuer_url.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.issuer_url),
                    )
                }
                "issuer_URL" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "username_claim" if self.username_claim.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.username_claim),
                    )
                }
                "username_claim" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "groups_claim" if self.groups_claim.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.groups_claim),
                    )
                }
                "groups_claim" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "client_ID" if self.client_id.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.client_id),
                    )
                }
                "client_ID" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "client_secret" if self.client_secret.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.client_secret),
                    )
                }
                "client_secret" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
        fn midiserde_keys2(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "certificate_authority_data" if self
                    .certificate_authority_data
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.certificate_authority_data,
                        ),
                    )
                }
                "certificate_authority_data" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "additional_scopes" if self.additional_scopes.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.additional_scopes),
                    )
                }
                "additional_scopes" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "additional_authorize_parameters" if self
                    .additional_authorize_parameters
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.additional_authorize_parameters,
                        ),
                    )
                }
                "additional_authorize_parameters" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "allow_credentials_exchange" if self
                    .allow_credentials_exchange
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.allow_credentials_exchange,
                        ),
                    )
                }
                "allow_credentials_exchange" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "extra_claims" if self.extra_claims.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.extra_claims),
                    )
                }
                "extra_claims" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "enable_kubernetes_JWT_authentication" if self
                    .enable_kubernetes_jwt_authentication
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.enable_kubernetes_jwt_authentication,
                        ),
                    )
                }
                "enable_kubernetes_JWT_authentication" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
        fn midiserde_keys3(
            &mut self,
            midiserde_slot4: ::core::primitive::usize,
            midiserde_key1: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            if midiserde_slot4 < 6usize {
                self.midiserde_keys1(midiserde_key1)
            } else {
                self.midiserde_keys2(midiserde_key1)
            }
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match Self::midiserde_slot3(midiserde_key) {
                ::core::option::Option::Some(ref midiserde_slot4) => {
                    self.midiserde_keys3(*midiserde_slot4, midiserde_key)
                }
                ::core::option::Option::None => {
                    let (_, midiserde_slot2) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot2),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(SetSpec {
                display_name: self
                    .display_name
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                issuer_url: self.issuer_url.take().ok_or(::midiserde::protocol::Error)?,
                username_claim: self.username_claim.take().flatten(),
                groups_claim: self.groups_claim.take().flatten(),
                client_id: self.client_id.take().ok_or(::midiserde::protocol::Error)?,
                client_secret: self
                    .client_secret
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                certificate_authority_data: self
                    .certificate_authority_data
                    .take()
                    .flatten(),
                additional_scopes: self.additional_scopes.take().flatten(),
                additional_authorize_parameters: self
                    .additional_authorize_parameters
                    .take()
                    .flatten(),
                allow_credentials_exchange: self
                    .allow_credentials_exchange
                    .take()
                    .flatten(),
                extra_claims: self.extra_claims.take().flatten(),
                enable_kubernetes_jwt_authentication: self
                    .enable_kubernetes_jwt_authentication
                    .take()
                    .flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key2: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &[
            "additional_authorize_parameters",
            "additional_scopes",
            "allow_credentials_exchange",
            "certificate_authority_data",
            "client_ID",
            "client_secret",
            "display_name",
            "enable_kubernetes_JWT_authentication",
            "extra_claims",
            "groups_claim",
            "issuer_URL",
            "username_claim",
        ];
        KEYS.binary_search(&midiserde_key2).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b SetSpec,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready1(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => true,
                2usize => self.midiserde_data.username_claim.is_some(),
                3usize => self.midiserde_data.groups_claim.is_some(),
                4usize => true,
                5usize => true,
                _ => false,
            }
        }
        fn midiserde_steps1(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("display_name"),
                        &self.midiserde_data.display_name,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("issuer_URL"),
                        &self.midiserde_data.issuer_url,
                    ))
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value12) = self
                        .midiserde_data
                        .username_claim
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("username_claim"),
                            midiserde_value12,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value13) = self
                        .midiserde_data
                        .groups_claim
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("groups_claim"),
                            midiserde_value13,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("client_ID"),
                        &self.midiserde_data.client_id,
                    ))
                }
                5usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("client_secret"),
                        &self.midiserde_data.client_secret,
                    ))
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready2(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                6usize => self.midiserde_data.certificate_authority_data.is_some(),
                7usize => self.midiserde_data.additional_scopes.is_some(),
                8usize => self.midiserde_data.additional_authorize_parameters.is_some(),
                9usize => self.midiserde_data.allow_credentials_exchange.is_some(),
                10usize => self.midiserde_data.extra_claims.is_some(),
                11usize => {
                    self.midiserde_data.enable_kubernetes_jwt_authentication.is_some()
                }
                _ => false,
            }
        }
        fn midiserde_steps2(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                6usize => {
                    if let ::core::option::Option::Some(ref midiserde_value14) = self
                        .midiserde_data
                        .certificate_authority_data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("certificate_authority_data"),
                            midiserde_value14,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                7usize => {
                    if let ::core::option::Option::Some(ref midiserde_value15) = self
                        .midiserde_data
                        .additional_scopes
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("additional_scopes"),
                            midiserde_value15,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                8usize => {
                    if let ::core::option::Option::Some(ref midiserde_value16) = self
                        .midiserde_data
                        .additional_authorize_parameters
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "additional_authorize_parameters",
                            ),
                            midiserde_value16,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                9usize => {
                    if let ::core::option::Option::Some(ref midiserde_value17) = self
                        .midiserde_data
                        .allow_credentials_exchange
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("allow_credentials_exchange"),
                            midiserde_value17,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                10usize => {
                    if let ::core::option::Option::Some(ref midiserde_value18) = self
                        .midiserde_data
                        .extra_claims
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("extra_claims"),
                            midiserde_value18,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                11usize => {
                    if let ::core::option::Option::Some(ref midiserde_value19) = self
                        .midiserde_data
                        .enable_kubernetes_jwt_authentication
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "enable_kubernetes_JWT_authentication",
                            ),
                            midiserde_value19,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            if midiserde_index < 6usize {
                self.midiserde_ready1(midiserde_index)
            } else {
                self.midiserde_ready2(midiserde_index)
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            if midiserde_index < 6usize {
                self.midiserde_steps1(midiserde_index)
            } else {
                self.midiserde_steps2(midiserde_index)
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 12usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for SetSpec {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl SetSpec {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        display_name: impl Into<String>,
        issuer_url: impl Into<String>,
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
    ) -> Self {
        Self {
            display_name: display_name.into(),
            issuer_url: issuer_url.into(),
            username_claim: None,
            groups_claim: None,
            client_id: client_id.into(),
            client_secret: client_secret.into(),
            certificate_authority_data: None,
            additional_scopes: None,
            additional_authorize_parameters: None,
            allow_credentials_exchange: None,
            extra_claims: None,
            enable_kubernetes_jwt_authentication: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vcenter.NamespaceManagement.Supervisors.Identity.Providers.Summary schema provides an overview of an identity provider configured for the given Supervisor.
///
/// This schema was added in __vSphere API 8.0.0.1__.
#[derive(Debug)]
pub struct Summary {
    /// The immutable identifier of an identity provider generated when an identity provider is registered for a Supervisor.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.identity.Provider`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.vcenter.namespace_management.identity.Provider`.
    pub provider: String,
    /// A name to be used for the given identity provider. This name will be displayed in the vCenter UI.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub display_name: String,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for Summary {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<Summary> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    provider: ::core::option::Option::None,
                    display_name: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Summary>,
        provider: ::core::option::Option<String>,
        display_name: ::core::option::Option<String>,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "provider" if self.provider.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.provider),
                    )
                }
                "provider" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "display_name" if self.display_name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.display_name),
                    )
                }
                "display_name" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(Summary {
                provider: self.provider.take().ok_or(::midiserde::protocol::Error)?,
                display_name: self
                    .display_name
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["display_name", "provider"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b Summary,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            ::core::matches!(midiserde_index, 0usize..= 1usize)
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("provider"),
                        &self.midiserde_data.provider,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("display_name"),
                        &self.midiserde_data.display_name,
                    ))
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 2usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for Summary {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl Summary {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(provider: impl Into<String>, display_name: impl Into<String>) -> Self {
        Self {
            provider: provider.into(),
            display_name: display_name.into(),
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vcenter.NamespaceManagement.Supervisors.Identity.Providers.UpdateSpec schema contains the specification required to update the configuration of an identity provider used with a Supervisor.
///
/// This schema was added in __vSphere API 8.0.0.1__.
#[derive(Default)]
pub struct UpdateSpec {
    /// A name to be used for the given identity provider. This name will be displayed in the vCenter UI.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// if missing or `null`, the name will remained unchanged.
    pub display_name: Option<String>,
    /// The URL to the identity provider issuing tokens. The OIDC discovery URL will be derived from the issuer URL, according to [RFC8414](https://datatracker.ietf.org/doc/html/rfc8414): https://issuerURL/.well-known/openid-configuration. This must use HTTPS as the scheme.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, the issuer URL will not be updated.
    pub issuer_url: Option<String>,
    /// The claim from the upstream identity provider ID token or user info endpoint to inspect to obtain the username for the given user.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, the username claim will not be updated.
    pub username_claim: Option<String>,
    /// This represents the intent of the change to *Vcenter.NamespaceManagement.Supervisors.Identity.Providers.UpdateSpec.username_claim*. If this field is set to `true`, the existing 'usernameClaim' value will be removed. If this field is set to `false`, the existing username claim will be changed to the value specified in *Vcenter.NamespaceManagement.Supervisors.Identity.Providers.UpdateSpec.username_claim*, if any.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, the existing 'usernameClaim' value will be changed to the value specified in *Vcenter.NamespaceManagement.Supervisors.Identity.Providers.UpdateSpec.username_claim*, if any.
    pub unset_username_claim: Option<bool>,
    /// The claim from the upstream identity provider ID token or user info endpoint to inspect to obtain the groups for the given user.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, the groups claim will not be updated.
    pub groups_claim: Option<String>,
    /// This represents the intent of the change to *Vcenter.NamespaceManagement.Supervisors.Identity.Providers.UpdateSpec.groups_claim*. If this field is set to `true`, the existing 'groupsClaim' value will be removed. If this field is set to `false`, the existing groups claim will be changed to the value specified in *Vcenter.NamespaceManagement.Supervisors.Identity.Providers.UpdateSpec.groups_claim*, if any.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, the existing 'groupsClaim' value will be changed to the value specified in *Vcenter.NamespaceManagement.Supervisors.Identity.Providers.UpdateSpec.groups_claim*, if any.
    pub unset_groups_claim: Option<bool>,
    /// The clientID is the OAuth 2.0 client ID registered in the upstream identity provider and used by the Supervisor.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, the client ID will not be updated.
    pub client_id: Option<String>,
    /// The OAuth 2.0 client secret to be used by the Supervisor when authenticating to the upstream identity provider.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, the client secret will not be updated.
    pub client_secret: Option<String>,
    /// Certificate authority data to be used to establish HTTPS connections with the identity provider. This must be a PEM-encoded value.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, the certificate authority data will not be updated.
    pub certificate_authority_data: Option<String>,
    /// This represents the intent of the change to *Vcenter.NamespaceManagement.Supervisors.Identity.Providers.UpdateSpec.certificate_authority_data*. If this field is set to `true`, the existing 'certificateAuthorityData' value will be removed. If this field is set to `false`, the existing certificate authority data will be changed to the value specified in *Vcenter.NamespaceManagement.Supervisors.Identity.Providers.UpdateSpec.certificate_authority_data*, if any.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, the existing 'certificateAuthorityData' value will be changed to the value specified in *Vcenter.NamespaceManagement.Supervisors.Identity.Providers.UpdateSpec.certificate_authority_data*, if any.
    pub unset_certificate_authority_data: Option<bool>,
    /// Additional scopes to be requested in tokens issued by this identity provider.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, the additional scopes will not be updated.
    pub additional_scopes: Option<Vec<String>>,
    /// Any additional parameters to be sent to the upstream identity provider during the authorize request in the OAuth2 authorization code flow. One use case is to pass in a default tenant ID if you have a multi-tenant identity provider. For instance, with VMware's Cloud Services Platform, if your organization ID is 'long-form-org-id', the 'orgLink' parameter can be set to "/csp/gateway/am/api/orgs/long-form-org-id" to allow users logging in to leverage that organization.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, the additional parameters will not be updated.
    pub additional_authorize_parameters: Option<::std::collections::BTreeMap<String, String>>,
    /// Enables a client to exchange an identity provider issued ID token for an mTLS client certificate key pair using the Supervisor 'TokenCredentialRequest' API. Note: Supervisor only supports public OAuth 2.0 clients, which do not require client secrets.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// Defaults to ```false``` if missing or `null`.
    pub allow_credentials_exchange: Option<bool>,
    /// A list of additional claims from the upstream identity provider's ID token to propagate to the Kubernetes [UserInfo](https://kubernetes.io/docs/reference/generated/kubernetes-api/v1.30/#userinfo-v1-authentication-k8s-io) object upon successful authentication. 
    ///
    ///  For each claim name in this list, a corresponding entry will be added to the `UserInfo.Extra` map. The key will be formatted as `"vcf.vmware.com/<claim-name>"`, and the value will be the corresponding claim value from the ID token. 
    ///
    ///  Each claim name must consist of valid HTTP path characters as defined in [RFC3986](https://datatracker.ietf.org/doc/html/rfc3986). If a claim is not present in the ID token, it will not be included in the `UserInfo.Extra` map. 
    ///
    ///  This functionality is available only if the *GET /vcenter/namespace-management/supervisors/{supervisor}/capabilities* operation reports that the `supports_supervisor_privileged_labels` capability is enabled for the Supervisor.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null`, no extra claims will be added.
    pub extra_claims_to_add: Option<Vec<String>>,
    /// A list of claims from the upstream identity provider's ID token to not propagate to the Kubernetes [UserInfo](https://kubernetes.io/docs/reference/generated/kubernetes-api/v1.30/#userinfo-v1-authentication-k8s-io) object upon successful authentication. 
    ///
    ///  This functionality is available only if the *GET /vcenter/namespace-management/supervisors/{supervisor}/capabilities* operation reports that the `supports_supervisor_privileged_labels` capability is enabled for the Supervisor.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null`, no extra claims will be removed.
    pub extra_claims_to_remove: Option<Vec<String>>,
    /// If set to true, enables direct JSON Web Token (JWT) authentication with the Supervisor API server. 
    ///
    ///  This allows clients, such as `kubectl`, to use ID tokens issued by the identity provider for direct authentication against the Supervisor API server. 
    ///
    ///  This functionality is available only if the *GET /vcenter/namespace-management/supervisors/{supervisor}/capabilities* operation reports that the `supports_supervisor_privileged_labels` capability is enabled for the Supervisor.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null`, this setting will not be updated.
    pub enable_kubernetes_jwt_authentication: Option<bool>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

impl std::fmt::Debug for UpdateSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateSpec")
            .field("display_name", &self.display_name)
            .field("issuer_url", &self.issuer_url)
            .field("username_claim", &self.username_claim)
            .field("unset_username_claim", &self.unset_username_claim)
            .field("groups_claim", &self.groups_claim)
            .field("unset_groups_claim", &self.unset_groups_claim)
            .field("client_id", &self.client_id)
            .field("client_secret", &"<redacted>")
            .field("certificate_authority_data", &self.certificate_authority_data)
            .field("unset_certificate_authority_data", &self.unset_certificate_authority_data)
            .field("additional_scopes", &self.additional_scopes)
            .field("additional_authorize_parameters", &self.additional_authorize_parameters)
            .field("allow_credentials_exchange", &self.allow_credentials_exchange)
            .field("extra_claims_to_add", &self.extra_claims_to_add)
            .field("extra_claims_to_remove", &self.extra_claims_to_remove)
            .field("enable_kubernetes_jwt_authentication", &self.enable_kubernetes_jwt_authentication)
            .finish_non_exhaustive()
    }
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for UpdateSpec {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<UpdateSpec> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    display_name: ::core::option::Option::None,
                    issuer_url: ::core::option::Option::None,
                    username_claim: ::core::option::Option::None,
                    unset_username_claim: ::core::option::Option::None,
                    groups_claim: ::core::option::Option::None,
                    unset_groups_claim: ::core::option::Option::None,
                    client_id: ::core::option::Option::None,
                    client_secret: ::core::option::Option::None,
                    certificate_authority_data: ::core::option::Option::None,
                    unset_certificate_authority_data: ::core::option::Option::None,
                    additional_scopes: ::core::option::Option::None,
                    additional_authorize_parameters: ::core::option::Option::None,
                    allow_credentials_exchange: ::core::option::Option::None,
                    extra_claims_to_add: ::core::option::Option::None,
                    extra_claims_to_remove: ::core::option::Option::None,
                    enable_kubernetes_jwt_authentication: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<UpdateSpec>,
        display_name: ::core::option::Option<::core::option::Option<String>>,
        issuer_url: ::core::option::Option<::core::option::Option<String>>,
        username_claim: ::core::option::Option<::core::option::Option<String>>,
        unset_username_claim: ::core::option::Option<::core::option::Option<bool>>,
        groups_claim: ::core::option::Option<::core::option::Option<String>>,
        unset_groups_claim: ::core::option::Option<::core::option::Option<bool>>,
        client_id: ::core::option::Option<::core::option::Option<String>>,
        client_secret: ::core::option::Option<::core::option::Option<String>>,
        certificate_authority_data: ::core::option::Option<
            ::core::option::Option<String>,
        >,
        unset_certificate_authority_data: ::core::option::Option<
            ::core::option::Option<bool>,
        >,
        additional_scopes: ::core::option::Option<::core::option::Option<Vec<String>>>,
        additional_authorize_parameters: ::core::option::Option<
            ::core::option::Option<::std::collections::BTreeMap<String, String>>,
        >,
        allow_credentials_exchange: ::core::option::Option<::core::option::Option<bool>>,
        extra_claims_to_add: ::core::option::Option<::core::option::Option<Vec<String>>>,
        extra_claims_to_remove: ::core::option::Option<
            ::core::option::Option<Vec<String>>,
        >,
        enable_kubernetes_jwt_authentication: ::core::option::Option<
            ::core::option::Option<bool>,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_slot3(
            midiserde_key: &::core::primitive::str,
        ) -> ::core::option::Option<::core::primitive::usize> {
            const KEYS: &[(&::core::primitive::str, ::core::primitive::usize)] = &[
                ("additional_authorize_parameters", 11usize),
                ("additional_scopes", 10usize),
                ("allow_credentials_exchange", 12usize),
                ("certificate_authority_data", 8usize),
                ("client_ID", 6usize),
                ("client_secret", 7usize),
                ("display_name", 0usize),
                ("enable_kubernetes_JWT_authentication", 15usize),
                ("extra_claims_to_add", 13usize),
                ("extra_claims_to_remove", 14usize),
                ("groups_claim", 4usize),
                ("issuer_URL", 1usize),
                ("unset_certificate_authority_data", 9usize),
                ("unset_groups_claim", 5usize),
                ("unset_username_claim", 3usize),
                ("username_claim", 2usize),
            ];
            match KEYS
                .binary_search_by(|midiserde_probe| ::core::cmp::Ord::cmp(
                    midiserde_probe.0,
                    midiserde_key,
                ))
            {
                ::core::result::Result::Ok(ref midiserde_at) => {
                    ::core::option::Option::Some(KEYS[*midiserde_at].1)
                }
                ::core::result::Result::Err(_) => ::core::option::Option::None,
            }
        }
        fn midiserde_keys1(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "display_name" if self.display_name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.display_name),
                    )
                }
                "display_name" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "issuer_URL" if self.issuer_url.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.issuer_url),
                    )
                }
                "issuer_URL" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "username_claim" if self.username_claim.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.username_claim),
                    )
                }
                "username_claim" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "unset_username_claim" if self.unset_username_claim.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.unset_username_claim),
                    )
                }
                "unset_username_claim" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "groups_claim" if self.groups_claim.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.groups_claim),
                    )
                }
                "groups_claim" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "unset_groups_claim" if self.unset_groups_claim.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.unset_groups_claim),
                    )
                }
                "unset_groups_claim" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
        fn midiserde_keys2(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "client_ID" if self.client_id.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.client_id),
                    )
                }
                "client_ID" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "client_secret" if self.client_secret.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.client_secret),
                    )
                }
                "client_secret" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "certificate_authority_data" if self
                    .certificate_authority_data
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.certificate_authority_data,
                        ),
                    )
                }
                "certificate_authority_data" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "unset_certificate_authority_data" if self
                    .unset_certificate_authority_data
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.unset_certificate_authority_data,
                        ),
                    )
                }
                "unset_certificate_authority_data" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "additional_scopes" if self.additional_scopes.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.additional_scopes),
                    )
                }
                "additional_scopes" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "additional_authorize_parameters" if self
                    .additional_authorize_parameters
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.additional_authorize_parameters,
                        ),
                    )
                }
                "additional_authorize_parameters" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
        fn midiserde_keys3(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "allow_credentials_exchange" if self
                    .allow_credentials_exchange
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.allow_credentials_exchange,
                        ),
                    )
                }
                "allow_credentials_exchange" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "extra_claims_to_add" if self.extra_claims_to_add.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.extra_claims_to_add),
                    )
                }
                "extra_claims_to_add" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "extra_claims_to_remove" if self.extra_claims_to_remove.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.extra_claims_to_remove),
                    )
                }
                "extra_claims_to_remove" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "enable_kubernetes_JWT_authentication" if self
                    .enable_kubernetes_jwt_authentication
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.enable_kubernetes_jwt_authentication,
                        ),
                    )
                }
                "enable_kubernetes_JWT_authentication" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
        fn midiserde_keys4(
            &mut self,
            midiserde_slot4: ::core::primitive::usize,
            midiserde_key1: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            if midiserde_slot4 < 12usize {
                self.midiserde_keys2(midiserde_key1)
            } else {
                self.midiserde_keys3(midiserde_key1)
            }
        }
        fn midiserde_keys5(
            &mut self,
            midiserde_slot4: ::core::primitive::usize,
            midiserde_key2: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            if midiserde_slot4 < 6usize {
                self.midiserde_keys1(midiserde_key2)
            } else {
                self.midiserde_keys4(midiserde_slot4, midiserde_key2)
            }
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match Self::midiserde_slot3(midiserde_key) {
                ::core::option::Option::Some(ref midiserde_slot4) => {
                    self.midiserde_keys5(*midiserde_slot4, midiserde_key)
                }
                ::core::option::Option::None => {
                    let (_, midiserde_slot2) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot2),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(UpdateSpec {
                display_name: self.display_name.take().flatten(),
                issuer_url: self.issuer_url.take().flatten(),
                username_claim: self.username_claim.take().flatten(),
                unset_username_claim: self.unset_username_claim.take().flatten(),
                groups_claim: self.groups_claim.take().flatten(),
                unset_groups_claim: self.unset_groups_claim.take().flatten(),
                client_id: self.client_id.take().flatten(),
                client_secret: self.client_secret.take().flatten(),
                certificate_authority_data: self
                    .certificate_authority_data
                    .take()
                    .flatten(),
                unset_certificate_authority_data: self
                    .unset_certificate_authority_data
                    .take()
                    .flatten(),
                additional_scopes: self.additional_scopes.take().flatten(),
                additional_authorize_parameters: self
                    .additional_authorize_parameters
                    .take()
                    .flatten(),
                allow_credentials_exchange: self
                    .allow_credentials_exchange
                    .take()
                    .flatten(),
                extra_claims_to_add: self.extra_claims_to_add.take().flatten(),
                extra_claims_to_remove: self.extra_claims_to_remove.take().flatten(),
                enable_kubernetes_jwt_authentication: self
                    .enable_kubernetes_jwt_authentication
                    .take()
                    .flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key3: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &[
            "additional_authorize_parameters",
            "additional_scopes",
            "allow_credentials_exchange",
            "certificate_authority_data",
            "client_ID",
            "client_secret",
            "display_name",
            "enable_kubernetes_JWT_authentication",
            "extra_claims_to_add",
            "extra_claims_to_remove",
            "groups_claim",
            "issuer_URL",
            "unset_certificate_authority_data",
            "unset_groups_claim",
            "unset_username_claim",
            "username_claim",
        ];
        KEYS.binary_search(&midiserde_key3).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b UpdateSpec,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready1(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => self.midiserde_data.display_name.is_some(),
                1usize => self.midiserde_data.issuer_url.is_some(),
                2usize => self.midiserde_data.username_claim.is_some(),
                3usize => self.midiserde_data.unset_username_claim.is_some(),
                4usize => self.midiserde_data.groups_claim.is_some(),
                5usize => self.midiserde_data.unset_groups_claim.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps1(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    if let ::core::option::Option::Some(ref midiserde_value16) = self
                        .midiserde_data
                        .display_name
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("display_name"),
                            midiserde_value16,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value17) = self
                        .midiserde_data
                        .issuer_url
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("issuer_URL"),
                            midiserde_value17,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value18) = self
                        .midiserde_data
                        .username_claim
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("username_claim"),
                            midiserde_value18,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value19) = self
                        .midiserde_data
                        .unset_username_claim
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("unset_username_claim"),
                            midiserde_value19,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value20) = self
                        .midiserde_data
                        .groups_claim
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("groups_claim"),
                            midiserde_value20,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value21) = self
                        .midiserde_data
                        .unset_groups_claim
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("unset_groups_claim"),
                            midiserde_value21,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready2(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                6usize => self.midiserde_data.client_id.is_some(),
                7usize => self.midiserde_data.client_secret.is_some(),
                8usize => self.midiserde_data.certificate_authority_data.is_some(),
                9usize => self.midiserde_data.unset_certificate_authority_data.is_some(),
                10usize => self.midiserde_data.additional_scopes.is_some(),
                11usize => self.midiserde_data.additional_authorize_parameters.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps2(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                6usize => {
                    if let ::core::option::Option::Some(ref midiserde_value22) = self
                        .midiserde_data
                        .client_id
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("client_ID"),
                            midiserde_value22,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                7usize => {
                    if let ::core::option::Option::Some(ref midiserde_value23) = self
                        .midiserde_data
                        .client_secret
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("client_secret"),
                            midiserde_value23,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                8usize => {
                    if let ::core::option::Option::Some(ref midiserde_value24) = self
                        .midiserde_data
                        .certificate_authority_data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("certificate_authority_data"),
                            midiserde_value24,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                9usize => {
                    if let ::core::option::Option::Some(ref midiserde_value25) = self
                        .midiserde_data
                        .unset_certificate_authority_data
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "unset_certificate_authority_data",
                            ),
                            midiserde_value25,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                10usize => {
                    if let ::core::option::Option::Some(ref midiserde_value26) = self
                        .midiserde_data
                        .additional_scopes
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("additional_scopes"),
                            midiserde_value26,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                11usize => {
                    if let ::core::option::Option::Some(ref midiserde_value27) = self
                        .midiserde_data
                        .additional_authorize_parameters
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "additional_authorize_parameters",
                            ),
                            midiserde_value27,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready3(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                12usize => self.midiserde_data.allow_credentials_exchange.is_some(),
                13usize => self.midiserde_data.extra_claims_to_add.is_some(),
                14usize => self.midiserde_data.extra_claims_to_remove.is_some(),
                15usize => {
                    self.midiserde_data.enable_kubernetes_jwt_authentication.is_some()
                }
                _ => false,
            }
        }
        fn midiserde_steps3(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                12usize => {
                    if let ::core::option::Option::Some(ref midiserde_value28) = self
                        .midiserde_data
                        .allow_credentials_exchange
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("allow_credentials_exchange"),
                            midiserde_value28,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                13usize => {
                    if let ::core::option::Option::Some(ref midiserde_value29) = self
                        .midiserde_data
                        .extra_claims_to_add
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("extra_claims_to_add"),
                            midiserde_value29,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                14usize => {
                    if let ::core::option::Option::Some(ref midiserde_value30) = self
                        .midiserde_data
                        .extra_claims_to_remove
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("extra_claims_to_remove"),
                            midiserde_value30,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                15usize => {
                    if let ::core::option::Option::Some(ref midiserde_value31) = self
                        .midiserde_data
                        .enable_kubernetes_jwt_authentication
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "enable_kubernetes_JWT_authentication",
                            ),
                            midiserde_value31,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready4(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            if midiserde_index < 12usize {
                self.midiserde_ready2(midiserde_index)
            } else {
                self.midiserde_ready3(midiserde_index)
            }
        }
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            if midiserde_index < 6usize {
                self.midiserde_ready1(midiserde_index)
            } else {
                self.midiserde_ready4(midiserde_index)
            }
        }
        fn midiserde_steps4(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            if midiserde_index < 12usize {
                self.midiserde_steps2(midiserde_index)
            } else {
                self.midiserde_steps3(midiserde_index)
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            if midiserde_index < 6usize {
                self.midiserde_steps1(midiserde_index)
            } else {
                self.midiserde_steps4(midiserde_index)
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 16usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for UpdateSpec {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

