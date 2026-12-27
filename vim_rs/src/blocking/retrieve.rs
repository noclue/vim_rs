use vc_core::__private::wait;

use super::Client;
use crate::core::error::Result;
use crate::core::pc_helpers::BoxableError;
use crate::core::pc_retrieve::{self, Retrievable};
use crate::types::structs::{ManagedObjectReference, ObjectContent, ObjectSpec};

/// Like [`crate::core::pc_retrieve::ObjectRetriever`], but its calls block the thread.
///
/// Types from [`vim_retrievable!`](crate::vim_retrievable) work with both.
pub struct ObjectRetriever(pc_retrieve::ObjectRetriever);

impl ObjectRetriever {
    /// See [`pc_retrieve::ObjectRetriever::new`].
    pub fn new(client: &Client) -> Result<Self> {
        pc_retrieve::ObjectRetriever::new(client.handle()).map(Self)
    }

    /// See [`pc_retrieve::ObjectRetriever::retrieve_objects_from_container`].
    pub fn retrieve_objects_from_container<T: Retrievable>(
        &self,
        container: &ManagedObjectReference,
    ) -> Result<Vec<T>>
    where
        <T as TryFrom<ObjectContent>>::Error: BoxableError,
    {
        wait(self.0.retrieve_objects_from_container(container))
    }

    /// See [`pc_retrieve::ObjectRetriever::retrieve_objects_from_list`].
    pub fn retrieve_objects_from_list<T: Retrievable>(
        &self,
        objs: &[ManagedObjectReference],
    ) -> Result<Vec<T>>
    where
        <T as TryFrom<ObjectContent>>::Error: BoxableError,
    {
        wait(self.0.retrieve_objects_from_list(objs))
    }

    /// See [`pc_retrieve::ObjectRetriever::retrieve_object`].
    pub fn retrieve_object<T: Retrievable>(&self, obj: &ManagedObjectReference) -> Result<Option<T>>
    where
        <T as TryFrom<ObjectContent>>::Error: BoxableError,
    {
        wait(self.0.retrieve_object(obj))
    }

    /// See [`pc_retrieve::ObjectRetriever::retrieve_objects`].
    pub fn retrieve_objects<T: Retrievable>(&self, object_set: Vec<ObjectSpec>) -> Result<Vec<T>>
    where
        <T as TryFrom<ObjectContent>>::Error: BoxableError,
    {
        wait(self.0.retrieve_objects(object_set))
    }
}
