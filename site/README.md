# Hello App

The site uses Web Bluetooth for device selection and transport. The Rust codec validates structured diagnostic responses, decodes LS16 B45 module metadata, and builds the clock-sync payload. Studio loads the same page and uses its Rust transport when served from the local bridge.

Rebuild the browser codec and copy it to the site:

```powershell
rustup target add wasm32-unknown-unknown
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path site/codec/Cargo.toml
Copy-Item site/codec/target/wasm32-unknown-unknown/release/haylou_site_codec.wasm site/haylou.wasm
```

GitHub Pages deploys the HTML and WebAssembly. The public diagnostics report includes probe outcomes and reviewed technical values. **Publish issue** opens the prefilled GitHub form. The contributor reviews and submits it there.

Ordinary LS16 sync reads current battery, settings, alarms and the latest available measurement. Full diagnostics additionally read module metadata, product capabilities and visible Bluetooth services. Firmware-only diagnostics check module metadata and the OTA service without starting a transfer. Other watches can use the standard Bluetooth Device Information and Battery services when available. Installed flash extraction remains unavailable. Independent archive evidence is listed in the [OTA attribution matrix](../devices/OTA_ACQUISITION_MATRIX.json).
