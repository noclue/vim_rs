//! Time of `PerfQuery::fetch` without a network: the client returns canned replies, so this
//! measures decoding. 200 VMs, 4 counters and 180 samples make 13 requests, 4 at a time.
//!
//! `cargo bench --features perf --bench perf_fetch`

use std::collections::HashMap;
use std::fmt::Write;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use bytes::Bytes;
use criterion::{criterion_group, criterion_main, Criterion};
use tokio::runtime::{Builder, Runtime};

use vim_rs::core::client::{BoxFuture, PropertyValue, Result, Transport, VimClient};
use vim_rs::perf::{Interval, PerfClient, WireFormat};
use vim_rs::types::enums::MoTypesEnum;
use vim_rs::types::structs::{ManagedObjectReference, ServiceContent};

#[path = "../tests/support/perf_mock.rs"]
#[allow(dead_code)]
mod perf_mock;

const VMS: usize = 200;
const SAMPLES: usize = 180;
const COUNTERS: [&str; 4] = [
    "cpu.usage.average",
    "cpu.usage.maximum",
    "cpu.ready.summation",
    "mem.usage.average",
];

type Params<'a> = Option<&'a (dyn miniserde::Serialize + Send + Sync)>;

/// Answers `QueryPerf` with a large reply, made once per request body. The rest is the mock's.
struct LargeReplies {
    mock: Arc<perf_mock::PerfMockClient>,
    replies: Mutex<HashMap<String, Bytes>>,
}

impl VimClient for LargeReplies {
    fn service_content(&self) -> &ServiceContent {
        self.mock.service_content()
    }

    fn transport(&self) -> Transport {
        Transport::Json
    }

    fn api_release(&self) -> String {
        self.mock.api_release()
    }

    fn invoke<'a>(
        &'a self,
        svc: &'a str,
        mo_type: &'a str,
        mo_id: &'a str,
        method: &'a str,
        params: Params<'a>,
    ) -> BoxFuture<'a, Result<Bytes>> {
        self.mock.invoke(svc, mo_type, mo_id, method, params)
    }

    fn invoke_optional<'a>(
        &'a self,
        _svc: &'a str,
        _mo_type: &'a str,
        _mo_id: &'a str,
        method: &'a str,
        params: Params<'a>,
    ) -> BoxFuture<'a, Result<Option<Bytes>>> {
        assert_eq!(method, "QueryPerf");
        let request = miniserde::json::to_string(params.unwrap());
        let reply = self
            .replies
            .lock()
            .unwrap()
            .entry(request)
            .or_insert_with(|| large_reply(params))
            .clone();
        Box::pin(async move {
            // Suspends once, as a real request does.
            tokio::task::yield_now().await;
            Ok(Some(reply))
        })
    }

    fn invoke_void<'a>(
        &'a self,
        svc: &'a str,
        mo_type: &'a str,
        mo_id: &'a str,
        method: &'a str,
        params: Params<'a>,
    ) -> BoxFuture<'a, Result<()>> {
        self.mock.invoke_void(svc, mo_type, mo_id, method, params)
    }

    fn fetch_property_raw<'a>(
        &'a self,
        svc: &'a str,
        mo_type: &'a str,
        mo_id: &'a str,
        property: &'a str,
    ) -> BoxFuture<'a, Result<Option<PropertyValue>>> {
        self.mock.fetch_property_raw(svc, mo_type, mo_id, property)
    }
}

fn large_reply(params: Params<'_>) -> Bytes {
    let specs = perf_mock::parse_query_specs(params);
    let csv = specs[0].format.as_deref() == Some("csv");
    let stamp = |i: usize| {
        format!(
            "2026-10-24T{:02}:{:02}:{:02}Z",
            i / 180,
            i / 3 % 60,
            i % 3 * 20
        )
    };
    let samples: Vec<String> = (0..SAMPLES)
        .map(|i| match csv {
            true => format!("20,{}", stamp(i)),
            false => format!(
                r#"{{"_typeName":"PerfSampleInfo","timestamp":"{}","interval":20}}"#,
                stamp(i)
            ),
        })
        .collect();
    let samples = samples.join(",");
    let values: Vec<String> = (0..SAMPLES)
        .map(|i| (i * 37 % 10_000).to_string())
        .collect();
    let values = values.join(",");

    let mut out = String::from("[");
    for spec in &specs {
        if out.len() > 1 {
            out.push(',');
        }
        let (kind, info) = match csv {
            true => (
                "PerfEntityMetricCSV",
                format!(r#""sampleInfoCSV":"{samples}""#),
            ),
            false => ("PerfEntityMetric", format!(r#""sampleInfo":[{samples}]"#)),
        };
        write!(
            out,
            r#"{{"_typeName":"{kind}","entity":{{"_typeName":"ManagedObjectReference","type":"VirtualMachine","value":"{}"}},{info},"value":["#,
            spec.entity
        )
        .unwrap();
        for (i, id) in spec.counter_ids.iter().enumerate() {
            let comma = if i > 0 { "," } else { "" };
            let (kind, value) = match csv {
                true => ("PerfMetricSeriesCSV", format!(r#""{values}""#)),
                false => ("PerfMetricIntSeries", format!("[{values}]")),
            };
            write!(
                out,
                r#"{comma}{{"_typeName":"{kind}","id":{{"_typeName":"PerfMetricId","counterId":{id},"instance":""}},"value":{value}}}"#
            )
            .unwrap();
        }
        out.push_str("]}");
    }
    out.push(']');
    Bytes::from(out)
}

fn fetch(c: &mut Criterion) {
    let runtimes: [(&str, Runtime); 2] = [
        ("multi_thread", Builder::new_multi_thread().build().unwrap()),
        ("one_thread", Builder::new_current_thread().build().unwrap()),
    ];
    let vms: Vec<_> = (0..VMS)
        .map(|i| ManagedObjectReference {
            r#type: MoTypesEnum::VirtualMachine,
            value: format!("vm-{i}"),
        })
        .collect();
    let mut group = c.benchmark_group("perf_fetch");
    group
        .sample_size(30)
        .warm_up_time(Duration::from_secs(1))
        .measurement_time(Duration::from_secs(4));
    for (name, runtime) in &runtimes {
        for (format_name, format) in [("csv", WireFormat::Csv), ("normal", WireFormat::Normal)] {
            let perf = PerfClient::new(Arc::new(LargeReplies {
                mock: perf_mock::PerfMockClient::new(),
                replies: Mutex::default(),
            }))
            .unwrap();
            group.bench_function(format!("{name}/{format_name}"), |b| {
                b.iter(|| {
                    let query = perf
                        .query()
                        .entities(&vms)
                        .metrics_by_name(&COUNTERS)
                        .interval(Interval::Realtime)
                        .latest(SAMPLES as i32)
                        .format(format);
                    let result = runtime.block_on(query.fetch()).unwrap();
                    assert_eq!(result.entity(&vms[VMS - 1]).unwrap().series.len(), 4);
                    result
                })
            });
        }
    }
    group.finish();
}

criterion_group!(benches, fetch);
criterion_main!(benches);
