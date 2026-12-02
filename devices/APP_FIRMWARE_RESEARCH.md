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

Haylou Sport (LS01): [manual](https://manuals.plus/haylou/haylou-smartwatch-user-manual), [historical app com.ido.dongha_ls](https://www.appbrain.com/app/haylou-sport/com.ido.dongha_ls). Haylou Move: [com.crrepa.haylou.move](https://play.google.com/store/apps/details?id=com.crrepa.haylou.move), related ZL54CJ/Zwear lead. These two additional archives have not yet been downloaded or statically analyzed. / Ainda não baixados/analisados.

## Static findings / Resultados estáticos

- **Haylou Fun:** [37 WATCH entries with official original image references](haylou-fun-catalog.json). DEX 6 contains `app/device/getDeviceVersion` and `app/device/getFontVersion`; DEX 7 contains `app/device/getOTAVersion` (exact behavior not established). Known production metadata hosts include morefitapphk.haylou.com and morefitappcn.haylou.com. Response fields include projectNo, versionNo, packageFile, packageMd5, totalPackageFile and totalPackageMd5. These are metadata, not a physical backup.
- **Filwans Watch:** 321074 DEX strings examined. Observed morefitapphk.filwans.com, morefitappcn.filwans.com, Haylou hosts and getDeviceVersion/getDeviceOta/getOTAVersion route strings. Shared LS-model strings are not a Filwans compatibility table. No validated firmware URL or structured device catalog extracted.
- **Haylou Watch:** 657581 DEX strings examined. Observed api.smartdevices.health, api.smawatch.cn and SMA storage hosts. DFU-related methods, `r8_pair.webp` resource and two font binaries (`arialuni_U24.bin`, `korean_lane.bin`) found. Two firmware URL strings explicitly identify KUMI test files; excluded as not established Haylou firmware. No Haylou R8/S8 OTA acquired.
- **Haylou Fit:** 3149 parsed DEX strings; no confirmed OTA route or exact model table extracted. Two unclassified binary resources `res/Bv.bin` (644672 bytes) and `res/sU.bin` (521896 bytes) are candidates for format identification, not proven firmware.

PT-BR: Os quatro pacotes foram inspecionados sem instalar. Filwans compartilha arquitetura de consulta semelhante à Haylou; Haylou Watch usa infraestrutura SMA. Recursos de fontes, mostradores, arquivos de teste KUMI e binários sem formato confirmado não são considerados firmwares Haylou. As duas outras aplicações legadas foram identificadas, não analisadas.

## Actual public firmware download rechecks / Downloads reais revalidados

| Model | File | HTTP | Bytes | SHA-256 |
|---|---|---:|---:|---|
| LS05 | [1594435107_8146.bin](https://update.ute-tech.com.cn/ble/b5f657fe23dbd12aa96abe70932618c0/RH192IA/1594435107_8146.bin) | 200 | 236600 | cae4b864eb773539f5394287c170e429c24fcc00ae5ab44113a6eaca7f7b0f2d |
| LS11 | [V22.07.001.1.1.1.3.46_4_1_code_res_font.zip](https://ls-app-file.haylou.com/firmwares/V22.07.001.1.1.1.3.46_4_1_code_res_font.zip) | 200 | 25298655 | 5716d74e750366e68ab364a76c0f1f7afa20e078787c31a086ebf8276abf1ea4 |
| LS16 | [LS16_V1.0.0B45.zip](https://ls-app-file.haylou.com/firmwares/LS16_V1.0.0B45.zip) | 200 | 941008 | 7cb47382ee437dcf8be6df71b96cb7492035d01eeccbf5f469e03aedb141f776 |

These are existing archived versions re-downloaded in the research session, not three new supported models. ZIP structure was checked; no firmware was installed. LS16 previously acquired via documented vendor metadata, expected/computed MD5 ca578a7d349b28aa313fc29a6c736ddb; archive includes Core1.0.0B45(LS16).bin (1620864 bytes). Prior generic metadata requests without individual watch identity returned HTTP 500 for LS16/LS11/LS12/LS05S/LS17/LS19/LS20/LS23. Candidate LS11 4.28 storage URL returned HTTP 404; [forum attachment](https://4pda.to/forum/index.php?showtopic=1045780&st=5460) remains a lead, not a validated download.

PT-BR: Pacotes existentes baixados novamente; estrutura ZIP e hashes conferidos, nenhum novo modelo obteve OTA. Consultas sem identidade individual retornaram erro 500, e o caminho candidato 4.28 retornou 404. Não foram usados identificadores inventados, gravação, DFU ou contorno de autenticação. A emulação de um relógio real e a captura dinâmica dos demais aplicativos não foram realizadas.
