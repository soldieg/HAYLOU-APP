# Haylou Studio Universal

Independent Rust desktop tool for discovering Haylou smartwatches, inspecting firmware, and experimenting with documented and reverse-engineered device protocols.

[Download for Windows / Baixar para Windows](https://github.com/soldieg/HAYLOU-APP/releases/latest) · [Report a device / Solicitar suporte](https://github.com/soldieg/HAYLOU-APP/issues/new?template=device-support.yml)

## English

All source code and build scripts are located in [program/](program/). The repository root contains documentation, license and GitHub configuration.

### Features
- Bluetooth LE discovery and model recognition using a 37-entry catalog (including catalog/certification candidates).
- Clearly distinguishes experimental physical support, offline firmware analysis, recognized unsupported models, and unknown Haylou advertisements.
- English / Brazilian Portuguese interface, selected from the system locale with a manual language switch.
- LS16 Solar Plus / RT3: experimental, explicitly selected, exclusive read-only session for model, B45 firmware identity and battery; validated local capture import.
- LS16 virtual smartwatch: synthetic display, power profiles, temporary access, settings, protocol GETs, events, fault injection, local snapshots, historical replay and offline laboratories.
- LS05 Solar V001947: verified OTA structure, headers, SHA-256, entropy, strings, and Realtek application-patch metadata.
- LS11 RS4 Plus 4.21: verified ZIP components, SiFli HCPU compression metadata and resource comparison; decompression and physical protocol are still unresolved.
- Contribution form for models not yet supported. Nothing is uploaded automatically.

### Compatibility
| Device | Code | Firmware | Support |
| --- | --- | --- | --- |
| Solar Plus / RT3 | LS16 | B45 | Virtual model and experimental physical reader (model LS16002, exact validated firmware only) |
| Solar | LS05 | V001947 | Offline firmware analysis |
| RS4 Plus | LS11 | 4.21 | Offline firmware analysis |
| Other Haylou watches | Other / unknown | Not determined | Advertisement discovery and support requests only |

This is a research preview, not an official Haylou product. Discovery relies on advertised names, which are not authenticated. Devices without identifying advertisements may not be recognized. The new public reader and discovery have not been validated on every physical model. No firmware flashing, complete physical flash dump, recovery guarantee, clinical measurements, or automatic control of unsupported watches is provided.

### Run
Download the Windows x64 ZIP from Releases, extract everything together, then run `haylou-studio-universal.exe`. Keep `ls16-strict-reader.exe` next to it. Click **Scan for devices**. For LS16, select the correct watch and confirm ownership and exclusive access before starting a read. Other watches remain discovery/offline-only.

Firmware images and personal captures are intentionally not bundled. For offline inspection obtain the original matching firmware from a legitimate source, then use the import instructions below. Source is provided for all 23 local Rust crates used by the application; Cargo resolves third-party libraries from their own published packages and licenses.

### Build and tests (Windows x64)
Install stable Rust and the MSVC C++ build tools. In PowerShell, from the repository root:

```powershell
.\program\scripts\build-release.ps1
```

The script builds the reader, computes its SHA-256 for the Studio, runs public tests, and produces a self-tested release in `dist\Haylou-Studio-Universal`. Use `-Offline` if the Cargo dependencies are already cached. Tests needing original device firmware or the developer's private capture are marked ignored by default; they are not claimed to run in a fresh checkout. Low-level diagnostics and imported raw protocol data may remain in their original language.

### Firmware import (optional)

The known expected files and SHA-256 values are in [the manifest](program/studio/evidence/universal_firmware_manifest.json). Place the two locally acquired packages in a local directory, then:

```powershell
.\program\scripts\import-firmware.ps1 -SolarBin "C:\path\1610954814_9204.bin" -RS4PlusZip "C:\path\V22.07.001.1.1.1.4.21_5_1_code_res_font.zip" -Destination ".\dist\Haylou-Studio-Universal\firmware_samples"
```

When using the extracted release instead of the source checkout, run scripts/import-firmware.ps1 from the release folder and use firmware_samples as the destination.

The import script validates original package hashes, creates the expected subfolders and extracts only the four expected LS11 components. For source-based firmware tests use `program\studio\firmware_samples` as the destination and run the ignored firmware tests. For other models submit a support request with the model, firmware version, and a public legitimate source or a file you have permission to redistribute. **Never post private full-device dumps, MAC addresses, serial numbers, tokens, account data or health records.** Remove personal details from screenshots and logs.

## Português (Brasil)

Todo o código-fonte e os scripts de compilação estão em [program/](program/). A raiz contém documentação, licença e configurações do GitHub.

Ferramenta de pesquisa independente para localizar smartwatches Haylou por Bluetooth LE, analisar firmware e estudar protocolos. O programa seleciona português ou inglês pela configuração do sistema; o idioma pode ser alterado na interface.

### Funcionalidades
- Detecção e identificação por anúncios Bluetooth LE de modelos em um catálogo de 37 entradas, incluindo candidatos de catálogo/certificação.
- Diferencia dispositivo com leitor experimental, análise offline, modelo sem suporte e Haylou desconhecido.
- Solar Plus / RT3 (LS16, B45): leitura experimental de modelo, firmware e bateria, com seleção explícita, confirmação de propriedade e sessão exclusiva; importação local de captura.
- Simulação virtual do LS16: tela, energia, acesso temporário, configurações, consultas de protocolo, eventos, falhas, snapshots, replay e laboratórios offline.
- Solar LS05 V001947: inspeção de cabeçalhos, SHA-256, entropia, strings e estrutura OTA Realtek.
- RS4 Plus LS11 4.21: inspeção dos componentes ZIP, metadados SiFli HCPU e comparação de recursos; descompactação e protocolo físico ainda não resolvidos.
- Solicitação de suporte no GitHub Issues para dispositivos ainda não aceitos.

### Compatibilidade
| Modelo | Código | Firmware | Estado |
| --- | --- | --- | --- |
| Solar Plus / RT3 | LS16 | B45 | Simulação e leitor físico experimental (LS16002, firmware validado exato) |
| Solar | LS05 | V001947 | Análise offline |
| RS4 Plus | LS11 | 4.21 | Análise offline |
| Outros Haylou | Outros / desconhecido | Não identificado | Detecção e solicitação de suporte |

Esta é uma versão experimental, não oficial da Haylou. A identificação por nome anunciado não autentica o relógio. Dispositivos sem anúncio identificável podem não aparecer. A nova versão pública não foi validada fisicamente em todos os modelos. Não há gravação de firmware, dump integral validado, recuperação garantida, medição clínica ou controle automático de modelos sem suporte.

### Instalação e compilação
Baixe o ZIP Windows x64 na página Releases, extraia todos os arquivos e execute `haylou-studio-universal.exe`. Mantenha o leitor auxiliar na mesma pasta. Clique em **Buscar dispositivos**. Selecione seu LS16 e confirme a propriedade/exclusividade para leitura.

Para compilar, instale Rust e as ferramentas C++ MSVC e execute `.\program\scripts\build-release.ps1` no PowerShell. O script compila o leitor, calcula seu SHA-256, compila e testa o Studio e gera o pacote em `dist\Haylou-Studio-Universal`. A opção `-Offline` utiliza dependências já armazenadas. O código Rust dos 23 módulos locais está incluído. Testes que dependem de firmware original ou captura privada estão marcados como ignorados por padrão. Alguns diagnósticos técnicos e dados brutos podem permanecer no idioma original.

Os firmwares não são redistribuídos no repositório ou no pacote. Use o script de importação mostrado acima com os arquivos originais e o manifesto de hashes. Para contribuir com modelos pendentes, abra uma issue. Envie apenas arquivos cuja redistribuição seja autorizada. Não publique endereços MAC, números de série, credenciais, capturas privadas, dados de saúde ou dumps integrais sem revisão.

## License / Licença

MIT for the project-authored source code. Third-party libraries retain their own licenses; manufacturer firmware, product names and other third-party materials are not relicensed or redistributed here. Independent project, not affiliated with Haylou.
