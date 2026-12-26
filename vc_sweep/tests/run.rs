use std::collections::{HashMap, VecDeque};

use vc_auto::{Call, Error, Limits, Response, TransportError, TransportErrorKind};
use vc_sweep::generated;
use vc_sweep::probe::{Filter, Probe};
use vc_sweep::report::{record, Report};

const SENTINEL_VALUE: &str = "SENTINEL_VALUE_9f3a";
const SENTINEL_ID: &str = "SENTINEL_ID_9f3a";
const SENTINEL_ERROR: &str = "SENTINEL_ERROR_9f3a";

enum Entry {
    Http {
        status: u16,
        headers: Vec<(String, String)>,
        body: Vec<u8>,
        limits: Limits,
    },
    Transport(TransportError),
}

struct FakeProbe {
    filter: Filter,
    per_list: usize,
    report: Report,
    table: HashMap<&'static str, VecDeque<Entry>>,
    calls: Vec<&'static str>,
    listed: Vec<(&'static str, usize)>,
}

impl FakeProbe {
    fn new(only: &[&str], per_list: usize) -> Self {
        Self {
            filter: Filter {
                only: only.iter().map(|s| (*s).to_string()).collect(),
                skip: Vec::new(),
            },
            per_list,
            report: Report::default(),
            table: HashMap::new(),
            calls: Vec::new(),
            listed: Vec::new(),
        }
    }

    fn skip(mut self, prefixes: &[&str]) -> Self {
        self.filter.skip = prefixes.iter().map(|s| (*s).to_string()).collect();
        self
    }

    fn json(mut self, operation: &'static str, status: u16, body: &str) -> Self {
        self.push(
            operation,
            Entry::Http {
                status,
                headers: vec![("content-type".into(), "application/json".into())],
                body: body.as_bytes().to_vec(),
                limits: Limits::default(),
            },
        );
        self
    }

    fn raw(
        mut self,
        operation: &'static str,
        status: u16,
        content_type: &str,
        body: &str,
        limits: Limits,
    ) -> Self {
        self.push(
            operation,
            Entry::Http {
                status,
                headers: vec![("content-type".into(), content_type.into())],
                body: body.as_bytes().to_vec(),
                limits,
            },
        );
        self
    }

    fn transport(mut self, operation: &'static str, error: TransportError) -> Self {
        self.push(operation, Entry::Transport(error));
        self
    }

    fn push(&mut self, operation: &'static str, entry: Entry) {
        self.table.entry(operation).or_default().push_back(entry);
    }
}

impl Probe for FakeProbe {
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
        self.calls.push(operation);
        let result = match call.into_parts() {
            Err(error) => Err(error),
            Ok((_request, decoder)) => {
                let entry = self
                    .table
                    .get_mut(operation)
                    .and_then(VecDeque::pop_front)
                    .unwrap_or(Entry::Http {
                        status: 404,
                        headers: vec![("content-type".into(), "text/plain".into())],
                        body: b"missing".to_vec(),
                        limits: Limits::default(),
                    });
                match entry {
                    Entry::Transport(error) => Err(Error::Transport(error)),
                    Entry::Http {
                        status,
                        headers,
                        body,
                        limits,
                    } => {
                        let mut response = Response::new(status, headers, limits);
                        let _ = response.push(&body);
                        decoder.decode(response)
                    }
                }
            }
        };
        record(&mut self.report, operation, result)
    }

    fn per_list(&self) -> usize {
        self.per_list
    }

    fn listed(&mut self, operation: &'static str, ids: usize) {
        self.listed.push((operation, ids));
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

fn category(id: &str) -> String {
    format!(
        r#"{{"id":"{id}","name":"{SENTINEL_VALUE}","description":"d","cardinality":"SINGLE","associable_types":[],"used_by":[]}}"#
    )
}

#[test]
fn per_list_limits_gets_and_listed_keeps_full_length() {
    let mut probe = FakeProbe::new(&["Cis.Tagging.Category_"], 2)
        .json("Cis.Tagging.Category_list", 200, r#"["a","b","c"]"#)
        .json("Cis.Tagging.Category_get", 200, &category("a"))
        .json("Cis.Tagging.Category_get", 200, &category("b"));
    generated::run(&mut probe);
    assert_eq!(probe.listed, vec![("Cis.Tagging.Category_list", 3)]);
    assert_eq!(
        probe
            .calls
            .iter()
            .filter(|id| **id == "Cis.Tagging.Category_get")
            .count(),
        2
    );
}

#[test]
fn per_list_zero_skips_dependents() {
    let mut probe = FakeProbe::new(&["Cis.Tagging.Category_"], 0).json(
        "Cis.Tagging.Category_list",
        200,
        r#"["a"]"#,
    );
    generated::run(&mut probe);
    let rendered = probe.report.render(false);
    assert!(
        rendered.contains("skipped Cis.Tagging.Category_get"),
        "{rendered}"
    );
    assert!(!probe.calls.contains(&"Cis.Tagging.Category_get"));
}

#[test]
fn empty_or_failed_list_skips_without_gets() {
    let mut empty =
        FakeProbe::new(&["Cis.Tagging.Category_"], 3).json("Cis.Tagging.Category_list", 200, "[]");
    generated::run(&mut empty);
    assert!(empty
        .report
        .render(false)
        .contains("Cis.Tagging.Category_list returned no items"));
    assert!(!empty.calls.contains(&"Cis.Tagging.Category_get"));

    let mut failed = FakeProbe::new(&["Cis.Tagging.Category_"], 3).json(
        "Cis.Tagging.Category_list",
        503,
        r#"{"error_type":"SERVICE_UNAVAILABLE","messages":[{"id":"x","default_message":"no","args":[]}]}"#,
    );
    generated::run(&mut failed);
    assert!(failed
        .report
        .render(false)
        .contains("Cis.Tagging.Category_list failed"));
    assert!(!failed.calls.contains(&"Cis.Tagging.Category_get"));
}

#[test]
fn only_and_skip_select_lists_for_dependents() {
    let mut probe = FakeProbe::new(&["Cis.Tagging.Category_get"], 1)
        .json("Cis.Tagging.Category_list", 200, r#"["a"]"#)
        .json("Cis.Tagging.Category_get", 200, &category("a"));
    generated::run(&mut probe);
    assert!(probe.calls.contains(&"Cis.Tagging.Category_list"));
    assert!(probe.calls.contains(&"Cis.Tagging.Category_get"));

    let mut skipped = FakeProbe::new(&["Cis.Tagging.Category_"], 1)
        .skip(&["Cis.Tagging.Category_get"])
        .json("Cis.Tagging.Category_list", 200, r#"["a"]"#);
    generated::run(&mut skipped);
    assert!(skipped.calls.contains(&"Cis.Tagging.Category_list"));
    assert!(!skipped.calls.contains(&"Cis.Tagging.Category_get"));
}

#[test]
fn every_outcome_row_is_produced() {
    let vapi_503 = r#"{"error_type":"SERVICE_UNAVAILABLE","messages":[{"id":"x","default_message":"no","args":[]}]}"#;
    let vapi_missing = r#"{"error_type":"OPERATION_NOT_FOUND","messages":[{"id":"x","default_message":"no","args":[]}]}"#;
    let vapi_not_found =
        r#"{"error_type":"NOT_FOUND","messages":[{"id":"x","default_message":"gone","args":[]}]}"#;

    let mut probe = FakeProbe::new(
        &[
            "Cis.Tagging.Category_",
            "Appliance.System.Version_get",
            "Vcenter.VM_list",
        ],
        1,
    )
    .json("Cis.Tagging.Category_list", 200, r#"["ok"]"#)
    .json("Cis.Tagging.Category_get", 200, &category("ok"))
    .json(
        "Appliance.System.Version_get",
        200,
        r#"{"version":"9.0.0.0","product":"vCenter","build":"1","type":"vCenter","summary":"s","releasedate":"d","install_time":"t","extra_field":"x"}"#,
    )
    .json(
        "Vcenter.VM_list",
        200,
        r#"[{"vm":"vm-1","name":"n","power_state":"NVME_FILE"}]"#,
    );

    generated::run(&mut probe);
    let rendered = probe.report.render(false);
    assert!(
        rendered.contains("ok Cis.Tagging.Category_get"),
        "{rendered}"
    );
    assert!(
        rendered.contains("extra Appliance.System.Version_get"),
        "{rendered}"
    );
    assert!(rendered.contains("variant Vcenter.VM_list"), "{rendered}");

    let mut decode = FakeProbe::new(&["Cis.Tagging.Category_list"], 1).json(
        "Cis.Tagging.Category_list",
        200,
        "{",
    );
    generated::run(&mut decode);
    assert!(decode.report.render(false).contains("decode"));

    let mut missing = FakeProbe::new(&["Cis.Tagging.Category_list"], 1).json(
        "Cis.Tagging.Category_list",
        404,
        vapi_missing,
    );
    generated::run(&mut missing);
    assert!(missing.report.render(false).contains("missing"));

    let mut missing_404 = FakeProbe::new(&["Cis.Tagging.Category_list"], 1).raw(
        "Cis.Tagging.Category_list",
        404,
        "text/plain",
        "nope",
        Limits::default(),
    );
    generated::run(&mut missing_404);
    assert!(missing_404.report.render(false).contains("missing"));

    let mut error_body = FakeProbe::new(&["Cis.Tagging.Category_list"], 1).json(
        "Cis.Tagging.Category_list",
        500,
        r#"{"not":"an error model"}"#,
    );
    generated::run(&mut error_body);
    assert!(error_body.report.render(false).contains("error-body"));

    let mut error = FakeProbe::new(&["Cis.Tagging.Category_list"], 1).json(
        "Cis.Tagging.Category_list",
        503,
        vapi_503,
    );
    generated::run(&mut error);
    assert!(error.report.render(false).contains("error"));

    let mut not_found = FakeProbe::new(&["Cis.Tagging.Category_get"], 1)
        .json("Cis.Tagging.Category_list", 200, r#"["gone"]"#)
        .json("Cis.Tagging.Category_get", 404, vapi_not_found);
    generated::run(&mut not_found);
    assert!(not_found.report.render(false).contains("error"));

    // Without an ID, a vAPI 404 means the operation is missing, not an object.
    let mut gone_operation = FakeProbe::new(&["Cis.Tagging.Category_list"], 1).json(
        "Cis.Tagging.Category_list",
        404,
        vapi_not_found,
    );
    generated::run(&mut gone_operation);
    let rendered = gone_operation.report.render(false);
    assert!(
        rendered.contains("missing Cis.Tagging.Category_list"),
        "{rendered}"
    );

    // A vAPI body without error_type is named as such.
    let mut untyped = FakeProbe::new(&["Cis.Tagging.Category_list"], 1).json(
        "Cis.Tagging.Category_list",
        400,
        r#"{"messages":[{"id":"x","default_message":"bad","args":[]}]}"#,
    );
    generated::run(&mut untyped);
    let rendered = untyped.report.render(false);
    assert!(
        rendered.contains("error Cis.Tagging.Category_list ×1 400 vAPI error without type"),
        "{rendered}"
    );

    let mut too_large = FakeProbe::new(&["Cis.Tagging.Category_list"], 1).raw(
        "Cis.Tagging.Category_list",
        200,
        "application/json",
        r#"["a","b"]"#,
        {
            let mut limits = Limits::default();
            limits.error_body = 64 * 1024;
            limits.success_body = 2;
            limits
        },
    );
    generated::run(&mut too_large);
    assert!(too_large.report.render(false).contains("too-large"));

    let mut transport = FakeProbe::new(&["Cis.Tagging.Category_list"], 1).transport(
        "Cis.Tagging.Category_list",
        TransportError::new(TransportErrorKind::Timeout, true, "slow"),
    );
    generated::run(&mut transport);
    assert!(transport.report.render(false).contains("transport"));

    let mut argument = FakeProbe::new(&["Cis.Tagging.Category_"], 1).json(
        "Cis.Tagging.Category_list",
        200,
        r#"[""]"#,
    );
    generated::run(&mut argument);
    assert!(argument.report.render(false).contains("argument"));
}

#[test]
fn not_covered_respects_only_and_skip() {
    let mut probe = FakeProbe::new(&["Content.Library.Item_get"], 1);
    generated::run(&mut probe);
    let rendered = probe.report.render(true);
    assert!(rendered.contains("Content.Library.Item_get"), "{rendered}");
    assert!(!rendered.contains("Vcenter.VM_get"), "{rendered}");
}

#[test]
fn unknown_field_in_vapi_error_uses_error_prefix() {
    let mut probe = FakeProbe::new(&["Cis.Tagging.Category_list"], 1).json(
        "Cis.Tagging.Category_list",
        503,
        r#"{"error_type":"SERVICE_UNAVAILABLE","messages":[{"id":"x","default_message":"no","args":[]}],"extra_error":true}"#,
    );
    generated::run(&mut probe);
    let rendered = probe.report.render(false);
    assert!(rendered.contains("error.extra_error"), "{rendered}");
}

#[test]
fn printed_report_hides_sentinels() {
    let mut probe = FakeProbe::new(&["Cis.Tagging.Category_"], 1)
        .json(
            "Cis.Tagging.Category_list",
            200,
            &format!(r#"["{SENTINEL_ID}"]"#),
        )
        .json(
            "Cis.Tagging.Category_get",
            404,
            &format!(
                r#"{{"error_type":"NOT_FOUND","messages":[{{"id":"x","default_message":"{SENTINEL_ERROR}","args":[]}}]}}"#
            ),
        );
    generated::run(&mut probe);
    let rendered = probe.report.render(true);
    assert!(!rendered.contains(SENTINEL_VALUE), "{rendered}");
    assert!(!rendered.contains(SENTINEL_ID), "{rendered}");
    assert!(!rendered.contains(SENTINEL_ERROR), "{rendered}");
}

#[test]
fn report_aggregates_and_orders() {
    let mut report = Report::default();
    report.listed("B_list", 4);
    let _ = record(&mut report, "B_list", Ok::<_, Error>(vec!["a".to_string()]));
    let call = vc_auto::api::cis::tagging::Category::new(&vc_auto::SansIo).list();
    let (_request, decoder) = call.into_parts().unwrap();
    let mut response = Response::new(
        200,
        vec![("content-type".into(), "application/json".into())],
        Limits::default(),
    );
    assert!(response.push(b"{"));
    let _ = record(&mut report, "A_get", decoder.decode(response));
    report.skipped("C_get", "list failed");
    report.not_covered("D_get", "starts a task");
    let rendered = report.render(true);
    let a = rendered.find("decode A_get").unwrap();
    let b = rendered.find("ok B_list").unwrap();
    let c = rendered.find("skipped C_get").unwrap();
    let d = rendered.find("D_get").unwrap();
    assert!(a < b && b < c && c < d, "{rendered}");
}

#[test]
fn findings_are_grouped_by_normalized_path() {
    let mut probe = FakeProbe::new(&["Vcenter.VM_list"], 0).json(
        "Vcenter.VM_list",
        200,
        r#"[{"vm":"vm-1","name":"n","power_state":"POWERED_ON","foo":1},
            {"vm":"vm-2","name":"m","power_state":"POWERED_ON","foo":2}]"#,
    );
    generated::run(&mut probe);
    let rendered = probe.report.render(false);
    assert!(
        rendered.contains("extra Vcenter.VM_list ×1 [].foo"),
        "{rendered}"
    );
    assert_eq!(rendered.matches("extra ").count(), 1, "{rendered}");
}

#[test]
fn untyped_error_shows_message_ids_and_text_only_on_request() {
    let body = format!(
        r#"{{"messages":[{{"id":"com.example.untyped","default_message":"{SENTINEL_ERROR}","args":[]}}]}}"#
    );

    let mut quiet = FakeProbe::new(&["Cis.Tagging.Category_list"], 1).json(
        "Cis.Tagging.Category_list",
        500,
        &body,
    );
    generated::run(&mut quiet);
    let rendered = quiet.report.render(false);
    assert!(
        rendered.contains("500 vAPI error without type: com.example.untyped"),
        "{rendered}"
    );
    assert!(!rendered.contains(SENTINEL_ERROR), "{rendered}");

    let mut loud = FakeProbe::new(&["Cis.Tagging.Category_list"], 1).json(
        "Cis.Tagging.Category_list",
        500,
        &body,
    );
    loud.report.show_messages(true);
    generated::run(&mut loud);
    let rendered = loud.report.render(false);
    assert!(
        rendered.contains(&format!("message: com.example.untyped {SENTINEL_ERROR}")),
        "{rendered}"
    );
}
