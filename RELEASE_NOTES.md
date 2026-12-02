# Haylou Studio Universal v0.4.0

## English

- Replaced the public virtual dashboard with a real selected-device interface. Device, Firmware and Communication views use observed BLE data only.
- All recognized or unknown Haylou advertisements can be selected. Generic standard GATT reads are attempted after ownership confirmation.
- Experimental LS16 B45 reader: 29 distinct historically observed GET requests plus battery reread, with model/firmware gate and bounded transport.
- Local BIN/JSON/ZIP technical communication logs, no raw/private data. Latest collected OTA history per model.
- Public report preview, optional direct issue submission via the user's authenticated GitHub CLI, or prefilled browser issue. ZIP attachment is manual.
- English / Brazilian Portuguese UI.
- Full physical firmware dump and expanded hardware validation are pending. No SET, DFU, flashing or unsupported proprietary commands.

## Português (Brasil)

- Interface voltada exclusivamente para o relógio físico selecionado, sem tela virtual.
- Leitura GATT padrão e leitor experimental específico LS16 B45, com 29 consultas distintas observadas historicamente.
- Logs BIN/JSON e ZIP local sanitizado, versão e histórico de OTA; contribuição para GitHub com autorização explícita.
- Envio de relatório direto via GitHub CLI autenticado ou formulário; anexo manual do ZIP. Dump integral não implementado.
- Interface PT-BR/inglês. A nova sessão BLE ampliada ainda requer testes físicos.

Download the ZIP or standalone EXE. No separate physical-reader executable is required.
