## Haylou Studio Universal 0.3.0

First public Windows x64 research release / Primeira versão pública experimental para Windows x64.

- Full project-authored Rust source, including 23 local crates and reproducible build scripts.
- Bluetooth LE advertisement discovery with a 37-entry model catalog, unknown-model detection, and GitHub device-support issue form.
- English and Brazilian Portuguese UI with system-language selection and a manual switch.
- LS16: virtual simulation and a narrowly scoped experimental physical reader for model, B45 firmware identity and battery.
- LS05 V001947 and LS11 4.21: offline firmware integrity and structural analysis; no physical read/write support.
- Firmware import tool and expected SHA-256 manifest. Firmware images and private captures are intentionally excluded.

**Download the ZIP** and extract its contents together. The standalone Studio EXE is also provided, but the LS16 physical reader requires its companion EXE.
**Baixe o ZIP** e extraia todos os arquivos juntos. O EXE principal também está disponível individualmente, mas a leitura física do LS16 depende do leitor auxiliar.

No full-device flash dump or firmware flashing is implemented in this public release. Name-based discovery is not proof of hardware identity. Do not share personal device addresses, credentials, health records, private logs, or proprietary firmware without permission.

Build and test information, limitations and contribution instructions are in the bilingual README.
