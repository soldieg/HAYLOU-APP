# HAYLOU Smart Watch 2

[← Device index / Índice de dispositivos](../README.md) · [Project README](../../README.md)

Research dossier / Dossiê de pesquisa — 2026-12-02

> Evidence policy / Política de evidências: information is collected from public internet sources and public project-authored evidence derived from authorized device observations, firmware analysis or local simulation. Each category is kept separate. No private captures, personal identifiers, health records, raw device dumps or manufacturer binaries are redistributed. A public link is not a redistribution license. No unverified command or inferred chip is presented as a confirmed capability.
>
> As informações vêm de fontes públicas da internet e evidências públicas do projeto derivadas de observações autorizadas, análise de firmware ou simulação local. Cada categoria é separada. Não são redistribuídos dados pessoais, capturas privadas, dumps brutos ou binários do fabricante. Link público não equivale a licença de redistribuição.

## Official app identification / Identificação no aplicativo oficial

Source / Fonte: Haylou Fun 4.0.8 (`com.yingsheng.hayloufun`), `assets/device_list.json`; [extracted catalog and provenance](../haylou-fun-catalog.json). The following are exact app records, not firmware project numbers or proof of physical compatibility. / Registros exatos do app, não números de projeto de firmware nem prova de compatibilidade física.

| App device name / Nome no app | Internal model / Modelo interno | Device code | Eigenvalue | Shape / Formato |
|---|---|---|---|---|
| HAYLOU Smart Watch2 | `LS02` | `02_02` | `0534C` | SQUARE |

<img src="https://ls-app-file.haylou.com/device/ls02.png" alt="HAYLOU Smart Watch2 (LS02) — official app image" width="220" />

[Original manufacturer image — LS02](https://ls-app-file.haylou.com/device/ls02.png)

All linked assets above returned HTTP 200 and a PNG signature on 2026-12-02. Images remain hosted by Haylou, not redistributed as repository binary assets. / Todas as imagens referenciadas retornaram HTTP 200 e assinatura PNG em 02/12/2026. Permanecem hospedadas pela Haylou.


## Identification / Identificação

| Field / Campo | Value / Valor |
|---|---|
| Commercial name / Nome comercial | HAYLOU Smart Watch 2 |
| Model and aliases / Modelo e aliases | LS02 |
| FCC ID / Homologação | [2AMQ6-LS02](https://fccid.io/2AMQ6-LS02) |
| FCC action date (not launch) / Data FCC (não lançamento) | 2020-05-08 |
| Software identification / Identificação de software | RH208DV000924; V003416 (owner report) |
| Evidence type / Tipo de evidência | Reverse-engineering + historical report / engenharia reversa + relato |
| Board/platform / Placa/plataforma | RH208D (firmware identifier / identificador) |
| Studio status / Estado Studio | Discovery + standard GATT when exposed / detecção + GATT padrão quando exposto |

## Public specifications and observations / Especificações e observações públicas

**English:** Public reverse engineering documents firmware query 0xA1 and actual response RH208DV000924; separate historical V003416 report lacks a validated binary here. LS02 is not the Watch 2 Pro. Do not treat watch-face resources as firmware.

**Português (Brasil):** Engenharia reversa pública documenta consulta de firmware 0xA1 e resposta RH208DV000924; relato histórico V003416 não tem binário validado aqui. LS02 não é Watch 2 Pro. Recursos de mostradores não são firmware.

## Firmware and protocol / Firmware e protocolo

No verified proprietary Studio protocol or backup for this exact variant; standard GATT may be read if exposed. The advertised version, test-software string or OS entry is not proof of a valid, current OTA. / Sem protocolo proprietário ou backup validado no Studio para esta variante exata; GATT padrão pode ser lido se exposto. String relatada, software de ensaio ou SO não comprova OTA atual válida.

## Photographs and certification / Fotos e homologação

[Open FCC exhibits / Abrir documentos FCC](https://fccid.io/2AMQ6-LS02). Select Internal Photos, External Photos, label and user manual for the exact model. The FCC index and textual records were cross-referenced; individual photo pages and component markings have not all been inspected visually. For shared filings or variants, confirm model on the exhibit before using the photos. / Selecione fotos internas, externas, etiqueta e manual do modelo exato. O índice e os textos foram cruzados; páginas e marcações dos componentes ainda não foram todas conferidas visualmente. Para registros compartilhados/variantes, conferir o modelo do documento.

## Public FCC exhibits / Documentos públicos FCC

Source / Fonte: [2AMQ6-LS02 — complete FCC exhibit index](https://fccid.io/2AMQ6-LS02#exhibits). Only publicly listed technical exhibits are reproduced as references; a file listing is not a visual inspection. / Apenas documentos técnicos públicos são referenciados; listar o arquivo não equivale a inspecionar sua imagem.

| Exhibit name / Documento | Type / Tipo | Available / Disponível | Size / Tamanho |
|---|---|---|---|
| um | Users Manual | 2020-05-08 | PDF 1 MB |
| INT | Internal Photos | 2020-05-08 | PDF 375.3 KB |
| EXT | External Photos | 2020-05-08 | PDF 488.9 KB |
| LABEL | ID Label/Location Info | 2020-05-08 | PDF 184.2 KB |
| setup | Test Setup Photos | 2020-05-08 | PDF 415.3 KB |
| DTS REP | Test Report | 2020-05-08 | PDF 4.1 MB |
| RF EXPO INFO | RF Exposure Info | 2020-05-08 | PDF 189.4 KB |

Direct photo exhibits / Fotos diretas: [Internal 4715827](https://fccid.io/2AMQ6-LS02/Internal-Photos/INT-4715827) · [External 4715826](https://fccid.io/2AMQ6-LS02/External-Photos/EXT-4715826).

The FCC test-software field, if present, describes the test sample and is not necessarily a retail OTA filename. Confidential schematics and unverified markings are not included. / O software de ensaio, quando informado, descreve a amostra; não equivale necessariamente ao nome da OTA comercial. Esquemas confidenciais e marcações não verificadas não são incluídos.

## Product identity audit / Auditoria de identidade do produto

**Confirmed smartwatch / Smartwatch confirmado:** Smart Watch 2. Evidence / Evidência: [manual or original report](https://fccid.io/2AMQ6-LS02/User-Manual/um-4715832) · [exact FCC filing](https://fccid.io/2AMQ6-LS02). This verifies product category and association, not every image pixel or hardware revision. / Confirma categoria e associação, não cada pixel da foto ou revisão de hardware.

## Sources / Fontes

- [FCC dossier — manual, internal/external photos, label and test exhibits / dossiê FCC](https://fccid.io/2AMQ6-LS02)
- [LS02 protocol documentation](https://github.com/XorTroll/ls02-re/blob/main/RE.md)
- [Developer write-up](https://xortroll.github.io/posts/ls02/)
- [Haywatch](https://github.com/XorTroll/Haywatch)
- [Studio discovery catalog / catálogo do Studio](../../program/studio/src/discovery.rs)
- [Public supported-device reference / referência pública](https://github.com/tibor-borsos-developments/hello-haylou)
