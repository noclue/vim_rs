//! Probe trait and the live ureq implementation.

use vc_auto::blocking::Client;
use vc_auto::{Call, Execute};

use crate::report::{record, Report};

pub trait Probe {
    /// True if any of these operations is selected by --only / --skip.
    fn wants(&self, operations: &[&'static str]) -> bool;
    /// Sends the call, records the outcome, and returns the value. Never panics on a server answer.
    fn call<T: std::fmt::Debug + Send + 'static>(
        &mut self,
        operation: &'static str,
        call: vc_auto::Call<T>,
    ) -> Option<T>;
    fn per_list(&self) -> usize;
    fn listed(&mut self, operation: &'static str, ids: usize);
    fn skipped(&mut self, operations: &[&'static str], reason: &str);
    fn not_covered(&mut self, operation: &'static str, reason: &'static str);
}

pub struct Filter {
    pub only: Vec<String>,
    pub skip: Vec<String>,
}

impl Filter {
    pub fn selected(&self, operation: &str) -> bool {
        let only_ok =
            self.only.is_empty() || self.only.iter().any(|prefix| operation.starts_with(prefix));
        let skipped = self.skip.iter().any(|prefix| operation.starts_with(prefix));
        only_ok && !skipped
    }
}

pub struct UreqProbe {
    client: Client,
    report: Report,
    filter: Filter,
    per_list: usize,
}

impl UreqProbe {
    pub fn new(client: Client, filter: Filter, per_list: usize) -> Self {
        Self {
            client,
            report: Report::default(),
            filter,
            per_list,
        }
    }

    pub fn show_messages(&mut self, on: bool) {
        self.report.show_messages(on);
    }

    pub fn into_report(self) -> Report {
        self.report
    }
}

impl Probe for UreqProbe {
    fn wants(&self, operations: &[&'static str]) -> bool {
        operations
            .iter()
            .any(|operation| self.filter.selected(operation))
    }

    fn call<T: std::fmt::Debug + Send + 'static>(
        &mut self,
        operation: &'static str,
        call: Call<T>,
    ) -> Option<T> {
        let result = self.client.execute(call);
        record(&mut self.report, operation, result)
    }

    fn per_list(&self) -> usize {
        self.per_list
    }

    fn listed(&mut self, operation: &'static str, ids: usize) {
        self.report.listed(operation, ids);
    }

    fn skipped(&mut self, operations: &[&'static str], reason: &str) {
        for operation in operations {
            if self.filter.selected(operation) {
                self.report.skipped(operation, reason);
            }
        }
    }

    fn not_covered(&mut self, operation: &'static str, reason: &'static str) {
        if self.filter.selected(operation) {
            self.report.not_covered(operation, reason);
        }
    }
}
