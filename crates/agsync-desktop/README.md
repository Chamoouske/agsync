# agsync desktop

App Tauri v2 sobre o `agsync-core`, com o frontend Vite em `ui/`. Requisitos e build do app completo: [docs/src/contribuicao/desenvolvimento.md](../../docs/src/contribuicao/desenvolvimento.md#app-desktop).

## Instalar, atualizar e remover

O instalador do app traz a CLI: põe o `agsync` (o mesmo binário da CLI avulsa da release) ao lado do `agsync-desktop` e a pasta no PATH. Os instaladores, as pastas e a ordem no PATH estão no [README da raiz](../../README.md#instalação).

| | Windows NSIS (`-setup.exe`) | Windows MSI | Linux deb | Linux AppImage |
|---|---|---|---|---|
| Pasta | `%LOCALAPPDATA%\Programs\agsync` | `C:\Program Files\agsync` | `/usr/bin` | dentro do AppImage |
| PATH | do usuário, no fim | da máquina | já está | não entra |
| `agsync` no terminal | sim, num terminal novo | sim, num terminal novo | sim | não |

**Instalar.** Rode o instalador e abra um terminal novo (o terminal aberto antes não vê o PATH novo). Depois registre o agendamento e o hook de shell com o `agsync` instalado:

```sh
agsync schedule install
agsync hook install
agsync doctor
```

Os dois gravam o caminho do `agsync` que os rodou, por isso rode de novo sempre que esse caminho mudar: ao trocar a CLI do Scoop, do WinGet ou do `install.sh`/`install.ps1` pela do app, ao trocar o NSIS pelo MSI ou o contrário. O assistente de Primeiro uso e o botão **Reinstalar agendamento** da tela Saúde fazem o mesmo com o `agsync` ao lado do app. O `doctor` acusa "agendamento aponta para outro binario" quando falta rodar.

O agendamento roda `conhost.exe --headless "<pasta>\agsync.exe" check` e o hook roda o `agsync` dentro do próprio shell, e o `check` que o hook dispara sobe sem janela (`CREATE_NO_WINDOW`): nenhum dos dois abre janela nem pisca console.

**Atualizar.** Com versão nova, **Atualizar agsync para X…** na bandeja pergunta antes e, confirmado, baixa o app novo da release, confere a assinatura, instala e reabre o app na versão nova, com a CLI junto na mesma versão. Vale para o NSIS, o MSI e o AppImage (o app sabe qual o instalou pelo tipo de pacote que o Tauri grava no binário); o app nunca atualiza sem perguntar. No MSI o Windows pede permissão de administrador; negada, nada é trocado e o app precisa ser aberto de novo. Sem o `latest.json` na release ou com assinatura que não confere, mostra o erro e nada é trocado. O deb não se atualiza pelo app: baixe o deb novo da [página de releases](https://github.com/Chamoouske/agsync/releases) e rode `sudo apt install ./agsync-desktop-amd64.deb`, como a tela diz. Também dá para rodar o instalador novo por cima, do mesmo tipo (NSIS sobre NSIS, MSI sobre MSI). A pasta não muda, então o agendamento e o hook continuam valendo. O `agsync update` não troca a CLI que veio com o app (o app e a CLI andam na mesma versão) e manda atualizar pelo app. Ver [Atualizar](../../docs/src/guias/atualizar.md).

A release assina os instaladores NSIS e MSI e o AppImage com a chave do updater (secrets `TAURI_SIGNING_PRIVATE_KEY` e `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` do environment `release`, que só aceita deploy de `master` e só o job `sign` usa; a chave pública fica em `plugins.updater.pubkey` do `tauri.conf.json`) num job à parte, sem o repositório nem o build, com a versão ligada à assinatura (o app exige isso: `requireSignedVersion`), e publica o `latest.json` que o app lê em `releases/latest/download/latest.json`, montado por `scripts/updater-manifest.sh` (testado por `scripts/test-updater-manifest.sh`), só com as plataformas tipadas (`windows-x86_64-nsis`, `windows-x86_64-msi`, `linux-x86_64-appimage`), para o deb não achar atualização. Se o build do desktop ou a assinatura falha, a release leva o `latest.json` da anterior. Trocar a chave exige publicar um app com a chave pública nova antes: os apps instalados só aceitam a antiga.

### Remover

O agendamento e o hook são do usuário (Agendador de Tarefas ou cron/systemd do usuário, e o perfil do shell). Só o NSIS desinstala como o próprio usuário, por isso só ele os remove sozinho; o MSI e o deb rodam como administrador/root e não sabem de qual usuário remover.

- **NSIS:** desinstale em Configurações > Aplicativos ou pelo `uninstall.exe` da pasta. Antes de apagar os arquivos, o desinstalador fecha o app aberto e roda `agsync uninstall --yes` com o `agsync.exe` da pasta: tira dos agentes os mcps, skills e plugins que o agsync pôs, remove o agendamento do `check` e o bloco do hook de todos os perfis de shell (com backup de cada perfil antes), e apaga `state.json` e `pending.json`. Se o `agsync uninstall` falha (ou passa de 5 minutos), o desinstalador avisa e segue; rode `agsync schedule remove` e `agsync hook remove` com outro `agsync`, ou tire à mão. Na atualização (instalador novo por cima, inclusive com a opção de desinstalar antes) ele não roda. Também não roda quando o agendamento aponta para outro `agsync` (do Scoop, do WinGet ou do script): o agendamento, o hook e as entradas ficam com ele.
- **MSI:** rode `agsync uninstall` antes, como cada usuário que registrou o agendamento ou o hook. O MSI não mexe em agendamento, hook nem dados; o aviso fica nos comentários da entrada em Programas e Recursos, porque o Windows Installer não mostra mensagem no `msiexec /x` sem uma ação customizada. Depois desinstale em Configurações > Aplicativos ou com `msiexec /x <arquivo.msi>`.
- **deb:** rode `agsync uninstall` antes, como cada usuário. Depois `sudo apt remove` do pacote que `dpkg -S /usr/bin/agsync-desktop` mostrar; o `prerm` só avisa que agendamento e hook ficam.
- **AppImage:** não tem desinstalador. Rode `agsync uninstall` com a CLI que registrou o agendamento e o hook (a avulsa ou a extraída) e apague o arquivo `.AppImage` (e a pasta `squashfs-root`, se extraiu).

Em todos, ficam a config com o `machine.toml` (`%APPDATA%\agsync` no Windows, `~/.config/agsync` no Linux) e os dados com os backups (`%LOCALAPPDATA%\agsync\backups` no Windows, `~/.local/share/agsync/backups` no Linux); o `agsync uninstall` imprime onde ficaram. Para apagá-los, `agsync uninstall --purge` antes de desinstalar. O NSIS e o MSI tiram a pasta do PATH. Com **Iniciar com o sistema** ligado, desligue antes na tela Bandeja: o desinstalador do NSIS tira a entrada `agsync` de `HKCU\...\CurrentVersion\Run` sozinho, mas o MSI e o deb não sabem de qual usuário, e no Linux a entrada é `~/.config/autostart/agsync.desktop` de cada usuário. Ver [Desinstalar](../../docs/src/guias/desinstalar.md).

### Convivência com Scoop e WinGet

O instalador do app não mexe numa CLI instalada pelo Scoop ou pelo WinGet. Com as duas, o PATH tem dois `agsync`: no NSIS o do Scoop/WinGet fica na frente (a pasta do app vai no fim do PATH do usuário); no MSI o do app fica na frente (o PATH da máquina vem antes). O `agsync doctor` e a tela Saúde avisam, com o ativo, os outros e o comando para remover o que sobra (`scoop uninstall agsync` ou `winget uninstall Chamoouske.agsync`); o app nunca remove a outra CLI, e o desinstalador do NSIS não roda o `agsync uninstall` quando o agendamento é dela. Fique com uma só: removida a do Scoop/WinGet, rode `agsync schedule install` e `agsync hook install` de novo num terminal novo, para que apontem para o `agsync` do app.

### AppImage

O AppImage leva a CLI dentro, mas ela não entra no PATH e o app não a usa para o agendamento nem para o hook, porque o caminho dela some quando o app fecha. Com o AppImage, instale a CLI à parte (o deb ou o `install.sh`) e rode `agsync schedule install` e `agsync hook install` com ela; ou extraia com `./agsync-desktop-x86_64.AppImage --appimage-extract` e use `squashfs-root/usr/bin/agsync`, sabendo que uma versão nova pede extrair e registrar de novo.

### Testes da instalação

- `scripts/test-windows-installer.ps1 -RunCli`: instala e desinstala o NSIS e o MSI de verdade e confere a pasta, o PATH (um shell novo acha o `agsync` pelo nome e roda `agsync --version`), o PATH limpo e os dados preservados depois de desinstalar, e o aviso do MSI nos comentários da entrada em Programas e Recursos. Com `-RunCli`, o desinstalador do NSIS roda dentro da pasta temporária do `test-installed-cli.ps1` e tem que remover a tarefa e o hook, fazer backup do perfil, manter `machine.toml` e os backups e não deixar processo da pasta rodando. Muda o PATH e o `%LOCALAPPDATA%` reais, por isso só roda no runner do CI (workflow `desktop` e release).
- `scripts/test-installed-cli.ps1 -Exe <agsync.exe>`: com o `agsync` instalado, roda `hook install`, o perfil do PowerShell com o hook (que dispara um `check` em segundo plano), `schedule install` e a ação da tarefa (`conhost --headless ... check`), e confere que o `check` chega a um repo git local e que nenhuma janela abriu. Config, dados, perfil e repo ficam numa pasta temporária; só a tarefa `agsync-test-installer` vai para o Agendador e sai no fim. O teste do instalador o chama com `-RealScheduler`, que também dispara a tarefa pelo próprio Agendador, e com `-Uninstaller`, que desinstala o NSIS no fim; com `-OtherOwner`, uma cópia do `agsync` fora da pasta registra a tarefa antes, e a desinstalação tem que mantê-la junto com o hook.
- `scripts/test-deb-prerm.sh`: o `prerm` do deb avisa no `remove`, fica quieto na atualização e sempre sai com 0 (workflow `ci`); a release confere que o deb leva o `prerm`.
- `scripts/test-watch-windows.ps1`: prova que o observador de janelas (`scripts/watch-windows.ps1`) vê um console que abre e não vê o `conhost --headless`. Só contam janelas de console (pela classe ou pelo processo dono), então uma dica de ferramenta ou notificação na tela não reprova. Numa sessão sem janelas visíveis o observador não prova nada: na sua máquina os dois scripts dizem `skip` em vez de passar, e no CI reprovam.

## Modo navegador

Para prototipar a interface sem Rust nem Tauri, só com Node.js:

```sh
cd crates/agsync-desktop
npm --prefix ui install
npm --prefix ui run dev
```

Abra http://localhost:5173. Fora do Tauri, `ui/ipc.js` responde cada comando com os dados fixos de `ui/mock.js`; dentro do Tauri, chama o comando real. A tela só usa `invoke` de `ui/ipc.js`, então não muda entre um e outro.

Cada tela que usar um comando novo adiciona a resposta de exemplo em `ui/mock.js`, no formato dos tipos descritos em `ui/ipc.js`.

No modo navegador e no `tauri dev`, a navegação mostra também a tela "Padrão visual", com os tokens de cor, as fontes e os componentes base de `ui/style.css`. Ela não entra no build.

O Tauri só injeta a CSP nos assets do próprio protocolo, não na página servida pelo `devUrl`. Por isso `ui/vite.config.js` envia o `devCsp` de `tauri.conf.json` como cabeçalho do servidor de desenvolvimento, e o modo dev e o modo navegador rodam sob a mesma política do app. O `devCsp` libera `style-src 'unsafe-inline'` porque o Vite injeta o CSS como `<style>` no dev; a `csp` do build não.

## Revisão e aplicação

A tela `Revisão e aplicação` equivale a `agsync diff` + `agsync apply` e é a única porta para aplicar: o painel e a bandeja abrem esta tela, nunca aplicam direto. Comandos IPC: `status` (o plano; com `adopt` planeja como `--adopt`), `apply` (aplica o plano revisado, com os passos chegando por um canal), `rollback_plan` e `rollback` (o modo rollback, em [Rollback pela Revisão](#rollback-pela-revisão)) e `open_logs`.

O `apply` recusa, sem escrever nada, quando o repo mudou desde a revisão ou quando há build e a confirmação de código de terceiros não veio. A lógica pura da tela fica em `ui/plan.js`, testada com `npm --prefix ui test` (Node, sem navegador).

No modo navegador, `?estado=` escolhe o que a tela mostra, como os botões do protótipo: `normal` (padrão), `vazio`, `lento` (cada resposta leva 5 s), `erro`, `erro-uma-vez` (a primeira leitura falha) e `falha` (o primeiro apply falha em um item e o plano passa a mostrá-lo pendente no commit já aplicado; o seguinte funciona), `build-mudou` (o apply recusa: um build mudou desde a revisão) e `comandos-mudaram` (o apply recusa: os comandos de um build mudaram desde a revisão). Exemplo: http://localhost:5173/?estado=falha#revisao.

## Primeiro uso

A tela `Primeiro uso` é o assistente do `agsync init` em 5 passos: repositório (URL, ref e perfis), acesso ao repo, agendamento, hook de shell e primeiro apply. Ela só aparece no menu enquanto a máquina não tem `machine.toml`, e o app abre nela. Depois de **Salvar e continuar** no passo 2, o menu a mantém até o assistente acabar (Revisar e aplicar, Pular por agora ou Ir para o painel). Quando o teste achou problema (repo inacessível ou `agsync.yaml` inválido), o mesmo botão se chama **Seguir mesmo assim**, e a nota acima dele usa esse nome.

Acessibilidade: cada campo é descrito pela sua ajuda (`aria-describedby`, com o erro somado quando há). O aviso de teste lento entra numa região viva que já está na tela e é anunciado uma vez. O "×" de cada perfil tem área de toque de 24x24 px. Enquanto salva, o foco fica no título do passo; se falha, vai para o erro. A tela Saúde segue a mesma regra: a ajuda do formulário descreve os dois campos do segredo, e o foco nunca cai no body com o botão desabilitado (vai para a tela enquanto o diagnóstico roda e para o erro quando ele ou a gravação do segredo falha).

Comandos IPC: `init_test` (lê o repo com `git ls-remote` e o `agsync.yaml`; não grava nada), `init_save` (grava o `machine.toml`; recusa quando ele já existe), `init_schedule` (registra o check), `init_shells` (os shells com perfil e a pasta de backup) e `init_hook` (instala o hook só nos shells marcados, com backup do perfil). O agendamento e o hook apontam para a CLI `agsync` ao lado do app (D-004), nunca para o `agsync-desktop`; sem ela vira aviso com o comando de terminal. Falha no agendamento ou no hook não para o assistente. O primeiro apply é da tela Revisão, nunca feito às escondidas. O agente nunca pede senha: o repo inacessível mostra a saída do git e a dica da credencial, com a URL sem usuário e senha (`***`). A lógica pura fica em `ui/assistente.js`; os passos 3 a 5 em `ui/passos.js`.

Os testes de agendador e de hook rodam só em sandbox (HOME temporário, agendador em arquivo, shells falsos): ver `tests/init_wizard.rs`.

No modo navegador, `?estado=vazio#init` abre o assistente. O texto da URL escolhe o resultado: `inacessivel`, `invalido`, `lento` (20 s), `erro` (o comando falha) e `falha-ao-salvar` valem para os passos 1 e 2; `sem-agendador`, `sem-shells` e `sem-hook` valem para os passos 3 e 4. Qualquer outra URL dá um repo válido e tudo certo.

## Saúde e segredos

A tela mostra o `agsync doctor`: uma linha por verificação, com o nível (ok, info, aviso, problema), o texto do CLI, o resumo no alto ("Nenhum problema.", "N problemas, M avisos.", com o zero omitido), "Rodado há N min" e o "há N min" de cada linha. Textos confirmados pelo UX (PER-50-03). O diagnóstico usa a rede (repo, git), por isso só roda no botão **Rodar diagnóstico**; antes disso a tela diz que ele ainda não rodou, e o resultado fica ao trocar de tela. Os textos passam pela redação central de segredos antes de chegar à janela.

**Reinstalar agendamento** aparece na linha do agendamento quando o doctor acusa agendamento ausente (aviso) ou apontando para outro binário (problema). O app registra o `agsync` que fica ao lado dele (D-004), como o passo 3 do Primeiro uso, e roda o doctor de novo; o agendamento é julgado contra esse mesmo `agsync`, não contra o app. Sem o `agsync` ao lado do app (os instaladores trazem o sidecar, mas um app copiado sozinho não; no AppImage o app não usa o de dentro, que some quando ele fecha), o agendamento não é julgado: a linha vira info ("agendamento não verificado aqui") e sem botão, para não acusar de errada a tarefa do usuário, e o resumo diz "Nenhum problema. O agendamento não foi verificado aqui." em vez de ficar verde. Se falhar, a tela avisa e manda rodar `agsync schedule install` no terminal. O campo `fix` do JSON do doctor (`"schedule"`) é o que liga a linha ao botão; sem correção possível ele não aparece.

Com mais de um `agsync` no PATH (o do app e um do Scoop ou do WinGet, por exemplo), o doctor dá um aviso com o ativo, os outros e o comando para remover o que sobra (`scoop uninstall agsync` ou `winget uninstall Chamoouske.agsync`); a tela mostra esse aviso como qualquer outro, sem botão: o app nunca remove uma instalação. É também o que explica o agendamento apontando para outro binário de quem já tinha a CLI do Scoop ou do `install.sh`.

Comandos IPC: `health` (roda o doctor e devolve o relatório com a hora) e `reinstall_schedule` (registra o check e devolve o resultado com um doctor novo). Os testes de agendamento rodam só em sandbox (agendador em arquivo, HOME temporário): ver `tests/doctor_saude.rs`.

No modo navegador, `?saude=` escolhe o que o doctor acha: `normal` (agendamento ausente e um segredo ausente), `limpo`, `problema` (agendamento aponta para outro binário), `parou` (o doctor para antes do fim), `erro`, `lento` (20 s), `sem-cli` (sem o agsync ao lado do app: o agendamento não é julgado), `sem-agendador` (reinstalar falha) e `dois-agsync` (um agsync do Scoop no PATH além do app).

### Segredos

Abaixo do diagnóstico, a tabela de segredos (`agsync secret list`, com origem e "usado por") e o formulário para definir um (`agsync secret set`).

- **Arquivo e permissão:** `secrets.env` na pasta de configuração do agsync (`secret::file_path(config_dir)`: `AGSYNC_CONFIG_DIR` ou o padrão do SO), escrito por `secret::file::write_private`: modo 0600 no Linux, DACL protegida só com o usuário atual no Windows, por arquivo temporário e rename. O doctor confere o mesmo ("acessivel so pelo usuario").
- **Origem:** o ambiente vence o arquivo, como na resolução de `${VAR}`. Vindo do ambiente, a tela só informa e não oferece gravar por cima; ausente é o que o `agsync.yaml` pede e nada define.
- **Usado por:** os `${VAR}` dos mcps do `agsync.yaml` do commit aplicado, lido do cache de snapshots, sem rede. Sem commit aplicado ou sem o cache, a coluna fica vazia e a tela avisa. Não cobre mcps de imports.
- **Gravar:** nome só letras, números e `_` (sem começar por número); valor vazio não grava. Sobrescrever um valor que o `secrets.env` já tem pede confirmação (em "Trocar valor" e ao digitar um nome que já existe). Depois de gravar o campo é limpo e o valor não é mostrado de novo.
- **Do doctor:** "Definir segredo" na linha de um segredo ausente leva o nome ao formulário e foca o campo Nome. O doctor só é lido de novo no botão.
- **Valor (D-009):** a tabela e o diagnóstico não trazem valor; o único ponto em que um valor entra é o argumento de `secret_set`, da janela para o app, e nada o devolve. O log recebe só o nome ("segredos: NOME gravado"), uma falha é mascarada com o valor antes de sair, e `secret_set` fica fora do mapa de chamadas em curso do `ipc.js` (a chave dele seria feita dos argumentos). Teste: `tests/secret_saude.rs`, em sandbox.

Comandos IPC: `secrets` (a tabela) e `secret_set` (nome e valor). No modo navegador, `?segredos=` escolhe a tabela: `normal`, `vazio`, `sem-yaml`, `erro`, `lento` e `falha-ao-gravar`; o mock guarda só os nomes.

## Histórico e rollback

A tela `Histórico e rollback` mostra o que dá para saber sem mudar a CLI nem gravar histórico novo (decisão do dono): o commit aplicado e o anterior, que é o alvo do `agsync rollback`, com o nº de itens e de agentes que o agsync gerencia na máquina agora (do `state.json`; depois de um apply com falhas, inclui o que ele escreveu); os backups; e as verificações recentes do `logs/check.log`. Lê só arquivos locais, sem rede, e relê cada vez que a tela abre.

- **Datas dos commits:** a data do commit no git. O cache de snapshots guarda essa data (`<entrada>/committed`) quando cria a entrada, antes de descartar o `.git`; uma entrada criada antes disso, ou um commit fora do cache, mostra "data desconhecida".
- **Apply parcial (PER-81):** o `commit` fica no último commit sem falhas, que vira também o anterior. A linha do tempo mostra então o mesmo commit duas vezes e explica que o rollback aplica esse commit de novo para desfazer o apply parcial.
- **Voltar para o anterior:** sem commit anterior, o botão fica desabilitado com o motivo ao lado (ligado por `aria-describedby`). A tela nunca aplica: o botão abre a Revisão em modo rollback (abaixo).
- **Backups:** os 50 mais recentes da pasta `backups/`, com data, agente e arquivo, tirados do nome (`claude.json.<ms>`, `skill-<nome>-<ms>`, `shell-<shell>.<ms>`); um nome sem os milissegundos (a pasta `legacy-<data>` do `migrate-legacy`) é datado pela data de modificação. **Mostrar** abre o gerenciador de arquivos com o backup selecionado; **Abrir pasta** abre a pasta. A janela manda só o nome do backup, nunca um caminho: o app recusa nome com separador, `..` ou que não esteja na pasta. O conteúdo de um backup não aparece na tela, porque ele pode ter segredo.
- **Verificações recentes:** as 20 últimas linhas do `check.log` (e do `check.log.1`), da mais nova para a mais velha, com pill: **pendência** (o check achou mudanças), **erro** (falhou, remoto inacessível, `agsync.yaml` inválido) ou **info**. Cada linha passa de novo pela redação dos valores de `secrets.env`, por causa de linhas gravadas antes da redação central.

Comandos IPC: `history` (`agsync_core::history::load`), `show_backup` (nome do backup) e `open_backups`.

### Rollback pela Revisão

"Voltar para o anterior" abre a Revisão em modo rollback, só naquela visita: sair da tela e voltar mostra o plano normal de novo. O modo rollback lê `rollback_plan` no lugar de `status` (o plano do commit anterior, com os mesmos blocos; `applied` é o commit atual e `remote` o anterior) e aplica com `rollback`, o mesmo caminho do `agsync rollback`.

- O banner acima do plano diz para qual commit volta e que, depois, o check volta a acusar o commit remoto como pendente até o próximo apply. Depois de um apply parcial o anterior é o próprio commit aplicado (B → B), e o banner explica que o rollback aplica esse commit de novo para desfazer o apply com falhas. Um rollback sem item a mudar ainda mostra o plano, porque o commit registrado muda; não há adotar no modo rollback.
- A guarda é a do apply: o `rollback` recebe os commits revisados (`from` e `to`) e os builds mostrados, e recusa sem escrever nada quando o histórico mudou desde a revisão (`agsync_core::rollback::ensure_reviewed`), quando um build mudou (o commit ou os comandos) ou quando falta a confirmação de código de terceiros (`apply::ensure_reviewed`). Recusar responde `{outcome: "refused", reason}`, não erro, para a tela dizer "O rollback não foi feito. Nada mudou.".
- Os erros do rollback dizem se algo mudou: o plano não pôde ser lido (o commit anterior pode ter sumido do remoto num force-push) e recusa dizem que nada mudou; um erro no meio diz que parte pode ter sido escrita; um rollback com falhas diz que o commit registrado continua o de antes e que tentar de novo refaz o mesmo rollback. Todos apontam os backups ("Ver os backups" abre o Histórico), porque o rollback nunca copia backups de volta.
- No modo navegador, a partir de `#historico`: `normal`, `parcial` (B → B, sem item a mudar), `rollback-sumiu` (o plano do anterior não pode ser lido), `rollback-recusado` (o histórico mudou desde a revisão), `falha` (um item falha) e `lento`. Exemplo: http://localhost:5173/?estado=rollback-recusado#historico, depois "Voltar para 1c07e9b".

No modo navegador, `?estado=` escolhe o que a tela mostra: `normal`, `vazio` (sem machine.toml), `nunca` (nada aplicado), `sem-anterior`, `parcial` (o anterior é o próprio commit aplicado), `lento`, `erro`, `erro-uma-vez` e `travado`. Exemplo: http://localhost:5173/?estado=parcial#historico.

## Falhas inesperadas

Falha que nenhuma tela esperava (exceção na tela, promessa sem tratamento, tela que não consegue ser desenhada) vai para o log e aparece como um banner vermelho no alto da tela, com a saída real, o próximo passo e os botões **Recarregar**, **Abrir log** e **Fechar** (Esc também fecha). O banner fica fixo no alto da área da tela, à vista mesmo com a tela rolada. A tela e a navegação continuam funcionando. Um banner só serve a uma sequência de falhas: a mesma falha repetida só muda a contagem (×3), e uma falha diferente só troca o texto. As falhas que as telas esperam (não ler o plano, um item que falhou) continuam sendo mostradas pela própria tela.

- **Comando que não responde:** a leitura do plano diz "Ainda lendo…" depois de 15 s e desiste depois de 5 minutos ("A leitura do plano não respondeu em 300 s"; a primeira leitura, com o repo ainda por clonar, pode ser lenta). A tela mostra isso como qualquer outro erro, com **Tentar de novo**, e a falha vai para o log. O comando em si continua rodando, porque o app não consegue pará-lo, e **Tentar de novo** se junta a ele em vez de começar outro: se a resposta chegar depois, aparece, sem ler de novo. O `apply` não tem prazo (um build pode demorar) e mostra o andamento.
- **Tela que não pôde ser desenhada:** a tela diz em texto simples o que não conseguiu mostrar. Se foi o resultado de um apply, diz que ele pode ter terminado e manda conferir no log ou com `agsync status` antes de aplicar de novo, sem spinner parado.
- **Página que nem abre:** `ui/public/boot.js` espera 4 s; se a primeira tela não foi desenhada, escreve na página o que o navegador informou, o que fazer, onde fica o log e um botão **Recarregar**. Nunca fica em branco.
- No modo navegador só existe o tratamento de erro (não há log: a falha vai para o console). `?estado=travado&timeout=6000` (a leitura nunca responde; a tela desiste em 6 s, com o prazo de `?timeout=` em milissegundos) e `?estado=excecao` (o apply responde algo que a tela não consegue desenhar) mostram os dois casos.

## Log

O app grava `app.log` na pasta de logs do agsync, a mesma do `check.log` e dos logs de build:

| sistema | arquivo |
|---|---|
| Windows | `%LOCALAPPDATA%\agsync\logs\app.log` |
| Linux e macOS | `~/.local/share/agsync/logs/app.log` |

`AGSYNC_DATA_DIR` troca a pasta de dados (e portanto a dos logs). O botão **Abrir log** da tela de revisão abre este arquivo com o programa que o sistema usa para `.log`.

- **Formato:** uma linha por evento, `<hora UTC> <nível> <texto>`, como no `check.log`. Quebras de linha viram `\n`; uma linha com mais de 4096 caracteres é cortada (`…[cortado]`).
- **Níveis:** `INFO` (o app abriu; um apply começou e terminou com os totais) e `ERRO` (comando que falhou, build, backup ou item que falhou, exceção da tela, pânico). Não há nível de depuração.
- **Rotação:** acima de 1 MB o arquivo vira `app.log.1` (o anterior é substituído), então o log ocupa no máximo uns 2 MB. É o mesmo código do `check.log`.
- **Segredos:** a redação é a do `agsync-core` (`secret::redact_with`), a mesma do `check.log`, dos logs de build e da saída do terminal. Antes de a linha ser cortada ou gravada, são trocados por `***`: todo valor de `secrets.env` (e o valor que o ambiente dá a cada nome definido lá, que vale mais que o arquivo); todo valor a que o `agsync-core` resolveu um `${NOME}` do `agsync.yaml` neste processo, venha do ambiente ou do arquivo (por isso um `${GITHUB_TOKEN}` que só existe no ambiente também é coberto, a partir do momento em que o plano o usa); e o usuário e o token de uma URL (`https://usuario:token@host` vira `https://***@host`; o `git` de `ssh://git@host` fica). Valores de 1 ou 2 caracteres resolvidos pelo core não são mascarados (não são segredo e picotariam a linha). Há testes para cada caso. O app não grava argumentos de comando nem variáveis de ambiente. O que o app não conhece: um segredo que ele nunca viu o core usar e que não está em `secrets.env`.
- **Falhas da tela no log:** no máximo 20 linhas por minuto; o excesso vira uma linha "N falhas descartadas" quando o minuto seguinte abre. Assim um laço de erros não apaga o histórico do log.
- **O que não existe:** envio do log ou de relatório de erro para fora da máquina.

## Painel

A tela `Painel` mostra de relance o que o `agsync status` mostra: banner de pendência (ou "Em dia"), contadores, o repositório (repo, ref, perfis, commit aplicado, commit remoto, último e próximo check), os agentes e a tabela de itens gerenciados. Os botões são **Recarregar** (relê os arquivos locais), **Verificar agora** (roda o `check`, que usa a rede) e **Revisar N mudanças** (abre a tela de revisão).

Comandos IPC: `panel` lê só arquivos locais (`machine.toml`, `state.json`, `pending.json`, `watch.json`, `logs/check.log`) e o `PATH`, sem rede e sem rodar CLI de agente (`agsync_core::panel`); `check_now` roda um `check` e diz se rodou ou se outro agsync tinha o lock.

- **Atualização:** não há observador de arquivos. O painel relê ao receber o foco da janela e a cada 60 s enquanto está aberto (e não relê com a janela escondida). Uma mudança feita pela CLI aparece na próxima leitura. A releitura é silenciosa: não volta a "Carregando…", não move o foco nem a rolagem e não gera anúncio novo para leitor de tela. Se nada mudou, só os textos relativos ("há 12 min") e o "Dados lidos às hh:mm" se atualizam; se mudou, o conteúdo é redesenhado com o foco e a rolagem de volta onde estavam. Só um erro novo aparece: o mesmo erro, minuto após minuto, não é redesenhado nem anunciado de novo.
- **URL do repo:** chega do core já mascarada (`https://***@host`), sem o usuário e a senha. Na barra de título e na linha Repo do painel, a dica (`title`) é o mesmo texto visível, e o leitor de tela anuncia ali cada `***` como "dados ocultos" (`aria-label`), não como asteriscos.
- **Última verificação:** o horário da última linha de `logs/check.log`, mesmo se aquele check não alcançou o remoto, em texto relativo ("há 2 h") com o horário exato na dica (`title`); sem linha, "Última verificação: nunca". Ela aparece uma vez, no banner do estado; é o único texto para "sem verificação" (sem pílula "nunca verificado"). O **próximo check** é esse horário mais o `check_interval_minutes` do `machine.toml`; o agendador não é consultado, então um check muito atrasado avisa que ele pode não estar ativo.
- **Commit aplicado (aplicado em DD/MM/AAAA HH:MM):** o commit do `state.json` e a hora em que esse arquivo foi gravado pela última vez: o último apply, mesmo sem mudanças ou com falhas, ou um uninstall que não terminou. Não é a data do commit. **Commit remoto:** o da última pendência, ou o último commit planejado (`watch.json`); é o que um check viu, não o que está no remoto agora. Sem ele, "—".
- **Itens gerenciados:** o que o agsync escreveu (do `state.json`) com o que o último check achou (do `pending.json`): em dia, novo, mudou no repo, sai do repo, manual com mesmo nome, ou pulado (item de agente que não está mais no `PATH`, com o motivo). Os motivos de pulado que só o plano completo sabe (agente sem suporte, segredo ausente) aparecem na tela Revisão e aplicação.
- **Com N = 0:** banner "Em dia. Nada a revisar." e o botão Revisar desabilitado, com o motivo visível ao lado ("Nada a revisar") e ligado ao botão por `aria-describedby`, não só por opacidade. Com o `agsync.yaml` inválido, o banner vermelho mostra a mensagem do check e o próximo passo; sem nenhum check ainda, o banner "Nenhum check leu o repo ainda" e, ao lado do Revisar, "Use Verificar agora primeiro".
- **"Verificação concluída.":** vale até a próxima leitura. A recarga automática (foco ou 60 s) ou o Recarregar a tiram, e ela só volta com um novo Verificar agora.
- **Sem `machine.toml`:** "Esta máquina ainda não foi configurada." com o próximo passo em texto ("rode `agsync init` no terminal; o assistente de Primeiro uso ainda não chegou") e a barra de título em "sem repo". Os links para a tela Primeiro uso e para Saúde e segredos entram quando essas telas existirem (PER-46, PER-50).
- No modo navegador, `?estado=` escolhe o que o painel mostra: `normal`, `vazio` (sem machine.toml), `em-dia`, `invalido`, `nunca`, `lento`, `erro`, `erro-uma-vez`, `ocupado` e `inacessivel` (para o Verificar agora). O que ele mostra segue o plano da revisão: depois de um apply lá, o painel fica em dia.

## Bandeja

O app põe um ícone na área de notificação do Windows e no tray do Linux. **Fechar a janela deixa o app na bandeja**; só **Sair**, no menu do ícone, fecha o app e a bandeja. Sem bandeja (um desktop Linux sem tray, ou o ícone que não pôde ser criado), fechar a janela fecha o app, e o motivo vai para o log. Num GNOME sem a extensão AppIndicator o ícone é criado mas não aparece: fechar a janela deixa o app oculto, e abrir o app de novo traz a mesma janela de volta (instância única), sem segundo processo.

- **Ícone:** quatro estados, lidos de `machine.toml` e `pending.json` (`src/tray.rs`), relidos a cada 15 s, e da versão nova que o updater do app achou no `latest.json` da release, perguntada ao abrir e a cada 6 h (`src/app_update.rs`; só no NSIS, no MSI e no AppImage, os que se atualizam sozinhos): em dia, pendência (mudanças, instalações manuais com o mesmo nome ou outra novidade do check; também a máquina sem `machine.toml`), versão nova do agsync e problema (`agsync.yaml` inválido ou `machine.toml` ilegível). A pendência e o problema vencem a versão nova no ícone; o item de atualizar continua no menu.
- **Menu (clique direito):** cabeçalho com o estado e `repo · ref` (sem usuário nem senha na URL), depois **Revisar pendências…** (abre a Revisão; a bandeja nunca aplica direto), **Configurar esta máquina…** (sem `machine.toml`), **Abrir saúde…** (com problema), **Abrir painel**, **Atualizar agsync para X…** (com versão nova) e **Sair**. O clique simples abre o painel. No Linux o AppIndicator não entrega o clique simples; o menu tem **Abrir painel**.
- **Instância única:** abrir o app de novo só traz para a frente a janela que já existe, no painel; nunca há dois processos nem dois ícones.
- **Iniciar com o sistema:** desligado por padrão; liga e desliga na tela Bandeja. Ligado, o login abre o app com `--minimized`, só com o ícone na bandeja (sem bandeja, a janela abre). No Windows a entrada é o valor `agsync` em `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`; no Linux, `~/.config/autostart/agsync.desktop` (no AppImage aponta para o `$APPIMAGE`). A entrada é sempre do usuário, nunca da máquina (`HKLM`), mesmo com o app rodando como administrador. Desligado, a entrada sai. Desligado no Gerenciador de Tarefas, ou nas configurações de inicialização do KDE (`Hidden=true`) ou do GNOME (`X-GNOME-Autostart-enabled=false`), a tela mostra desligado e o app não regrava a entrada. A atualização pelo instalador mantém a opção; o app instalado em outra pasta precisa dela desligada e ligada de novo. No Linux a entrada vai sempre para `~/.config/autostart`, mesmo com `XDG_CONFIG_HOME` em outro lugar.
- **Sem rede, sem aviso:** a bandeja não roda `check` nem acessa a rede, e não notifica: só troca o ícone. Quem notifica é o `agsync check` agendado, uma vez por novidade.
- **Atualizar agsync:** abre a tela Bandeja com a pergunta (`#bandeja/atualizar`). Instalado pelo NSIS, pelo MSI ou pelo AppImage (`app_update` no `TrayView`), a confirmação roda `update_app`: lê o `latest.json` da release, baixa o app novo mostrando o progresso, confere a assinatura, instala e reabre o app (no Windows o instalador fecha e reabre o app; no AppImage o app reinicia sozinho), com a CLI dentro na mesma versão. Qualquer falha antes da instalação deixa o app como está. Com a CLI avulsa, roda `agsync update --yes` da CLI ao lado do app (`update_cli`) e mostra a saída. Um segundo pedido enquanto um deles roda é recusado. A versão atual e a nova são as da CLI (`agsync --version`), não as do app. Instalado pelo Scoop, não roda nada: mostra `scoop update agsync` para o usuário rodar, como o próprio `agsync update` diz. Com a CLI que veio no deb, também não roda nada: aponta para o deb novo na página de releases e para o `sudo apt install`; o `update_cli` recusa a CLI que veio com o app pelo mesmo motivo.

A tela `Bandeja` mostra o mesmo que o ícone: os quatro estados com o atual marcado, o menu de agora com os itens clicáveis e a pergunta de atualizar. Comandos IPC: `tray` (o `TrayView` que desenha o ícone), `update_cli`, `autostart` (a opção está ligada?) e `autostart_set` (liga ou desliga e devolve como ficou). A lógica pura da tela fica em `ui/bandeja-estado.js`.

No modo navegador, `?bandeja=` escolhe o que a bandeja mostra: `normal` (pendência e versão nova), `em-dia`, `versao`, `problema`, `vazio` (sem machine.toml), `scoop` (a atualização só mostra o comando), `instalador` (a CLI veio com o deb: a atualização aponta para o deb novo), `app` (o app se atualiza: baixa com progresso e instala), `erro`, `lento` (5 s para ler e para atualizar), `falha-update` e `falha-app` (a assinatura do app baixado não confere). Exemplo: http://localhost:5173/?bandeja=scoop#bandeja/atualizar.
