# Hello App

The site uses Web Bluetooth for device selection and transport. The Rust codec validates structured diagnostic responses, decodes LS16 B45 module metadata, and builds the clock-sync payload. Studio loads the same page and uses its Rust transport when served from the local bridge.

Rebuild the browser codec and copy it to the site:

```powershell
rustup target add wasm32-unknown-unknown
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path site/codec/Cargo.toml
Copy-Item site/codec/target/wasm32-unknown-unknown/release/haylou_site_codec.wasm site/haylou.wasm
```

GitHub Pages deploys the HTML and WebAssembly. The public diagnostics report includes probe outcomes and reviewed technical values. The official site can submit the reviewed report through the GitHub API with a fine-grained, repository-scoped token granting write access to Issues. The token is used only for that request. The GitHub issue form is also available. Studio publishes with its existing GitHub CLI authentication.

The LS16 diagnostic scan reads firmware version, module metadata and visible Bluetooth services. Other watches can use the standard Bluetooth Device Information and Battery services when available. The legacy OTA service can be inventoried in the current Bluetooth session. The scan has no validated read path for the installed flash or a transfer feature. Independent archive evidence is listed in the [OTA attribution matrix](../devices/OTA_ACQUISITION_MATRIX.json).
