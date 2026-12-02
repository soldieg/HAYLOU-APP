# Haylou Studio Universal v0.5.1

## English

- Separate firmware extraction-support check and Extract firmware buttons.
- Focused check reads device identity, firmware and GATT capabilities; it does not repeat the full settings scan or write settings.
- Explicit verification status: not checked, checking, unavailable, inconclusive or cancelled. Technical GATT counts are collapsed by default.
- Extract firmware is visibly disabled in this release for every model because no validated physical flash-read method exists. No dump is produced.
- Verification result is included in the communication report. Existing v0.5.0 controls and catalog are retained.

## Português (Brasil)

- Botões separados: Verificar possibilidade de extração e Extrair firmware.
- Verificação focada em identidade, firmware e capacidades GATT, sem repetir a leitura de todas as configurações nem alterá-las.
- Resultado explícito: não verificado, verificando, indisponível, inconclusivo ou cancelado. Contagens GATT em detalhes opcionais.
- Extrair firmware permanece desabilitado para todos os modelos: ainda não existe método validado de leitura física da flash. Nenhum dump é produzido.
- Resultado da verificação incluído no relatório de comunicação. Controles e catálogo da v0.5.0 preservados.
