# Roadmap do Hello App · Hello App roadmap

[Português](#português) · [English](#english)

## Português

O Hello App e o Haylou Studio evoluem por modelo de relógio. Cada ficha registra separadamente a evidência de identificação, leitura, transferência e firmware. Os estados previstos são **Em pesquisa**, **Testado em simulação** e **Confirmado no relógio**.

### 1. Identificação e diagnóstico — em desenvolvimento

- Compartilhar em Rust o catálogo do Studio e do site, com códigos, aliases, fotos públicas e referências de cada modelo.
- Usar a leitura Bluetooth padrão para modelo, versão e bateria quando disponíveis. Habilitar consultas específicas apenas após identificar o perfil correto. O Solar Plus LS16 B45 é a referência física já validada.
- Oferecer sincronização rápida dos valores atuais e um diagnóstico mais amplo com o resultado de cada consulta. Para um aparelho sem perfil conhecido, exibir os dados recebidos e omitir campos sem resposta.
- Gerar um relatório público revisável e abrir um formulário preenchido no GitHub. O relatório mantém endereços Bluetooth, números de série e dados de saúde fora da contribuição pública.
- Priorizar a validação física de Solar LS05, RS4 Plus LS11 e um aparelho BLE de outra marca.

**Critério de conclusão:** reconhecer os modelos testados, preservar o funcionamento do LS16 e gerar um relatório útil a partir de um aparelho desconhecido.

### 2. Transferência de arquivos e OTA — em pesquisa

- Verificar origem, integridade e compatibilidade de cada pacote com o modelo e a revisão do relógio. O arquivo pode vir de uma biblioteca local.
- Validar no Studio a transferência autorizada de um pacote original por modelo. Começar pelo LS16 B45 e registrar confirmações, interrupções e resultado após reconexão.
- Tratar mostradores, recursos e firmware como tipos de transferência com requisitos próprios. Levar cada operação ao navegador depois de validar o transporte e o tratamento de falhas naquela plataforma.

**Critério de conclusão:** transferir um arquivo conhecido e confirmar o efeito no relógio após a reconexão. A leitura da memória flash instalada tem uma validação própria. No LS16, essa extração e a recuperação sem Bluetooth continuam pendentes.

### 3. Firmware próprio e modificações — planejado

- Escolher uma variante de hardware com caminho de desenvolvimento e instalação autorizado. Confirmar o formato da imagem, a inicialização, a assinatura quando exigida e o procedimento de restauração.
- Validar primeiro uma alteração observável e reversível em simulação ou bancada. Após a instalação autorizada, verificar inicialização, Bluetooth e a função alterada.
- Ampliar o escopo da imagem própria após demonstrar uma restauração para o modelo.

**Critério de conclusão:** a imagem é aceita pelo mecanismo autorizado, a funcionalidade é observada no relógio e a restauração é reproduzível.

[Catálogo de dispositivos](devices/README.md) · [Matriz de evidências OTA](devices/OTA_ACQUISITION_MATRIX.json) · [Contribuir com um diagnóstico](https://github.com/soldieg/HAYLOU-APP/issues/new?template=device-support.yml)

## English

Hello App and Haylou Studio evolve one watch model at a time. Each model record tracks evidence for identification, reading, transfer, and firmware separately. The planned statuses are **Under research**, **Tested in simulation**, and **Confirmed on the watch**.

### 1. Identification and diagnostics — in development

- Share a Rust catalog between Studio and the website, including codes, aliases, public photos, and model references.
- Read model, version, and battery through standard Bluetooth services when available. Enable model-specific reads after identifying the correct profile. The Solar Plus LS16 B45 is the reference already verified on a physical watch.
- Offer a quick sync for current values and a broader diagnostic with the outcome of each probe. For a device without a known profile, display the data it returned and omit fields with no response.
- Generate a reviewable public report and open a prefilled GitHub issue form. Keep Bluetooth addresses, serial numbers, and health data out of the public contribution.
- Prioritize physical validation of the Solar LS05, RS4 Plus LS11, and a BLE device from another manufacturer.

**Completion criteria:** identify the tested models, preserve LS16 functionality, and produce a useful report from an unknown device.

### 2. File transfers and OTA — under research

- Verify package provenance, integrity, and compatibility with the watch model and revision. The file can come from a local library.
- Validate authorized transfer of an original package per model in Studio. Start with LS16 B45 and record acknowledgments, interruptions, and the result after reconnecting.
- Treat watch faces, resources, and firmware as separate transfer types with their own requirements. Bring each operation to the browser after validating transport and failure handling on that platform.

**Completion criteria:** transfer a known file and confirm its effect on the watch after reconnecting. Reading installed flash has its own validation requirements. On the LS16, flash extraction and recovery without Bluetooth remain open.

### 3. Custom firmware and modifications — planned

- Choose a hardware variant with an authorized development and installation path. Verify the image format, boot process, signing requirements, and restoration procedure.
- Validate an observable, reversible change in simulation or on a test bench first. After authorized installation, verify boot, Bluetooth, and the changed feature.
- Expand the scope of the custom image after demonstrating restoration for the model.

**Completion criteria:** the authorized update mechanism accepts the image, the changed functionality is observable on the watch, and restoration is reproducible.

[Device catalog](devices/README.md) · [OTA evidence matrix](devices/OTA_ACQUISITION_MATRIX.json) · [Contribute a diagnostic report](https://github.com/soldieg/HAYLOU-APP/issues/new?template=device-support.yml)
