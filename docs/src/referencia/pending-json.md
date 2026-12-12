# pending.json

O que o último `agsync check` achou que o `agsync apply` mudaria. Fica na pasta de dados (veja [Arquivos e pastas](arquivos.md)). A CLI escreve (o `check` e o `agsync secret set`, que anota os segredos alterados); o `agsync hook`, os outros comandos e o app desktop leem. Não edite à mão.

Sem novidade, o arquivo não existe. O `apply` o apaga.

## Exemplo

```json
{
  "format": 1,
  "commit": "8b41d07a1b2c3d4e5f60718293a4b5c6d7e8f901",
  "checked_at": "2026-12-12T10:00:00Z",
  "sources": [
    { "url": "https://github.com/acme/skills", "ref": "main", "sha": "1f2e3d4c5b6a79881726354433221100ffeeddcc" }
  ],
  "secrets": [
    { "name": "DB_TOKEN", "items": ["claude: mcp db"] }
  ],
  "kind": "changes",
  "agents": {
    "claude": {
      "added": ["mcp echo"],
      "changed": ["skill review"],
      "removed": [],
      "conflicts": ["plugin lint"]
    }
  },
  "builds": [
    { "name": "echo", "repo": "https://github.com/acme/echo", "sha": "a1b2c3d4e5f60718293a4b5c6d7e8f9012345678" }
  ]
}
```

Com o `agsync.yaml` remoto inválido, `kind` é `invalid`:

```json
{
  "format": 1,
  "commit": "8b41d07a1b2c3d4e5f60718293a4b5c6d7e8f901",
  "checked_at": "2026-12-12T10:00:00Z",
  "sources": [],
  "kind": "invalid",
  "line": 4,
  "reason": "agsync.yaml linha 4: mcp 'x': falta command"
}
```

## Campos

| campo | tipo | descrição |
|---|---|---|
| `format` | inteiro | versão do formato deste arquivo; hoje `1`. Ausente vale `1` |
| `commit` | texto | SHA do commit do repo de config que o `check` leu |
| `checked_at` | texto | hora do `check`, em UTC (`AAAA-MM-DDTHH:MM:SSZ`) |
| `sources` | lista de objetos | fontes git móveis (branch ou tag) e o commit de cada uma: `url`, `ref`, `sha` (textos). Ausente vale `[]` |
| `secrets` | lista de objetos | segredos do `secrets.env` alterados desde o último `apply`: `name` (texto) e `items` (lista de texto, `agente: tipo nome`). Só aparece quando há algum |
| `kind` | texto | `changes` ou `invalid` |

Com `kind` = `changes`:

| campo | tipo | descrição |
|---|---|---|
| `agents` | objeto | por agente, listas de texto `added`, `changed`, `removed` e `conflicts` (instalações manuais com o mesmo nome), cada item como `tipo nome` |
| `builds` | lista de objetos | builds que o `apply` rodaria: `name`, `repo` (sem segredos), `sha` (textos) |

Com `kind` = `invalid`:

| campo | tipo | descrição |
|---|---|---|
| `line` | inteiro ou `null` | linha do erro no `agsync.yaml`, quando a mensagem diz |
| `reason` | texto | o erro de validação, sem segredos |

## Escrita e leitura

- A CLI grava num arquivo temporário na mesma pasta e o renomeia por cima do `pending.json`: quem lê vê o arquivo antigo ou o novo inteiro, nunca pela metade. O `agsync.lock` deixa um só `check` ou `apply` escrever por vez.
- Quem lê trata arquivo ausente, ilegível, corrompido ou com `format` diferente de `1` como "sem novidade": a bandeja fica em dia e o hook não imprime nada. O próximo `check` regrava o arquivo no formato que conhece.
- Campos desconhecidos são ignorados na leitura e não sobrevivem a uma regravação: quem regrava o arquivo escreve só os campos que conhece. Acrescentar campo opcional não muda `format`; mudar ou tirar campo, ou mudar o sentido de um, sobe `format`.
- Um `agsync` mais antigo que encontra `format` maior regrava o arquivo no formato dele (no próximo `check` ou num `secret set`); o que só o formato novo dizia se perde até o próximo `check` do `agsync` novo com o remoto em outro commit.
