# HAYLOU Smart Watch 2

[← Device index / Índice de dispositivos](../README.md) · [Project README](../../README.md)

Research dossier / Dossiê de pesquisa — 2026-12-02

> Evidence policy / Política de evidências: information is collected from public internet sources and public project-authored evidence derived from authorized device observations, firmware analysis or local simulation. Each category is kept separate. No private captures, personal identifiers, health records, raw device dumps or manufacturer binaries are redistributed. A public link is not a redistribution license. No unverified command or inferred chip is presented as a confirmed capability.
>
> As informações vêm de fontes públicas da internet e evidências públicas do projeto derivadas de observações autorizadas, análise de firmware ou simulação local. Cada categoria é separada. Não são redistribuídos dados pessoais, capturas privadas, dumps brutos ou binários do fabricante. Link público não equivale a licença de redistribuição.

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
| Factory in report / Fábrica no relatório | Not established / não estabelecida |
| Studio status / Estado Studio | Discovery + standard GATT when exposed / detecção + GATT padrão quando exposto |

## Public specifications and observations / Especificações e observações públicas

**English:** Public reverse engineering documents firmware query 0xA1 and actual response RH208DV000924; separate historical V003416 report lacks a validated binary here. LS02 is not the Watch 2 Pro. Do not treat watch-face resources as firmware.

**Português (Brasil):** Engenharia reversa pública documenta consulta de firmware 0xA1 e resposta RH208DV000924; relato histórico V003416 não tem binário validado aqui. LS02 não é Watch 2 Pro. Recursos de mostradores não são firmware.

## Firmware and protocol / Firmware e protocolo

No verified proprietary Studio protocol or backup for this exact variant; standard GATT may be read if exposed. The advertised version, test-software string or OS entry is not proof of a valid, current OTA. / Sem protocolo proprietário ou backup validado no Studio para esta variante exata; GATT padrão pode ser lido se exposto. String relatada, software de ensaio ou SO não comprova OTA atual válida.

## Photographs and certification / Fotos e homologação

[Open FCC exhibits / Abrir documentos FCC](https://fccid.io/2AMQ6-LS02). Select Internal Photos, External Photos, label and user manual for the exact model. The FCC index and textual records were cross-referenced; individual photo pages and component markings have not all been inspected visually. For shared filings or variants, confirm model on the exhibit before using the photos. / Selecione fotos internas, externas, etiqueta e manual do modelo exato. O índice e os textos foram cruzados; páginas e marcações dos componentes ainda não foram todas conferidas visualmente. Para registros compartilhados/variantes, conferir o modelo do documento.

## Remaining gaps / Pendências

- Latest official firmware, exact package filename/URL, source and hash unless explicitly documented above. / Firmware oficial mais recente, nome/URL do pacote, fonte e hash salvo evidência explícita acima.
- PCB revision, SoC, flash, display controller, touch and sensor markings unless confirmed above; validate using matching public images or authorized device inspection. / Revisão, SoC, flash, controlador de tela, touch e sensores salvo confirmação acima; validar em fotos correspondentes ou inspeção autorizada.
- Distinguish advertised capability, third-party observation, project simulation and physical validation. No cross-model OTA compatibility assumed. / Distinguir capacidade anunciada, observação de terceiros, simulação e validação física. Não presumir compatibilidade OTA.

## Sources / Fontes

- [FCC dossier — manual, internal/external photos, label and test exhibits / dossiê FCC](https://fccid.io/2AMQ6-LS02)
- [LS02 protocol documentation](https://github.com/XorTroll/ls02-re/blob/main/RE.md)
- [Developer write-up](https://xortroll.github.io/posts/ls02/)
- [Haywatch](https://github.com/XorTroll/Haywatch)
- [Studio discovery catalog / catálogo do Studio](../../program/studio/src/discovery.rs)
- [Public supported-device reference / referência pública](https://github.com/tibor-borsos-developments/hello-haylou)
