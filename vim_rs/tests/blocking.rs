//! `vim_rs::blocking` against a fake server, without any runtime or I/O.
#![cfg(feature = "blocking")]

use std::path::Path;
use std::sync::{Arc, Mutex, RwLock};

use vim_rs::blocking::{
    BlockingTransport, CacheManager, Client, ClientBuilder, Connection, Folder, ObjectRetriever,
    RootObjects,
};
use vim_rs::core::client::Error;
use vim_rs::core::pc_cache::{ObjectCache, ReadWriteCacheProxy};
use vim_rs::vc_core::{Credentials, Limits, Request, Response, TransportError};
use vim_rs::{vim_retrievable, vim_updatable};

vim_retrievable!(
    struct Vm: VirtualMachine {
        name = "name",
    }
);

vim_updatable!(
    struct LiveVm: VirtualMachine {
        name = "name",
    }
);

const CONTENT: &str = r#"{"_typeName":"ServiceContent",
    "rootFolder":{"_typeName":"ManagedObjectReference","type":"Folder","value":"group-d1"},
    "propertyCollector":{"_typeName":"ManagedObjectReference","type":"PropertyCollector","value":"pc"},
    "viewManager":{"_typeName":"ManagedObjectReference","type":"ViewManager","value":"vmgr"},
    "sessionManager":{"_typeName":"ManagedObjectReference","type":"SessionManager","value":"SM"},
    "about":{"_typeName":"AboutInfo","name":"n","fullName":"f","vendor":"v","version":"8","build":"b",
        "osType":"o","productLineId":"p","apiType":"VirtualCenter","apiVersion":"8"}}"#;
const USER_SESSION: &str = r#"{"_typeName":"UserSession","key":"k","userName":"u","fullName":"f",
    "loginTime":"2026-01-01T00:00:00Z","lastActiveTime":"2026-01-01T00:00:00Z","locale":"en",
    "messageLocale":"en","extensionSession":false,"ipAddress":"","userAgent":"","callCount":0}"#;
const VIEW: &str =
    r#"{"_typeName":"ManagedObjectReference","type":"ContainerView","value":"view"}"#;
const FILTER: &str =
    r#"{"_typeName":"ManagedObjectReference","type":"PropertyFilter","value":"filter"}"#;
const VMS: &str = r#"{"_typeName":"RetrieveResult","objects":[{"_typeName":"ObjectContent",
    "obj":{"_typeName":"ManagedObjectReference","type":"VirtualMachine","value":"vm-1"},
    "propSet":[{"_typeName":"DynamicProperty","name":"name",
        "val":{"_typeName":"string","_value":"web"}}]}]}"#;
const UPDATES: &str = r#"{"_typeName":"UpdateSet","version":"1","filterSet":[
    {"_typeName":"PropertyFilterUpdate","filter":{"_typeName":"ManagedObjectReference",
        "type":"PropertyFilter","value":"filter"},"objectSet":[{"_typeName":"ObjectUpdate",
        "kind":"enter","obj":{"_typeName":"ManagedObjectReference","type":"VirtualMachine",
        "value":"vm-1"},"changeSet":[{"_typeName":"PropertyChange","name":"name","op":"assign",
        "val":{"_typeName":"string","_value":"web"}}]}]}]}"#;

#[derive(Clone, Default)]
struct Fake(Arc<Mutex<Vec<String>>>);

impl Fake {
    /// The last part of the targets since the last call.
    fn log(&self) -> Vec<String> {
        std::mem::take(&mut self.0.lock().unwrap())
    }
}

impl BlockingTransport for Fake {
    fn send(&self, _: &str, request: Request, limits: Limits) -> Result<Response, TransportError> {
        let call = request.target.rsplit('/').next().unwrap().to_string();
        let mut headers = vec![];
        let (status, body) = match call.as_str() {
            "system?action=hello" => (200, r#"{"api_release":"8.0.3.0"}"#),
            "content" => (200, CONTENT),
            "Login" => {
                headers.push(("vmware-api-session-id".to_string(), "S".to_string()));
                (200, USER_SESSION)
            }
            "session" => (201, r#""S""#),
            "name" => (200, r#""Datacenters""#),
            "CreateContainerView" => (200, VIEW),
            "RetrievePropertiesEx" => (200, VMS),
            "CreateFilter" => (200, FILTER),
            "WaitForUpdatesEx" => (200, UPDATES),
            _ => (204, ""),
        };
        self.0.lock().unwrap().push(call);
        Ok(Response::from_parts(status, headers, body.into(), limits))
    }
}

fn connect(fake: &Fake) -> Client {
    let builder = ClientBuilder::new("vc.example.com").http_transport(fake.clone());
    let client = builder.basic_authn("u", "p").build().unwrap();
    fake.log();
    client
}

#[test]
fn properties_retriever_and_logout_on_drop() {
    let fake = Fake::default();
    let client = connect(&fake);
    let root = client.service_content().root_folder.clone();
    assert_eq!(client.api_release(), "8.0.3.0");
    let folder = Folder::new(&client, &root.value);
    assert_eq!(folder.name().unwrap(), "Datacenters");
    let name: String = client.fetch_property(root.clone(), "name").unwrap();
    assert_eq!(name, "Datacenters");

    let retriever = ObjectRetriever::new(&client).unwrap();
    let vms: Vec<Vm> = retriever.retrieve_objects_from_container(&root).unwrap();
    assert_eq!(vms.len(), 1);
    assert_eq!(
        (vms[0].id.value.as_str(), vms[0].name.as_str()),
        ("vm-1", "web")
    );

    let objects = RootObjects::new(&client);
    objects.vim_service_instance().content().unwrap();
    let _: Client = objects.vsan_object_catalog().client();
    fake.log();

    // The objects keep the session.
    drop(client);
    drop(folder);
    drop(retriever);
    assert!(fake.log().is_empty());
    drop(objects);
    assert_eq!(fake.log(), ["Logout"]);
}

#[test]
fn a_cache_with_its_monitor() {
    let fake = Fake::default();
    let client = connect(&fake);
    let cache = Arc::new(RwLock::new(ObjectCache::<LiveVm>::new()));
    let mut manager = CacheManager::new(&client).unwrap();
    let proxy = Box::new(ReadWriteCacheProxy::new(cache.clone()));
    let root = &client.service_content().root_folder;
    manager.add_container_cache(proxy, root).unwrap();
    let mut monitor = manager.create_monitor().unwrap();
    let updates = monitor.wait_updates(10).unwrap().unwrap();
    manager.apply_updates(updates).unwrap();
    assert_eq!(cache.read().unwrap().get("vm-1").unwrap().name, "web");
    fake.log();
    manager.destroy().unwrap();
    assert_eq!(fake.log(), ["DestroyPropertyFilter", "DestroyView"]);
    client.close().unwrap();
    client.close().unwrap();
    assert_eq!(fake.log(), ["Logout"]);
}

#[test]
fn on_a_connection() {
    let fake = Fake::default();
    let builder = Connection::builder("vc.example.com").transport(fake.clone());
    let conn = builder.build().unwrap();
    let result = Client::from_connection(&conn).map(|_| ());
    assert!(matches!(result, Err(Error::LoginRequired)));

    conn.login(&Credentials::password("u", "p")).unwrap();
    let client = Client::from_connection(&conn).unwrap();
    client.connection().close().unwrap();
    // The session was opened by the Automation API.
    assert_eq!(fake.log().last().unwrap(), "session");

    let error = ClientBuilder::from_connection(&conn).locale("de").build();
    assert!(matches!(error.map(|_| ()), Err(Error::InvalidArgument(_))));
}

#[cfg(not(feature = "ureq"))]
#[test]
fn without_ureq_a_transport_is_required() {
    let error = ClientBuilder::new("vc.example.com").build().map(|_| ());
    assert!(matches!(error, Err(Error::InvalidArgument(_))));
}

/// Every async method has a blocking one with the same signature.
#[test]
fn the_generated_bindings_match() {
    let signatures = |dir: &str| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(dir);
        let mut found = Vec::new();
        for file in std::fs::read_dir(dir).unwrap() {
            let path = file.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap().to_string();
            let text = std::fs::read_to_string(&path).unwrap();
            for line in text.lines().map(str::trim) {
                let line = line.replace("pub async fn ", "pub fn ");
                if line.starts_with("pub fn ") && !line.starts_with("pub fn new(") {
                    found.push(format!("{name}: {line}"));
                }
            }
        }
        found.sort();
        found
    };
    let expected = signatures("mo");
    assert!(expected.len() > 2000);
    let blocking = signatures("blocking/mo");
    assert_eq!(expected.len(), blocking.len());
    for (expected, blocking) in expected.iter().zip(&blocking) {
        assert_eq!(expected, blocking);
    }
}
