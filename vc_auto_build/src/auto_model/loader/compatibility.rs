use crate::auto_model::model::{ApiModel, DataType};

/// Relax `Vapi.Std.Errors.Error.error_type` on the base before inheritance.
pub fn relax_base_error_type(api_model: &mut ApiModel) -> Option<String> {
    let field = api_model
        .structs
        .get_mut("Vapi.Std.Errors.Error")
        .and_then(|s| s.fields.get_mut("error_type"))?;
    if matches!(field.data_type, DataType::Optional(_)) {
        return None;
    }
    field.data_type = DataType::Optional(Box::new(field.data_type.clone()));
    Some(
        "Relaxed Vapi.Std.Errors.Error.error_type to optional for documented legacy servers".into(),
    )
}

/// After inheritance, relax only the CreateSpec base capability.
pub fn relax_create_spec_capability(api_model: &mut ApiModel) -> Option<String> {
    let field = api_model
        .structs
        .get_mut("Vcenter.Compute.Policies.CreateSpec")
        .and_then(|s| s.fields.get_mut("capability"))?;
    if matches!(field.data_type, DataType::Optional(_)) {
        return None;
    }
    field.data_type = DataType::Optional(Box::new(field.data_type.clone()));
    Some(
        "Relaxed Vcenter.Compute.Policies.CreateSpec.capability to Option<String> for documented inference"
            .into(),
    )
}
