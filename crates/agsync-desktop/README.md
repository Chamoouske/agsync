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
