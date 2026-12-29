use crate::auto_model::loader::circular_references::has_by_value_cycle;
use crate::auto_model::model::{ApiModel, DataType};
use openapi30::OpenAPI;

#[test]
fn committed_spec_boxes_one_metamodel_field() {
    let json = std::fs::read_to_string("data/vcenter.json").expect("read vcenter.json");
    let openapi: OpenAPI = serde_json::from_str(&json).expect("parse OpenAPI");
    let model = ApiModel::try_from(openapi).expect("load committed model");

    assert!(
        !has_by_value_cycle(&model),
        "by-value cycle remains after boxing"
    );

    match &model.structs["Vapi.Metadata.Metamodel.Type"].fields["generic_instantiation"].data_type {
        DataType::Optional(inner) => assert!(
            matches!(inner.as_ref(), DataType::Boxed(_)),
            "Type.generic_instantiation should be Option<Box<GenericInstantiation>>, got {inner:?}"
        ),
        other => panic!("Type.generic_instantiation = {other:?}"),
    }
    match &model.structs["Vapi.Metadata.Metamodel.GenericInstantiation"].fields["element_type"]
        .data_type
    {
        DataType::Optional(inner) => assert!(
            matches!(inner.as_ref(), DataType::Object(_)),
            "GenericInstantiation.element_type should stay Option<Type>, got {inner:?}"
        ),
        other => panic!("GenericInstantiation.element_type = {other:?}"),
    }

    let boxed: Vec<_> = model
        .decisions
        .iter()
        .filter(|d| d.starts_with("Boxed field"))
        .cloned()
        .collect();
    assert_eq!(boxed.len(), 1, "expected one boxed field, got {boxed:?}");
    assert!(
        boxed[0].contains("generic_instantiation")
            && boxed[0].contains("Vapi.Metadata.Metamodel.Type"),
        "{boxed:?}"
    );
}
