# Supported devices / Dispositivos suportados

Current application release: **0.6.1**. Firmware versions listed here are the latest collected by this project, not necessarily the latest from the manufacturer. Catalog entries include regional or certification candidates.

Versões listadas são as últimas coletadas pelo projeto, não necessariamente as últimas do fabricante. O catálogo contém candidatos regionais ou de certificação.

| Model | Code | Latest collected OTA | Research version references (not collected/latest) | Support | Physical firmware dump |
| --- | --- | --- | --- | --- | --- |
| Solar Plus / RT3 | LS16 | B45 | — | LS16 B45 experimental read/control | Not implemented |
| Solar | LS05 | V001947 | RH192IBV003868 | OTA archive; standard GATT only | Not implemented |
| RS4 Plus | LS11 | 4.21 | V22.07.006.1.1.1.5.5 | OTA archive; standard GATT only | Not implemented |
| Smart Watch | LS01 | Unknown | V9 | Advertisement + standard GATT only | Not implemented |
| Smart Watch 2 | LS02 | Unknown | RH208DV000924, V003416 | Advertisement + standard GATT only | Not implemented |
| RS3 | LS04 | Unknown | — | Advertisement + standard GATT only | Not implemented |
| RT | LS05S | Unknown | V21.01.004.2.1.1.3.51 | Advertisement + standard GATT only | Not implemented |
| GS | LS09A | Unknown | — | Advertisement + standard GATT only | Not implemented |
| GST | LS09B | Unknown | — | Advertisement + standard GATT only | Not implemented |
| RT2 | LS10 | Unknown | — | Advertisement + standard GATT only | Not implemented |
| RS4 | LS12 | Unknown | V21.05.010.2.1.1.4.25, V21.05.010.2.1.1.4.30 | Advertisement + standard GATT only | Not implemented |
| GST Lite | LS13 | Unknown | — | Advertisement + standard GATT only | Not implemented |
| Solar Lite | R001 | Unknown | V23.12.001.1.1.16.11.38 | Advertisement + standard GATT only | Not implemented |
| Watch 2 Pro | S001 / HF001 | Unknown | V23.19.001.1.1.1.1.3 | Advertisement + standard GATT only | Not implemented |
| RS4 Max | LS17 | Unknown | V23.14.016.1.1.1.1.24 | Advertisement + standard GATT only | Not implemented |
| Watch R8 | R002 | Unknown | 0.0.4, 0.0.7 | Advertisement + standard GATT only | Not implemented |
| Watch S8 | S002 | Unknown | — | Advertisement + standard GATT only | Not implemented |
| Solar Pro | LS18 | Unknown | LS18_B04 | Advertisement + standard GATT only | Not implemented |
| RS5 | LS19 | Unknown | V23.17.001.1.1.1.1.2 | Advertisement + standard GATT only | Not implemented |
| Solar Neo | LS21 / HF008 | Unknown | V24.19.001.1.1.9.1.48 | Advertisement + standard GATT only | Not implemented |
| Solar 5 | LS20 / HF004 | Unknown | V24.18.001.1.1.1.1.5 | Advertisement + standard GATT only | Not implemented |
| Iron N1 | LS24 / HF006 | Unknown | V24.23.001.1.1.9.1.31 | Advertisement + standard GATT only | Not implemented |
| Solar Ultra | LS23 / HF009 | Unknown | V24.24.001.1.1.1.11.69 | Advertisement + standard GATT only | Not implemented |
| Watch S6 | S003 / HF010 | Unknown | V24.26.001.2.1.9.1.26 | Advertisement + standard GATT only | Not implemented |
| Watch 4 | LS25 / HF011 | Unknown | — | Advertisement + standard GATT only | Not implemented |
| Iron Neo | LS28 / HF014 | Unknown | — | Advertisement + standard GATT only | Not implemented |
| Watch 4S | LS26 / HF012 | Unknown | — | Advertisement + standard GATT only | Not implemented |
| Vibe | LS30 | Unknown | — | Advertisement + standard GATT only | Not implemented |
| Solar Lite 2 | HCR01 | Unknown | — | Advertisement + standard GATT only | Not implemented |
| Watch 3 | HCS02 | Unknown | — | Advertisement + standard GATT only | Not implemented |
| Solar Neo 2 | HSR01 | Unknown | — | Advertisement + standard GATT only | Not implemented |
| Watch Faro | HCS04 | Unknown | — | Advertisement + standard GATT only | Not implemented |
| Watch Hyper | HSS02 | Unknown | — | Advertisement + standard GATT only | Not implemented |
| Velo | HPS02 | Unknown | — | Advertisement + standard GATT only | Not implemented |
| GTS (catalog candidate) | HF002 | Unknown | — | Advertisement + standard GATT only | Not implemented |
| GTR (catalog candidate) | HF003 | Unknown | — | Advertisement + standard GATT only | Not implemented |
| RT3 LS15 (research variant) | LS15 | Unknown | — | Advertisement + standard GATT only | Not implemented |
| RS4 Plus LS11-551 (research variant) | LS11-551 | Unknown | — | Advertisement + standard GATT only | Not implemented |
| Solar LS05-1 (research variant) | LS05-1 | Unknown | RH192IBV003006 | Advertisement + standard GATT only | Not implemented |

Research version references are transcribed from the [39 device dossiers](devices/README.md) and include reported firmware strings and variant references; they are not downloaded OTA files or verified latest releases. Generic FCC test versions are omitted here. LS15, LS11-551 and LS05-1 are distinct research variants, not aliases for validated profiles. LS21Y Runner was removed from the named catalog because identity is uncorroborated. HF001 and other variants are not assumed firmware-compatible.

As referências de versões vêm dos [39 dossiês](devices/README.md); incluem versões relatadas e variantes, não arquivos OTA baixados nem últimas versões comprovadas. Versões genéricas de ensaio FCC foram omitidas. LS15, LS11-551 e LS05-1 são variantes de pesquisa distintas; LS21Y Runner não tem identidade corroborada.

## Controls / Controles

Only the exact LS16002/B45 protocol profile can send the fixed setting commands. Every SET requires the current value, explicit user confirmation, an unambiguous ACK and a new readback. The new hardware integration is not physically validated. Historical ACK/readback was observed for brightness 20/40, 12-hour format and Celsius. All other offered controls remain experimental. No automatic retry, no unknown proprietary commands, no firmware flashing.

O perfil exato LS16002/B45 é o único autorizado a enviar comandos fixos de configuração. Cada SET exige valor atual, autorização, ACK inequívoco e releitura. A nova integração ainda não foi validada fisicamente. Brilho 20/40, formato 12 h e Celsius possuem ACK/releitura históricos; os demais controles oferecidos são experimentais. Sem repetição automática, comandos proprietários desconhecidos ou gravação de firmware.

## Firmware extraction / Extração de firmware

Every physical session inspects GATT capabilities. There is no verified physical export method for any catalog model in this release. This is a capability check, not a flash read or a completed dump. The SDK OTA-address operation is not a firmware read. Communication BIN/JSON is not firmware.

Toda sessão física examina capacidades GATT. Não há método de exportação física comprovado para nenhum modelo nesta versão. Essa etapa verifica possibilidades, não lê a flash. O comando SDK de endereço OTA não equivale à leitura de firmware. O BIN/JSON de comunicação não é firmware.

In v0.5.1 the extraction support check is a dedicated action, separate from the disabled Extract firmware button. No validated extraction backend is implemented. / Na v0.5.1 a verificação de suporte à extração é separada do botão Extrair firmware, desabilitado. Nenhum método de extração validado está implementado.

Official B45 OTA package download/extraction is available separately from the physical dump check. It is not a backup of installed flash. / A obtenção e extração do pacote OTA B45 oficial é separada do dump físico.
