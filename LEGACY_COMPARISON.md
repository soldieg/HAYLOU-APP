# Legacy application comparison / Comparação do aplicativo antigo

Inspected executable: Haylou LS16.exe, 10,847,232 bytes, SHA-256 D14D99523C74E99FB107A563162DD05CDA4B368CCB5688E215278BDD469F353B, matching local build manifest. Related current source: haylou_ls16_rust_v12 0.12.0, desktop firmware panel and OTA helper. Source was modified after the EXE timestamp; an exact reproducible source-to-binary match was not established.

| Legacy capability | Universal v0.6.0 |
|---|---|
| Retirar arquivo / extract official OTA ZIP member | Implemented natively for exact B45 ZIP/BIN hashes |
| Export BLE diagnostic | Existing sanitized communication logs retained |
| Send official firmware | Legacy helper has identity/battery gates and OTA transfer implementation; not migrated to physical runtime pending recovery and hardware validation |
| Full installed flash dump | Not implemented in legacy panel; no validated method |
| Modified firmware flash | Legacy helper rejects ZIPs whose SHA-256 differs from the official preserved package |
| Firmware module metadata | Restored detailed eight-word metadata display and dedicated read-only refresh; not partition/flash evidence |
| Persistent collector/monitoring, workout, SpO2, media/weather, sedentary controls, notifications, watch-face editor | Identified in current related source; not migrated in this change; further per-function verification required |

The legacy firmware panel calls firmware_app.py extract/export/send. Its extract function reads the official ZIP, not the watch. The official archive is 941,008 bytes and its extracted member is 1,620,864 bytes. No proprietary binary or private capture is redistributed. Images are requested from manufacturer-hosted URLs found in the public GitHub catalog; they are not bundled. The application does not send personal identifiers to retrieve these static assets.

Binary string inspection of the exact executable also confirms firmware_app.py, Retirar arquivo and LS16_V1.0.0B45.zip. The current debug executable hashes differ, so the current source is related but not proven identical to the released binary.

The additional read-only legacy requests selected from response-window evidence: 3. Historical request/response evidence is not new runtime hardware validation.
