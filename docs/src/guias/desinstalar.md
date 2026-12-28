# Desinstalar

```sh
agsync uninstall
```

O `uninstall`:

1. tira dos agentes tudo o que está no `state.json` (MCPs, skills e plugins);
2. remove o agendamento do `check`;
3. remove o hook dos perfis de shell;
4. apaga `state.json`, `pending.json` e `mcp-commits.json`;
5. imprime onde ficaram o `machine.toml` e os backups.

Entradas manuais nunca são tocadas. Os dados dos plugins ficam no disco (`--keep-data` no Claude), e os marketplaces continuam registrados no Claude.

Para apagar também as pastas de config e de dados, incluindo `secrets.env`, cache e **todos os backups**:

```sh
agsync uninstall --purge
```

O binário nunca é removido; o comando imprime onde ele está. Apague-o à mão:

- Windows (script): `%LOCALAPPDATA%\agsync\bin\agsync.exe`, e tire a pasta do PATH do usuário.
- Scoop: `scoop uninstall agsync`.
- Linux: `~/.local/bin/agsync`.
- App desktop (a CLI veio no instalador do app): desinstale o app (Configurações > Aplicativos no Windows; `sudo apt remove` do pacote no deb). O desinstalador do NSIS roda o `agsync uninstall` sozinho, salvo quando o agendamento é de outro `agsync`; com o MSI, o deb ou o AppImage, rode o `agsync uninstall` antes, porque eles não tiram o agendamento nem o hook. Ver [Instalar, atualizar e remover](https://github.com/Chamoouske/agsync/blob/master/crates/agsync-desktop/README.md#instalar-atualizar-e-remover).

Sem terminal, o `uninstall` só roda com `--yes`.
