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
- **Segredos:** antes de a linha ser cortada ou gravada, são trocados por `***`: todo valor de `secrets.env` (e o valor que o ambiente dá a cada nome definido lá, que vale mais que o arquivo); todo valor a que o `agsync-core` resolveu um `${NOME}` do `agsync.yaml` neste processo, venha do ambiente ou do arquivo (por isso um `${GITHUB_TOKEN}` que só existe no ambiente também é coberto, a partir do momento em que o plano o usa); e o usuário e o token de uma URL (`https://usuario:token@host` vira `https://***@host`; o `git` de `ssh://git@host` fica). Valores de 1 ou 2 caracteres resolvidos pelo core não são mascarados (não são segredo e picotariam a linha). Há testes para cada caso. O app não grava argumentos de comando nem variáveis de ambiente. O que o app não conhece: um segredo que ele nunca viu o core usar e que não está em `secrets.env`.
- **Falhas da tela no log:** no máximo 20 linhas por minuto; o excesso vira uma linha "N falhas descartadas" quando o minuto seguinte abre. Assim um laço de erros não apaga o histórico do log.
- **O que não existe:** envio do log ou de relatório de erro para fora da máquina.
