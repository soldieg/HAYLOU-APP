# HAYLOU RS4 Plus

[← Device index / Índice de dispositivos](../README.md) · [Project README](../../README.md)

Research dossier / Dossiê de pesquisa — 2026-12-02

> Evidence policy / Política de evidências: information is collected from public internet sources and public project-authored evidence derived from authorized device observations, firmware analysis or local simulation. Each category is kept separate. No private captures, personal identifiers, health records, raw device dumps or manufacturer binaries are redistributed. A public link is not a redistribution license. No unverified command or inferred chip is presented as a confirmed capability.
>
> As informações vêm de fontes públicas da internet e evidências públicas do projeto derivadas de observações autorizadas, análise de firmware ou simulação local. Cada categoria é separada. Não são redistribuídos dados pessoais, capturas privadas, dumps brutos ou binários do fabricante. Link público não equivale a licença de redistribuição.

## Official app identification / Identificação no aplicativo oficial

Source / Fonte: Haylou Fun 4.0.8 (`com.yingsheng.hayloufun`), `assets/device_list.json`; [extracted catalog and provenance](../haylou-fun-catalog.json). The following are exact app records, not firmware project numbers or proof of physical compatibility. / Registros exatos do app, não números de projeto de firmware nem prova de compatibilidade física.

| App device name / Nome no app | Internal model / Modelo interno | Device code | Eigenvalue | Shape / Formato |
|---|---|---|---|---|
| HAYLOU RS4 Plus | `LS11` | `02_12` | `0534C` | SQUARE |

- LS11: [generic app icon](https://ls-app-file.haylou.com/device/ic_watch.png); no model-specific product photo is claimed. / Ícone genérico, não foto do modelo.

All linked assets above returned HTTP 200 and a PNG signature on 2026-12-02. Images remain hosted by Haylou, not redistributed as repository binary assets. / Todas as imagens referenciadas retornaram HTTP 200 e assinatura PNG em 02/12/2026. Permanecem hospedadas pela Haylou.


## Identification / Identificação

| Field / Campo | Value / Valor |
|---|---|
| Commercial name / Nome comercial | HAYLOU RS4 Plus |
| Model and aliases / Modelo e aliases | LS11 / LS11001 |
| FCC ID / Homologação | [2AMQ6-LS11](https://fccid.io/2AMQ6-LS11) |
| FCC action date (not launch) / Data FCC (não lançamento) | 2021-10-14 |
| Software identification / Identificação de software | V22.07.001.1.1.1.4.21 (project); V22.07.006.1.1.1.5.5 (reported variant) |
| Evidence type / Tipo de evidência | Verified offline manifest + forum / manifesto offline + fórum |
| Board/platform / Placa/plataforma | SiFli HCPU compression metadata; exact chip marking unverified / metadados de compressão; chip exato não confirmado |
| Studio status / Estado Studio | Firmware archive + standard GATT / acervo + GATT padrão |

## Public specifications and observations / Especificações e observações públicas

**English:** Firmware packages 3.46, 3.55, 4.14 and 4.21 were structurally analyzed in the project; the forum additionally reports 4.28 and a separate 5.5 variant. 4.21 is the offline sample used by Studio. Do not infer cross-variant compatibility.

**Português (Brasil):** Pacotes 3.46, 3.55, 4.14 e 4.21 foram analisados estruturalmente no projeto; o fórum também registra 4.28 e variante 5.5. A amostra offline do Studio é 4.21. Não presumir compatibilidade entre variantes.

## Firmware and protocol / Firmware e protocolo

See project evidence below / Consulte evidências do projeto abaixo.

## Firmware evidence / Evidências de firmware

[Public manifest](../../program/studio/evidence/universal_firmware_manifest.json) records `V22.07.001.1.1.1.4.21_5_1_code_res_font.zip` (normalized `V4.21.zip`), 25563931 bytes, SHA-256 `8081273bcf7dad56774c673a73ea8b8742aeb5f60b71d8ff0ed5696287b2b804`.

| Component | Bytes | SHA-256 |
|---|---:|---|
| ctrl_packet.bin | 1127 | 850a9e522a29682eb493674a6a0d5a3305b62392936ffe0f4449e2f50bdea264 |
| outcom_app.bin | 1334672 | 034675dd4a0a33b4dfedb03ac413acb13ace8bb25fcd37b4dc8566fccef05983 |
| outfont.bin | 6681380 | 414bffc21cc9a5f9810f4928f4fb94c7ca63efbea98cc95c98a8966b44ab2f45 |
| outres.bin | 20445044 | be36a6e1be5eae0151e3e1f05fce5f516b521c2835270c3587e431bc034339bc |

[Compression diagnostics](../../program/studio/evidence/LS11_COMPRESSION_DIAGNOSTICS_R02.json) identify four archives: `V22.07.001.1.1.1.3.46_4_1_code_res_font.zip`, `V22.07.001.1.1.1.3.55_code_res_font_ota.zip`, `V22.07.001.1.1.1.4.14_5_1_code_res_font.zip`, `V22.07.001.1.1.1.4.21_5_1_code_res_font.zip`. HCPU metadata for 4.21 declares 2112528 output bytes and 10240-byte chunks; bounded zlib fails validation. Historical [3.46 vendor URL](https://ls-app-file.haylou.com/firmwares/V22.07.001.1.1.1.3.46_4_1_code_res_font.zip) not re-downloaded; forum 4.28 and 5.5 variant remain unverified packages.
PT-BR: A estrutura ZIP, componentes, hashes e metadados SiFli HCPU são evidências de análise offline. Descompactação integral, protocolo físico, chip exato e backup completo seguem pendentes. Não há gravação, leitor físico ou garantia de recuperação.

## Photographs and certification / Fotos e homologação

[Open FCC exhibits / Abrir documentos FCC](https://fccid.io/2AMQ6-LS11). Select Internal Photos, External Photos, label and user manual for the exact model. The FCC index and textual records were cross-referenced; individual photo pages and component markings have not all been inspected visually. For shared filings or variants, confirm model on the exhibit before using the photos. / Selecione fotos internas, externas, etiqueta e manual do modelo exato. O índice e os textos foram cruzados; páginas e marcações dos componentes ainda não foram todas conferidas visualmente. Para registros compartilhados/variantes, conferir o modelo do documento.

## Public FCC exhibits / Documentos públicos FCC

Source / Fonte: [2AMQ6-LS11 — complete FCC exhibit index](https://fccid.io/2AMQ6-LS11#exhibits). Only publicly listed technical exhibits are reproduced as references; a file listing is not a visual inspection. / Apenas documentos técnicos públicos são referenciados; listar o arquivo não equivale a inspecionar sua imagem.

| Exhibit name / Documento | Type / Tipo | Available / Disponível | Size / Tamanho |
|---|---|---|---|
| USERS MANUAL | Users Manual | 2021-10-14 | PDF 2.6 MB |
| INTERNAL PHOTO | Internal Photos | 2021-10-14 | PDF 905.8 KB |
| EXTERNAL PHOTO | External Photos | 2021-10-14 | PDF 526.7 KB |
| LABEL | ID Label/Location Info | 2021-10-14 | PDF 44.3 KB |
| SETUP PHOTO | Test Setup Photos | 2021-10-14 | PDF 301.9 KB |
| DTS BLE REPORT 1 | Test Report | 2021-10-14 | PDF 5.2 MB |
| DTS BLE REPORT 2 | Test Report | 2021-10-14 | PDF 4.1 MB |
| DTS BLE REPORT 3 | Test Report | 2021-10-14 | PDF 5.5 MB |
| RF REPOSURE LETTER | RF Exposure Info | 2021-10-14 | PDF 133.8 KB |

Direct photo exhibits / Fotos diretas: [Internal 5491425](https://fccid.io/2AMQ6LS11/Internal-Photos/INTERNAL-PHOTO-5491425) · [External 5491424](https://fccid.io/2AMQ6LS11/External-Photos/EXTERNAL-PHOTO-5491424).

The FCC test-software field, if present, describes the test sample and is not necessarily a retail OTA filename. Confidential schematics and unverified markings are not included. / O software de ensaio, quando informado, descreve a amostra; não equivale necessariamente ao nome da OTA comercial. Esquemas confidenciais e marcações não verificadas não são incluídos.

## Product identity audit / Auditoria de identidade do produto

**Confirmed smartwatch / Smartwatch confirmado:** RS4 Plus. Evidence / Evidência: [manual or original report](https://fccid.io/2AMQ6LS11/User-Manual/USERS-MANUAL-5491431) · [exact FCC filing](https://fccid.io/2AMQ6-LS11). This verifies product category and association, not every image pixel or hardware revision. / Confirma categoria e associação, não cada pixel da foto ou revisão de hardware.

## Sources / Fontes

- [FCC dossier — manual, internal/external photos, label and test exhibits / dossiê FCC](https://fccid.io/2AMQ6-LS11)
- [4PDA firmware archive](https://4pda.to/forum/index.php?showtopic=1045780)
- [Historical archives](https://4pda.to/forum/index.php?showtopic=1045780&st=3520)
- [4.28 report](https://4pda.to/forum/index.php?showtopic=1045780&st=5460)
- [FCC internal photographs](https://fccid.io/2AMQ6-LS11/Internal-Photos/INTERNAL-PHOTO-5491425)
- [Studio discovery catalog / catálogo do Studio](../../program/studio/src/discovery.rs)
- [Public supported-device reference / referência pública](https://github.com/tibor-borsos-developments/hello-haylou)
