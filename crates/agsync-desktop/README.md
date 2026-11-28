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
