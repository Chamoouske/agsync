# Branches e CI

## Fluxo de branches

O repo publica no máximo uma release por dia, fora hotfixes. `master` só recebe dois PRs: a promoção de `stage` e os manifests da release (`release/manifests-*`, aberto pelo workflow `release`).

- **Mudança normal**: crie a branch a partir de `stage` e abra o PR para `stage` (a branch padrão do repo).
- **Promoção diária**: o workflow `promote` roda todo dia às 00:00 UTC (21:00 em Brasília) e também pode ser disparado na mão (Actions > promote > Run workflow). Se `stage` tem mudanças que `master` não tem, ele abre o PR `stage` -> `master` e liga o auto-merge com merge commit. Se os checks obrigatórios do commit de `stage` já passaram, o PR nasce pronto para merge e o GitHub recusa o auto-merge ("clean status"); nesse caso o workflow faz o merge direto, preso ao commit que foi checado (`--match-head-commit`). Se nesse meio tempo o CI do PR entrou na fila, o ruleset bloqueia o merge direto, e o workflow espera alguns segundos e liga o auto-merge de novo, até 6 tentativas (`scripts/merge-pr.sh`). Qualquer outra falha faz o job falhar. O merge em `master` dispara a release. Sem mudanças, não faz nada. Na execução agendada, se todos os commits novos de `stage` (fora merges e o `chore: sync stage with master`) forem `chore(deps)`, `chore(deps-dev)` ou `ci(deps)`, ele também não abre o PR e registra no resumo do job que pulou por só ter dependências (`scripts/only-deps.sh`); essas atualizações vão junto com a próxima promoção que tiver outro commit (`feat`, `fix`, `docs` etc.). Disparado na mão, o `promote` não pula: assim um hotfix só de dependência também sai. O agendamento do GitHub pode atrasar alguns minutos.
- **Hotfix**: crie a branch a partir de `stage` e abra o PR para `stage`, como uma mudança normal. Depois do merge, dispare o `promote` na mão (Actions > promote > Run workflow) para a release sair na hora, sem esperar o horário diário.
- **Volta para `stage`**: a cada push em `master` (promoção ou PR de manifests), o workflow `sync-stage` abre o PR `master` -> `stage` com auto-merge, para `stage` sempre conter `master`. Como no `promote`, se o PR já nasce pronto para merge, o workflow faz o merge direto. Se esse PR tiver conflito, o job falha e o PR fica aberto: resolva numa branch a partir de `stage` e faça o merge na mão.

Os PRs `stage` -> `master` e `master` -> `stage` são sempre mergeados com merge commit, nunca squash ou rebase: o squash juntaria os commits num título só e o `scripts/next-version.sh` perderia os `feat`/`fix`, e os dois deixariam `stage` e `master` divergentes.

## CI obrigatória

Toda mudança entra em `stage` ou `master` por PR. Os rulesets `stage` ([`.github/rulesets/stage.json`](https://github.com/Chamoouske/agsync/blob/stage/.github/rulesets/stage.json)) e `master` ([`.github/rulesets/master.json`](https://github.com/Chamoouske/agsync/blob/stage/.github/rulesets/master.json)) exigem:

- os checks `check (ubuntu-latest)` e `check (windows-latest)` do workflow `ci` (`cargo fmt --check`, `cargo clippy -D warnings` com os lints de qualidade em deny, definidos em `[workspace.lints]`, e `cargo test`), vindos do GitHub Actions;
- o check `quality` do workflow `ci` (`scripts/check-standards.sh`, `cargo deny check` (raiz e app desktop), `cargo machete` e `gitleaks`);
- os checks `desktop (ubuntu-latest)` e `desktop (windows-latest)` do workflow `desktop` (build do frontend, `cargo fmt --check`, `cargo clippy -D warnings` e `cargo test` em `crates/agsync-desktop`); num PR que não mexe em `crates/agsync-desktop/`, `crates/agsync-core/` nem no workflow, os passos são pulados e o check passa;
- o check `conventional commits` do workflow `conventional-commits`;
- nenhum push direto, force push ou remoção da branch.

Se o `quality` achar algo no passo do gitleaks, o log mostra arquivo, linha e commit (o valor fica escondido). Segredo de verdade: troque o segredo no serviço de origem; apagar num commit novo não resolve, porque o histórico da branch também é varrido. Token falso de teste: acrescente uma linha com o motivo em `[[allowlists]]` do `.gitleaks.toml`. Dependência apontada pelo `cargo machete`: remova do `Cargo.toml`.

O `master` exige também o check `master pull request` do workflow `master-pr`. Ele falha quando a branch do PR não é `stage` nem `release/manifests-*` deste repo, ou quando o título do PR não segue Conventional Commits (o squash usa o título). Um check obrigatório vale pelo commit, não pelo PR: dois PRs com o mesmo commit no topo dividem o resultado. Por isso o check também confere todo outro PR aberto para `master` com o mesmo commit no topo, e fica vermelho se algum deles estiver fora da regra. Depois de fechar o PR errado, rode o check de novo no PR certo (Re-run jobs). Os PRs para `stage` não rodam o workflow `master-pr`.

Só o `master` exige também a branch do PR atualizada com `master` antes do merge. O `stage` não exige, senão o PR `master` -> `stage` nunca poderia ser mergeado.

Enquanto um check obrigatório estiver pendente, rodando ou falho, o botão de merge fica bloqueado. Não há exceção por autor ou aprovador, nem para admins: os rulesets não têm bypass. Se um check falhar, corrija na branch e faça push; o CI roda de novo. Num PR para `master`, se `master` andar, atualize a branch ("Update branch") e espere o CI.

Admins do repo podem editar ou desativar os rulesets em Settings > Rules. Para reaplicar a versão do repo:

```bash
gh api -X PUT repos/Chamoouske/agsync/rulesets/27269112 --input .github/rulesets/master.json
gh api -X PUT repos/Chamoouske/agsync/rulesets/27474564 --input .github/rulesets/stage.json
```

## Workflows

| workflow | quando | o que faz |
|---|---|---|
| `ci` | push, PR e chamado pelo `release` | job `check` (fmt, clippy, testes) em Windows e Linux; job `quality` (regras de `scripts/check-standards.sh`, cargo-deny, cargo-machete e gitleaks, em Linux); job `manifests` (actionlint, testes dos scripts, manifests contra o binário publicado, schemas) |
| `desktop` | push em `stage` ou `master` e PR | job `desktop` (build do frontend, fmt, clippy e testes do app desktop) em Windows e Linux; em PR, só roda os passos se o PR mexe no desktop ou no `agsync-core` |
| `conventional-commits` | PR (aberto, editado, push ou reaberto) | check `conventional commits`: título do PR e commits (fora merges) em Conventional Commits |
| `master-pr` | PR para `master` (aberto, editado, push ou reaberto) | check `master pull request`: branch do PR é `stage` ou `release/manifests-*` e título em Conventional Commits, neste PR e em todo PR aberto para `master` com o mesmo commit no topo (`scripts/check-master-pr.sh`) |
| `pr-summary` | PR (aberto, push ou reaberto) para outra branch que não `master` | job `pr summary`: `scripts/pr-summary.sh` comenta no PR o tamanho do diff, as áreas sensíveis tocadas (core, segredo, IPC, config dos agentes, apply, dependências, CI) e se o `security-auditor` é preciso; o comentário é atualizado a cada push. Em PR de fork só aparece no resumo do job |
| `docs` | PR e push em `stage` ou `master` que mexem em `docs/`, no `CHANGELOG.md` ou no próprio workflow | gera a ajuda da CLI e confere que está em dia, roda `mdbook build` e confere os links internos; em push em `master`, publica no GitHub Pages |
| `promote` | todo dia às 00:00 UTC e manual | PR `stage` -> `master` |
| `sync-stage` | push em `master` e manual | PR `master` -> `stage` |
| `release` | push em `master` fora de docs e packaging, e manual | build, release e manifests; veja [Releases](releases.md) |

## Dependabot

O [`.github/dependabot.yml`](https://github.com/Chamoouske/agsync/blob/stage/.github/dependabot.yml) abre, toda segunda-feira às 06:00 (horário de Brasília), PRs para `stage` com as atualizações de crates do `Cargo.toml` e das actions dos workflows. As atualizações minor e patch vêm num PR só por ecossistema; cada major vem num PR próprio. No máximo 5 PRs abertos por ecossistema.

Actions que não são do GitHub (`actions/*` e `github/*`) vão fixadas pelo SHA completo do commit, com a versão em comentário (`uses: dono/acao@<sha> # v1.2.3`); o Dependabot atualiza os dois juntos, e o `scripts/check-standards.sh` recusa tag, branch ou SHA curto.

Os títulos seguem Conventional Commits: `chore(deps): ...` para crates (seção Manutenção do changelog) e `ci(deps): ...` para actions (seção CI). Sozinhos, não disparam release: o `promote` agendado pula a promoção quando `stage` só tem esses commits, e eles vão para `master` junto com a próxima mudança. Os checks obrigatórios rodam nesses PRs como em qualquer outro, porque nenhum deles usa secrets.
