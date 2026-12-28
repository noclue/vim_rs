// Auto-generated API structs

/// The Appliance.Networking.Firewall.Inbound resource provides operations to manage inbound firewall rules.
///
/// This resource was added in __vSphere API 6.7.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Inbound<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Inbound<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get the ordered list of firewall rules. Within the list of traffic rules, rules are processed in order of appearance, from top to bottom. When a connection matches a firewall rule, further processing for the connection stops, and the appliance ignores any additional firewall rules you have set.
    ///
    /// This operation was added in __vSphere API 6.7.1__.
    ///
    /// `GET /api/appliance/networking/firewall/inbound`
    ///
    /// Operation ID: `Appliance.Networking.Firewall.Inbound_get`
    ///
    /// ## Returns:
    ///
    /// List of address-based firewall rules.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<Vec<crate::api::appliance::networking::firewall::inbound::Rule>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/networking/firewall/inbound")
                .json(),
        )
    }

    /// Set the ordered list of firewall rules to allow or deny traffic from one or more incoming IP addresses. This overwrites the existing firewall rules and creates a new rule list. Within the list of traffic rules, rules are processed in order of appearance, from top to bottom. For example, the list of rules can be as follows: <table>  AddressPrefixInterface NamePolicy   10.112.0.10*REJECT   10.112.0.10nic0ACCEPT  </table> In the above example, the first rule drops all packets originating from 10.112.0.1 and  
    ///  the second rule accepts all packets originating from 10.112.0.1 only on nic0. In effect, the second rule is always ignored which is not desired, hence the order has to be swapped. When a connection matches a firewall rule, further processing for the connection stops, and the appliance ignores any additional firewall rules you have set.
    ///
    /// This operation was added in __vSphere API 6.7.1__.
    ///
    /// `PUT /api/appliance/networking/firewall/inbound`
    ///
    /// Operation ID: `Appliance.Networking.Firewall.Inbound_set`
    ///
    /// ## Parameters:
    ///
    /// ### rules
    /// List of address-based firewall rules.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn set(
        &self,
        rules: &[crate::api::appliance::networking::firewall::inbound::Rule],
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/networking/firewall/inbound")
                .field("rules", &rules)
                .empty(),
        )
    }
}

