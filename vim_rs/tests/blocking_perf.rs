//! `vim_rs::blocking::perf` on the scripted `PerformanceManager`, without any runtime.
#![cfg(all(feature = "blocking", feature = "perf"))]

#[path = "support/perf_mock.rs"]
#[allow(dead_code)]
mod perf_mock;

use std::sync::Arc;
use std::time::{Duration, SystemTime};

use perf_mock::PerfMockClient;
use vim_rs::blocking::perf::{PerfClient, PerfQuery, TypedPerfQuery};
use vim_rs::blocking::{BlockingTransport, Client, ClientBuilder, VirtualMachine};
use vim_rs::core::client::{Error, PropertyValue, VimClient};
use vim_rs::perf::metrics::by_entity::{host_system, virtual_machine};
use vim_rs::perf::typed::Entity;
use vim_rs::perf::{EntityStatus, Interval, PerfError, SampleWatermark};
use vim_rs::types::enums::MoTypesEnum;
use vim_rs::types::struct_enum::StructType;
use vim_rs::types::structs::ManagedObjectReference;
use vim_rs::vc_core::__private::wait;
use vim_rs::vc_core::{Limits, Method, Request, Response, TransportError};

/// Turns JSON requests into calls of the mock.
struct Bridge(Arc<PerfMockClient>);

impl BlockingTransport for Bridge {
    fn send(&self, _: &str, request: Request, limits: Limits) -> Result<Response, TransportError> {
        if request.target.ends_with("ProviderSummary") {
            // Long enough for other threads to come here too.
            std::thread::sleep(Duration::from_millis(2));
        }
        let mock = &self.0;
        let parts: Vec<&str> = request.target.split('/').collect();
        let ["", "sdk", "vim25", _, mo_type, mo_id, name] = parts[..] else {
            panic!("{}", request.target);
        };
        let result = if name == "content" {
            Ok(miniserde::json::to_string(mock.service_content()).into_bytes())
        } else if request.method == Method::Get {
            wait(mock.fetch_property_raw("", mo_type, mo_id, name)).map(|value| match value {
                Some(PropertyValue::Json(bytes)) => bytes.to_vec(),
                _ => Vec::new(),
            })
        } else {
            let body = request.body.unwrap_or_default();
            let body: miniserde::json::Value =
                miniserde::json::from_str(std::str::from_utf8(&body).unwrap()).unwrap();
            if name == "QueryPerf" || name == "QueryAvailablePerfMetric" {
                wait(mock.invoke_optional("", mo_type, mo_id, name, Some(&body)))
                    .map(|bytes| bytes.unwrap_or_default().to_vec())
            } else {
                wait(mock.invoke("", mo_type, mo_id, name, Some(&body))).map(|b| b.to_vec())
            }
        };
        let (status, body) = match result {
            Ok(body) => (200, body),
            Err(Error::MethodFault(fault)) => {
                (500, miniserde::json::to_string(&*fault).into_bytes())
            }
            Err(other) => panic!("{other}"),
        };
        Ok(Response::from_parts(status, vec![], body, limits))
    }
}

fn connect(mock: &Arc<PerfMockClient>) -> (Client, PerfClient) {
    let client = ClientBuilder::new("vc.example.com")
        .http_transport(Bridge(mock.clone()))
        .api_release("8.0.3.0")
        .build()
        .unwrap();
    let perf = PerfClient::new(&client).unwrap();
    (client, perf)
}

fn moref(kind: MoTypesEnum, id: &str) -> ManagedObjectReference {
    ManagedObjectReference {
        r#type: kind,
        value: id.to_string(),
    }
}

fn vm(id: &str) -> ManagedObjectReference {
    moref(MoTypesEnum::VirtualMachine, id)
}

/// The same as `fetch_works_without_a_runtime` in `perf_query.rs`.
#[test]
fn a_large_fetch() {
    let mock = PerfMockClient::new();
    let (_client, perf) = connect(&mock);
    let mut entities: Vec<_> = (0..70).map(|i| vm(&format!("vm-{i}"))).collect();
    entities.push(moref(MoTypesEnum::HostSystem, "host-1"));
    let query: PerfQuery = perf.query().entities(&entities).all_available();
    let result = query
        .interval(Interval::Realtime)
        .latest(2)
        .chunk_size(20)
        .fetch()
        .unwrap();
    for entity in &entities {
        let series = result.entity(entity).unwrap();
        assert!(matches!(series.status, EntityStatus::Ok));
    }
    assert_eq!(mock.summary_calls().len(), 2);
    assert_eq!(mock.available_calls().len(), entities.len());
    assert!(mock.queries().len() > 1);

    mock.fail_fatal(StructType::NotAuthenticated);
    let query = perf.query().entities(&entities).all_available();
    let err = query.latest(2).fetch().unwrap_err();
    assert!(matches!(err, PerfError::Client(e) if e.is_not_authenticated()));
}

#[test]
fn every_kind_of_query() {
    let mock = PerfMockClient::new();
    let (_client, perf) = connect(&mock);
    let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_780_000_000);
    mock.set_clock(now);
    perf.set_clock(now);
    let machine = vm("vm-1");
    let host = moref(MoTypesEnum::HostSystem, "host-1");
    let ok = |result: &vim_rs::perf::PerfResult, entity: &ManagedObjectReference| {
        matches!(result.entity(entity).unwrap().status, EntityStatus::Ok)
    };

    // The entity kind is the blocking type of that name.
    let typed: Entity<VirtualMachine> = machine.clone().try_into().unwrap();
    let query: TypedPerfQuery<VirtualMachine> = perf
        .query()
        .typed_entity(typed.clone())
        .metric(virtual_machine::cpu::USAGE_AVERAGE);
    assert!(ok(&query.latest(1).fetch().unwrap(), &machine));

    let prepared = perf
        .prepare()
        .metric(virtual_machine::cpu::USAGE_AVERAGE)
        .interval(Interval::Realtime)
        .build();
    let machines = [machine.clone()];
    assert!(ok(&prepared.fetch(&machines).unwrap(), &machine));
    let since = now - Duration::from_secs(300);
    assert!(ok(
        &prepared.fetch_since(&machines, since).unwrap(),
        &machine
    ));
    let watermark = SampleWatermark::default();
    let result = prepared.fetch_incremental(&machines, &watermark).unwrap();
    assert!(ok(&result, &machine));
    assert!(prepared.client().realtime_refresh_rate(&machine).is_ok());

    let result = perf
        .batch()
        .group(|q| {
            q.entity(&host)
                .metric(host_system::cpu::USAGE_AVERAGE)
                .latest(1)
        })
        .typed_group(|q| {
            q.typed_entity(typed.clone())
                .metric(virtual_machine::cpu::USAGE_AVERAGE)
                .latest(1)
        })
        .fetch()
        .unwrap();
    assert!(ok(&result, &host) && ok(&result, &machine));

    let query = perf
        .composite(&host)
        .metric(host_system::cpu::USAGE_AVERAGE);
    assert!(query.fetch().is_ok());
    let error = perf.composite(&machine).fetch().unwrap_err();
    assert!(matches!(error, PerfError::EntityKindMismatch { .. }));

    // A blocking stub, and the caches.
    assert!(perf.raw().perf_counter().unwrap().is_some());
    let generation = perf.registry().unwrap();
    assert!(Arc::ptr_eq(&generation, &perf.registry().unwrap()));
    assert!(!Arc::ptr_eq(&generation, &perf.refresh_registry().unwrap()));
}

/// The first fetches wait for each other's catalog and provider checks.
#[test]
fn threads_share_a_client() {
    for _ in 0..20 {
        let mock = PerfMockClient::new();
        let (_client, perf) = connect(&mock);
        let (done, finished) = std::sync::mpsc::channel();
        for i in 0..8 {
            let (perf, done) = (perf.clone(), done.clone());
            std::thread::spawn(move || {
                let entity = vm(&format!("vm-{i}"));
                let query = perf
                    .query()
                    .entity(&entity)
                    .metric(virtual_machine::cpu::USAGE_AVERAGE);
                done.send(query.latest(1).fetch().is_ok()).unwrap();
            });
        }
        for _ in 0..8 {
            let ok = finished.recv_timeout(Duration::from_secs(20));
            assert!(ok.expect("a thread hangs"));
        }
        assert_eq!(mock.summary_calls().len(), 1);
    }
}
