// Auto-generated operation options

/// Optional inputs of [`EffectiveComponents::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    ///  Filter spec to indicate whether removed components are included.
    ///
    /// If missing or `null`, removed components are not included.
    pub spec: Option<crate::api::esx::settings::repository::software::drafts::alternative_images::effective_components::FilterSpec>,
}

