# Haylou Studio Universal

Independent, open-source Windows tool for **reading real Haylou smartwatches over Bluetooth LE**. No simulated device, fictional values, or virtual smartwatch is exposed in the application.

[Download latest release](https://github.com/soldieg/HAYLOU-APP/releases/latest) · [Request device support](https://github.com/soldieg/HAYLOU-APP/issues/new?template=device-support.yml)

## Supported devices

[Browse the bilingual device catalog and 40 research dossiers](devices/README.md), including FCC identifiers, hardware evidence and known firmware strings. [Solar Plus RT3 (LS16)](devices/Haylou-Solar-Plus-RT3/README.md) has an experimental vendor reader; [Solar (LS05)](devices/Haylou-Solar/README.md) and [RS4 Plus (LS11)](devices/Haylou-RS4-Plus/README.md) have archived firmware research and standard GATT reading only. Other catalog entries have standard GATT reads when exposed, not validated proprietary support.

## English

### How to use

1. Extract the Windows x64 release ZIP and run `haylou-studio-universal.exe`.
2. Scan for nearby Haylou devices and select the correct watch. The device screen shows the advertised model/name; advertisement identification is not authentication.
3. Confirm ownership and exclusive access (disconnect the official app and other collectors). Click **Read device**. The program opens an actual read-only BLE session, updates the display as responses arrive, and disconnects at the end.
4. The **Device**, **Firmware**, and **Communication** views belong to the selected physical device. Unavailable fields remain "Not read". After disconnection, the displayed values are from the last read, not live telemetry.

### Supported reading

| Device | Code | Latest collected OTA | Current support |
| --- | --- | --- | --- |
| Solar Plus / RT3 | LS16 | B45 | Experimental actual BLE reader: exact LS16002/B45 identity gate, 29 distinct historically observed GET requests (plus a final battery reread); settings/metadata decoders |
| Solar | LS05 | V001947 | Firmware archive (V001142, V001947); generic GATT read only; proprietary protocol pending |
| RS4 Plus | LS11 | 4.21 | Firmware archive (3.46, 3.55, 4.14, 4.21); generic GATT read only; proprietary protocol pending |
| Other Haylou | Catalog or unknown | Not collected | Model recognition by advertisement and standard GATT identification/firmware/battery reads when exposed |

The 37-entry catalog includes catalog/certification candidates. Names and model codes are matched conservatively; a name alone does not verify the actual hardware. Standard GATT reads may be unavailable. For LS16, further vendor GETs are permitted only after the expected GATT service, model and firmware have been validated. No SET, OTA/DFU, pairing, firmware write, or unknown proprietary command is used. Some settings and SDK feature flags are only partially interpreted; unknown or empty responses are not zero values. Sensor configuration is not a clinical measurement. The public reader has offline regression tests, but the new expanded physical session has not yet been tested on hardware.

### Communication log and contributions

Each completed/cancelled read with recorded communications saves `communication.json`, `communication.bin` and a `communication.zip` containing the pair in a new local `communication_logs/session-...` folder beside the EXE. Logs contain relative time, direction, fixed operation name, request opcode/selector, byte count and result. They exclude BLE addresses, raw payloads, personal names, Windows information, location, account identifiers and health/history values. Model and a filtered firmware version are included as technical metadata. No automatic upload occurs.

If your device is unsupported, use the Firmware view. It shows the version read from the watch and the latest **collected** OTA (not a claim about the latest manufacturer version). Review the public report and authorize publication. **Submit report directly (GitHub CLI)** uses your own already-authenticated GitHub CLI to create an issue containing sanitized metadata and up to 160 communication events. Alternatively, open the prefilled GitHub issue form in your browser. Attach the reviewed `communication.zip` manually. GitHub's public issue API does not provide arbitrary BIN attachment upload for ordinary contributors. GitHub account authentication is separate; no token is stored in the app.

**Important:** The previous V12 BIN/JSON captures are communications, not complete flash dumps. This release has no validated on-device firmware dump method. The contribution BIN is a versioned HAYLOG metadata file, not firmware. Please share only firmware files you are authorized to redistribute, with model/version/source/hash; never post private full-device dumps. No manufacturer firmware, APK, or private captures are bundled.

### Build (Windows x64)

Install Rust stable and MSVC C++ build tools. From the repository root in PowerShell:

```powershell
.\program\scripts\build-release.ps1
```

Use `-Offline` if dependencies are cached. The build tests the retained protocol/research libraries and the real-device application, then generates the standalone release at `dist\Haylou-Studio-Universal-v0.4.0`. The older source and release v0.3.0 remain available in Git history. Historical virtual-model libraries remain internal research/test dependencies, not application screens. Original firmware and private fixture tests requiring local files are not bundled.

## Dispositivos suportados

[Consulte o catálogo bilíngue e os 40 dossiês de pesquisa](devices/README.md), incluindo identificadores FCC, evidências de hardware e versões conhecidas. [Solar Plus RT3 (LS16)](devices/Haylou-Solar-Plus-RT3/README.md) tem leitor proprietário experimental; [Solar (LS05)](devices/Haylou-Solar/README.md) e [RS4 Plus (LS11)](devices/Haylou-RS4-Plus/README.md) têm acervo de firmware e leitura GATT padrão. Demais entradas têm leitura GATT padrão quando disponível, não suporte proprietário validado.

## Português (Brasil)

Ferramenta independente e de código aberto para **ler smartwatches Haylou reais por Bluetooth LE**. A interface não apresenta simuladores, valores fictícios ou relógio virtual.

### Como utilizar

1. Extraia o ZIP Windows x64 e execute `haylou-studio-universal.exe`.
2. Busque dispositivos, selecione o relógio e confirme propriedade e exclusividade (desconecte o Haylou Fun e outros coletores).
3. Clique em **Ler dispositivo**. A sessão BLE é física, somente leitura, com atualização conforme as respostas chegam e desconexão ao final.
4. As abas **Dispositivo**, **Firmware** e **Comunicação** pertencem ao aparelho selecionado. Campos indisponíveis permanecem "Não lido"; valores após desconexão são da última leitura, não telemetria ao vivo.

### Compatibilidade

| Modelo | Código | Último OTA coletado | Suporte atual |
| --- | --- | --- | --- |
| Solar Plus / RT3 | LS16 | B45 | Leitor físico experimental: identidade LS16002/B45 validada, 29 GETs distintos observados historicamente (mais releitura da bateria); configurações e metadados |
| Solar | LS05 | V001947 | Acervo V001142/V001947; leitura GATT padrão; protocolo proprietário pendente |
| RS4 Plus | LS11 | 4.21 | Acervo 3.46/3.55/4.14/4.21; leitura GATT padrão; protocolo proprietário pendente |
| Outros Haylou | Catálogo ou desconhecido | Não coletado | Reconhecimento por anúncio e leitura GATT padrão quando exposta |

O catálogo de 37 entradas inclui candidatos de catálogo/certificação. Nome anunciado não autentica o hardware. GETs proprietários adicionais só são executados após validar o canal GATT, modelo e firmware LS16. Sem SET, OTA/DFU, pareamento, gravação ou comandos proprietários desconhecidos. Configurações de sensores e flags SDK são informações de configuração, não medições clínicas. A nova sessão física ampliada ainda precisa ser validada em hardware.

### Comunicação e contribuição

Ao terminar uma leitura com comunicação registrada, o aplicativo cria uma pasta local `communication_logs/session-...` ao lado do EXE, com **communication.bin**, **communication.json** e **communication.zip** contendo os dois arquivos. O log registra apenas tempo relativo, direção, operação, opcode/seletor da solicitação, tamanho e resultado. Não contém MAC, payload bruto, nome pessoal, Windows, localização, conta, dados de saúde ou histórico pessoal.

Na aba Firmware, consulte a versão lida e a mais recente coletada no projeto (não necessariamente a última oficial). Revise a prévia do relatório e autorize sua publicação. **Enviar relatório direto (GitHub CLI)** cria a issue com metadados sanitizados e até 160 eventos utilizando o GitHub CLI instalado e autenticado pelo usuário. Como alternativa, abra o formulário preenchido no navegador. Anexe manualmente o ZIP revisado. O programa não incorpora token, não envia dados automaticamente e não publica arquivos privados.

**Atenção:** as capturas BIN/JSON V12 anteriores são registros de comunicação, não dumps integrais da flash. Ainda não existe método de dump físico validado neste aplicativo. O BIN novo é um log HAYLOG, não firmware. Compartilhe apenas firmwares cuja redistribuição seja autorizada, com modelo, versão, origem e hash.

### Compilação

Instale Rust e ferramentas MSVC. Execute `.\program\scripts\build-release.ps1` no PowerShell da raiz. Use `-Offline` se as dependências já estiverem armazenadas. O pacote será gerado em `dist\Haylou-Studio-Universal-v0.4.0`. O conhecimento das bibliotecas de pesquisa e testes anteriores permanece no código, mas o aplicativo não exibe o ambiente virtual. A versão anterior continua no histórico do GitHub.

## License / Licença

MIT for project-authored code. Third-party libraries retain their own licenses; firmware and manufacturer material are not relicensed or redistributed here. Independent research project, not affiliated with Haylou.
