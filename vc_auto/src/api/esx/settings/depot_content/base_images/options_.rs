// Auto-generated operation options

/// Optional inputs of [`BaseImages::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// The specification of matching base images.
    ///
    /// If missing or `null`, the behavior is equivalent to a *Esx.Settings.DepotContent.BaseImages.FilterSpec* with all properties missing or `null`, which means all base images match the filter.
    pub filter: Option<crate::api::esx::settings::depot_content::base_images::FilterSpec>,
}

