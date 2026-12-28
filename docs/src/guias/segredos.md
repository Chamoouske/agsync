# Segredos

Tokens e chaves nunca vão no `agsync.yaml`. O arquivo cita a variável como `${VAR}`, e cada máquina fornece o valor.

```yaml
mcps:
  context7:
    url: https://mcp.context7.com/mcp
    headers:
      CONTEXT7_API_KEY: ${CONTEXT7_API_KEY}
```

`${VAR}` vale em `command`, `args`, `env`, `url` e `headers`.

## Fornecer o valor

Um `${VAR}` é resolvido primeiro pelo ambiente do processo e depois pelo `secrets.env`.

Pelo `secrets.env`:

```sh
agsync secret set CONTEXT7_API_KEY
```

O valor é lido sem eco do terminal, ou da stdin:

```sh
printf '%s' "$TOKEN" | agsync secret set CONTEXT7_API_KEY
```

- O nome aceita letras, números e `_`. Valor vazio não é gravado.
- O arquivo fica na pasta de config (veja [Arquivos e pastas](../referencia/arquivos.md)) e é acessível só pelo usuário: permissão `0600` no Linux e uma ACL protegida com uma única entrada para o usuário no Windows.
- `agsync secret list` mostra os nomes, nunca os valores.

### Levar o valor novo aos agentes

Depois de gravar, `secret set` lista os agentes e MCPs já aplicados que usam o segredo e pergunta se reaplica (padrão: sim). Só esses itens são regravados, com a definição do commit já aplicado; os demais e um commit novo do repo ficam para o `apply`. No fim, reinicie ou reconecte o MCP nos agentes já abertos.

- `--yes` reaplica sem perguntar.
- Sem TTY (valor vindo da stdin) e sem `--yes`, nada é reaplicado: o segredo fica como pendência `secret alterado` no hook, com o comando para aplicar.
- Se nenhum item aplicado usa o segredo, ele só é gravado.

## O que o agente recebe

| Valor | Onde o `${VAR}` está | Claude Code, opencode, hermes | Antigravity | Codex |
|---|---|---|---|---|
| `secrets.env` | MCP stdio | chamada do `agsync mcp-run`, sem o valor | chamada do `agsync mcp-run`, sem o valor | valor |
| `secrets.env` | MCP remoto (`url`, `headers`) | valor | valor | valor |
| ambiente | qualquer | referência `${VAR}` | valor | referência só onde ele expande; no resto, valor |

- O Codex só expande em alguns campos: env com o próprio nome, header `${VAR}` e `Authorization: Bearer ${VAR}`.
- Segredo ausente: o item é pulado e aparece em `status` e `doctor`.
- `agsync doctor` confere o caminho do `agsync` gravado nos MCP via `mcp-run`: se sumiu ou mudou, aparece como problema com o agente e o caminho; `agsync apply` grava o atual.

### MCP stdio com segredo do `secrets.env`

No agente, `command` vira o caminho absoluto do `agsync` e `args` vira `mcp-run NOME -- COMANDO [ARGS]...`. As entradas de `env` com segredo ficam de fora: o `mcp-run` lê o `secrets.env` e as põe no ambiente do servidor a cada início. Um `${VAR}` em `command` ou `args` é gravado como `$agsync{VAR}`, que os agentes não expandem e o `mcp-run` resolve. Quem tinha o valor gravado passa para a chamada no próximo `apply`, inclusive no `rollback`. Os backups e o `secrets.env` continuam com o valor em texto puro.

O caminho gravado é o que sobrevive à atualização: o shim do Scoop, o link do WinGet ou o próprio executável (instalador do app, `install.sh`, `install.ps1`). Dentro do AppImage, a CLI instalada fora dele. Com duas instalações (por exemplo Scoop e o app), o caminho já gravado é mantido enquanto existir e for um `agsync` com `mcp-run`. Se o `agsync` mudar de lugar ou for removido, esses MCPs param até o próximo `apply`, que grava o caminho atual.

O valor continua indo para o agente, com aviso no plano, quando não há um caminho fixo do `agsync`. O MCP importado de outro repo (`imports.mcps`) usa o mesmo `mcp-run`: o `apply` guarda no `imported-mcps.json`, no diretório de dados, de qual repo e commit veio, e o `mcp-run` o lê do cache local, sem rede. Se o cache for apagado, rode `agsync apply`.

Num `apply` com item que falhou, o commit aplicado não avança, mas os MCPs gravados já são do commit novo. O `apply` anota o commit de cada um no `mcp-commits.json`, e o `mcp-run` usa esse commit até o próximo `apply` sem falhas.

## Garantias

- Valores de `env` e `headers` nunca aparecem na saída do agsync.
- O hash do `state.json` não depende dos valores. Para cada valor do `secrets.env` gravado num agente, o `state.json` guarda só uma impressão HMAC-SHA256 com a chave desta máquina (`secrets.key`, ao lado do `secrets.env`), nunca o valor nem um hash simples dele.
- Trocar um valor do `secrets.env` vira pendência no próximo `check` e no hook, com o nome do segredo e os itens que o usam. `status` e `diff` mostram o item como `secret alterado, reaplicar`, e o `apply` o regrava como uma atualização; se a entrada também foi editada à mão, continua `desvio manual`. Segredo removido do `secrets.env` não é pendência: o item é pulado como segredo ausente. Sem a `secrets.key`, todo item com segredo vira pendência e o próximo `apply` cria outra chave.
- MCP importado só lê os segredos listados em `imports.mcps[].secrets`. Veja [Importar de outros repos](imports.md).
