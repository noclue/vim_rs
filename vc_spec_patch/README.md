# vc_spec_patch

The published vSphere Automation OpenAPI spec writes all field names in lower case. vCenter doesn't: it sends `guest_OS`, where the spec says `guest_os`. This tool corrects the spec with the names a vCenter reports about itself. Delete it when a newly published spec needs no corrections.

## Dump the metamodel

```sh
cargo run -- dump vc.example.com metamodel-8.0.3
```

This saves the description a vCenter gives of its own Automation API: one `<component>.json` per API component, exactly as the server sent it. The directory must not exist. Put the vCenter version in its name.

vCenter serves its metamodel without a login, so no credentials are needed. The tool accepts any TLS certificate. It only reads, and the dump has no inventory or host names.

## Patch the spec

```sh
cargo run -- patch ../vc_auto_build/data/vcenter.json metamodel-8.0.3
```

This corrects `vcenter.json` in place. `vcenter.yaml` beside it stays as published. Regenerate the bindings with `vc_auto_build` afterwards. Patching again, also with a dump of another version, is safe.

The tool changes only the capitalization of schema properties, and only where the metamodel has the same structure with the same field. It doesn't change operation parameters: in the metamodel of vCenter 8, none has capitals, except in path placeholders, which aren't sent.

It prints every correction, and lists as suspicious the fields it can't confirm whose name has capitals somewhere else. Use a dump of the same version as the spec to confirm those.
