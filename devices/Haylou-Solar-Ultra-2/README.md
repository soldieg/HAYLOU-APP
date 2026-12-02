# HAYLOU Solar Ultra 2 (HSR03)

[Device index / Índice de dispositivos](../README.md)

## Identification / Identificação

| Field / Campo | Value / Valor |
|---|---|
| Product / Produto | Haylou Solar Ultra 2 |
| Model / Modelo | HSR03 |
| FCC ID | [2AMQ6-HSR03](https://fccid.io/2AMQ6-HSR03) |
| FCC action date / Data FCC | 2026-12-01 (not launch date / não é lançamento) |
| Companion app / Aplicativo | Haylou Fun (manual) |
| Radio | 2402–2480 MHz |
| FCC test hardware / Hardware de ensaio | AT614S_V01 |
| FCC test software / Software de ensaio | V26.36.001.1.1.1.1.3 |
| Studio support / Suporte Studio | Research only / pesquisa somente |

The FCC user manual identifies the Solar Ultra 2 as a smartwatch. The analyzed Haylou Fun 4.0.8 asset does not contain HSR03; do not infer its deviceCode, product image URL or firmware package. / O manual FCC identifica o Solar Ultra 2 como smartwatch. O ativo analisado da versão 4.0.8 não contém HSR03; não inferir deviceCode, URL de imagem ou pacote OTA.

## FCC version and OTA attribution conflict / Versão FCC e divergência de atribuição OTA

[Report BLA-EMC-202610-A10-02](https://device.report/m/632cc9a033c1f97566c81733799ac4a81673d03013002b8d2c6dcc48b527773a.pdf) identifies model HSR03, hardware AT614S_V01 and software V26.36.001.1.1.1.1.3. Two other public reports corroborate these fields ([BLE](https://device.report/m/e6c7d10b3065b2aa557af94669d4698ce87169bf6a8d4da05f16421532788357), [RF exposure](https://device.report/m/637a43c6b39231bca990faa81b11ec0b5fe30b64f49c6d0048cc1c89f5986244)). Extracted report text reviewed; PDF page images not verified in this pass. / Texto extraído dos relatórios conferido; imagens das páginas PDF não verificadas nesta rodada.

The [public archive](https://ls-app-file.haylou.com/firmwares/V26.36.001.1.1.1.1.3.zip) returned HTTP 200 and passed CRC, but its member is named `HSS02_V1.1.3_ota_full.bin`. The separate confirmed Watch Hyper .21 archive has the same AOTA and configuration fields. Therefore the .3 package is an unresolved model-attribution candidate, **not** a confirmed HSR03 firmware acquisition. See [Watch Hyper package evidence](../Haylou-Watch-Hyper/README.md#public-ota-acquisition--aquisição-ota-pública-2026-12-02). / O arquivo público retornou HTTP 200 e passou CRC, porém o BIN identifica HSS02. Não contar como firmware HSR03 confirmado nem gravar em nenhum modelo com base nessa associação.

## Official documents / Documentos oficiais

- [FCC filing and exhibits: manual, internal and external photos, label, antenna and radio test reports](https://fccid.io/2AMQ6-HSR03#exhibits)
- [Manufacturer manual (public mirror)](https://manuals.plus/haylou/solar-ultra-2-hsr03-hsr03-haylou-solar-ultra-2-smart-watch-manual)

The FCC index lists public photographs; individual image pages and component markings have not been visually verified here. No proprietary binaries are redistributed. / O índice FCC lista fotos públicas; páginas e marcações dos componentes não foram conferidas visualmente nesta atualização. Nenhum binário proprietário redistribuído.
