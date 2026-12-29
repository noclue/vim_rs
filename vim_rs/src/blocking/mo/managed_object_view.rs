use crate::blocking::Client;
use crate::core::client::Result;
/// *ManagedObjectView* is the base class for view objects that provide access
/// to a set of *ManagedEntity* objects.
/// 
/// *ManagedObjectView* defines
/// a view list; the list contains references to objects in the view.
/// To create a view use the *ViewManager* methods.
#[derive(Clone)]
pub struct ManagedObjectView {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl ManagedObjectView {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Destroy this view.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn destroy_view(&self) -> Result<()> {
        self.client.invoke_void("", "ManagedObjectView", &self.mo_id, "DestroyView", None)
    }
    /// The list of references to objects mapped by this view.
    #[inline]
    pub fn view(&self) -> Result<Option<Vec<crate::types::structs::ManagedObjectReference>>> {
        let pv_opt = self.client.fetch_property_raw("", "ManagedObjectView", &self.mo_id, "view")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
