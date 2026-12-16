# Registro de Alterações (Changelog) — SignalHunter

Todas as alterações notáveis deste projeto serão documentadas neste arquivo.

O formato é baseado no [Keep a Changelog](https://keepachangelog.com/pt-BR/1.0.0/),
e este projeto adere ao [Semantic Versioning](https://semver.org/lang/pt-BR/).

---

## [1.3.0] — 2026-12-16

### 🔐 Criptografia Pós-Quântica & CNSA 2.0
- **TLS 1.3 Pós-Quântico (NIST FIPS 203 — ML-KEM)**:
  - Migração de `axum-server` (`tls-rustls-no-provider`), `rustls` (`0.23` com `aws-lc-rs` + `prefer-post-quantum`) e `sqlx` (`tls-rustls-aws-lc-rs`) de `ring` para `aws-lc-rs`.
  - Novo módulo `src/tls.rs` (`build_pqc_crypto_provider()` e `install_pqc_crypto_provider()`) priorizando grupos híbridos pós-quânticos (`X25519MLKEM768` primário, `SECP256R1MLKEM768` fallback) antes das curvas clássicas (`X25519`, `SECP256R1`, `SECP384R1`), com registro de `kx_groups` ativos no boot.
- **Assinatura JWT CNSA 2.0 (`src/auth.rs`)**:
  - Emissão de tokens JWT atualizada para `Algorithm::HS384`, mantendo aceitação retrocompatível (`[HS384, HS256]`) para preservar sessões ativas durante atualizações.

### 🔒 Segurança & Cadeia de Suprimentos
- **Zero Vulnerabilidades (`cargo audit`)**: Atualização de `serde_json` (`>= 1.0.157`, resolvendo **RUSTSEC-2026-0649**, **RUSTSEC-2026-0650**, **RUSTSEC-2026-0659**), `url` (`>= 2.5.9`, resolvendo **RUSTSEC-2026-0592**) e eliminação das crates yanked `serde` / `pin-project-lite`.
- **CI/CD**: Adicionado `cmake` no GitHub Actions (`.github/workflows/ci.yml`) e Codeberg Woodpecker CI (`.woodpecker.yml`) para compilação do `aws-lc-sys` (incluindo target `x86_64-unknown-linux-musl`).

### 🧪 Testes
- Adicionados testes unitários para validação de prioridade PQC (`src/tls.rs`) e emissão/transição JWT `HS384`/`HS256` (`src/auth.rs`).

---

## [1.2.1] — 2026-11-16

### ⚡ Melhorias de Interface & Telemetria de ONUs Ativas na Porta PON
- **Badge de ONUs Ativas no Cabeçalho do Modal de Auditoria de PON**:
  - Inclusão de badge de capacidade em tempo real (`[ X ONUs Ativas ]`) posicionado diretamente no título principal do `#ponAuditModal`, ao lado da interface PON (`S{slot}/P{pon_port}`).
  - Consome o cálculo estrito de ONUs ativas/online processado pelo motor analítico Rust (`OpticalEvaluator::evaluate_upstream_diagnostics`), refletindo a densidade real de clientes operacionais sem distorções de ONUs offline ou em LOS.
  - Otimização do subtítulo do modal eliminando redundâncias visuais e destacando a identificação da OLT e a potência óptica média de recepção (`avg_olt_rx_dbm`).

---

## [1.2.0] — 2026-11-14

### 🚀 Auditoria de Upstream (Rx OLT), Diagnóstico Bidirecional & Detecção de APD
- **Visualização Bidirecional no Modal de Diagnóstico da ONU**:
  - Reestruturação completa de `showOnuAuditModal` com grid analítico de 6 cards:
    - `Rx ONU (Downstream)` e `Tx ONU (Upstream)`
    - `Rx OLT (Recepção PON)` e `Tx OLT (Saída SFP PON)`
    - `Assimetria Óptica (Δ)` e `Temperatura do Transceiver`
  - Expansão da tabela histórica temporal para 7 colunas, com leitura bidirecional completa (`Rx ONU`, `Tx ONU`, `Rx OLT`, `Tx OLT`, `ΔdB`, `Status/Causa`).
  - Inclusão de `latest_olt_tx_power_dbm` no struct `OnuRecord` e em todas as consultas SQL do sistema.
- **Painel Dedicado de Auditoria de Upstream & Modal Interativo de Portas PON**:
  - Nova aba de primeiro nível `Auditoria Upstream & PONs` (`#content-upstream`) com KPIs em tempo real:
    - Saturação Upstream ($> -12.0\text{ dBm}$)
    - Atenção Upstream ($-25.0$ a $-27.0\text{ dBm}$)
    - Rx OLT Crítico ($\le -27.0\text{ dBm}$)
    - Assimetria Óptica ($\ge 3.0\text{ dB}$)
    - Portas PON com Suspeita no Receptor APD / DIO Central (degradação coletiva)
  - Modal Interativo de Auditoria da PON: clique em qualquer card de porta PON abre modal dedicado com a relação de todas as ONUs problemáticas da interface, busca em tempo real, badges de criticidade e atalho para o diagnóstico da ONU.
  - Refinamento do critério de saturação upstream: disparado estritamente pela média da porta PON na OLT (`avg_rx > -12.00 dBm`), eliminando falsos positivos em ONUs isoladas.
  - Exclusão rigorosa de ONUs offline ou em LOS do cálculo de upstream, zerando leituras residuais de cache SNMP (`-3.91 dBm`, `-3.56 dBm`).
- **Relatório Executivo em PDF ("Auditoria de Upstream & Saúde das Portas PON")**:
  - Novo endpoint `/api/reports/pdf?type=upstream` para geração de relatórios técnicos em PDF com cabeçalho NOC confidencial.
  - Seção 1: Tabela executiva de portas PON com suspeita de falha em APD/DIO.
  - Seção 2: Relação detalhada de ONUs com anomalia agrupadas por OLT e ordenadas estritamente do pior para o melhor Rx OLT (Saturação $> -12\text{ dBm}$ $\rightarrow$ Crítico $\le -27\text{ dBm}$ $\rightarrow$ Atenção $-25\text{ a }-27\text{ dBm}$ $\rightarrow$ Assimetria Óptica).
  - Diagramação calibrada de colunas prevenindo sobreposição de texto em múltiplas páginas.
- **Arquitetura Limpa, Zero Warnings & Otimização de Dependências**:
  - Expurgo de dependências não utilizadas (`axum-extra`, `futures`, `quick-xml`, `tower-http`) do `Cargo.toml`, reduzindo de 346 para 328 crates.
  - Cobertura de testes unitários para avaliação de upstream, saturação e exclusão de LOS.
  - Conformidade estrita: 0 warnings no `cargo clippy`, formatação padronizada via `cargo fmt` e 12/12 testes unitários aprovados.

---

## [1.1.2] — 2026-11-02

### 🛡️ Segurança & Hardening de Cadeia de Suprimentos
- **Remediação Integral de Vulnerabilidades RustSec (Zero Vulnerabilities)**:
  - Saneamento de 10 advisories de segurança e 12 avisos via atualização cirúrgica do grafo de dependências:
    - `zstd` (0.13.3 -> 0.14.3 / RUSTSEC-2026-0391: prevenção de vazamento de dados entre streams).
    - `zstd-safe` (7.2.4 -> 8.2.0 / RUSTSEC-2026-0398 e RUSTSEC-2026-0403: segurança de memória e validação de buffers).
    - `zstd-sys` (2.0.16 -> 2.1.2 / RUSTSEC-2026-0410).
    - `rustls` (0.23.45 -> 0.23.46 / RUSTSEC-2026-0349, 0347, 0346, 0348).
    - `rustls-webpki` (0.103.14 -> 0.103.16 / RUSTSEC-2026-0382).
    - `webpki-roots` (1.0.9 -> 1.0.11 / RUSTSEC-2026-0381).
    - `tokio` (1.53.1 -> 1.54.1 / RUSTSEC-2026-0386: I/O safety).
    - `chacha20` (0.10.1 -> 0.10.2: saneamento de versão yanked).
  - Preservada conformidade estrita com a suíte de testes unitários (6/6 aprovados) e `cargo clippy`.

---

## [1.1.1] — 2026-10-13

### 🚀 Resiliência de Drivers & Padronização de Fabricantes
- **Alinhamento do Driver TP-Link DeltaStream com MIBs Oficiais da Engenharia**:
  - Migração da consulta primária de causa de queda para a tabela dinâmica de eventos `.1.3.6.1.4.1.11863.6.107.1.5.2.1.42`, com fallback automático para `.100.1.7.2.1.42` em firmwares legados.
  - Implementação de decodificação dual (`TpLinkDriver::decode_down_reason`) suportando tanto strings descritivas (`DisplayString`) quanto enums numéricos inteiros (`INTEGER` ITU-T G.984 / DeltaStream).
  - Adicionada coleta da estampa temporal da última conexão online da ONT via `.1.3.6.1.4.1.11863.6.107.1.5.2.1.19`.
  - Adicionado suporte a identificação de chassis modulares (`DS-P8000-X2` e `DS-P8000-X7`) via `tpControlBoardTable` (`.1.3.6.1.4.1.11863.6.103.1.1`) em testes de conectividade e inventário de hardware.
  - Normalização do campo `offline_reason` para ser preenchido estritamente quando a ONU estiver desconectada (`!is_online`), mantendo paridade com os demais drivers.
  - Implementação de suíte de testes unitários integrados cobrindo decodificação de motivos de queda, parsing de índices de OID e potências ópticas.

---

## [1.1.0] — 2026-09-19

### 🚀 Correções & Resiliência de Drivers
- **Padronização e Correção de Dying Gasp vs LOS em OLTs ZTE (C300 / C600 Titan)**:
  - Substituição da OID incorreta de `PhaseState` (`.8.1.4`) pelas OIDs oficiais corporativas de causa de queda:
    - Primária (MIB 1082 - C600 Titan / C300 moderna): `.1.3.6.1.4.1.3902.1082.500.10.2.3.8.1.7` (`zxAnGponOnuLastOfflineReason`).
    - Fallback (MIB 1012 - C300 legada): `.1.3.6.1.4.1.3902.1012.3.28.2.1.11` (`zxAnGponOntLastDownCause`).
  - Implementação do decodificador determinístico `ZteDriver::decode_zte_offline_reason`:
    - Códigos `9` (`onuPowerOff`), `12` (`onuReboot`), `13` (`onuShutdown`), `14` e `15` normalizados como `dying_gasp`.
    - Códigos `2` (`oltLos`), `3` (`onuLos`), `4` (`onuLof`), `5` (`onuSf`) normalizados como `los`.
    - Na MIB 1012 legada: códigos `1` (`powerOff`) e `4` (`reboot`) mapeados como `dying_gasp`.
  - Eliminação de falso positivo onde fases de sincronismo eram interpretadas como falhas de energia ou rompimentos ópticos.

---

## [1.0.9] — 2026-09-04

### 🚀 Melhorias & Resiliência de Drivers
- **Aprimoramento e Blindagem do Driver TP-Link DeltaStream**:
  - Implementado parser dual (`parse_power_value`, `parse_temp_value`, `parse_bias_value`) suportando tanto `DisplayString` quanto números inteiros (centi-dBm / centi-graus) nas respostas SNMP entre diferentes revisões de firmware da TP-Link.
  - Adicionada decodificação híbrida de seriais (`decode_serial`) com suporte a texto ASCII puro, arrays binários e formato Hex-STRING (`54 50 4C 47...` -> `TPLG...`).
  - Implementada coleta de potência Tx do SFP da porta PON da OLT (`.1.3.6.1.4.1.11863.6.96.1.7.1.1.5`), permitindo cálculo exato da atenuação óptica da fibra ($\text{Atenuação} = \text{Tx}_{\text{OLT}} - \text{Rx}_{\text{ONU}}$).
  - Adicionado fallback automático de status operacional: consulta `omOnlineStatus` (`.11`) com fallback para o OID `.41`.
  - Integrada detecção proprietária de hardware/modelo (`.1.3.6.1.4.1.11863.6.1.1.5.0`) e firmware (`.1.3.6.1.4.1.11863.6.1.1.6.0`) com persistência automática no banco de dados.

---

## [1.0.8] — 2026-09-03

### 🚀 Funcionalidades & Usabilidade
- **Motor de Busca Multi-Termos Concatenado**: Implementação de busca inteligente com interseção lógica (`AND`) em toda a interface SPA (`src/web/index.html`):
  - Permite aos operadores realizar consultas combinadas como **OLT e porta PON** (ex: `HUAWEI S1/P2`, `ZTE P3`, `FIBERHOME S1/P1:2`).
  - Filtra simultaneamente registros cruzando nome da OLT, IP da OLT, porta PON (`sX/pY`, `X/Y`, `pon Y`, `slot X`), número de série da ONU e identificador do cliente.
  - Integrado a todas as tabelas ativas da aplicação: **Dashboard Geral** (`#globalSearch`), **ONUs & Sinais** (`#searchOnusInput`), **Piora de Sinal (ΔdB)** (`#searchDegradationInput`) e **Diagnóstico Óptico** (`#searchDiagInput`).
  - Atualização dos placeholders dos campos de busca com exemplos intuitivos de consultas concatenadas.

---

## [1.0.7] — 2026-08-29

### 🛡️ Segurança & Validação de Entrada
- **Validação Estrita de Credenciais de Usuários**: Restrição obrigatória do login a caracteres alfanuméricos (`[a-z0-9._-]`) e rejeição ativa de tags HTML (`<` / `>`) nos campos de nome completo e gerenciamento de contas.

### 🎨 Melhorias de Interface (UI/UX)
- **Tabela de Usuários em Largura Total (100%)**: Expansão do container de usuários para 100% da área útil com truncamento inteligente de texto (`text-overflow: ellipsis`) em nomes e e-mails extensos, garantindo a exibição integral e alinhada dos botões de ação.

---

## [1.0.6] — 2026-08-29

### 🛡️ Segurança & Hardening
- **Mitigação Universal de XSS Armazenado e DOM-Based (SEC-01)**: Implementação e aplicação da função `escapeHtml` em todas as tabelas dinâmicas, modais, tooltips e notificações toast da SPA (`src/web/index.html`).
- **Trava de Inicialização contra Segredos Padrão em Produção (SEC-02)**: Validação ativa no boot do serviço recusando a inicialização em modo de produção caso `jwt_secret` ou `master_encryption_key` contenham os valores padrão de exemplo.
- **Autenticação Estrita e Obrigatória em Todas as Rotas REST e Relatórios (SEC-03 / SEC-04)**: Padronização da verificação de sessão (`extract_authenticated_session`) em `/api/dashboard`, `/api/diagnostics`, `/api/olts`, `/api/onus`, `/api/onus/:id/history` e `/api/reports/pdf` sem exceções em todos os ambientes.

---

## [1.0.5] — 2026-08-28

### 🚀 Funcionalidades & Escalabilidade
- **Arquitetura Carrier-Grade para Redes Massivas**: Adicionada a diretiva configurável `max_onus_per_olt` no `config.toml` (padrão: 150.000 ONUs por OLT, superando o dobro da capacidade física dos maiores chassis modulares do mercado mundial: Huawei MA5800-X17 e ZTE C600 Titan).
- **Consultas e Relatórios sem Travas Artificiais**: Removidos os limites fixos de 5.000/10.000 registros nos endpoints REST (`/api/onus`) e na geração de relatórios PDF, habilitando suporte nativo para operações com centenas de milhares a milhões de ONUs.

### 🛡️ Segurança & Hardening
- **Controle Estrito de Tamanho de Payloads (Mitigação CWE-400 / CWE-770)**: Validação em profundidade com limites de caracteres (`maxlength`) nos formulários de autenticação, gerenciamento de usuários e CAPTCHA tanto na interface web quanto nos handlers Axum.
- **Padronização de Código**: Código 100% alinhado às diretrizes oficiais do `cargo fmt`.

---

## [1.0.4] — 2026-08-27

### 🚀 Funcionalidades & Interface (UI/UX)
- **Driver Nativo 100% SNMPv2c para OLTs TP-Link DeltaStream GPON**: Suporte completo a telemetria física e diagnóstico óptico para a linha **TP-Link** (`DS-P7001-01`, `DS-P7001-04`, `DS-P7001-08`, `DS-P7001-16` e `Linha DS-P8000`):
  - Mapeamento estrito de OIDs baseado na MIB oficial `tplink-olt-onuManagement.mib` sob `.1.3.6.1.4.1.11863.6.100.1.7.2.1`.
  - Resolução hierárquica do índice da tabela `{omSlotId, omPortId, omOnuId}`.
  - Coleta de potência óptica: Rx ONU (`omReceivedOpticalPower`), Tx ONU (`omTransmittedOpticalPower`) e OLT-Rx Upstream (`omOltReceivedOpticalPower`).
  - Diagnósticos físicos DDM: Corrente de Bias do Laser (`omBiasCurrent`), Tensão de Alimentação (`omWorkingVoltage`), Temperatura do Transceiver (`omWorkingTemperature`), Distância em metros (`omDistance`) e Causa da Última Desconexão (`omOnuLastDownCauses`).
  - Inclusão do showcase interativo com renderização 3D de estúdio do chassi DeltaStream na interface Web.
- **Paginação Dinâmica Adaptativa Universal Sem Scroll**: Implementado cálculo automático e responsivo da quantidade ideal de registros por página em todas as tabelas da aplicação, eliminando barras de rolagem verticais:
  - **Dashboard Geral (`#onuAlertsTableBody`)**: cálculo dinâmico (`calculateDashboardPageSize`) preenchendo a altura da tela, distribuição por 100% da largura do card e ampliação da coluna OLT (24%).
  - **ONUs & Sinais (`#onusFullTableBody` e `#onuHistoryTableBody`)**: cálculo independente para ambos os lados (Lista de ONUs e Histórico de Sinais via `calculateOnusPageSize` e `calculateHistoryPageSize`), com ampliação do painel de listagem para 52% da largura.
  - **OLTs / Equipamentos (`#oltsFullTableBody`)**: paginação dinâmica adaptativa (`calculateOltsPageSize`) integrada ao painel de showcase de hardware.
  - **Piora de Sinal (`#degradationTableBody`)**: layout 100% de largura e paginação dinâmica (`calculateDegradationPageSize`) com exibição inline das 5 últimas coletas de potência óptica Rx formatadas com 2 casas decimais (`{:.2}`).
  - **Usuários / RBAC (`#usersTableBody`)**: paginação dinâmica (`calculateUsersPageSize`) e card otimizado (`max-width: 960px`).
  - **Logs de Auditoria (`#auditLogsTableBody`)**: dimensionamento automático (`calculateAuditPageSize`), layout 100% de largura e ampliação da coluna IP Origem (20%) para endereços IPv6 completos.
- **Controles Interativos Padronizados**: Barras de paginação com indicador `Pág X / Y`, totalizador dinâmico `Mostrando X a Y de Z registros (N/pág)` e botões `← Anterior` / `Próxima →`.
- **Eliminação de Cortes no Rodapé & Otimização de Espaço Útil**: Calibração precisa da altura de linha (24.2px) e margem de cabeçalho (28px), acomodando de +2 a +3 registros extras por página sem transbordamento visual.
- **Listener Global de Redimensionamento em Tempo Real**: Atualização instantânea com debounce no evento de `resize` do navegador recalculando o espaço de cada tabela sem perda de filtros ou estados de busca.

---

## [1.0.3] — 2026-08-26

### 🔒 Segurança & RBAC
- **Modo Demonstração (Live Demo)**: Adicionado suporte a `mode = "demo"` com proteção contra mutações de contas e dados por visitantes, exibindo badge `Protegido (Demo)`.
- **Anonimização de IP em Auditoria**: No modo Demo, endereços IP de origem são mascarados como `"--"` para operadores e visitantes, preservando visualização real apenas para administradores autenticados.
- **Resolução Precisa de IP com Camadas**: Detecção aprimorada de IP de origem via headers de proxies reversos (`X-Forwarded-For`, `X-Real-IP`, `CF-Connecting-IP`, etc.) com fallback nativo direto TCP/TLS via `ConnectInfo<SocketAddr>`.
- **Refinamento de Permissões de Usuários**: Operadores têm permissão estrita para alterar exclusivamente a sua própria senha (`/api/users/:id`), sem acesso à alteração de perfis (`role`) ou dados de terceiros.

### 📄 Relatórios & PDF
- **Alinhamento e Ajustes de Colunas**: Correção de alinhamentos e espaçamentos no gerador de PDF nativo (`printpdf`), garantindo exibição de metadados, modelos e 5 últimas potências ópticas sem truncamento.

---

## [1.0.2] — 2026-08-25

### ⚡ Coletor SNMP & Multi-Vendor
- **Descoberta Automática de Modelo e Firmware**: Sincronização automática de modelo e versão de firmware das OLTs no banco de dados durante a coleta periódica.
- **Leitura do Serial Real Datacom via MIB `.38`**: Implementada captura do número de série oficial (`onuIfSerialNumber` na OID `.1.3.6.1.4.1.3709.3.6.2.1.1.38`) para chassis Datacom DmOS.
- **Suporte Multi-Família ZTE (Titan C600 e C300)**: Mapeamento de OIDs de diagnóstico óptico e motivos de queda (`zxAnGponOntLastDownCause`) com diferenciação precisa entre *Dying Gasp* e *LOS*.
- **Firmware Huawei via RFC 2737**: Leitura de versão de software via `entPhysicalSoftwareRev` com fallback na MIB corporativa `hwGponDevSoftwareVersion` para OLTs MA5800 e MA5600.
- **Proteção contra Loop Infinito em SNMP**: Proteção no algoritmo `bulk_walk` contra OLTs que não avançam ponteiros de OIDs lexicográficas.

### 🗄️ Banco de Dados & Performance
- **Índice de Histórico por OLT**: Criação do índice `idx_onus_olt_id` para otimizar exclusão e busca de histórico temporal.
- **Eliminação de Campos Legados**: Remoção de colunas de SSH/Netconf e SNMPv3 (`snmp_v3_*`) não utilizadas, unificando o schema em 100% SNMPv2c.
- **Remoção de `ALTER TABLE` Síncronos no Boot**: Eliminação de migrações pesadas no arranque do daemon para prevenir bloqueios de I/O em bases com centenas de milhares de registros.

### 🖥️ Interface & Relatórios
- **Menu Dropdown de Relatórios**: Adicionado menu executivo na barra de navegação com exportação em PDF de Modelos/Firmwares de OLTs, Inventário Geral e Piora de Sinal ($\Delta\text{dB}$).
- **Correção de Z-Index nos Modais**: Modais elevados com `z-index: 90000+` para sobrepor adequadamente menus fixos.

---

## [1.0.1] — 2026-08-25

### ⚡ Performance do Dashboard
- **Subquery Correlacionada Indexada no Dashboard**: Otimização da rota `/api/dashboard/metrics` reduzindo tempo de agregação para submilisegundos ($O(1)$ por ONU ativa) com suporte do índice composto `idx_onu_latest_id (onu_id, id DESC)`.
- **Intervalo Padrão de 24 Horas**: Ajuste do ciclo padrão de varredura periódica para 1440 minutos (24h) no `config.toml`, reduzindo I/O desnecessário e preservando controladoras ópticas.

### 🔌 Drivers & Protocolos
- **Transição de ZTE e Huawei para 100% SNMPv2c**: Eliminação total de chamadas SSH nos drivers ZTE e Huawei, migrando a extração de status de desconexão para MIBs nativas.

---

## [1.0.0] — 2026-08-22

### 🎉 Lançamento Inicial
- **Arquitetura Rust de Alta Concorrência**: Backend assíncrono em `tokio` e `axum` com consumo ultrabaixo de memória (<50MB RAM).
- **Telemetria Óptica GPON/EPON**: Coleta de Rx/Tx ONU, OLT-Rx, atenuação, voltagem, corrente de bias e temperatura com cálculo contínuo de delta ($\Delta\text{dB}$).
- **Diagnóstico Automatizado (RCA)**: Classificação preditiva de falhas (curvatura de fibra, conectorização suja, falha de laser/transceiver, instabilidade de alimentação).
- **Frontend SPA Glassmorphism**: Interface Dark/Cyberpunk sem frameworks pesados, servida diretamente pelo binário Axum.
- **Segurança Robusta (SSDLC)**: Autenticação JWT encapsulada em cookies `HttpOnly` com flag `Secure` condicional, proteção anti-XSS, CAPTCHA criptográfico SHA-256 e controle RBAC (`admin`, `operator`, `viewer`).
- **Exportação Nativa em PDF**: Relatórios executivos de rede e laudos de degradação com `printpdf`.
- **Suporte Multi-Vendor Inicial**: Drivers SNMP para ZTE, Huawei, FiberHome, Datacom, Nokia e Parks.
- **CI/CD Automatizado**: Pipelines de compilação e release para Linux (GitHub Actions e Codeberg Woodpecker).
