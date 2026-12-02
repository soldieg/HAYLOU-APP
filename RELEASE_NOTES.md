# Haylou Studio Universal v0.6.1

- Selected-device reference card with manufacturer-hosted model image, decoded image dimensions, documented display resolution, official app name/code/shape, connection state, identity comparison and GitHub dossier link.
- Restores legacy official B45 OTA ZIP acquisition and BIN extraction, verifying both exact SHA-256 hashes. No physical dump or firmware flashing is implemented.
- Preserves v0.5.1 controls and separate firmware extraction-capability check.

- Ficha do relógio selecionado com imagem oficial, dimensões recebidas, resolução documentada, nome/código/formato, estado de conexão, comparação da identidade e link ao dossiê.
- Recupera a obtenção e extração do pacote OTA B45 oficial, com verificação dos dois hashes SHA-256. Não é dump físico; não grava firmware.
- Preserva controles e verificação separada da v0.5.1.

- Detailed eight-word B45 module metadata and dedicated read-only refresh; additional legacy read-only fields when supported by capture evidence. / Metadados detalhados dos oito campos B45 e atualização dedicada; campos adicionais de leitura com evidência histórica.

- Five focused legacy-inspired read groups for LS16 B45; no new proprietary write commands.
- Explicit normal-mode diagnostic/OTA GATT channel inventory in the firmware check and sanitized report; not a flash read.
- All 39 catalog entries link to their dossiers, with 32 unambiguous model-specific image references and separate exact model/firmware comparisons.
- Corrected legacy executable identity using matching R07 build hashes. Physical dump and firmware flashing remain unimplemented.

- Cinco grupos de leitura do coletor antigo, sem novos comandos proprietários de escrita.
- Inventário de canais GATT de diagnóstico/OTA em modo normal e no relatório; não é leitura da flash.
- Dossiês para as 39 entradas, 32 imagens específicas e comparação separada de modelo e firmware.
- Identidade do EXE antigo corrigida por hashes R07. Dump físico e gravação de firmware pendentes.
