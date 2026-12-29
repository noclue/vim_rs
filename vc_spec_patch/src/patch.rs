//! Gives the fields of an OpenAPI spec the capitalization they have in a metamodel dump.

use anyhow::{Context, Result, bail};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::Path;

/// Field names of every structure, by normalized structure ID. Two different structures can have
/// the same ID: vCenter 9 has a `deployment` package and a `deployment` service, and both define
/// `info`.
type Structures = HashMap<String, Vec<Vec<String>>>;

#[derive(Debug, Default, PartialEq)]
struct Report {
    /// Schema, published name, corrected name.
    corrected: Vec<(String, String, String)>,
    /// Number of fields that the metamodel doesn't have.
    unconfirmed: usize,
    /// Unconfirmed fields whose name has capitals somewhere else: schema, name, other spelling.
    suspicious: Vec<(String, String, String)>,
}

/// Patches the spec in place.
pub fn run(file: &Path, dump: &Path) -> Result<()> {
    let text =
        fs::read_to_string(file).with_context(|| format!("Could not read '{}'", file.display()))?;
    let mut spec: Value = serde_json::from_str(&text).context("The spec isn't valid JSON")?;
    let mut structures = Structures::new();
    for entry in
        fs::read_dir(dump).with_context(|| format!("Could not read '{}'", dump.display()))?
    {
        let file = entry?.path();
        if file.extension().is_some_and(|e| e == "json") {
            let component = serde_json::from_slice(&fs::read(&file)?)
                .with_context(|| format!("'{}' isn't valid JSON", file.display()))?;
            collect(&component, &mut structures)
                .with_context(|| format!("Unexpected content in '{}'", file.display()))?;
        }
    }

    let report = patch(&mut spec, &structures)?;
    for (schema, from, to) in &report.corrected {
        println!("corrected   {schema}: {from} -> {to}");
    }
    for (schema, name, other) in &report.suspicious {
        println!(
            "suspicious  {schema}: {name} isn't in the metamodel, but {other} is used elsewhere"
        );
    }
    println!(
        "{} fields corrected, {} not in the metamodel, {} of them suspicious",
        report.corrected.len(),
        report.unconfirmed,
        report.suspicious.len()
    );
    if report.corrected.is_empty() {
        println!("Nothing to correct");
        return Ok(());
    }

    fs::write(file, format!("{spec}\n"))
        .with_context(|| format!("Could not write '{}'", file.display()))
}

/// `com.vmware.vcenter.vm_template.info` and `Vcenter.VmTemplate.Info` are the same structure.
fn normalize(id: &str) -> String {
    id.strip_prefix("com.vmware.")
        .unwrap_or(id)
        .replace('_', "")
        .to_lowercase()
}

fn collect(component: &Value, structures: &mut Structures) -> Result<()> {
    for package in object(component.pointer("/info/packages"))?.values() {
        add(package, structures)?;
        for service in object(package.get("services"))?.values() {
            add(service, structures)?;
        }
    }
    Ok(())
}

fn add(parent: &Value, structures: &mut Structures) -> Result<()> {
    for (id, structure) in object(parent.get("structures"))? {
        let fields = structure["fields"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|field| field["name"].as_str().map(str::to_string))
            .collect::<Option<Vec<_>>>()
            .with_context(|| format!("A field of '{id}' has no name"))?;
        let same_id = structures.entry(normalize(id)).or_default();
        if !same_id.contains(&fields) {
            same_id.push(fields);
        }
    }
    Ok(())
}

fn object(value: Option<&Value>) -> Result<&Map<String, Value>> {
    value
        .and_then(Value::as_object)
        .context("A map is missing from the metamodel")
}

fn patch(spec: &mut Value, structures: &Structures) -> Result<Report> {
    // Every spelling with capitals, from the metamodel and from the descriptions in the spec
    let mut spellings: BTreeMap<String, String> = BTreeMap::new();
    let mut add_spelling = |word: &str| {
        if word != word.to_lowercase() && word != word.to_uppercase() {
            spellings.insert(word.to_lowercase(), word.to_string());
        }
    };
    words(spec, &mut add_spelling);
    structures
        .values()
        .flatten()
        .flatten()
        .for_each(|f| add_spelling(f));

    let mut report = Report::default();
    let schemas = spec
        .pointer_mut("/components/schemas")
        .and_then(Value::as_object_mut)
        .context("The spec has no schemas")?;
    for (schema_name, schema) in schemas {
        let Some(properties) = schema.get("properties").and_then(Value::as_object) else {
            continue;
        };
        let fields = choose(
            schema_name,
            properties,
            structures.get(&normalize(schema_name)),
        )?;
        let mut renamed: BTreeMap<String, String> = BTreeMap::new();
        for name in properties.keys() {
            let matches: BTreeSet<&String> = fields
                .into_iter()
                .flatten()
                .filter(|field| field.eq_ignore_ascii_case(name))
                .collect();
            match matches.into_iter().collect::<Vec<_>>().as_slice() {
                [] => {
                    report.unconfirmed += 1;
                    if let Some(other) = spellings.get(name) {
                        report
                            .suspicious
                            .push((schema_name.clone(), name.clone(), other.clone()));
                    }
                }
                [field] if *field == name => {}
                [field] => {
                    renamed.insert(name.clone(), field.to_string());
                }
                _ => bail!("{schema_name}.{name} matches several fields in the metamodel"),
            }
        }
        rename(schema, &renamed);
        report.corrected.extend(
            renamed
                .into_iter()
                .map(|(from, to)| (schema_name.clone(), from, to)),
        );
    }
    Ok(report)
}

/// The structure with the most fields of the schema, ignoring case.
fn choose<'a>(
    schema_name: &str,
    properties: &Map<String, Value>,
    candidates: Option<&'a Vec<Vec<String>>>,
) -> Result<Option<&'a Vec<String>>> {
    let overlap = |fields: &Vec<String>| {
        properties
            .keys()
            .filter(|name| fields.iter().any(|field| field.eq_ignore_ascii_case(name)))
            .count()
    };
    let mut ranked: Vec<_> = candidates
        .into_iter()
        .flatten()
        .map(|fields| (overlap(fields), fields))
        .collect();
    ranked.sort_by_key(|(overlap, _)| std::cmp::Reverse(*overlap));
    match ranked.as_slice() {
        [(first, _), (second, _), ..] if first == second => {
            bail!("{schema_name} matches several structures in the metamodel equally well")
        }
        [(_, fields), ..] => Ok(Some(fields)),
        [] => Ok(None),
    }
}

/// Renames properties everywhere a schema mentions them, and keeps their order.
fn rename(schema: &mut Value, renamed: &BTreeMap<String, String>) {
    if renamed.is_empty() {
        return;
    }
    if let Some(properties) = schema["properties"].as_object_mut() {
        *properties = std::mem::take(properties)
            .into_iter()
            .map(|(name, value)| (renamed.get(&name).cloned().unwrap_or(name), value))
            .collect();
    }
    if let Some(required) = schema.get_mut("required").and_then(Value::as_array_mut) {
        for name in required {
            replace(name, renamed);
        }
    }
    if let Some(name) = schema.pointer_mut("/discriminator/propertyName") {
        replace(name, renamed);
    }
}

fn replace(name: &mut Value, renamed: &BTreeMap<String, String>) {
    if let Some(new) = name.as_str().and_then(|name| renamed.get(name)) {
        *name = Value::String(new.clone());
    }
}

/// Calls `f` with every word that has an underscore in the descriptions below `value`.
fn words(value: &Value, f: &mut impl FnMut(&str)) {
    match value {
        Value::Object(map) => {
            for (key, value) in map {
                match value {
                    Value::String(text) if key == "description" => text
                        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                        .filter(|word| word.contains('_'))
                        .for_each(&mut *f),
                    _ => words(value, f),
                }
            }
        }
        Value::Array(values) => values.iter().for_each(|value| words(value, f)),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn structures() -> Structures {
        let fields = |names: &[&str]| json!({"fields": names.iter().map(|n| json!({"name": n})).collect::<Vec<_>>()});
        let component = json!({"info": {"packages": {"com.vmware.vcenter": {
            "structures": {"com.vmware.vcenter.vm_template.info": fields(&["guest_OS", "name"])},
            "services": {"com.vmware.vcenter.oidc": {"structures": {
                "com.vmware.vcenter.oidc.info": fields(&["client_id", "issuer_URL"]),
                "com.vmware.vcenter.oidc.old_info": fields(&["client_ID"]),
            }}},
        }}}});
        let mut structures = Structures::new();
        collect(&component, &mut structures).unwrap();
        structures
    }

    #[test]
    fn corrects_only_capitalization_of_matching_structures() {
        let mut spec = json!({"components": {"schemas": {
            "Vcenter.VmTemplate.Info": {
                "required": ["guest_os", "name"],
                "discriminator": {"propertyName": "guest_os"},
                "properties": {"name": {}, "guest_os": {"type": "string"}, "size": {}},
            },
            "Vcenter.Oidc.Info": {"properties": {"client_id": {}, "issuer_url": {}}},
            "Vcenter.Oidc.OldInfo": {"properties": {"client_id": {}}},
            "Vcenter.New": {"properties": {"guest_os": {}, "dns_names": {"description": "See server_DNS."}, "server_dns": {}}},
        }}});
        let report = patch(&mut spec, &structures()).unwrap();

        assert_eq!(
            spec.to_string(),
            json!({"components": {"schemas": {
                "Vcenter.VmTemplate.Info": {
                    "required": ["guest_OS", "name"],
                    "discriminator": {"propertyName": "guest_OS"},
                    "properties": {"name": {}, "guest_OS": {"type": "string"}, "size": {}},
                },
                "Vcenter.Oidc.Info": {"properties": {"client_id": {}, "issuer_URL": {}}},
                "Vcenter.Oidc.OldInfo": {"properties": {"client_ID": {}}},
                "Vcenter.New": {"properties": {"guest_os": {}, "dns_names": {"description": "See server_DNS."}, "server_dns": {}}},
            }}})
            .to_string()
        );
        let row = |a: &str, b: &str, c: &str| (a.to_string(), b.to_string(), c.to_string());
        assert_eq!(report.corrected.len(), 3);
        assert_eq!(report.unconfirmed, 4);
        assert_eq!(
            report.suspicious,
            [
                row("Vcenter.New", "guest_os", "guest_OS"),
                row("Vcenter.New", "server_dns", "server_DNS"),
            ]
        );

        // A corrected spec needs no more corrections
        let corrected = spec.clone();
        assert_eq!(patch(&mut spec, &structures()).unwrap().corrected, []);
        assert_eq!(spec, corrected);
    }

    #[test]
    fn structures_with_the_same_id_are_told_apart_by_their_fields() {
        let component = |a: &[&str], b: &[&str]| {
            let fields = |names: &[&str]| json!({"fields": names.iter().map(|n| json!({"name": n})).collect::<Vec<_>>()});
            json!({"info": {"packages": {"com.vmware.vcenter.deployment": {
                "structures": {"com.vmware.vcenter.deployment.info": fields(a)},
                "services": {"com.vmware.vcenter.deployment": {"structures": {
                    "com.vmware.vcenter.deployment.info": fields(b),
                }}},
            }}}})
        };
        let spec = || {
            json!({"components": {"schemas": {
                "Vcenter.Deployment.Info": {"properties": {"state": {}, "status": {}, "start_url": {}}},
            }}})
        };

        let mut structures = Structures::new();
        collect(
            &component(&["size", "cpu_count"], &["state", "status", "start_URL"]),
            &mut structures,
        )
        .unwrap();
        let mut patched = spec();
        let report = patch(&mut patched, &structures).unwrap();
        assert_eq!(report.corrected.len(), 1);
        assert!(
            patched
                .pointer("/components/schemas/Vcenter.Deployment.Info/properties/start_URL")
                .is_some()
        );

        let mut structures = Structures::new();
        collect(
            &component(&["state", "size"], &["status", "cpu"]),
            &mut structures,
        )
        .unwrap();
        assert!(patch(&mut spec(), &structures).is_err());
    }
}
