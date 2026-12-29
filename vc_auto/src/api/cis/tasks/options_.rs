// Auto-generated operation options

/// Optional inputs of [`Tasks::get`].
#[derive(Debug, Default)]
pub struct GetOptions {
    /// Specification on what to get for a task.
    ///
    /// If missing or `null`, the behavior is equivalent to a *Cis.Tasks.GetSpec* with all properties missing or `null` which means only the data described in *Cis.Task.Info* will be returned and the result of the operation will be return.
    pub spec: Option<crate::api::cis::tasks::GetSpec>,
}

/// Optional inputs of [`Tasks::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// The Cis.Tasks.FilterSpec schema contains properties used to filter the results when listing tasks (see *POST /cis/tasks?action=list*). If multiple properties are specified, only tasks matching all of the properties match the filter. 
    ///
    ///  Currently at least one of *Cis.Tasks.FilterSpec.tasks* or *Cis.Tasks.FilterSpec.services* must be specified and not empty.
    ///
    /// This schema was added in __vSphere API 6.7.1__.
    pub filter_spec: Option<crate::api::cis::tasks::FilterSpec>,
    /// The Cis.Tasks.GetSpec schema describes what data should be included when retrieving information about a task.
    ///
    /// This schema was added in __vSphere API 6.7.1__.
    pub result_spec: Option<crate::api::cis::tasks::GetSpec>,
}

