// Binary serialization/deserialization is now handled by:
// - Serialization: base64::display::Base64Display in generated Serializer structs
// - Deserialization: crate::types::mini_helpers::Base64 wrapper in generated Fields structs
//
// The SerializeBinary/DeserializeBinary wrappers and FmtWriter are no longer needed.
// Pretty-print Debug is handled by crate::types::mini_helpers::write_pretty_json.

use miniserde::Serialize;

/// An optional list parameter of a request. The generated code calls this.
///
/// `None` is sent as an empty list. Both mean the same in the VIM API, but over JSON some servers
/// can't handle a missing one. XML has no difference between the two.
pub(crate) fn list_or_empty<'a, T: Serialize>(list: &'a Option<&[T]>) -> &'a dyn Serialize {
    static EMPTY: Vec<bool> = Vec::new();
    match list {
        Some(list) => list,
        None => &EMPTY,
    }
}

#[cfg(test)]
mod tests {
    use crate::mo::list_view::ModifyListViewRequestType;
    use crate::types::enums::MoTypesEnum;
    use crate::types::structs::ManagedObjectReference;

    #[test]
    fn a_missing_list_is_sent_as_an_empty_one() {
        let vm = [ManagedObjectReference {
            r#type: MoTypesEnum::VirtualMachine,
            value: "vm-1".into(),
        }];
        let (add, remove) = (Some(&vm[..]), None);
        let missing = ModifyListViewRequestType { add, remove };
        let remove = Some(&[][..]);
        let empty = ModifyListViewRequestType { add, remove };

        let json = miniserde::json::to_string(&missing);
        assert!(json.contains(r#""value":"vm-1"}]"#), "{json}");
        assert!(json.ends_with(r#""remove":[]}"#), "{json}");
        assert_eq!(json, miniserde::json::to_string(&empty));

        #[cfg(feature = "xml")]
        {
            let xml = crate::xml::ser::to_xml(&missing, "ModifyListView");
            assert!(xml.contains("vm-1") && !xml.contains("remove"), "{xml}");
            assert_eq!(xml, crate::xml::ser::to_xml(&empty, "ModifyListView"));
        }
    }
}
