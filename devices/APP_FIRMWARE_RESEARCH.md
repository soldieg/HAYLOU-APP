# Official companion apps and OTA evidence / Aplicativos oficiais e evidências OTA

[Device index / Índice](README.md) — 2026-12-02.

## App archives / Arquivos de aplicativos

Downloaded mirror archives were statically inspected without installation or execution. Hashes identify the downloaded bytes, not independently verified developer signatures. Versions advertised by the mirrors may differ from the retrieved latest archive; the Haylou Fun version was previously identified as 4.0.8. No APKs are redistributed here. / Arquivos de espelho analisados estaticamente sem instalar ou executar. Hashes identificam os bytes baixados, não assinatura do desenvolvedor validada independentemente. A versão anunciada pode diferir do arquivo mais recente baixado; Haylou Fun 4.0.8 foi identificado anteriormente.

| App | Package | Bytes | SHA-256 | DEX inspected |
|---|---|---:|---|---:|
| [Haylou Fun](https://play.google.com/store/apps/details?id=com.yingsheng.hayloufun) | com.yingsheng.hayloufun | 81221138 | ec1441fffc43f2b76d88db1adf84779e5ba3983dd8ae5d2814510f385bb12249 | 8 (prior inventory) |
| [Haylou Fit](https://apkpure.net/haylou-fit/com.yc.hayloufit/download) | com.yc.hayloufit | 62956555 | 6b571c0283eac726c922f703e2aa81f0c41b8fa4eaf05a54de501ebb0f446afb | 3 |
| [Haylou Watch](https://play.google.com/store/apps/details?id=com.smart.haylou) | com.smart.haylou | 110059853 | 30ed150e397fd47e8b2da352d14e36b0566b536582a38a7802c3140be756df8e | 12 |
| [Filwans Watch](https://play.google.com/store/apps/details?id=com.yingsheng.filwans) | com.yingsheng.filwans | 49895972 | 98cdb5b82acc2549667da07add25c6d9804359025bb98035e9cd3656d4fab954 | 7 |

Haylou Sport (LS01): [manual](https://manuals.plus/haylou/haylou-smartwatch-user-manual), [historical app com.ido.dongha_ls](https://www.appbrain.com/app/haylou-sport/com.ido.dongha_ls). Haylou Move: [com.crrepa.haylou.move](https://play.google.com/store/apps/details?id=com.crrepa.haylou.move), related ZL54CJ/Zwear lead. Both additional archives were downloaded and inspected in the follow-up below. / Ambos os arquivos adicionais foram baixados e inspecionados na etapa complementar abaixo.

## Static findings / Resultados estáticos

- **Haylou Fun:** [37 WATCH entries with official original image references](haylou-fun-catalog.json). DEX 6 contains `app/device/getDeviceVersion` and `app/device/getFontVersion`; DEX 7 contains `app/device/getOTAVersion` (exact behavior not established). Known production metadata hosts include morefitapphk.haylou.com and morefitappcn.haylou.com. Response fields include projectNo, versionNo, packageFile, packageMd5, totalPackageFile and totalPackageMd5. These are metadata, not a physical backup.
- **Filwans Watch:** 321074 DEX strings examined. Observed morefitapphk.filwans.com, morefitappcn.filwans.com, Haylou hosts and getDeviceVersion/getDeviceOta/getOTAVersion route strings. Shared LS-model strings are not a Filwans compatibility table. No validated firmware URL or structured device catalog extracted.
- **Haylou Watch:** 657581 DEX strings examined. Observed api.smartdevices.health, api.smawatch.cn and SMA storage hosts. DFU-related methods, `r8_pair.webp` resource and two font binaries (`arialuni_U24.bin`, `korean_lane.bin`) found. Two firmware URL strings explicitly identify KUMI test files; excluded as not established Haylou firmware. No Haylou R8/S8 OTA acquired.
- **Haylou Fit:** 3149 parsed DEX strings; no confirmed OTA route or exact model table extracted. Two unclassified binary resources `res/Bv.bin` (644672 bytes) and `res/sU.bin` (521896 bytes) are candidates for format identification, not proven firmware.

PT-BR: Os quatro pacotes foram inspecionados sem instalar. Filwans compartilha arquitetura de consulta semelhante à Haylou; Haylou Watch usa infraestrutura SMA. Recursos de fontes, mostradores, arquivos de teste KUMI e binários sem formato confirmado não são considerados firmwares Haylou. As duas outras aplicações legadas foram posteriormente baixadas e analisadas, conforme a etapa complementar.

## Actual public firmware download rechecks / Downloads reais revalidados

| Model | File | HTTP | Bytes | SHA-256 |
|---|---|---:|---:|---|
| LS05 | [1594435107_8146.bin](https://update.ute-tech.com.cn/ble/b5f657fe23dbd12aa96abe70932618c0/RH192IA/1594435107_8146.bin) | 200 | 236600 | cae4b864eb773539f5394287c170e429c24fcc00ae5ab44113a6eaca7f7b0f2d |
| LS11 | [V22.07.001.1.1.1.3.46_4_1_code_res_font.zip](https://ls-app-file.haylou.com/firmwares/V22.07.001.1.1.1.3.46_4_1_code_res_font.zip) | 200 | 25298655 | 5716d74e750366e68ab364a76c0f1f7afa20e078787c31a086ebf8276abf1ea4 |
| LS16 | [LS16_V1.0.0B45.zip](https://ls-app-file.haylou.com/firmwares/LS16_V1.0.0B45.zip) | 200 | 941008 | 7cb47382ee437dcf8be6df71b96cb7492035d01eeccbf5f469e03aedb141f776 |

These are existing archived versions re-downloaded in the research session, not three new supported models. ZIP structure was checked; no firmware was installed. LS16 previously acquired via documented vendor metadata, expected/computed MD5 ca578a7d349b28aa313fc29a6c736ddb; archive includes Core1.0.0B45(LS16).bin (1620864 bytes). Prior generic metadata requests without individual watch identity returned HTTP 500 for LS16/LS11/LS12/LS05S/LS17/LS19/LS20/LS23. Candidate LS11 4.28 storage URL returned HTTP 404; [forum attachment](https://4pda.to/forum/index.php?showtopic=1045780&st=5460) remains a lead, not a validated download.

PT-BR: Pacotes existentes baixados novamente; estrutura ZIP e hashes conferidos, nenhum novo modelo obteve OTA. Consultas sem identidade individual retornaram erro 500, e o caminho candidato 4.28 retornou 404. Não foram usados identificadores inventados, gravação, DFU ou contorno de autenticação. A emulação de um relógio real e a captura dinâmica dos demais aplicativos não foram realizadas.

## Follow-up: legacy apps / Etapa complementar: aplicativos legados

| App | Package | Bytes | SHA-256 | DEX parsed |
|---|---|---:|---|---:|
| [Haylou Sport](https://apkpure.net/haylou-sport/com.ido.dongha_ls/download) | com.ido.dongha_ls | 24075274 | 53db0b54696f1d7aa14fffc08057de0dc7b9623068b9f1625bcab89603c254c0 | 2 |
| [Haylou Move](https://play.google.com/store/apps/details?id=com.crrepa.haylou.move) | com.crrepa.haylou.move | 66715814 | 8d0a7ceb7b706a9ac2fb996f576d68243816b2cd5c198c1e3474093d6a06bf3d | 3 |

- Haylou Sport: 100474 DEX strings parsed; app.haylou.com, ms.app.haylou.com, ms.haylou.com; firmware/getLatestByFirmwareId route string, legacy getLatest reference; resource names device_ls_round.png, ic_search_device_ls_icon.png and iv_device_ls.png. Resource-to-product mapping and actual OTA URL not validated. No public firmware downloaded from this service.
- Haylou Move: 179578 DEX strings parsed; api.crrepa.com and Moyoung upgrade references. These are service references, not validated OTA file links. No device catalog or new OTA identified.
- On the research Windows PC, no ADB or Android emulator executable was found in PATH or the standard Android SDK location. No dynamic emulation or connection was performed; static inspection and authorized public downloads only.

PT-BR: Haylou Sport e Haylou Move baixados e analisados estaticamente. Foram encontradas referências a rotas/servidores de atualização e recursos de imagem, não URLs de firmwares confirmados. ADB/emulador não encontrados no PATH nem no SDK padrão; não houve emulação dinâmica.

## Newly extracted embedded firmware family / Família de firmware incorporado recém-extraída

Haylou Fit contained two binary resources with Realtek headers and the same RH266FP version family. The bytes were extracted to the local research directory, not uploaded to GitHub. The commercial Haylou model association is unresolved; these are not additional confirmed Haylou product OTA acquisitions.

| Original APK entry | Header target | Embedded version | Bytes | SHA-256 | Interpretation |
|---|---|---|---:|---|---|
| res/sU.bin | RTL8762C | RH266FPV000682 | 521896 | 1ad7fdaa783062cae446941e1df0a0ec82711e553bc32ecfd58c395d5d8da710 | Firmware image |
| res/Bv.bin | RTL8762D | RH266FPV000682_U0001 | 644672 | 440bd17ece826d745789c68ad4cfbf0b060519df2d241b60f6e9fc6d4f7a2fda | Associated UI/resources candidate |

Independent [RH266FP reverse-engineering documentation](https://github.com/davidbuzz/RyzeWaveWatch/blob/main/docs/PROTOCOL.md) describes the identical version and byte lengths for a sibling GloryFit-family APK's rh266fp.bin and rh266fp_ui.bin. This corroborates the interpretation of application image and UI package, but is not an independent byte-hash match or proof of a specific Haylou retail device. Local sU.bin contains readable UTE GUI file paths, DFU log strings, and repeated exact RH266FPV000682. No cross-flash. These candidates are outside the 41 Haylou product dossiers pending model association.

PT-BR: Dois BINs extraídos do Haylou Fit, família RH266FP, cabeçalhos RTL8762C/D. A documentação independente corrobora versão/tamanhos e a distinção firmware principal e interface; não confirma igualdade byte a byte nem nome comercial Haylou. Os arquivos permanecem no acervo local de pesquisa, sem redistribuição.

## Additional real OTA rechecks / Revalidações OTA adicionais

| Model | File | HTTP | Bytes | SHA-256 |
|---|---|---:|---:|---|
| LS11 | [3.55](https://ls-app-file.haylou.com/firmwares/V22.07.001.1.1.1.3.55_code_res_font_ota.zip) | 200 | 25296009 | 4c6eba887146f6eefdcb7eee1ee65b37c900113dd976ded58a4ac21237488e31 |
| LS11 | [4.14](https://ls-app-file.haylou.com/firmwares/V22.07.001.1.1.1.4.14_5_1_code_res_font.zip) | 200 | 25563403 | fb965c937e04083d819314ec95f5e60ce184b4b684a34fa3e470b4054800c89d |
| LS11 | [4.21](https://ls-app-file.haylou.com/firmwares/V22.07.001.1.1.1.4.21_5_1_code_res_font.zip) | 200 | 25563931 | 8081273bcf7dad56774c673a73ea8b8742aeb5f60b71d8ff0ed5696287b2b804 |

All three ZIPs passed CRC and matched the corresponding existing local archives. The public forum request for LS11 4.28 returned HTTP 403; no attachment obtained. Six known OTA files were actually re-downloaded in the combined session. No new commercial Haylou model OTA was validated. / Os três ZIPs passaram CRC e coincidiram com o acervo local. A consulta do fórum 4.28 retornou 403. Seis arquivos OTA conhecidos foram efetivamente baixados novamente. Nenhuma OTA de novo modelo comercial Haylou foi validada.

## New model public OTA acquisition / Aquisição OTA pública de novos modelos (2026-12-02)

A bounded check of known version strings and observed archive filename patterns at the official public file host yielded three new model packages, not repeat downloads of LS05/LS11/LS16. Twenty-two distinct candidate URLs tested; three returned firmware-bearing archives (two ZIPs, one RAR5 with a .zip suffix). Nineteen returned HTTP 404. R001 was fetched again for format identification because the first pass recognized only ZIP. No identities were fabricated, no authentication bypassed, no physical writes performed.

| Model | Public download | Format | Bytes | SHA-256 | BINs |
|---|---|---|---:|---|---:|
| LS24 / HF006 | [V24.23.001.1.1.9.1.31](https://ls-app-file.haylou.com/firmwares/V24.23.001.1.1.9.1.31.zip) | ZIP | 861131 | `6f0f5d76f255cef5df399f1314e60ace31b38f7af3cea6e9d67f5c6f8abdb1b2` | 1 |
| R001 | [V23.12.001.1.1.16.11.38](https://ls-app-file.haylou.com/firmwares/V23.12.001.1.1.16.11.38.zip) | RAR5, despite .zip URL | 3369261 | `0bcfb9809f9e618a74909103692216ea2ea4d1b5bf53cf78376b5971121392c4` | 7 |
| S003 / HF010 | [V24.26.001.2.1.9.1.26](https://ls-app-file.haylou.com/firmwares/V24.26.001.2.1.9.1.26.zip) | ZIP | 2862446 | `e2d07f30096e0de1efe0d33bde1bf3594f4b4fc22b0bd79f4476071a870b1122` | 3 |

- [Iron N1 evidence and member hashes](Haylou-Iron-N1/README.md): ZIP CRC passed; the BIN header identifies RTL8763E and ASCII `HAYLOU IRON N1` at offset 290296. / CRC aprovado; cabeçalho RTL8763E e nome ASCII `HAYLOU IRON N1` no deslocamento 290296.
- [Solar Lite evidence and member hashes](Haylou-Solar-Lite/README.md): All seven BINs successfully extracted with Windows tar; the AP BIN contains ASCII `Solar Lite` at offset 123720 and `R001` at offset 865725. R001P equivalence is not established. / Sete BINs extraídos; AP contém `Solar Lite` no deslocamento 123720 e `R001` no deslocamento 865725. Equivalência R001P não comprovada.
- [Watch S6 evidence and member hashes](Haylou-Watch-S6/README.md): ZIP CRC passed; all three BINs extracted. AP tail contains `JLUFW` at offset 1781168. Exact public version previously recorded in this dossier matches server filename; internal commercial name was not found, and physical hardware compatibility is unverified. / CRC aprovado, três BINs extraídos; rodapé AP contém `JLUFW`. Versão coincide com o dossiê, mas nome comercial interno não localizado e compatibilidade física não validada.

PT-BR: 3 pacotes novos, 11 BINs extraídos, 17.045.774 bytes descompactados. Identidade interna comprovada para Iron N1 e Solar Lite; Watch S6 associado pela versão exata do dossiê, sem nome interno confirmado. Os binários permanecem no acervo local, em `APK_RESEARCH_MULTI_APP/PUBLIC_OTA_NEW_MODEL_CANDIDATES`. Nenhum arquivo proprietário republicado; OTA não equivale a dump integral.

## Watch Hyper acquisition and HSR03 attribution conflict / Aquisição Watch Hyper e divergência HSR03 (2026-12-02)

| Version / Versão | Archive bytes | Archive SHA-256 | Extracted BIN | BIN bytes | BIN SHA-256 |
|---|---:|---|---|---:|---|
| [V26.36.001.1.1.1.1.21](https://ls-app-file.haylou.com/firmwares/V26.36.001.1.1.1.1.21.zip) | 5701825 | `7e7fc92df01960f2e5639896b453977ffa5e58d194a9a6222df7e79192417caa` | `HSS02_V1.1.21_20260626_ota_firmware.bin` | 5735424 | `82ba31706733c2f329e29f8727d745fee1764741f28889add551bf6c45a90de4` |
| [V26.36.001.1.1.1.1.3](https://ls-app-file.haylou.com/firmwares/V26.36.001.1.1.1.1.3.zip) | 20184686 | `356f1174bdadfb2146d5fd0b7c9a647bac604cb4f29b28f976c2d455196fd30f` | `HSS02_V1.1.3_ota_full.bin` | 20216832 | `95a1989b178e9256d30fb7bb62ad6a109c0f3273ef2bc978ca0d324a0e10fe1b` |

The .21 archive matches the HSS02 commercial version independently recorded in [the product review](https://chinagadgetsreviews.com/haylou-watch-hyper-unboxing-first-impressions.html) and its member is named HSS02. The .3 archive uses the exact HSR03 FCC test-software string, but its BIN filename identifies HSS02; assignment to HSR03 is unresolved. Both archives were downloaded from the public manufacturer host (HTTP 200), passed ZIP CRC validation and were extracted. Both BINs start with `AOTA` and contain `ats514s_390x450_config_n` at offset 96. No signature verification, physical installation, shared-board equivalence or cross-flash compatibility is established. / A versão .21 coincide com a versão comercial HSS02 e com o nome do BIN; a .3 coincide com a versão de ensaio HSR03, mas seu BIN é nomeado HSS02. A atribuição ao HSR03 permanece incerta. Ambos foram baixados (HTTP 200), passaram CRC e foram extraídos. Cabeçalho AOTA e configuração comum não comprovam equivalência física. Não houve gravação nem validação de assinatura.

FCC evidence: [HSR03 report BLA-EMC-202610-A10-02](https://device.report/m/632cc9a033c1f97566c81733799ac4a81673d03013002b8d2c6dcc48b527773a.pdf) gives AT614S_V01 and V26.36.001.1.1.1.1.3. The Hyper review gives V26.36.001.1.1.1.1.21. The firmware BIN .3 has high entropy outside its small header; its payload is not decoded, so no claim of encryption or exact partition layout. Both original packages and extracted BINs preserved in local research directories. Ten additional candidate archive URLs for previously documented other models returned HTTP 404; no new acquisition from those requests. / Dois pacotes novos, um modelo novo corroborado (Watch Hyper), HSR03 pendente por conflito de identidade. Não repetir as tentativas 404 sem nova evidência.

## Solar Pro acquisition / Aquisição Solar Pro (2026-12-02)

Twelve new public filename candidates checked against recorded prior attempts, using known version strings and packaging conventions; eleven returned HTTP 404. One successful archive for a previously unacquired device: [LS18_V1.0.0B04.zip](https://ls-app-file.haylou.com/firmwares/LS18_V1.0.0B04.zip), 969633 bytes, SHA-256 `c7d6fbed07fb700f23f8412314001989e7af85ca48a0980a20e6a3a3661fc625`; CRC passed; `Core1.0.0B04(LS18).bin`, 1681076 bytes, SHA-256 `eea97b9d163808ff8b13947740a9d4a630161a19196c6c3281feecf6e186fee7`. Embedded name HAYLOU Solar Pro and LS18001 corroborate the model. An RTL8763EW software reference is present, without physical silicon validation. See [Solar Pro dossier](Haylou-Solar-Pro/README.md). The other tested names (RS4, RT, RS4 Max, RS5, Watch 2 Pro, Solar 5, Solar Neo, Solar Ultra) were not valid public downloads. Local evidence: `APK_RESEARCH_MULTI_APP/PUBLIC_OTA_NEW_MODEL_CANDIDATES/PACKAGING_VARIANT_RESULTS_R4.json`. No old firmware redownloaded and no physical writing performed.

PT-BR: 12 endereços candidatos novos; 11 HTTP 404, um OTA novo confirmado para Solar Pro. Total do catálogo: sete modelos com associação corroborada e um associado por versão (Watch S6), 8/41 incluindo esse último. HSR03 permanece com divergência de identificação e não é contado. Sem redistribuição do binário, gravação física ou dump integral.

## Cross-application acquisition audit / Auditoria entre aplicativos

See [routing and revised acquisition plan](OTA_ACQUISITION_PLAN.md) and [machine-readable matrix](OTA_ACQUISITION_MATRIX.json). Local scoped audit: 79 unique file URLs, 72 HTTP 404, seven HTTP 200, all on one host. New evidence prioritizes Move for HF014 Iron Neo (with documented Fun support as an alternative), Watch for R8/S8, Fit for original LS02 and LS05-1, Filwans for HF002/HF003, and Sport for LS01. No new OTA downloaded; coverage unchanged. / Sem novo download OTA; cobertura inalterada. Os aplicativos e as variantes são separados por evidência.

## Smart-Time Pro base APK follow-up / Revisão do APK base Smart-Time Pro

The local 78,643,200-byte historical XAPK is truncated. Its first member, the
58,289,218-byte base APK, was recoverable as a complete ZIP; all 11,056 ZIP members
passed CRC. Base APK SHA-256:
`e68d7a60db548f11ac7b0dcf3a374cd12fabfd366b35bbd13d8064eca8bef11f`.
The historical version label comes from the mirror. The signer and exact installed
version were not independently authenticated.

A static scan of the APK base found `Haylou Watch R8` and `Haylou Watch S8` in
`classes3.dex`, alongside a reference to the firmware check route.
The latest-version route also appears in `classes4.dex`, which references
`api.smawatch.cn`. Shared DEX placement does not prove that both models use
those routes or can pair with this release. There were no matching board identifiers
`JL13-MB-V11` or `JL14-MB-V12` in the inspected DEX and bounded asset scope.
The three archive members with firmware-like suffixes were one debug-named
resource and two fonts. No R8/S8 firmware package or flash readback was obtained.

PT-BR: o XAPK está truncado, mas o APK base foi recuperado e validado por CRC.
Os nomes R8 e S8 aparecem no código estático. Pareamento, elegibilidade,
pacotes específicos e leitura física continuam pendentes. Os binários
permanecem no acervo local.
