# HAYLOU Solar Plus RT3

[← Device index / Índice de dispositivos](../README.md) · [Project README](../../README.md)

Research dossier / Dossiê de pesquisa — 2026-12-02

> Evidence policy / Política de evidências: information is collected from public internet sources and public project-authored evidence derived from authorized device observations, firmware analysis or local simulation. Each category is kept separate. No private captures, personal identifiers, health records, raw device dumps or manufacturer binaries are redistributed. A public link is not a redistribution license. No unverified command or inferred chip is presented as a confirmed capability.
>
> As informações vêm de fontes públicas da internet e evidências públicas do projeto derivadas de observações autorizadas, análise de firmware ou simulação local. Cada categoria é separada. Não são redistribuídos dados pessoais, capturas privadas, dumps brutos ou binários do fabricante. Link público não equivale a licença de redistribuição.

## Official app identification / Identificação no aplicativo oficial

Source / Fonte: Haylou Fun 4.0.8 (`com.yingsheng.hayloufun`), `assets/device_list.json`; [extracted catalog and provenance](../haylou-fun-catalog.json). The following are exact app records, not firmware project numbers or proof of physical compatibility. / Registros exatos do app, não números de projeto de firmware nem prova de compatibilidade física.

| App device name / Nome no app | Internal model / Modelo interno | Device code | Eigenvalue | Shape / Formato |
|---|---|---|---|---|
| HAYLOU Solar Plus | `LS16` | `02_89` | `0534C` | CIRCLE |

<img src="https://ls-app-file.haylou.com/device/LS16_1168px.png" alt="HAYLOU Solar Plus (LS16) — official app image" width="220" />

[Original manufacturer image — LS16](https://ls-app-file.haylou.com/device/LS16_1168px.png) · [Second official image](https://ls-app-file.haylou.com/device/LS16.png)

All linked assets above returned HTTP 200 and a PNG signature on 2026-12-02. Images remain hosted by Haylou, not redistributed as repository binary assets. / Todas as imagens referenciadas retornaram HTTP 200 e assinatura PNG em 02/12/2026. Permanecem hospedadas pela Haylou.


## Identification / Identificação

| Field / Campo | Value / Valor |
|---|---|
| Commercial name / Nome comercial | HAYLOU Solar Plus RT3 |
| Model and aliases / Modelo e aliases | LS16 / LS16002 |
| FCC ID / Homologação | [2AMQ6-LS16](https://fccid.io/2AMQ6-LS16) |
| FCC action date (not launch) / Data FCC (não lançamento) | 2022-09-07 |
| Software identification / Identificação de software | V1.0.0R0.8T0.9H0.0B45 |
| Evidence type / Tipo de evidência | Project reader / leitor do projeto |
| Board/platform / Placa/plataforma | FCC sample PCB HR02_MB_V1.2; Realtek RTL87x3E SDK family correlation / correlação com família SDK RTL87x3E; exact SoC marking not confirmed / marcação exata não confirmada |
| Factory in report / Fábrica no relatório | Dongguan Zhengrong Electronic Co., Ltd. (FCC test sample / amostra) |
| Studio status / Estado Studio | Experimental vendor read / leitura proprietária experimental |

## Public specifications and observations / Especificações e observações públicas

**English:** Manufacturer/distributor describes a 1.43-inch 466×466 AMOLED touch display, Bluetooth 5.2, 280 mAh battery, IP68, heart rate and SpO₂, steps, sleep, stress, sports, notifications, calls and alarms. Haylou Fun is the companion app. FCC report does not provide an exact software version. The physical reader's exact B45 string is not a proof of latest OTA.

**Português (Brasil):** Fabricante/distribuidor informa AMOLED touch de 1,43″, 466×466, Bluetooth 5.2, bateria de 280 mAh, IP68, frequência cardíaca e SpO₂, passos, sono, estresse, esportes, notificações, chamadas e alarmes. Aplicativo Haylou Fun. A FCC não informa a versão exata de software. A string B45 do leitor não comprova a OTA mais recente.

## Firmware and protocol / Firmware e protocolo

See project evidence below / Consulte evidências do projeto abaixo.

## Project evidence / Evidências do projeto

- Exact model `LS16002`, exact firmware `V1.0.0R0.8T0.9H0.0B45`; see [strict reader](../../program/strict_reader_ble002_r03/src/lib.rs). Historical B38 (`V1.0.0R0.8T0.3H0.0B38`) and B43 reports in 4PDA require independent matching to hardware/region. B45 is the known target, not a claim about latest vendor release.
- Historical strict reader: explicitly select target and confirm ownership/exclusive access, query model/firmware/battery (three GETs), disconnect. Historical v0.4.0 extended the gated read plan to 29 historically observed vendor GETs plus battery reread; expanded session is not yet physically validated. [Live plan](../../program/studio/evidence/LIVE_READ_PLAN_V040.json) records 53 historical communication records examined, zero physical firmware dumps. [Live implementation](../../program/studio/src/live.rs). No physical SET, OTA, persistent connection or automatic control. ACK UUID `00008002-0000-1000-8000-00805f9b34fb` is defined in the reader.
- Historical extended GET parser documents device information, face styles, contact count, language, indicators, sedentary schedule, reminder counts, binding, social mask, raise-to-wake and AOD. Language list remains opaque, several fields partial, empty responses are not zero or success. Personal values are not included. See [extended parser](../../program/protocol_extended_core_v4/src/lib.rs).
- Historical REV72 fixture metadata: 8 SDK-named words, not evidence of installed partitions, semantic versions or a live physical inventory. See [inventory parser](../../program/studio/src/inventory.rs).
- Static firmware/SDK comparison REV80 and REV81 uses recorded SHA-256 `30c94c2172c9e63a7c8b0dcf4c6f1fc3d2025e2cf128c450a10dc7637bd2da1c` and RTL87x3E SDK sources; display/pad, clock, flash and power paths were studied. Exact part marking and full original flash recovery remain unknown. [REV80](../../program/studio/evidence/rev80_power_map.json) · [REV81](../../program/studio/evidence/rev81_contract.json).
- [REV78/79 contract](../../program/studio/evidence/rev78_79_contract.json): 50 static/mock cases, 25 state pairs, 13 accepted, 12 blocked, 8 off/sleep path classifications, 3 wake paths, 2 unclassified; **0 verified physical effects**. Numeric states are not proven physical display states.
- [Virtual device](../../program/device_model/src/lib.rs), [digital twin](../../program/digital_twin/src/lib.rs), [power lab](../../program/power_lab_h012/src/lib.rs), [history contracts](../../program/history_contracts_h010/src/lib.rs) and [configuration transactions](../../program/config_transactions_h009/src/lib.rs) are local research/simulation, not proven hardware functions.

**PT-BR:** O leitor estrito histórico executava três GETs; a v0.4.0 usa plano ampliado de 29 GETs historicamente observados e releitura da bateria, após validar canal GATT/modelo/B45, ainda sem teste físico ampliado. A interface atual não expõe simulação. O protocolo estendido documenta metadados, mostradores, contagem de contatos, idioma, indicadores, sedentarismo, lembretes, vínculo, máscara social, gesto de despertar e AOD, com campos parciais/opacos. A pesquisa estática e a simulação de tela/energia não comprovam controle físico de brilho, desligamento de tela, recuperação, bootloader ou gravação. Os oito campos de metadados não demonstram partições instaladas. O arquivo original de flash e a restauração integral permanecem não validados. Consulte os links de código e evidências acima.

### Open questions / Pendências
Exact SoC/flash/display/touch/sensors markings; original complete flash backup with verified readback and provenance; exact latest OTA package; independent visual review of FCC photo pages; unresolved GET semantics; physical validation of screen/power behavior. / Marcações exatas dos componentes; backup integral da flash com leitura verificada; OTA mais recente; revisão visual FCC; semântica GET e validação física de tela/energia.

## Photographs and certification / Fotos e homologação

[Open FCC exhibits / Abrir documentos FCC](https://fccid.io/2AMQ6-LS16). Select Internal Photos, External Photos, label and user manual for the exact model. The FCC index and textual records were cross-referenced; individual photo pages and component markings have not all been inspected visually. For shared filings or variants, confirm model on the exhibit before using the photos. / Selecione fotos internas, externas, etiqueta e manual do modelo exato. O índice e os textos foram cruzados; páginas e marcações dos componentes ainda não foram todas conferidas visualmente. Para registros compartilhados/variantes, conferir o modelo do documento.

## Public FCC exhibits / Documentos públicos FCC

### 2AMQ6-LS16

Source / Fonte: [complete FCC exhibit index](https://fccid.io/2AMQ6-LS16#exhibits). Listing is not visual inspection. / Listar o arquivo não equivale a inspecionar sua imagem.

| Exhibit name / Documento | Type / Tipo | Available / Disponível | Size / Tamanho |
|---|---|---|---|
| User Manual | Users Manual | 2022-09-07 | PDF 1.3 MB |
| Internal Photo | Internal Photos | 2022-09-07 | PDF 1.1 MB |
| External Photo | External Photos | 2022-09-07 | PDF 1.2 MB |
| Label | ID Label/Location Info | 2022-09-07 | PDF 30.1 KB |
| Test Setup Photo | Test Setup Photos | 2022-09-07 | PDF 366.8 KB |
| Test report part 1 | Test Report | 2022-09-07 | PDF 2.4 MB |
| Test report part 2 | Test Report | 2022-09-07 | PDF 3.8 MB |
| Test report part 3 | Test Report | 2022-09-07 | PDF 5.6 MB |
| RF Exposure Info | RF Exposure Info | 2022-09-07 | PDF 356.9 KB |

Direct photo exhibits / Fotos diretas: [Internal 6104941](https://fccid.io/2AMQ6-LS16/Internal-Photos/Internal-Photo-6104941) · [External 6104973](https://fccid.io/2AMQ6-LS16/External-Photos/External-Photo-6104973).

### Visually confirmed hardware / Hardware conferido visualmente

Source: [FCC internal photos, document 6104941, pp. 1–5](https://fccid.io/2AMQ6-LS16/Internal-Photos/Internal-Photo-6104941) · [document metadata and SHA-256](https://fccid.io/2AMQ6-LS16/Internal-Photos/Internal-Photo-6104941).

| Component / Componente | Marking or observation / Marcação ou observação | Page / Página |
|---|---|---|
| Main PCB / placa principal | `HR02_MB_V1.2` | 3–4 |
| Battery / bateria | `ABD 402030`, 3.8 V, 280 mAh, 1.064 Wh, dated 2022-05-13 | 3–4 |
| PCB printed labels / inscrições da placa | GND, +5V, CH, MIC (legible labels only / apenas inscrições legíveis) | 3–4 |
| Antenna / antena | Wire antenna marked ANT in FCC photo / antena de fio marcada ANT | 1 |
| Internal assembly / conjunto interno | Main PCB and display assembly separated; flexible display connector visible / placa principal e conjunto da tela separados; conector flexível visível | 2 |
| Battery reverse side / verso da bateria | Pouch cell and leads visible | 5 |

These are markings of the FCC sample; they do not prove the same revision in every retail watch. Exact IC markings were not legible enough to confirm. All five internal-photo pages were visually reviewed using the public mirror. No circuit schematic is public. The FCC radio report lists software and hardware version as N/A; B45 comes from project evidence, not FCC. / São marcações da amostra FCC, não de toda unidade comercial. As cinco páginas de fotos internas foram conferidas visualmente; a marcação exata dos CIs não pôde ser confirmada. B45 vem das evidências do projeto, não da FCC.

The FCC test-software field, if present, describes the test sample, not necessarily the retail OTA filename. Confidential schematics and unverified markings are not included. / O software de ensaio, quando informado, descreve a amostra; não equivale necessariamente ao nome da OTA comercial. Esquemas confidenciais e marcações não verificadas não são incluídos.

## Product identity audit / Auditoria de identidade do produto

**Confirmed smartwatch / Smartwatch confirmado:** Solar Plus RT3. Evidence / Evidência: [manual, report or manufacturer product page](https://fccid.io/2AMQ6-LS16/User-Manual/User-Manual-6104965) · [exact FCC filing](https://fccid.io/2AMQ6-LS16). This verifies product category and association, not every photo pixel or hardware revision. / Confirma categoria e associação, não cada pixel da foto ou revisão de hardware.

## Sources / Fontes

- [FCC dossier — manual, internal/external photos, label and test exhibits / dossiê FCC](https://fccid.io/2AMQ6-LS16)
- [FCC test report](https://fccid.io/2AMQ6-LS16/Test-Report/Test-report-part-1-6104971.pdf)
- [FCC internal photographs (6104941)](https://fccid.io/2AMQ6-LS16/Internal-Photos/Internal-Photo-6104941)
- [FCC external photographs (6104973)](https://fccid.io/2AMQ6-LS16/External-Photos/External-Photo-6104973)
- [Official product page / distributor](https://haylou.com.py/product/detail/haylou-solar-plus-ls16)
- [Official manual](https://www.haylou.cn/upfile/1670913727866724.pdf)
- [Owner discussion](https://4pda.to/forum/index.php?showtopic=1057387)
- [Studio discovery catalog / catálogo do Studio](../../program/studio/src/discovery.rs)
- [Public supported-device reference / referência pública](https://github.com/tibor-borsos-developments/hello-haylou)

## v0.5.0 implementation update / Atualização da implementação v0.5.0

The new application adds 15 readback-gated setting control types and experimental toggling of existing alarms, only for exact LS16002/B45. Previous captures show ACK/readback for brightness 20/40, 12-hour format and Celsius. The new integration remains physically unvalidated. No full-device firmware dump is available. See [control evidence](../../program/studio/evidence/CONTROL_PROFILE_V050.json) and [current compatibility](../../SUPPORTED_DEVICES.md).

A nova versão acrescenta 15 tipos de controle com releitura e ativação/desativação experimental de alarmes existentes, apenas para LS16002/B45. Capturas anteriores mostram ACK/releitura de brilho 20/40, formato 12 h e Celsius. A nova integração permanece sem validação física. Dump integral não disponível.
