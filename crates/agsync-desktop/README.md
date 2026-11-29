# agsync desktop

App Tauri v2 sobre o `agsync-core`, com o frontend Vite em `ui/`. Requisitos e build do app completo: [docs/src/contribuicao/desenvolvimento.md](../../docs/src/contribuicao/desenvolvimento.md#app-desktop).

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

A tela `Revisão e aplicação` equivale a `agsync diff` + `agsync apply` e é a única porta para aplicar: o painel e a bandeja abrem esta tela, nunca aplicam direto. Comandos IPC: `status` (o plano; com `adopt` planeja como `--adopt`), `apply` (aplica o plano revisado, com os passos chegando por um canal) e `open_logs`.

O `apply` recusa, sem escrever nada, quando o repo mudou desde a revisão ou quando há build e a confirmação de código de terceiros não veio. A lógica pura da tela fica em `ui/plan.js`, testada com `npm --prefix ui test` (Node, sem navegador).

No modo navegador, `?estado=` escolhe o que a tela mostra, como os botões do protótipo: `normal` (padrão), `vazio`, `lento` (cada resposta leva 5 s), `erro`, `erro-uma-vez` (a primeira leitura falha) e `falha` (o primeiro apply falha em um item e o plano passa a mostrá-lo pendente no commit já aplicado; o seguinte funciona) e `build-mudou` (o apply recusa: um build mudou desde a revisão). Exemplo: http://localhost:5173/?estado=falha#revisao.

## Falhas inesperadas

Falha que nenhuma tela esperava (exceção na tela, promessa sem tratamento, tela que não consegue ser desenhada) vai para o log e aparece como um banner vermelho no alto da tela, com a saída real, o próximo passo e os botões **Recarregar**, **Abrir log** e **Fechar**. A tela e a navegação continuam funcionando. A mesma falha repetida vira um só banner com contagem (×3). As falhas que as telas esperam (não ler o plano, um item que falhou) continuam sendo mostradas pela própria tela.

- **Comando que não responde:** depois de 120 s sem resposta, a chamada falha com "`<comando>` não respondeu em 120 s", a tela mostra isso como qualquer outro erro, com **Tentar de novo**, e a falha vai para o log. O `apply` não tem prazo (um build pode demorar) e mostra o andamento. O comando em si continua rodando: o app não consegue pará-lo.
- **Página que nem abre:** `ui/public/boot.js` espera 4 s; se a primeira tela não foi desenhada, escreve na página o que o navegador informou e o que fazer. Nunca fica em branco.
- No modo navegador só existe o tratamento de erro (não há log: a falha vai para o console). `?estado=travado&timeout=2000` (a leitura nunca responde; a tela desiste em 2 s) e `?estado=excecao` (o apply responde algo que a tela não consegue desenhar) mostram os dois casos.

## Log

O app grava `app.log` na pasta de logs do agsync, a mesma do `check.log` e dos logs de build:

| sistema | arquivo |
|---|---|
| Windows | `%LOCALAPPDATA%agsynclogsapp.log` |
| Linux e macOS | `~/.local/share/agsync/logs/app.log` |

`AGSYNC_DATA_DIR` troca a pasta de dados (e portanto a dos logs). O botão **Abrir log** da tela de revisão abre este arquivo com o programa que o sistema usa para `.log`.

- **Formato:** uma linha por evento, `<hora UTC> <nível> <texto>`, como no `check.log`. Quebras de linha viram `
`; uma linha passa de 4096 caracteres só até aí (`…[cortado]`).
- **Níveis:** `INFO` (o app abriu; um apply começou e terminou com os totais) e `ERRO` (comando que falhou, build, backup ou item que falhou, exceção da tela, pânico). Não há nível de depuração.
- **Rotação:** acima de 1 MB o arquivo vira `app.log.1` (o anterior é substituído), então o log ocupa no máximo uns 2 MB. É o mesmo código do `check.log`.
- **Segredos:** todo valor de `secrets.env`, e o valor que o ambiente dá a cada nome definido lá (o ambiente vale mais que o arquivo), é trocado por `***` antes de a linha ser cortada ou gravada, e há teste para isso. O app não grava argumentos de comando nem variáveis de ambiente. Um segredo que só existe no ambiente e não está em `secrets.env` o app não conhece: as mensagens do `agsync-core` não trazem valores de env nem de header.
- **O que não existe:** envio do log ou de relatório de erro para fora da máquina.
