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
| FCC ID / Homologação | Not independently verified / não confirmado separadamente |
| FCC action date (not launch) / Data FCC (não lançamento) | Not established / não estabelecida |
| Software identification / Identificação de software | RH192IBV003006 |
| Evidence type / Tipo de evidência | Public physical test / teste físico público |
| Board/platform / Placa/plataforma | RH192IB (firmware identifier / identificador) |
| Factory in report / Fábrica no relatório | Not established / não estabelecida |
| Studio status / Estado Studio | Research variant only / apenas variante em pesquisa |

## Public specifications and observations / Especificações e observações públicas

**English:** Public 2026 reverse-engineering report documents UTE/Youcy byte protocol on RH192IBV003006, with battery and version queries. Report distinguishes it from original LS05 protobuf protocol. No separate FCC ID or binary verified.

**Português (Brasil):** Relato público de engenharia reversa de 2026 documenta protocolo de bytes UTE/Youcy em RH192IBV003006, com consultas de bateria e versão. Distingue do protocolo protobuf do LS05 original. FCC ID separado e binário não validados.

## Firmware and protocol / Firmware e protocolo

No verified proprietary Studio protocol or backup for this exact variant; standard GATT may be read if exposed. The advertised version, test-software string or OS entry is not proof of a valid, current OTA. / Sem protocolo proprietário ou backup validado no Studio para esta variante exata; GATT padrão pode ser lido se exposto. String relatada, software de ensaio ou SO não comprova OTA atual válida.

## Photographs and certification / Fotos e homologação

No separate FCC photo dossier verified. Use the linked public product/manual sources; no photo borrowed from another model. / Sem dossiê fotográfico FCC separado confirmado. Consulte as fontes de produto/manual; nenhuma foto de outro modelo foi utilizada.

## Remaining gaps / Pendências

- Latest official firmware, exact package filename/URL, source and hash unless explicitly documented above. / Firmware oficial mais recente, nome/URL do pacote, fonte e hash salvo evidência explícita acima.
- PCB revision, SoC, flash, display controller, touch and sensor markings unless confirmed above; validate using matching public images or authorized device inspection. / Revisão, SoC, flash, controlador de tela, touch e sensores salvo confirmação acima; validar em fotos correspondentes ou inspeção autorizada.
- Distinguish advertised capability, third-party observation, project simulation and physical validation. No cross-model OTA compatibility assumed. / Distinguir capacidade anunciada, observação de terceiros, simulação e validação física. Não presumir compatibilidade OTA.

## Sources / Fontes

- [Protocol project](https://github.com/eralpozcan/haylou-ls05)
- [Gadgetbridge report](https://codeberg.org/Freeyourgadget/Gadgetbridge/issues/7009)
- [Studio discovery catalog / catálogo do Studio](../../program/studio/src/discovery.rs)
- [Public supported-device reference / referência pública](https://github.com/tibor-borsos-developments/hello-haylou)
