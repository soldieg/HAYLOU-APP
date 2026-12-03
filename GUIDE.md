# Haylou Studio Universal

Independent, open-source Windows application for reading and controlling real Haylou smartwatches over Bluetooth LE. No virtual smartwatch or fictional device values.

[Download latest release](https://github.com/soldieg/HAYLOU-APP/releases/latest) · [Supported devices](SUPPORTED_DEVICES.md) · [41 research dossiers](devices/README.md) · [Request device support](https://github.com/soldieg/HAYLOU-APP/issues/new?template=device-support.yml)

[Project roadmap (English)](ROADMAP.md#english) · [Roadmap do projeto (português)](ROADMAP.md#português)

## Supported devices

[Browse the bilingual device catalog and 41 research dossiers](devices/README.md), including FCC identifiers, hardware evidence and known firmware strings. [Solar Plus RT3 (LS16)](devices/Haylou-Solar-Plus-RT3/README.md) has an experimental vendor reader and readback-gated controls; [Solar (LS05)](devices/Haylou-Solar/README.md) and [RS4 Plus (LS11)](devices/Haylou-RS4-Plus/README.md) have archived firmware research and standard GATT reading only. Other catalog entries have standard GATT reads when exposed, not validated proprietary support.

## English

The selected-device card uses the GitHub Haylou Fun catalog snapshot, manufacturer-hosted images and documented display resolution. It separates image dimensions from display resolution and advertisement matching from read identity. The LS16 Firmware tab can download and extract the exact hash-verified official B45 OTA package, without accessing installed flash. No physical dump or flashing backend is enabled.

### How to use

1. Extract the Windows x64 ZIP or run the standalone `haylou-studio-universal.exe`.
2. Scan and select the watch. Confirm ownership and exclusive access (disconnect the official app and any other collector).
3. Click **Read device**. The application obtains real BLE responses, reads available settings and disconnects. Unknown values remain "Not read".
4. In **Device**, available controls show the read value and supported candidate choices. Prepare an individual change, review its evidence level, authorize it and apply. The application revalidates the exact LS16002/B45 identity and reads the old setting before a SET; a unique ACK and matching readback are required to confirm success. Changes are never retried automatically. If confirmation fails, read again before changing another setting.
5. **Firmware** shows the actual firmware, latest locally collected OTA history, public GitHub support status and firmware-export capability examination. **Communication** explains and saves the technical exchange.

### Compatibility

| Device | Code | Latest collected OTA | Current support |
| --- | --- | --- | --- |
| Solar Plus / RT3 | LS16 | B45 | Experimental physical reader and fixed setting controls for exact LS16002/B45 |
| Solar | LS05 | V001947 | OTA archive; generic standard GATT reads only |
| RS4 Plus | LS11 | 4.21 | OTA archive; generic standard GATT reads only |
| Other Haylou | 39-entry catalog or unknown | Unknown | Advertisement recognition and standard GATT reads when available |

The [41 research dossiers](devices/README.md) preserve FCC and firmware evidence separately from actual app compatibility. Research-reported version strings are not necessarily current or downloaded OTA packages. The complete [model matrix](SUPPORTED_DEVICES.md) and [machine-readable catalog](supported-devices.json) are public. On selection, the application attempts to fetch that static catalog from GitHub using Windows curl, with local fallback. No selected-device identifier is sent. Remote information never grants permission to execute a new command.

### LS16 controls

| Function | Implementation/evidence |
| --- | --- |
| Brightness (20/40/60/80/100), display duration (5/10/15 s) | Individual SET + readback; historical physical ACK/readback for brightness 20/40 only |
| Metric/imperial, 12/24 h, Celsius/Fahrenheit, English/Portuguese watch language | Individual SET + readback; historical physical ACK/readback for 12 h and Celsius only; full supported-language list remains unresolved |
| Power saving, raise to wake, AOD, Pan/touch vibration | Experimental SDK bit controls; preserve and verify all other reported bits |
| Heart-rate monitor mode, real-time and monitoring flags | Experimental controls, not medical measurements |
| Last reported heart-rate sample | Local read; not a new actively initiated measurement; no sample value or timestamp in exported logs |
| Existing watch-face selection | Experimental; only a nonzero ID in a freshly read, fully parsed installed list |
| Existing alarms | Read complete list; experimental enable/disable only; fresh list/count and preservation check before/after |
| Bluetooth indicator, heart-rate alert limits, new alarm creation/time change, new watch-face upload | Read where available; no validated write path enabled |

The expanded public runtime has **not yet been validated on physical hardware**. Historical evidence for individual operations is not proof of the new runtime. Device-reported SDK flags do not prove physical sensor support. Read-only and unsupported fields remain explicitly marked. A failed write/readback can mean the value changed; no automatic retry or rollback is claimed. No SET is sent to other models/firmware. No flashing, DFU, binding or unknown memory commands.

### Firmware extraction and contributions

The Firmware tab now has two separate buttons: **Check extraction support** runs a focused session (identity, firmware and GATT inventory only, without the full settings scan); **Extract firmware** remains disabled because no validated flash-read backend is implemented for any model. The result is explicitly displayed as Not checked, Checking, Unavailable, Inconclusive or Cancelled. Bluetooth service/characteristic counts are optional technical details, not proof of flash access. The check outcome is included in the communication report.


Every connected session examines the GATT services and readable-characteristic count. This is an **extraction capability check**, not a flash read. No verified physical firmware export method currently exists in this application for any catalog model, including LS16. The official B45 OTA image and previous V12 communication captures do not establish the installed flash contents. The program never fabricates a firmware dump or labels communication bytes as firmware.

The communication report explains how many read requests, validated replies/list results, verified changes and unresolved events were recorded. For each session with communication, the app saves `communication.json`, `communication.bin` (HAYLOG metadata, not firmware) and `communication.zip` containing the pair. It includes extraction-check status and model/filtered firmware metadata. No raw BLE payload, MAC, account identifiers, personal names, operating-system information, location, heart-rate samples or alarm content are exported.

To contribute, review the public report and authorize publication. Direct submission uses your own authenticated GitHub CLI to create an issue containing the sanitized report; no embedded token. **Open form and select ZIP** opens the prefilled form and selects the actual ZIP in Windows Explorer. Drag the selected file onto GitHub's attachment area or choose it with the attachment button. The public issue API does not automatically attach the binary file. No automatic upload of a firmware image or private dump occurs. Share only manufacturer firmware or other files you are authorized to redistribute.

### Build (Windows x64)

Install stable Rust and MSVC C++ build tools. From the repository root:

```powershell
.\program\scripts\build-release.ps1
```

Use `-Offline` if dependencies are cached. Release files are generated in `dist\Haylou-Studio-Universal-v0.6.1`. Prior release v0.4.0 and Git history remain available. Historical research libraries remain internal; no virtual UI is exposed.

## Dispositivos suportados

[Consulte o catálogo bilíngue e os 41 dossiês de pesquisa](devices/README.md), incluindo identificadores FCC, evidências de hardware e versões conhecidas. [Solar Plus RT3 (LS16)](devices/Haylou-Solar-Plus-RT3/README.md) tem leitor proprietário e controles experimentais com releitura; [Solar (LS05)](devices/Haylou-Solar/README.md) e [RS4 Plus (LS11)](devices/Haylou-RS4-Plus/README.md) têm acervo de firmware e leitura GATT padrão. Demais entradas têm leitura GATT padrão quando disponível, não suporte proprietário validado.

## Português (Brasil)

A ficha do relógio selecionado usa o catálogo Haylou Fun do GitHub, imagens hospedadas pelo fabricante e resolução de tela documentada. Dimensão da imagem não é resolução da tela; anúncio não comprova identidade. A aba Firmware do LS16 permite obter e extrair o pacote OTA oficial B45 com hashes verificados, sem ler a flash instalada. Dump físico e gravação continuam pendentes.

Ferramenta independente e de código aberto para ler e controlar smartwatches Haylou reais via Bluetooth LE. Não há simulador ou relógio virtual na interface.

### Como utilizar

1. Abra o EXE Windows x64, busque e selecione seu relógio.
2. Confirme a propriedade e desconecte o aplicativo oficial e outros coletores.
3. Clique em **Ler dispositivo**. O programa lê os dados reais; campos sem resposta permanecem "Não lido".
4. Em **Dispositivo**, escolha a configuração, prepare uma alteração e confirme a autorização. A sessão verifica o modelo LS16002/B45, lê o valor atual, envia um SET permitido e exige ACK inequívoco e releitura correspondente. Não há repetição automática. Se uma mudança ficar incerta, leia novamente antes de prosseguir.
5. As abas **Firmware** e **Comunicação** mostram a versão, o histórico coletado, a situação de suporte e o resumo técnico.

### Dispositivos e controles

| Modelo | Código | Último OTA coletado | Suporte |
| --- | --- | --- | --- |
| Solar Plus / RT3 | LS16 | B45 | Leitura física e controles experimentais no perfil LS16002/B45 |
| Solar | LS05 | V001947 | Acervo OTA; leitura GATT padrão |
| RS4 Plus | LS11 | 4.21 | Acervo OTA; leitura GATT padrão |
| Demais Haylou | Catálogo ou desconhecido | Não coletado | Detecção e GATT padrão quando disponível |

Os [39 dossiês técnicos](devices/README.md) preservam evidências FCC, variantes e versões relatadas, sem confundi-las com OTAs coletadas ou versões mais recentes. O [catálogo completo](SUPPORTED_DEVICES.md) contém 39 entradas. O programa consulta o [manifesto público](supported-devices.json) ao selecionar um dispositivo (curl do Windows; usa informações locais se indisponível). A consulta não transmite a identidade do relógio e não altera as permissões do protocolo.

Os controles do LS16 incluem brilho, tempo de tela, métrica, formato de hora, temperatura, idioma, economia de energia, levantar pulso, AOD, vibração Pan/toque, flags e modo de monitor cardíaco, e seleção de mostradores instalados. Há leitura local da última amostra cardíaca e lista de alarmes, com opção experimental de ativar/desativar alarmes existentes. O histórico anterior confirma ACK/releitura de brilho 20/40, formato 12 h e Celsius. Os demais valores/controles são experimentais.

Indicador Bluetooth, limites cardíacos, criação/exclusão/alteração de horário de alarmes e envio de novos mostradores ainda não têm escrita validada. A nova integração não foi testada fisicamente; os testes são offline. A amostra cardíaca é a última informada pelo relógio, não uma medição clínica iniciada no momento.

### Firmware e relatório

A aba Firmware possui dois botões distintos: **Verificar possibilidade de extração** executa uma sessão dedicada à identidade, versão e inventário GATT, sem consultar todas as configurações; **Extrair firmware** permanece desabilitado porque nenhum modelo possui método validado de leitura da flash implementado. O resultado aparece explicitamente como Não verificado, Verificando, Indisponível, Inconclusivo ou Cancelado. As contagens Bluetooth ficam em detalhes opcionais; não comprovam acesso à flash. O resultado da verificação acompanha o relatório técnico.


Toda sessão conectada examina as capacidades GATT para verificar a possibilidade de exportação. **Não há dump físico validado para nenhum modelo nesta versão.** O B45 oficial é um pacote OTA, não uma cópia da flash instalada. O programa não inventa dumps nem tenta comandos proprietários de memória desconhecidos.

O relatório mostra consultas, resultados validados, alterações confirmadas e eventos não resolvidos. Os arquivos `communication.bin` e `communication.json` são metadados da comunicação; `communication.zip` contém os dois. Não são incluídos payload bruto, MAC, nomes pessoais, Windows, localização, conta, amostras cardíacas ou conteúdo de alarmes. O relatório inclui o estado do exame de extração, não um firmware inexistente.

Revise e autorize a contribuição. O envio direto usa o GitHub CLI autenticado pelo próprio usuário. O botão **Abrir formulário e selecionar ZIP** abre o formulário preenchido e seleciona o ZIP real no Explorer. Arraste-o para a área de anexos ou use o botão de anexar. A API de issues não anexa esses arquivos automaticamente; não há token incorporado. Compartilhe somente arquivos autorizados.

### Compilação

Instale Rust e ferramentas MSVC. Execute `.\program\scripts\build-release.ps1` na raiz; use `-Offline` se as dependências estiverem em cache. Saída: `dist\Haylou-Studio-Universal-v0.6.1`. A versão anterior foi preservada.

## License / Licença

MIT for project-authored code. Third-party libraries retain their licenses. No manufacturer firmware, private captures or proprietary SDK source is redistributed. Independent research project, not affiliated with Haylou.

## Legacy parity v0.6.1 / Paridade com o aplicativo antigo

Five focused real-device read groups are available for the exact LS16 B45
profile: display/power, system, faces/storage, sensor settings/last sample, and
existing alarms. Each group verifies identity and refreshes only its fields.
The firmware check observes the documented diagnostic and OTA GATT channel
properties; it neither enters OTA mode nor proves flash-read capability.
The 39 model entries link to their GitHub dossiers; 32 have matched model-specific
image references. Model and firmware comparisons are independent, exact-string
checks, not compatibility or latest-version claims.

Cinco grupos de leitura dedicados ao perfil LS16 B45: tela/energia, sistema,
mostradores/armazenamento, sensores/última amostra e alarmes existentes. Cada
grupo verifica a identidade e atualiza apenas seus campos. A verificação de
firmware examina as propriedades GATT documentadas de diagnóstico e OTA, sem
ativar o modo OTA e sem alegar acesso à flash. As 39 entradas têm dossiê no
GitHub e 32 têm imagem específica associada. As comparações de modelo e firmware
são separadas e exatas; não comprovam compatibilidade ou última versão.

See / Consulte [LEGACY_COMPARISON.md](LEGACY_COMPARISON.md).

## Hello App

[Abrir Hello App](https://soldieg.github.io/HAYLOU-APP/) · [Código do site](site/)

O site mantém o modo de demonstração. No Windows, clique em **Hello App** no Studio para abrir a mesma interface e use **Avançado** para ler e controlar um relógio real. Essa sessão roda apenas no computador. A publicação no GitHub usa a confirmação do Studio.
