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

- Valor vindo do ambiente: o agente que expande variáveis recebe a referência `${VAR}`, não o valor.
  - O Codex só expande em alguns campos: env com o próprio nome, header `${VAR}` e `Authorization: Bearer ${VAR}`. Nos demais campos ele recebe o valor.
  - O Antigravity não expande `${VAR}`: o valor é gravado no arquivo.
- Valor só no `secrets.env`: o agente recebe o valor.
- Segredo ausente: o item é pulado e aparece em `status` e `doctor`.

## Guardar só a chamada no agente

Com `agsync mcp-run NOME -- COMANDO [ARGS]...` como comando do MCP no agente, o config do agente guarda só essa chamada, sem o valor. A cada início do MCP, o `mcp-run` lê o `secrets.env` e põe no ambiente do servidor as entradas de `env` que o MCP `NOME` declara no `agsync.yaml` aplicado. Trocar um valor no `secrets.env` vale no próximo início do MCP, sem reaplicar. O valor continua em texto puro no `secrets.env`; some só das cópias nos configs dos agentes. Veja [Comandos](../referencia/cli.md#mcp-run).

## Garantias

- Valores de `env` e `headers` nunca aparecem na saída do agsync.
- O hash do `state.json` não depende dos valores. Para cada valor do `secrets.env` gravado num agente, o `state.json` guarda só uma impressão HMAC-SHA256 com a chave desta máquina (`secrets.key`, ao lado do `secrets.env`), nunca o valor nem um hash simples dele.
- Trocar um valor do `secrets.env` vira pendência no próximo `check` e no hook, com o nome do segredo e os itens que o usam. `status` e `diff` mostram o item como `secret alterado, reaplicar`, e o `apply` o regrava como uma atualização; se a entrada também foi editada à mão, continua `desvio manual`. Segredo removido do `secrets.env` não é pendência: o item é pulado como segredo ausente. Sem a `secrets.key`, todo item com segredo vira pendência e o próximo `apply` cria outra chave.
- MCP importado só lê os segredos listados em `imports.mcps[].secrets`. Veja [Importar de outros repos](imports.md).
