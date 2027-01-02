---
type: Fact
title: Where the game reads object UUIDs and how module IDs differ
description: "The EE server reads an area's UUID from the GIT, ignores sounds, and rejects noncanonical or duplicate object IDs."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2027-01-02T10:54:20Z }
touches: ["crates/mg-module/src/uuids.rs:valid", "crates/mg-corpus-tests/tests/engine_ee_fields.rs:the_engine_reads_the_ee_fields_aurora_has_none_for", "crates/mg-ui/src/blueprint/uuid.rs:uuid"]
asks:
  - "How does NWN:EE load an area's or a blueprint's UUID?"
  - Does GetObjectByUUID find the module using Mod_UUID?
  - Should a copied object or a new instance inherit a UUID?
fingerprint: v3-92f1b25a497ee460.7422201669c7e90b.c1fafda2444f6c39.619b8b2e7a2f44f5
created: 2027-01-02
author: august
---
The private EE server fixture in crates/mg-corpus-tests/tests/engine_ee_fields.rs assigns distinct IDs and checks GetObjectUUID and GetObjectByUUID after load. Use a CExoString named UUID on each creature, door, encounter, item, placeable, store, trigger or waypoint. Use the GIT root for an area, even though its Advanced page edits the ARE too. A sound and GetModule() return an empty string. Module properties expose the separate Mod_UUID in module.ifo for NWSync. The editor and CLI reuse it when publishing with the module.

The server rejected uppercase, braces, missing dashes and collisions on January 2, 2027. Store lowercase ASCII in 8-4-4-4-12 form. It accepted the nil UUID and values outside v4. Generate v4 with mg_module::nwsync::new_uuid. A first scripted placeable, waypoint, item or store kept its blueprint's ID, a second got a different ID, and a scripted creature already had a different ID on first creation. In the same module, JsonToObject of TemplateToJson kept the template UUID for all eight kinds, including that same creature (supply valid Geometry for an encounter or trigger). Equipped and held items kept their IDs too. Assign on the placed object for reliable lookup. New editor copies should have no fixed identity, including copies of inventory contents. Retain identity on a move or update of an existing instance.
