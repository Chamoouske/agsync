#!/bin/sh
if [ "$1" = remove ]; then
  echo "agsync: this package does not remove any user's scheduled 'agsync check' or shell hook." >&2
  echo "agsync: each user should run 'agsync uninstall' before removing it; machine.toml and the backups stay." >&2
  echo "agsync: a user who turned on 'Iniciar com o sistema' keeps ~/.config/autostart/agsync.desktop: turn it off in the app first, or delete that file." >&2
fi
exit 0
