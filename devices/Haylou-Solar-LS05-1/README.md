# HAYLOU Solar LS05-1 (revision)

[← Device index / Índice de dispositivos](../README.md) · [Project README](../../README.md)

Research dossier / Dossiê de pesquisa — 2026-12-02

> Evidence policy / Política de evidências: information is collected from public internet sources and public project-authored evidence derived from authorized device observations, firmware analysis or local simulation. Each category is kept separate. No private captures, personal identifiers, health records, raw device dumps or manufacturer binaries are redistributed. A public link is not a redistribution license. No unverified command or inferred chip is presented as a confirmed capability.
>
> As informações vêm de fontes públicas da internet e evidências públicas do projeto derivadas de observações autorizadas, análise de firmware ou simulação local. Cada categoria é separada. Não são redistribuídos dados pessoais, capturas privadas, dumps brutos ou binários do fabricante. Link público não equivale a licença de redistribuição.

## Identification / Identificação

| Field / Campo | Value / Valor |
|---|---|
| Commercial name / Nome comercial | HAYLOU Solar LS05-1 (revision) |
| Model and aliases / Modelo e aliases | LS05-1 |
| FCC ID / Homologação | [2AMQ6-LS05 (shared filing / processo compartilhado)](https://fccid.io/2AMQ6-LS05) |
| FCC action date (not launch) / Data FCC (não lançamento) | Not established / não estabelecida |
| Software identification / Identificação de software | RH192IBV003006 |
| Evidence type / Tipo de evidência | Public physical test / teste físico público |
| Board/platform / Placa/plataforma | RH192IB (firmware identifier / identificador) |
| Studio status / Estado Studio | Research variant only / apenas variante em pesquisa |

## Public specifications and observations / Especificações e observações públicas

**English:** Public 2026 reverse-engineering report documents UTE/Youcy byte protocol on RH192IBV003006, with battery and version queries. Report distinguishes it from original LS05 protobuf protocol. No separate FCC ID or binary verified.

**Português (Brasil):** Relato público de engenharia reversa de 2026 documenta protocolo de bytes UTE/Youcy em RH192IBV003006, com consultas de bateria e versão. Distingue do protocolo protobuf do LS05 original. FCC ID separado e binário não validados.

## Firmware and protocol / Firmware e protocolo

No verified proprietary Studio protocol or backup for this exact variant; standard GATT may be read if exposed. The advertised version, test-software string or OS entry is not proof of a valid, current OTA. / Sem protocolo proprietário ou backup validado no Studio para esta variante exata; GATT padrão pode ser lido se exposto. String relatada, software de ensaio ou SO não comprova OTA atual válida.

## Photographs and certification / Fotos e homologação

The original LS05 FCC report explicitly lists both LS05 and LS05-1. The photo sample's precise variant is not established; no separate LS05-1 photo identification is claimed. / O relatório original LS05 lista LS05 e LS05-1. A variante exata da amostra fotografada não foi estabelecida; não se afirma identificação fotográfica separada.

## Product identity audit / Auditoria de identidade do produto

**Confirmed smartwatch / Smartwatch confirmado:** Solar LS05-1 (shared FCC model declaration). Evidence / Evidência: [manual, report or manufacturer product page](https://fcc.report/FCC-ID/2AMQ6-LS05/4701484.pdf) · [exact FCC filing](https://fccid.io/2AMQ6-LS05). The exact FCC report lists LS05 and LS05-1; this does not mean the firmware is interchangeable. / O relatório FCC lista LS05 e LS05-1; isso não implica compatibilidade de firmware. This verifies product category and association, not every photo pixel or hardware revision. / Confirma categoria e associação, não cada pixel da foto ou revisão de hardware.

## Sources / Fontes

- [Protocol project](https://github.com/eralpozcan/haylou-ls05)
- [Gadgetbridge report](https://codeberg.org/Freeyourgadget/Gadgetbridge/issues/7009)
- [Studio discovery catalog / catálogo do Studio](../../program/studio/src/discovery.rs)
- [Public supported-device reference / referência pública](https://github.com/tibor-borsos-developments/hello-haylou)
