# HAYLOU Solar

[← Device index / Índice de dispositivos](../README.md) · [Project README](../../README.md)

Research dossier / Dossiê de pesquisa — 2026-12-02

> Evidence policy / Política de evidências: information is collected from public internet sources and public project-authored evidence derived from authorized device observations, firmware analysis or local simulation. Each category is kept separate. No private captures, personal identifiers, health records, raw device dumps or manufacturer binaries are redistributed. A public link is not a redistribution license. No unverified command or inferred chip is presented as a confirmed capability.
>
> As informações vêm de fontes públicas da internet e evidências públicas do projeto derivadas de observações autorizadas, análise de firmware ou simulação local. Cada categoria é separada. Não são redistribuídos dados pessoais, capturas privadas, dumps brutos ou binários do fabricante. Link público não equivale a licença de redistribuição.

## Official app identification / Identificação no aplicativo oficial

Source / Fonte: Haylou Fun 4.0.8 (`com.yingsheng.hayloufun`), `assets/device_list.json`; [extracted catalog and provenance](../haylou-fun-catalog.json). The following are exact app records, not firmware project numbers or proof of physical compatibility. / Registros exatos do app, não números de projeto de firmware nem prova de compatibilidade física.

| App device name / Nome no app | Internal model / Modelo interno | Device code | Eigenvalue | Shape / Formato |
|---|---|---|---|---|
| HAYLOU Solar | `LS05` | `02_05` | `0534C` | CIRCLE |

<img src="https://ls-app-file.haylou.com/device/ls05.png" alt="HAYLOU Solar (LS05) — official app image" width="220" />

[Original manufacturer image — LS05](https://ls-app-file.haylou.com/device/ls05.png)

All linked assets above returned HTTP 200 and a PNG signature on 2026-12-02. Images remain hosted by Haylou, not redistributed as repository binary assets. / Todas as imagens referenciadas retornaram HTTP 200 e assinatura PNG em 02/12/2026. Permanecem hospedadas pela Haylou.


## Identification / Identificação

| Field / Campo | Value / Valor |
|---|---|
| Commercial name / Nome comercial | HAYLOU Solar |
| Model and aliases / Modelo e aliases | LS05 |
| FCC ID / Homologação | [2AMQ6-LS05](https://fccid.io/2AMQ6-LS05) |
| FCC action date (not launch) / Data FCC (não lançamento) | 2020-04-26 |
| Software identification / Identificação de software | RH192IBV003868 (reported); V001947 (project hash) |
| Evidence type / Tipo de evidência | Owner report + verified offline manifest / relato + manifesto offline |
| Board/platform / Placa/plataforma | RTL8762C in OTA header; RH192 platform / cabeçalho OTA; plataforma RH192 |
| Studio status / Estado Studio | Firmware archive + standard GATT / acervo + GATT padrão |

## Public specifications and observations / Especificações e observações públicas

**English:** Public reports distinguish RH192HA, IA, IB, M and S regional/platform variants. V001142, V001836 and V001947 OTA updates are documented; V003868 is a reported installed version, not a verified downloadable OTA. Historical dumps include V000854, V001160, V001947 and V003089. Custom watch faces are not firmware.

**Português (Brasil):** Relatos públicos distinguem variantes RH192HA, IA, IB, M e S. OTAs V001142, V001836 e V001947 documentadas; V003868 é versão instalada relatada, não OTA com download confirmado. Dumps históricos incluem V000854, V001160, V001947 e V003089. Mostradores não são firmware.

## Firmware and protocol / Firmware e protocolo

See project evidence below / Consulte evidências do projeto abaixo.

## Firmware evidence / Evidências de firmware

[Public manifest](../../program/studio/evidence/universal_firmware_manifest.json) records `V001947.bin` (original input `1610954814_9204.bin`), 302784 bytes, SHA-256 `8ee6a56f99ea1c005cebf39da92f4d0870b488130213665422e2743f83cddf83`.
[Structural analysis](../../program/studio/evidence/STRUCTURAL_ANALYSIS_R02.json) also records `1594435107_8146.bin` (236600 bytes, SHA-256 `cae4b864eb773539f5394287c170e429c24fcc00ae5ab44113a6eaca7f7b0f2d`), RTL8762C header and candidate Realtek application-patch metadata. Historical URL: [V001142 OTA](https://update.ute-tech.com.cn/ble/b5f657fe23dbd12aa96abe70932618c0/RH192IA/1594435107_8146.bin) (not re-downloaded in this catalog update).
Reported variants: `RH192HAV001836`, `RH192IAV001947`, `RH192IBV003006`, `RH192MV003089`, `RH192SV003264`, `RH192IBV003868`. Keep variant/language identity separate. See [community index](https://4pda.to/forum/index.php?showtopic=1017719).
PT-BR: O manifesto público registra os hashes da amostra analisada, não redistribui binários. O cabeçalho RTL8762C não demonstra identidade de todo relógio da família. OTA não é dump completo da flash. Sem leitor físico, gravação ou restauração confirmada no Studio.

## Photographs and certification / Fotos e homologação

[Open FCC exhibits / Abrir documentos FCC](https://fccid.io/2AMQ6-LS05). Select Internal Photos, External Photos, label and user manual for the exact model. The FCC index and textual records were cross-referenced; individual photo pages and component markings have not all been inspected visually. For shared filings or variants, confirm model on the exhibit before using the photos. / Selecione fotos internas, externas, etiqueta e manual do modelo exato. O índice e os textos foram cruzados; páginas e marcações dos componentes ainda não foram todas conferidas visualmente. Para registros compartilhados/variantes, conferir o modelo do documento.

## Public FCC exhibits / Documentos públicos FCC

Source / Fonte: [2AMQ6-LS05 — complete FCC exhibit index](https://fccid.io/2AMQ6-LS05#exhibits). Only publicly listed technical exhibits are reproduced as references; a file listing is not a visual inspection. / Apenas documentos técnicos públicos são referenciados; listar o arquivo não equivale a inspecionar sua imagem.

| Exhibit name / Documento | Type / Tipo | Available / Disponível | Size / Tamanho |
|---|---|---|---|
| UM | Users Manual | 2020-04-26 | PDF 1.3 MB |
| INT | Internal Photos | 2020-04-26 | PDF 570.6 KB |
| EXT | External Photos | 2020-04-26 | PDF 511.5 KB |
| LABEL | ID Label/Location Info | 2020-04-26 | PDF 410.3 KB |
| SETUP | Test Setup Photos | 2020-04-26 | PDF 240.1 KB |
| DTS REP | Test Report | 2020-04-26 | PDF 4.3 MB |
| RF EXPO INFO | RF Exposure Info | 2020-04-26 | PDF 235.9 KB |

Direct photo exhibits / Fotos diretas: [Internal 4701427](https://fccid.io/2AMQ6-LS05/Internal-Photos/INT-4701427) · [External 4701426](https://fccid.io/2AMQ6-LS05/External-Photos/EXT-4701426).

The FCC test-software field, if present, describes the test sample and is not necessarily a retail OTA filename. Confidential schematics and unverified markings are not included. / O software de ensaio, quando informado, descreve a amostra; não equivale necessariamente ao nome da OTA comercial. Esquemas confidenciais e marcações não verificadas não são incluídos.

### FCC test-sample hardware and software / Hardware e software da amostra FCC

[Report for 2AMQ6-LS05](https://fcc.report/FCC-ID/2AMQ6-LS05/4701484.pdf) explicitly lists:

| Field / Campo | Recorded value / Valor registrado |
|---|---|
| Hardware version | `V1.0` |
| Software version | `V1.0` |

Generic FCC test version; RTL8762C identified independently in firmware analysis. / Versão genérica FCC; RTL8762C identificado independentemente na análise de firmware.

### Visually inspected internal photographs / Fotos internas conferidas visualmente

[Original exhibit 4701427, all 3 pages](https://fccid.io/2AMQ6-LS05/Internal-Photos/INT-4701427) (FCC sample explicitly marked Haylou-LS05). Page 1 shows the separated circular case/display assembly, circular PCB and pouch battery; page 2 shows the battery and populated PCB; page 3 shows PCB reverse and the antenna annotated ANT. Exact IC markings are not legible at the reviewed resolution; no component number is inferred from the photos. / Página 1 mostra caixa/tela circular, placa e bateria separadas; página 2 mostra bateria e placa populada; página 3 mostra verso e antena marcada ANT. Marcações exatas dos CIs não são legíveis na resolução conferida.

## Product identity audit / Auditoria de identidade do produto

**Confirmed smartwatch / Smartwatch confirmado:** Solar LS05. Evidence / Evidência: [manual, report or manufacturer product page](https://fcc.report/FCC-ID/2AMQ6-LS05/4701484.pdf) · [exact FCC filing](https://fccid.io/2AMQ6-LS05). This verifies product category and association, not every photo pixel or hardware revision. / Confirma categoria e associação, não cada pixel da foto ou revisão de hardware.

## Sources / Fontes

- [FCC dossier — manual, internal/external photos, label and test exhibits / dossiê FCC](https://fccid.io/2AMQ6-LS05)
- [Owner firmware discussion](https://4pda.to/forum/index.php?showtopic=988205)
- [Firmware attachments](https://4pda.to/forum/index.php?showtopic=988205&st=2380)
- [OTA archive discussion](https://4pda.to/forum/index.php?showtopic=988205&st=2080)
- [FCC internal photographs](https://fccid.io/2AMQ6-LS05/Internal-Photos/INT-4701427)
- [XDA](https://xdaforums.com/t/xiaomi-haylou-solar-aka-ls05.4130041/)
- [Studio discovery catalog / catálogo do Studio](../../program/studio/src/discovery.rs)
- [Public supported-device reference / referência pública](https://github.com/tibor-borsos-developments/hello-haylou)
