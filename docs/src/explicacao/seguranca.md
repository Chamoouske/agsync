# Segurança

## Quem escreve no repo, executa na sua máquina

`source.build` executa comandos de terceiros. Na prática, quem escreve no repo de config executa código em todas as máquinas que aplicam esse repo. Por isso:

- Proteja a branch seguida pelo agsync com revisão obrigatória de pull request.
- A confirmação do `apply` lista cada build, com repo, commit e comandos, antes de rodar qualquer coisa. Leia antes de confirmar.
- Fixe `ref` por SHA completo quando não quiser seguir uma branch.

## Imports

Um repo em `imports` também vira quem escreve na sua máquina. Por isso:

- MCPs importados só leem os segredos listados em `imports.mcps[].secrets`;
- builds de MCP importado sempre pedem confirmação, mesmo com `silentUpdate` ou `--silent-update`;
- a origem de cada item importado aparece no `diff` e na confirmação;
- `imports` do repo importado não são seguidos.

## Git

- URLs com senha ou token embutido são recusadas; credenciais ficam no credential helper do git.
- Valor de `git` ou `ref` que começa com `-` é recusado, e o agsync chama o `git` com `--end-of-options` e com o transporte `ext::` desligado.
- SHA abreviado é recusado, para que um `ref` fixo não seja ambíguo.

## Segredos

- `secrets.env`, a pasta de backups e a `secrets.key` (chave das impressões HMAC dos segredos no `state.json`) são acessíveis só pelo usuário (`0600`/`0700` no Linux; ACL protegida com uma única entrada no Windows). O `doctor` confere.
- Configs de agente criadas por versões antigas podem continuar legíveis por outros usuários no Linux. O `doctor` avisa as que têm um segredo conhecido; a permissão só muda se você rodar o `chmod 600`. Em disco que recusa mudar permissão (vfat ou CIFS), ele diz que ali não dá para restringir, em vez de sugerir o `chmod`: mude as opções da montagem ou o arquivo de disco. Sem o `agsync.yaml` ou o `secrets.env` legíveis, ou sem conseguir ler uma config, ele diz que a checagem foi parcial. Um valor que é o caminho de um arquivo ou pasta existente não conta como segredo. Config de agente que não é um arquivo comum, não pode ser lida ou é inválida gera um aviso com o caminho; os outros arquivos do agente continuam verificados.
- Valores de `env` e `headers` nunca aparecem na saída do agsync, e o hash do state não depende deles.
- Quando o valor vem do ambiente, o agente que expande variáveis recebe `${VAR}`, não o valor.
- Uma só redação no core vale para a saída do terminal, o `check.log`, os logs de build, o `app.log` e os dados que o app desenha: todo valor que o agsync resolveu de um `${VAR}` (do ambiente ou do `secrets.env`, a partir de 3 caracteres) viram `***`; no `check.log` e no `app.log` também todo valor do `secrets.env`, mesmo que ainda não tenha sido resolvido. O usuário e o token de uma URL viram `https://***@host`. O usuário `git` de `ssh://git@host` fica. A redação roda antes de qualquer corte de linha. Não alcança o que já estava gravado em logs antigos, nem um segredo que um build imprime partido em duas linhas, nem um valor que o agsync nunca viu (fora do `secrets.env` e de qualquer `${VAR}` resolvido).

## O que nunca acontece

- O `check` nunca aplica nada, e o `hook` nunca acessa a rede.
- O agsync nunca pede senha.
- Backups nunca são copiados de volta automaticamente.

## Binários

Os binários das releases não têm assinatura de código. Os scripts de instalação e o `agsync update` conferem o SHA256 com o `SHA256SUMS` da release antes de instalar. Veja [Microsoft Defender e SmartScreen](../solucao-de-problemas.md#microsoft-defender-e-smartscreen).
