# Legacy application comparison / Comparação do aplicativo antigo

## Exact executable / Executável exato

Inspected on 2026-12-02: Haylou LS16.exe, 13,431,808 bytes, SHA-256
587261B89C91051DB8D4288B154E5361F7334ED3AC82CDFA436610F53DB53899.
The local build manifest matches. The executable is byte-identical to the R07
Rust project target/debug/haylou_desktop.exe. The companion collector is
10,228,736 bytes, SHA-256
488CD573FDBA248BC87FEF33DBDC6E4BFAA0C9295BBEF57AA638157FBB84D942,
matching target/debug/haylou_ls16_rust_v12.exe. Source-to-binary reproducibility
beyond the matching build artifacts has not been established.
Earlier analysis examined a different 10,847,232-byte executable; do not use its
hash to identify this build.

| Feature in exact legacy source | Universal v0.6.1 |
| --- | --- |
| Persistent collector and reconnect supervisor | Pending migration; existing bounded single-session reader retained |
| Display, system, resource, sensor and alarm query groups | Restored as five focused read groups using existing allowlisted GETs |
| Settings and existing alarm changes | v0.5.0 controls retained; experimental except historical evidence for specified values |
| Workout start/stop, SpO2 measurement start/stop, live event monitor | Legacy implementation observed; new physical validation pending, not enabled in this increment |
| Activity history and TBWF/watch-face editor | Local legacy implementation; migration pending |
| Internal firmware module metadata | v0.6.0 eight-word display and focused refresh retained |
| Retirar arquivo (official OTA ZIP extraction) | v0.6.0 native hash-verified extraction retained |
| Export diagnostics | Sanitized communication ZIP retained |
| Send official firmware | Legacy Python helper has official-package validation, identity/battery gates, transfer and ACK protocol; not migrated to physical runtime pending backup/recovery validation |
| Send modified firmware | Legacy helper rejects any ZIP with a different SHA-256; not demonstrated |
| Installed flash dump | Neither legacy nor universal has a validated physical readback method |

The legacy firmware panel invokes OTA_LS16_PC/firmware_app.py extract/export/send.
The extract function uses Image.from_zip and writes the address plus image data
from the official archive (941,008 bytes; BIN 1,620,864 bytes).
Export explicitly labels output as Bluetooth diagnostics without flash reading.
The OTA helper implements sending the official image, not retrieving installed
flash; its Image.from_zip gate rejects a changed package. The local V11 USB
readiness inventory reported no programmer/bridge candidate and no memory read.
GATT service visibility does not prove flash access or permission to read it.
The new firmware check observes only the documented diagnostic and OTA service
properties in normal mode, with no transition to OTA and no arbitrary memory
commands. This is a capability observation, not an attempted dump.

## Validation / Validação

- Exact legacy desktop source tests: 16 passed, 2 ignored (physical/isolated tests).
- Legacy OTA helper tests: 12 passed (offline test transports).
- Universal v0.6.0 self-test and exact B45 ZIP/BIN hash audit passed.
- v0.6.1 adds pure tests for focused GET groups, OTA channel interpretation,
  39 reference-dossier mappings and exact model/firmware comparison.
- No physical flash read, firmware write or modified firmware installation
  occurred during this audit.

## Device references / Referências de dispositivos

39 recognized research entries map to existing GitHub dossiers. 32 have an
unambiguous model-specific official-app photo; 11 have documented screen
resolution in the retained source. The other entries display a dossier without
a fabricated photo or specification. Downloaded image dimensions and physical
display resolution are separate. Identity match does not prove hardware,
firmware compatibility, or flash access. Manufacturer-hosted images are not
bundled or redistributed. Reports exclude raw packets and personal identifiers.
