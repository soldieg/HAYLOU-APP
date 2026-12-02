# Firmware acquisition routing audit / Auditoria de rotas de aquisição de firmware

2026-12-02 — [Device catalog](README.md) · [Machine-readable routing matrix](OTA_ACQUISITION_MATRIX.json) · [Earlier app and OTA evidence](APP_FIRMWARE_RESEARCH.md)

## Root cause / Causa do problema

Audit of local JSON acquisition results and CSV filename-probe logs: 80 records, 79 distinct URLs, 72 HTTP 404 and 7 HTTP 200. All 79 URLs were on ls-app-file.haylou.com. This is a scoped historical audit, not a count of all network requests. HTTP 404 is failure of the requested address, not proof that firmware does not exist. Of the seven successful URLs, one was an already known LS11 package. Earlier metadata tests returned HTTP 500 without complete identity; LS02 returned service code 800001007 (version parsing error); LS05S and LS11 returned 800001004 (service reported current version). These do not prove the server has no firmware, or that every model needs the same identity or access policy.

PT-BR: 79 endereços únicos auditados, 72 erros 404 e 7 sucessos, todos no mesmo servidor. A estratégia de tentar nomes presumidos não deve ser repetida sem evidência nova. Separar URL inexistente, incompatibilidade de versão, serviço diferente, identificação insuficiente, limite de requisições e restrição de acesso. Não inferir exclusão de firmware a partir de 404.

## Companion application evidence / Evidência de aplicativos

The 37 WATCH rows in the Haylou Fun 4.0.8 asset include shared product dossiers and one Kenshi entry outside the Haylou scope. Presence in a catalog is weaker evidence than the exact manual, an official publisher release note or a successful legitimate update. A shared commercial name is not a hardware/firmware identity. The routing matrix covers all 41 research dossiers, not 41 physically tested watches.

| Application / Aplicativo | Android package | Investigation priority / Prioridade | Dossiers routed |
|---|---|---|---:|
| Haylou Fun | `com.yingsheng.hayloufun` | LS16 end-to-end metadata and multiple public OTA packages validated | 30 |
| Haylou Fit | `com.yc.hayloufit` | Known LS05 historical public OTA; exact current LS02 service unresolved | 3 |
| Haylou Watch | `com.smart.haylou` | App contract observed statically; no R8/S8 OTA obtained | 2 |
| Haylou Move | `com.crrepa.haylou.move` | Download mechanism observed statically; no Iron Neo OTA obtained | 1 |
| Filwans Watch | `com.yingsheng.filwans` | Update contracts observed statically; no HF002/HF003 OTA obtained | 2 |
| Haylou Sport | `com.ido.dongha_ls` | Update contract observed statically; LS01 firmwareId and OTA URL unresolved | 1 |
| Unresolved / Não resolvido | — | Identify exact variant / identificar variante | 2 |

### Important corrections / Correções importantes

- Iron Neo HF014: [manual](https://manuals.plus/haylou/iron-neo-smart-watch-manual) and [publisher's Haylou Move listing](https://apps.apple.com/br/app/haylou-move/id6739205110) establish the Move route. [Haylou Fun release history](https://apps.apple.com/pt/app/haylou-fun/id1534983357) also records adding Iron Neo in 3.6.1. Keep both leads and verify the revision rather than declaring either universally correct.
- R8 and S8: [R8 manual](https://manuals.plus/haylou/r8-smartwatch-manual-2), [S8 manual](https://device.report/manual/11656595) indicate Haylou Watch; prioritize SMA rather than trying more Haylou Fun storage filenames.
- LS01: Haylou Sport. LS02 and LS05-1: original manuals identify Haylou Fit. Modern Fun catalog presence for LS02 does not confirm migration of OTA service.
- Filwans HF002/HF003: their manuals and manufacturer product page establish Filwans Watch. HF001 Haylou Watch 2 Pro manual specifically names Fun; do not merge with a Filwans-branded variant based only on HF001.
- RS3, RT, GS, GST, RT2, RS4, GST Lite, Watch 4 and 4S manuals identify Fun. For these devices, a different app is not presently the leading explanation of 404.
- HSR03: manual names Fun; downloaded .3 image has HSS02 name, so do not count as HSR03.
- The [publisher's release history](https://apps.apple.com/pt/app/haylou-fun/id1534983357) records support additions over time, including Vibe, Watch 3, Neo 2, Faro and Velo. App versions are not watch firmware versions. Availability of an app is not evidence of server OTA access.

## Per-dossier routing / Roteamento por dossiê

| Product | Model(s) | First app to investigate | Evidence | OTA |
|---|---|---|---|---|
| [HAYLOU Solar Ultra 2](Haylou-Solar-Ultra-2/README.md) | HSR03 | Haylou Fun | manual | acquired_attribution_conflict |
| [HAYLOU Solar Lite 2](Haylou-Solar-Lite-2/README.md) | HCR01 | Haylou Fun | manufacturer | not_acquired |
| [HAYLOU Watch Hyper](Haylou-Watch-Hyper/README.md) | HSS02 | Haylou Fun | publisher-release-history | acquired_model_corroborated |
| [HAYLOU Watch 4S](Haylou-Watch-4S/README.md) | LS26 / HF012 | Haylou Fun | manual | not_acquired |
| [HAYLOU Watch 4](Haylou-Watch-4/README.md) | LS25 / HF011 | Haylou Fun | manual | not_acquired |
| [HAYLOU Iron Neo](Haylou-Iron-Neo/README.md) | LS28 / HF014 | Haylou Move | dual-evidence | not_acquired |
| [HAYLOU Watch S6](Haylou-Watch-S6/README.md) | S003 / HF010 | Haylou Fun | catalog-only | acquired_version_association_only |
| [HAYLOU Solar Ultra](Haylou-Solar-Ultra/README.md) | LS23 / HF009 | Haylou Fun | catalog-only | not_acquired |
| [HAYLOU Solar 5](Haylou-Solar-5/README.md) | LS20 / HF004 | Haylou Fun | catalog-only | not_acquired |
| [HAYLOU Iron N1](Haylou-Iron-N1/README.md) | LS24 / HF006 | Haylou Fun | catalog-only | acquired_model_corroborated |
| [HAYLOU Solar Neo](Haylou-Solar-Neo/README.md) | LS21 / HF008 | Haylou Fun | catalog-only | not_acquired |
| [HAYLOU GTR / Filwans](Haylou-GTR-HF003/README.md) | HF003 | Filwans Watch | manual | not_acquired |
| [HAYLOU GTS / Filwans](Haylou-GTS-HF002/README.md) | HF002 | Filwans Watch | manual-and-manufacturer | not_acquired |
| [HAYLOU RS5](Haylou-RS5/README.md) | LS19 | Haylou Fun | catalog-only | not_acquired |
| [HAYLOU Watch R8](Haylou-Watch-R8/README.md) | R002 / R8 | Haylou Watch | manual | not_acquired |
| [HAYLOU Watch S8](Haylou-Watch-S8/README.md) | S002 / S8 | Haylou Watch | manual | not_acquired |
| [HAYLOU Solar Pro](Haylou-Solar-Pro/README.md) | LS18 | Haylou Fun | catalog-only | acquired_model_corroborated |
| [HAYLOU RS4 Max](Haylou-RS4-Max/README.md) | LS17 | Haylou Fun | catalog-only | not_acquired |
| [HAYLOU Watch 2 Pro](Haylou-Watch-2-Pro/README.md) | S001 / S001P / LS02 Pro; HF001 (separate certified variant) | Haylou Fun | manual-and-catalog | not_acquired |
| [HAYLOU Solar Lite](Haylou-Solar-Lite/README.md) | R001 / R001P | Haylou Fun | catalog-only | acquired_model_corroborated |
| [HAYLOU Solar Plus RT3](Haylou-Solar-Plus-RT3/README.md) | LS16 / LS16002 | Haylou Fun | catalog-only | acquired_model_corroborated |
| [HAYLOU RT3 LS15 (variant)](Haylou-RT3-LS15/README.md) | HAYLOULS15 / LS15 | Unresolved | unresolved | not_acquired |
| [HAYLOU GST](Haylou-GST/README.md) | LS09B | Haylou Fun | manual | not_acquired |
| [HAYLOU GST Lite](Haylou-GST-Lite/README.md) | LS13 | Haylou Fun | manual | not_acquired |
| [HAYLOU RS4 Plus LS11-551 (variant)](Haylou-RS4-Plus-LS11-551/README.md) | LS11-551 | Unresolved | unresolved | not_acquired |
| [HAYLOU RS4 Plus](Haylou-RS4-Plus/README.md) | LS11 / LS11001 | Haylou Fun | catalog-only | acquired_model_corroborated |
| [HAYLOU RS4](Haylou-RS4/README.md) | LS12 | Haylou Fun | manual | not_acquired |
| [HAYLOU GS](Haylou-GS/README.md) | LS09A | Haylou Fun | manual | not_acquired |
| [HAYLOU RT2](Haylou-RT2/README.md) | LS10 | Haylou Fun | manual | not_acquired |
| [HAYLOU RS3](Haylou-RS3/README.md) | LS04 | Haylou Fun | manual | not_acquired |
| [HAYLOU RT](Haylou-RT/README.md) | LS05S | Haylou Fun | manual | not_acquired |
| [HAYLOU Smart Watch 2](Haylou-Smart-Watch-2/README.md) | LS02 | Haylou Fit | manual | not_acquired |
| [HAYLOU Solar](Haylou-Solar/README.md) | LS05 | Haylou Fit | historical-platform | acquired_model_corroborated |
| [HAYLOU Smart Watch](Haylou-Smart-Watch/README.md) | LS01 | Haylou Sport | manual | not_acquired |
| [HAYLOU Solar LS05-1 (revision)](Haylou-Solar-LS05-1/README.md) | LS05-1 | Haylou Fit | manual | not_acquired |
| [HAYLOU Runner](Haylou-Runner-LS21Y/README.md) | LS21Y | Haylou Fun | catalog-only | not_acquired |
| [HAYLOU Solar Neo 2](Haylou-Solar-Neo-2/README.md) | HSR01 | Haylou Fun | publisher-release-history | not_acquired |
| [HAYLOU Velo](Haylou-Velo/README.md) | HPS02 | Haylou Fun | publisher-release-history | not_acquired |
| [HAYLOU Vibe](Haylou-Vibe/README.md) | LS30 | Haylou Fun | publisher-release-history | not_acquired |
| [HAYLOU Watch 3](Haylou-Watch-3/README.md) | HCS02 | Haylou Fun | publisher-release-history | not_acquired |
| [HAYLOU Watch Faro](Haylou-Watch-Faro/README.md) | HCS04 | Haylou Fun | publisher-release-history | not_acquired |

## Architecture change / Mudança de arquitetura

1. Separate model selection, commercial identity, deviceCode, firmware project identity, hardware revision, companion app version and region. Unknown values remain null; no fabricated device identities.
2. Replace filename-guessing as the default with evidence-based acquisition. Accept documented public URLs or update manifests obtained by normal authorized device/app interactions. A service string found statically is a lead, not permission or proof of a publicly accessible endpoint. No probing protected records or circumventing device eligibility. Use an offline simulator with local mocked responses to test parsers and package handling, not to impersonate another device to a production service.
3. Implement independent adapters for Haylou Fun, Fit/UTE, Watch/SMA, Sport/IDO, Move/CRREPA, Filwans. Begin with offline import of legitimate metadata and explicit public URL downloads. Unknown or gated routes stop with a clear reason. Keep known successful LS16 flow as a regression fixture, without downloading old archives again.
4. Build a versioned acquisition manifest covering all validated archive and extracted component hashes, provenance, archive format, model association strength, role (application/UI/font/resource), and distinct physical flash status. Detect real container format by signature (R001 is RAR5 despite .zip suffix); verify CRC where applicable, bounded extraction, size and expected vendor hash where available. Never equate a locally calculated SHA-256 with vendor signature verification.
5. Generalize the existing offline library in program/studio/src/universal.rs and ota_layout.rs, which presently focuses on LS05/LS11, and the exact LS16 downloader in ota_package.rs. Retain the existing LS16 verification and physical write guards. Add a separate read-only OTA import workflow and tests for invalid archives, identity conflicts, unknown model, existing file, unexpected size and incorrect hash. Do not label OTA as flash dump; no new physical read or flash writer until validated on owned/authorized hardware.
6. Keep an attempt ledger per URL/app/model with HTTP status, vendor result code, response type, provenance and next action. Do not retry 404 without a new documented address or version; stop on 401/403/429; keep transient transport errors distinct. Track package success separately from model attribution.
7. New acquisition priority: Iron Neo (Move/dual-app evidence), R8/S8 (Watch/SMA), LS02/LS05-1 (Fit/UTE), HF002/HF003 (Filwans), LS01 (Sport); Fun-confirmed models then need their exact public download URL or normal authorized update metadata. Already-acquired models are fixtures, not new acquisitions. A newer revision needs separate proof.

## Acceptance criteria / Critérios de conclusão

A newly acquired model requires an actual archive/binary, provenance from a public or authorized source, successful integrity/format checks and corroborated model identity; version-only associations and conflicts remain separate. At this checkpoint: 7 corroborated model associations + 1 version-only association (Watch S6); HSR03 remains a conflict and is excluded from 8/41. No physical flash dump validated for any model.

This commit is a routing and project-design correction only. No new firmware downloaded, no runtime adapter implemented, no physical write, no release built. / Este commit corrige o roteamento e o plano técnico, não implementa adaptadores nem baixa novo firmware. Sem alteração da versão executável e sem gravação.

## Offline archive interface / Consulta offline ao acervo

In Studio, open **OTA archive** without pairing a device. The view uses this
repository's acquisition matrix and shows every dossier with its companion-app
route and firmware evidence status. To inspect a local package, drop it into
the panel or paste its path. The inspector checks the actual format and
SHA-256, lists and validates ZIP members using CRC, and flags RAR headers
without expanding them. A hash match identifies a locally archived file.
Version-only and conflicting attributions retain their own labels.
The app also accepts `--ota-inspect <local-file>` for a JSON result.

PT-BR: em **Acervo OTA**, é possível consultar os 41 dossiês, a rota por
aplicativo e inspecionar arquivos locais. O leitor informa formato, SHA-256
e, no caso de ZIP, os componentes verificados por CRC. Arquivos RAR são
reconhecidos pelo cabeçalho. Os dois binários RH266FP ficam sem modelo
comercial atribuído. O extrator oficial B45 e o diagnóstico anterior
continuam disponíveis na aba Firmware.
