# Graph Report - per-91-painel-a11y  (2026-12-11)

## Corpus Check
- 267 files · ~191,296 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 15 file(s) not represented in the graph (top: (none) 7, .toml 3, .manifest 1)

## Summary
- 3966 nodes · 10062 edges · 190 communities (162 shown, 28 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 769 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `2991b39b`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- systray.rs
- tray/tests.rs
- source.rs
- git.rs
- agsync-core/src/init.rs
- self_update.rs
- apply/tests.rs
- agsync-core/src/rollback.rs
- mcp_source
- el
- revisao.js
- tests/update.rs
- super
- Claude
- painel.js
- deploy
- agsync-core/src/apply.rs
- steps
- Env
- agent/opencode.rs
- Dirs
- manifest.rs
- saude-segredos.js
- agsync-core/src/report.rs
- source.rs
- rollback_reviewed.rs
- src/legacy/windows.rs
- json_config.rs
- mock.js
- PluginSpec
- src/report.rs
- FakeElement
- applog/tests.rs
- acl.rs
- tests/check.rs
- tauri.conf.json
- startup/tests.rs
- secret/mod.rs
- Action
- tests/opencode.rs
- Key
- invoke
- main.js
- toast.rs
- agsync-desktop/src/main.rs
- link.rs
- Cmd
- key.rs
- env
- secret_reapply.rs
- TempDir
- Status
- compose.rs
- install_scripts.rs
- check
- shell/mod.rs
- bandeja.js
- saude.js
- promote
- sync
- src/legacy/linux.rs
- retention.rs
- path_with
- report/view.rs
- history/tests.rs
- panel.rs
- Report
- history.rs
- deliver.rs
- updates
- steps
- fake_bin
- sources.rs
- host/wsl.rs
- cron.rs
- ReviewedBuild
- task.rs
- fake_agents.rs
- systemd.rs
- applog.rs
- package.json
- fake_agent.rs
- test-installed-cli.ps1
- Adapter
- FakeElement
- Watched
- import_cache.rs
- checklog.rs
- attributes
- with
- init_golden.rs
- doctor.rs
- secret/file.rs
- tests/init.rs
- reapply.rs
- doctor_saude.rs
- apply_golden.rs
- tests/legacy/linux.rs
- tests/opencode.rs
- selected
- Action
- version
- test-windows-installer.ps1
- toast.rs
- cleanup.rs
- app_update/tests.rs
- jobs
- include
- env
- Manifest
- schedule/mod.rs
- body
- test-merge-pr.sh
- mcp.rs
- redact
- skills.rs
- Chamoouske.agsync.installer.yaml
- linux_schedule_chain.rs
- tests/legacy/windows.rs
- stale.rs
- desktop
- winget
- git
- tests/hook.rs
- prompt_golden.rs
- publish
- test-manifests.sh
- src/init.rs
- merge-pr.sh
- Cron
- contact_links
- test-patchelf-keep-sidecar.sh
- Confirm
- Notifier
- test-user-path.ps1
- check-manifests.sh
- test-check-bundles.sh
- test-deb-prerm.sh
- notices_golden.rs
- download
- test-check-conventional.sh
- test-check-sidecar.sh
- test-next-version.sh
- test-only-deps.sh
- test-place-sidecar.sh
- legacy.rs
- prerm.sh
- gen-cli-help.sh
- check-bundles.sh
- check-conventional.sh
- check-sidecar.sh
- next-version.sh
- only-deps.sh
- patchelf-keep-sidecar.sh
- place-sidecar.sh
- validate-manifest-schemas.sh
- agsync-core
- src/uninstall.rs
- install_scripts.rs
- report_golden.rs
- Task
- manifests
- find
- src/apply.rs
- Units
- test-check-release-ref.sh
- init_probe.rs
- secret_set.rs
- Leftover
- var_name
- src/hook.rs
- .skill_source
- Machine
- redaction.rs
- check-release-ref.sh
- on
- Mcp
- tests/rollback.rs
- test-check-master-pr.sh
- test-updater-manifest.sh
- check-master-pr.sh
- updater-manifest.sh
- write_atomic
- command
- schedule.rs

## God Nodes (most connected - your core abstractions)
1. `Env` - 183 edges
2. `git()` - 125 edges
3. `Dirs` - 111 edges
4. `el()` - 106 edges
5. `path_with()` - 94 edges
6. `fake_bin()` - 73 edges
7. `McpSpec` - 59 edges
8. `TempDir` - 51 edges
9. `Manifest` - 44 edges
10. `Confirm` - 42 edges

## Surprising Connections (you probably didn't know these)
- `unreadable_imports_fail_with_origin()` --references--> `fail`  [INFERRED]
  crates/agsync-core/src/compose.rs → .github/workflows/docs.yml
- `saving_needs_a_url_and_valid_profiles()` --calls--> `save_new()`  [INFERRED]
  tests/init_probe.rs → crates/agsync-core/src/init.rs
- `saving_writes_a_new_machine_and_never_overwrites_one()` --calls--> `save_new()`  [INFERRED]
  tests/init_probe.rs → crates/agsync-core/src/init.rs
- `init_apply()` --calls--> `yes_or()`  [INFERRED]
  src/apply.rs → crates/agsync-core/src/prompt.rs
- `reapply_users()` --calls--> `yes_or()`  [INFERRED]
  src/cmd.rs → crates/agsync-core/src/prompt.rs

## Import Cycles
- 1-file cycle: `crates/agsync-desktop/src/main.rs -> crates/agsync-desktop/src/main.rs`
- 2-file cycle: `crates/agsync-core/src/report.rs -> crates/agsync-core/src/report/view.rs -> crates/agsync-core/src/report.rs`
- 2-file cycle: `crates/agsync-core/src/desired.rs -> crates/agsync-core/src/hash.rs -> crates/agsync-core/src/desired.rs`
- 2-file cycle: `crates/agsync-core/src/pending.rs -> crates/agsync-desktop/src/tray.rs -> crates/agsync-core/src/pending.rs`
- 2-file cycle: `crates/agsync-core/src/desired.rs -> crates/agsync-core/src/state.rs -> crates/agsync-core/src/desired.rs`
- 3-file cycle: `crates/agsync-core/src/desired.rs -> crates/agsync-core/src/resolved.rs -> crates/agsync-core/src/paths.rs -> crates/agsync-core/src/desired.rs`
- 3-file cycle: `crates/agsync-core/src/desired.rs -> crates/agsync-core/src/resolved.rs -> crates/agsync-core/src/source.rs -> crates/agsync-core/src/desired.rs`
- 3-file cycle: `crates/agsync-core/src/desired.rs -> crates/agsync-core/src/plugin.rs -> crates/agsync-core/src/hash.rs -> crates/agsync-core/src/desired.rs`
- 3-file cycle: `crates/agsync-core/src/desired.rs -> crates/agsync-core/src/plugin.rs -> crates/agsync-core/src/state.rs -> crates/agsync-core/src/desired.rs`
- 3-file cycle: `crates/agsync-core/src/deliver.rs -> crates/agsync-core/src/hash.rs -> crates/agsync-core/src/desired.rs -> crates/agsync-core/src/deliver.rs`
- 3-file cycle: `crates/agsync-core/src/deliver.rs -> crates/agsync-core/src/secret/key.rs -> crates/agsync-core/src/desired.rs -> crates/agsync-core/src/deliver.rs`
- 3-file cycle: `crates/agsync-core/src/deliver.rs -> crates/agsync-core/src/state.rs -> crates/agsync-core/src/desired.rs -> crates/agsync-core/src/deliver.rs`
- 3-file cycle: `crates/agsync-core/src/agent/codex.rs -> crates/agsync-core/src/desired.rs -> crates/agsync-core/src/deliver.rs -> crates/agsync-core/src/agent/codex.rs`
- 4-file cycle: `crates/agsync-core/src/agent/backup.rs -> crates/agsync-core/src/desired.rs -> crates/agsync-core/src/deliver.rs -> crates/agsync-core/src/agent/codex.rs -> crates/agsync-core/src/agent/backup.rs`
- 4-file cycle: `crates/agsync-core/src/agent/codex.rs -> crates/agsync-core/src/hash.rs -> crates/agsync-core/src/desired.rs -> crates/agsync-core/src/deliver.rs -> crates/agsync-core/src/agent/codex.rs`
- 5-file cycle: `crates/agsync-core/src/agent/codex.rs -> crates/agsync-core/src/agent/mod.rs -> crates/agsync-core/src/state.rs -> crates/agsync-core/src/desired.rs -> crates/agsync-core/src/deliver.rs -> crates/agsync-core/src/agent/codex.rs`
- 5-file cycle: `crates/agsync-core/src/agent/codex.rs -> crates/agsync-core/src/plugin.rs -> crates/agsync-core/src/hash.rs -> crates/agsync-core/src/desired.rs -> crates/agsync-core/src/deliver.rs -> crates/agsync-core/src/agent/codex.rs`
- 5-file cycle: `crates/agsync-core/src/agent/codex.rs -> crates/agsync-core/src/plugin.rs -> crates/agsync-core/src/state.rs -> crates/agsync-core/src/desired.rs -> crates/agsync-core/src/deliver.rs -> crates/agsync-core/src/agent/codex.rs`
- 5-file cycle: `crates/agsync-core/src/agent/codex.rs -> crates/agsync-desktop/src/tray.rs -> crates/agsync-core/src/paths.rs -> crates/agsync-core/src/desired.rs -> crates/agsync-core/src/deliver.rs -> crates/agsync-core/src/agent/codex.rs`
- 5-file cycle: `crates/agsync-core/src/agent/codex.rs -> crates/agsync-desktop/src/tray.rs -> crates/agsync-core/src/update.rs -> crates/agsync-core/src/desired.rs -> crates/agsync-core/src/deliver.rs -> crates/agsync-core/src/agent/codex.rs`

## Communities (190 total, 28 thin omitted)

### Community 0 - "systray.rs"
Cohesion: 0.12
Nodes (19): EVERY, image(), install(), menu(), on_item(), open(), read(), redraw() (+11 more)

### Community 1 - "tray/tests.rs"
Cohesion: 0.10
Nodes (59): Action, Health, Panel, Quit, Review, Setup, Update, Item (+51 more)

### Community 2 - "source.rs"
Cohesion: 0.16
Nodes (29): backup_path(), a_backup_folder_is_found_by_its_name_too(), a_backup_is_found_only_by_its_plain_name(), a_backup_name_that_exists_only_outside_the_backups_folder_is_refused(), a_backup_name_with_a_stream_or_a_root_is_refused(), a_backup_without_millis_in_its_name_is_dated_by_its_time(), a_cache_entry_of_another_repo_gives_no_date(), a_date_past_the_clock_is_left_out_instead_of_failing() (+21 more)

### Community 3 - "git.rs"
Cohesion: 0.07
Nodes (62): a_network_timeout_says_the_remote_did_not_answer(), batch_mode_is_appended_to_the_users_ssh_command(), batch_mode_skips_ssh_that_is_not_openssh(), cached_snapshot_survives_close(), checkout(), clone_fallback_checks_head(), clone_ref(), fetch_sha() (+54 more)

### Community 4 - "agsync-core/src/init.rs"
Cohesion: 0.17
Nodes (20): Hook, hook(), Failed, NoTty, Offered, Options, Outcome, run() (+12 more)

### Community 5 - "self_update.rs"
Cohesion: 0.05
Nodes (58): ELSEWHERE, from_scoop(), from_winget(), none_or_one_is_no_warning(), off_windows_no_windows_package_manager_is_named(), paths(), removal(), SCOOP (+50 more)

### Community 6 - "apply/tests.rs"
Cohesion: 0.07
Nodes (55): init_confirm(), a_build_that_moved_since_the_review_is_refused_naming_it(), a_build_the_review_never_showed_is_refused_naming_it(), a_build_whose_commands_changed_at_the_same_sha_is_refused_naming_it(), a_changed_secret_is_reapplied_and_the_written_print_follows_it(), a_changed_secret_on_a_hand_edited_entry_is_still_manual_drift(), a_clean_apply_keeps_only_the_newest_copies_of_each_label(), a_first_ever_partial_apply_records_no_commit() (+47 more)

### Community 7 - "agsync-core/src/rollback.rs"
Cohesion: 0.16
Nodes (14): Inputs, a_rollback_runs_only_between_the_commits_the_user_reviewed(), ensure_reviewed(), forget_watch(), ForgetOnYes, plan_view(), Planned, Reviewed (+6 more)

### Community 8 - "mcp_source"
Cohesion: 0.10
Nodes (24): enter(), FILE_SECRET, machine(), no_output_carries_a_token_or_a_secret(), OTHER_TOKEN, TOKEN, YAML, CODEX_FIXTURE (+16 more)

### Community 9 - "el"
Cohesion: 0.12
Nodes (47): addProfiles(), formErrors(), hookSummary(), lastStep(), normalizeProfile(), probeSummary(), schedulerNote(), scheduleSummary() (+39 more)

### Community 10 - "revisao.js"
Cohesion: 0.10
Nodes (55): agentsWithChanges(), canAdopt(), changes(), closing(), conflicts(), countChanges(), describe(), isEmpty() (+47 more)

### Community 11 - "tests/update.rs"
Cohesion: 0.19
Nodes (33): agsync_copy(), ASSET, check_records_a_new_version_and_notifies_once(), corrupt_update_json_is_ignored_by_hook_and_doctor(), CURRENT, failed_notification_is_retried_by_the_next_check(), fake_scoop(), hook_ignores_a_recorded_version_that_is_not_newer() (+25 more)

### Community 12 - "super"
Cohesion: 0.08
Nodes (28): cli_args(), cli_only_when_no_env_var_is_passed_through(), Codex, CONFIG, entry_hash(), file_edit_keeps_the_rest_and_round_trips(), Headers, insert_map() (+20 more)

### Community 13 - "Claude"
Cohesion: 0.10
Nodes (8): Cache, Claude, InstalledPlugin, MarketplaceEntry, reads_one_entry_without_type_as_stdio(), reads_servers_and_skills_without_cli(), hash_value(), read_hash_ignores_defaults_and_extra_fields()

### Community 14 - "painel.js"
Cohesion: 0.07
Nodes (71): pill(), ago(), alerts(), appliedStamp(), clock(), counters(), describeCheck(), invalid() (+63 more)

### Community 15 - "deploy"
Cohesion: 0.05
Nodes (41): name, runs-on, steps, concurrency, cancel-in-progress, group, environment, if (+33 more)

### Community 16 - "agsync-core/src/apply.rs"
Cohesion: 0.11
Nodes (31): AfterClean, apply_agent(), apply_mcp(), apply_plugin(), apply_skill(), failed(), managed_plugins(), Event (+23 more)

### Community 17 - "steps"
Cohesion: 0.05
Nodes (40): run, defaults, name, runs-on, steps, strategy, BASE_REF, PATCHELF (+32 more)

### Community 18 - "Env"
Cohesion: 0.08
Nodes (15): antigravity_gets_mcps_skills_and_plugins(), config(), FIXTURE, gemini_dir(), last_call(), REF, SECRET, servers() (+7 more)

### Community 19 - "agent/opencode.rs"
Cohesion: 0.09
Nodes (20): json(), output(), run(), add_args(), config_dir(), cut_keeps_comments_and_other_entries(), entry_hash(), env_syntax_round_trips() (+12 more)

### Community 20 - "Dirs"
Cohesion: 0.11
Nodes (14): a_busy_lock_is_reported_not_run(), check(), check_in(), check_outcome(), last_success(), mark_success(), Outcome, Busy (+6 more)

### Community 21 - "manifest.rs"
Cohesion: 0.09
Nodes (23): check_paths_entry(), check_relative(), checks_skill_md_exists(), err(), every_git_field_rejects_options_and_credentials(), FULL, git_paths_become_one_skill_per_folder(), git_paths_checks_each_folder() (+15 more)

### Community 22 - "saude-segredos.js"
Cohesion: 0.11
Nodes (37): askBefore(), askReplace(), clearMessages(), content(), define, draw(), failure, fieldError() (+29 more)

### Community 23 - "agsync-core/src/report.rs"
Cohesion: 0.15
Nodes (17): Desired, skill_hash(), agent_targeting(), targets(), agents(), claude_config_dir_elsewhere_is_not_seen_by_opencode(), duplicate_items(), plan_plugins() (+9 more)

### Community 24 - "source.rs"
Cohesion: 0.14
Nodes (23): mcp_source(), McpSource, a_failing_build_keeps_its_exit_line_and_the_error_names_the_log(), build(), build_failure_leaves_checkout_unbuilt_and_names_log(), build_id(), build_ok_marks_and_logs(), BuildJob (+15 more)

### Community 25 - "rollback_reviewed.rs"
Cohesion: 0.23
Nodes (22): Untouched, a_reviewed_rollback_applies_the_previous_commit_and_records_it(), a_reviewed_rollback_is_refused_when_only_the_target_differs(), a_reviewed_rollback_is_refused_when_the_history_moved_after_the_review(), a_reviewed_rollback_whose_previous_commit_cannot_be_read_is_refused(), a_reviewed_rollback_without_a_previous_commit_is_refused_with_nothing_written(), an_applied_reviewed_rollback_serializes_with_the_applied_result_under_its_key(), codex_config() (+14 more)

### Community 26 - "src/legacy/windows.rs"
Cohesion: 0.09
Nodes (6): broadcast_environment_change(), command_line(), delete_user_var(), kill_trees(), process_ids(), system32()

### Community 27 - "json_config.rs"
Cohesion: 0.08
Nodes (19): Antigravity, entry_hash(), installed_plugin_needs_the_mark_of_the_same_spec(), MARK, reads_and_writes_mcp_config_without_cli(), to_spec(), URL_KEY, creates_a_missing_or_blank_file() (+11 more)

### Community 28 - "mock.js"
Cohesion: 0.10
Nodes (35): agents, appliedAt, apply(), asStatus, autostartSet(), checkNow(), commands, done (+27 more)

### Community 29 - "PluginSpec"
Cohesion: 0.11
Nodes (12): Codex, Marketplace, clone_url_expands_github_shorthand_only(), hash_is_stable_and_has_no_secret(), local_key(), local_marketplace_has_no_ref_in_description(), opencode_package_uses_git_plus_and_ref(), PluginSpec (+4 more)

### Community 30 - "src/report.rs"
Cohesion: 0.17
Nodes (21): status_view(), status_view_with(), AgentChanges, ChangeView, DiffView, StatusView, rollback_plan(), status() (+13 more)

### Community 31 - "FakeElement"
Cohesion: 0.13
Nodes (7): FakeElement, installDom(), checkAnswer, checked(), settle(), show(), times()

### Community 32 - "applog/tests.rs"
Cohesion: 0.14
Nodes (27): clean(), path(), a_clean_apply_is_one_info_line(), a_git_error_that_quotes_the_repo_url_does_not_leak_its_credential(), a_line_has_time_level_and_text(), a_missing_secrets_file_is_no_secrets(), a_secret_at_the_cut_is_masked_before_cutting_not_left_in_half(), a_secret_of_secrets_env_that_the_core_resolved_is_masked_under_any_name() (+19 more)

### Community 33 - "acl.rs"
Cohesion: 0.06
Nodes (10): is_private(), only_user(), only_user_allowed(), owner_only(), protected(), read_dacl(), restrict_dir(), token_user() (+2 more)

### Community 34 - "tests/check.rs"
Cohesion: 0.25
Nodes (17): a_changed_secret_is_news_at_the_same_commit_and_named_without_its_value(), a_changed_secret_is_shown_apart_from_drift_and_reapplied_without_conflict(), a_changed_secret_on_an_entry_edited_by_hand_stays_manual_drift(), a_lost_key_makes_every_item_with_a_secret_pending_and_apply_settles_it(), an_old_state_without_prints_is_no_news_until_the_next_apply(), busy_lock_makes_check_quiet_and_apply_wait(), check_records_news_once_and_apply_clears_it(), DB_YAML (+9 more)

### Community 35 - "tauri.conf.json"
Cohesion: 0.05
Nodes (39): app, security, windows, withGlobalTauri, cwd, script, cwd, script (+31 more)

### Community 36 - "startup/tests.rs"
Cohesion: 0.11
Nodes (23): desktop_entry_on(), desktop_turned_off(), entry(), is_on(), set(), gnome_turns_it_off_with_its_own_key(), kde_turns_it_off_with_hidden(), spaces_around_the_equal_sign_and_crlf_still_count() (+15 more)

### Community 37 - "secret/mod.rs"
Cohesion: 0.09
Nodes (28): a_command_masks_what_was_resolved_and_keeps_the_shell_code(), a_command_shows_shell_code_between_scheme_and_at_as_it_is(), a_command_still_masks_a_credential_of_a_url(), a_log_line_masks_a_password_with_shell_characters(), env_wins_over_file(), finds_refs(), lookup_remembers_every_value_it_hands_out_whichever_the_source(), MASK (+20 more)

### Community 38 - "Action"
Cohesion: 0.12
Nodes (12): a_failure_in_an_event_never_quotes_a_token(), TOKEN, Action, Add, Adopt, Conflict, Forget, Keep (+4 more)

### Community 39 - "tests/opencode.rs"
Cohesion: 0.13
Nodes (20): count(), config_text(), ENV_SECRET, FILE_SECRET, FIXTURE, opencode(), opencode_end_to_end(), real_files() (+12 more)

### Community 40 - "Key"
Cohesion: 0.23
Nodes (11): a_broken_key_file_is_replaced(), BLOCK, from_hex(), hex(), hmac_matches_rfc_4231_case_2(), hmac_sha256(), Key, key_is_created_once_private_and_reused() (+3 more)

### Community 41 - "invoke"
Cohesion: 0.12
Nodes (25): ./erro.js?banner, build(), counts, describeFailure(), dismiss(), failureKey(), install(), isNoise() (+17 more)

### Community 42 - "main.js"
Cohesion: 0.13
Nodes (28): withHidden(), restore(), announceScreen(), head(), learnConfigured(), load(), main, nav (+20 more)

### Community 43 - "toast.rs"
Cohesion: 0.17
Nodes (8): AUMID, escape(), real_toast(), TAG, Toast, toast_xml(), xml_escapes_text(), xml_escapes_title_and_quotes_and_is_well_formed()

### Community 44 - "agsync-desktop/src/main.rs"
Cohesion: 0.07
Nodes (44): info(), location(), app_exe(), ask_cli(), autostart(), autostart_set(), check_now(), cli() (+36 more)

### Community 45 - "link.rs"
Cohesion: 0.16
Nodes (28): cache_then_link_then_clear(), clear(), copy_dir(), copy_mode_is_a_full_copy(), copy_refuses_link_loop(), copy_refuses_link_outside(), ensure_cache(), forced_to_fail() (+20 more)

### Community 46 - "Cmd"
Cohesion: 0.06
Nodes (38): collect(), HEARD, line(), lines_reach_the_sink_in_order_with_their_stream(), err!, out!, set_sink(), Sink (+30 more)

### Community 47 - "key.rs"
Cohesion: 0.23
Nodes (13): a_timeout_gets_no_tls_or_auth_hint(), doctor(), Health, health_for(), hint(), hints_for_tls_and_auth(), print(), reinstall_schedule() (+5 more)

### Community 48 - "env"
Cohesion: 0.06
Nodes (30): env, name, runs-on, steps, concurrency, cancel-in-progress, group, GH_REPO (+22 more)

### Community 49 - "secret_reapply.rs"
Cohesion: 0.21
Nodes (8): enter(), fixes(), FROM_ENV, NEXT, row(), secrets_are_listed_and_set_and_no_value_reaches_the_window(), VALUE, YAML

### Community 50 - "TempDir"
Cohesion: 0.18
Nodes (20): desired(), git_items_use_checkout_and_sha(), held_sources_are_left_out(), linked_skill_with_trailing_slash_is_held(), mcp_with_missing_secret_is_held(), names(), remote_skill_with_missing_checkout_is_held_alone(), selects_by_profile_and_agent() (+12 more)

### Community 51 - "Status"
Cohesion: 0.11
Nodes (21): current_exe(), FileScheduler, current_frozen_path(), describe(), for_this_machine(), frozen_path(), frozen_path_keeps_existing_dirs_of_this_os_once(), install() (+13 more)

### Community 52 - "compose.rs"
Cohesion: 0.21
Nodes (20): command(), compose(), compose_yaml(), Composed, content_matches_the_ref_not_head(), excludes_only_that_origin(), imported_git_skill_clashing_with_mcp_source_is_dropped(), imported_local_paths_are_skipped() (+12 more)

### Community 53 - "install_scripts.rs"
Cohesion: 0.17
Nodes (12): Check, Fix, Schedule, Secret, Level, Info, Ok, Problem (+4 more)

### Community 54 - "check"
Cohesion: 0.09
Nodes (25): name, runs-on, steps, strategy, CHECK_JSONSCHEMA, jobs, check, manifests (+17 more)

### Community 55 - "shell/mod.rs"
Cohesion: 0.08
Nodes (32): appends_once_and_replaces_in_place(), BEGIN, END, has_block(), line_start(), removal_restores_the_rest_exactly(), split(), with_block() (+24 more)

### Community 56 - "bandeja.js"
Cohesion: 0.14
Nodes (30): content(), draw(), errorView(), ICONS, icons(), megabytes(), updateAsked(), updateDialog() (+22 more)

### Community 57 - "saude.js"
Cohesion: 0.13
Nodes (24): fixLabel(), fixOf(), levelOf(), LEVELS, reinstallSummary(), summary(), agoNode(), content() (+16 more)

### Community 58 - "promote"
Cohesion: 0.07
Nodes (26): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, promote, name (+18 more)

### Community 59 - "sync"
Cohesion: 0.07
Nodes (26): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, sync, name (+18 more)

### Community 60 - "src/legacy/linux.rs"
Cohesion: 0.20
Nodes (9): ExportLine, has_export(), is_export(), Linux, only_the_export_line_goes(), unit_dir(), units(), without_export() (+1 more)

### Community 61 - "retention.rs"
Cohesion: 0.27
Nodes (19): a_backups_failure_still_prunes_the_logs_and_is_reported(), a_file_and_a_folder_of_the_same_label_are_counted_apart(), a_folder_in_logs_named_like_a_build_log_is_kept(), a_name_that_is_not_utf8_is_kept(), a_read_only_backup_is_still_pruned(), builds_of_one_source_at_different_commits_share_a_label(), cache_folders_are_pruned_per_name(), dirs() (+11 more)

### Community 62 - "path_with"
Cohesion: 0.19
Nodes (23): path_with(), a_wrapper_next_to_agsync_in_the_same_folder_is_not_another_install(), agsync_in(), agsync_lines(), doctor(), make_executable(), one_agsync_in_path_adds_nothing(), one_folder_listed_twice_is_still_one_agsync() (+15 more)

### Community 63 - "report/view.rs"
Cohesion: 0.22
Nodes (17): Origins, a_build_escapes_bidi_in_its_repo_ref_and_origin(), a_build_escapes_every_bidi_character_of_its_commands(), a_build_escapes_invisible_and_line_breaking_characters_of_its_commands(), a_build_escapes_lookalike_and_blank_looking_characters_of_its_commands(), a_build_masks_a_credential_url_and_escapes_bidi_in_the_same_command(), a_build_never_shows_a_token_in_its_repo_commands_or_origin(), a_build_shows_bidi_and_control_characters_of_its_commands_escaped() (+9 more)

### Community 64 - "history/tests.rs"
Cohesion: 0.13
Nodes (14): init_plan(), first_apply(), write_first(), answer(), Confirm, confirm(), confirm_follows_the_fake_answer(), confirm_without_answer_names_the_yes_flag() (+6 more)

### Community 65 - "panel.rs"
Cohesion: 0.06
Nodes (61): embed(), main(), AgentView, detect_agents(), items(), ItemStatus, Changed, Manual (+53 more)

### Community 66 - "Report"
Cohesion: 0.36
Nodes (13): check_agents(), check_backups(), check_config_repo(), check_git(), check_items(), check_private(), check_remote(), check_schedule() (+5 more)

### Community 67 - "history.rs"
Cohesion: 0.16
Nodes (21): applied_items(), backup(), backups(), BackupView, check_line(), CheckLevel, Error, Info (+13 more)

### Community 68 - "deliver.rs"
Cohesion: 0.19
Nodes (17): an_entry_without_refs_has_no_prints(), codex_keeps_refs_only_in_its_native_spots(), env_only_secrets_are_never_printed(), env_refs_stay_for_expanding_agents_and_file_values_are_written(), ENV_VAR, KeepsRef, McpWant, missing_hint() (+9 more)

### Community 69 - "updates"
Cohesion: 0.09
Nodes (21): update-types, update-types, include, prefix, actions-minor-patch, cargo-minor-patch, npm-minor-patch, update-types (+13 more)

### Community 70 - "steps"
Cohesion: 0.09
Nodes (21): name, runs-on, steps, BASE_SHA, HEAD_SHA, PR_TITLE, jobs, check (+13 more)

### Community 71 - "fake_bin"
Cohesion: 0.15
Nodes (16): apply_uses_private_modes_symlinks_and_sh(), codex_env(), dirs_of(), hook_runs_in_real_interactive_bash_zsh_and_fish(), mode(), notification_daemon_running(), notify_send_shows_a_real_notification(), source_repo() (+8 more)

### Community 72 - "sources.rs"
Cohesion: 0.23
Nodes (11): arg0(), built(), checkout(), ENV_SECRET, FILE_SECRET, git_skill_paths_share_one_source(), git_sources_secrets_cleanup_and_doctor(), PROBE_JS (+3 more)

### Community 73 - "host/wsl.rs"
Cohesion: 0.24
Nodes (9): detects_wsl_from_release_or_variable(), doctor_says_wsl_uses_the_linux_home(), is_wsl(), mount_root(), never_notifies(), reads_the_automount_root(), windows_drives_are_foreign(), Wsl (+1 more)

### Community 74 - "cron.rs"
Cohesion: 0.25
Nodes (16): comment(), cron_line(), every(), exec_line(), line_only_runs_the_script(), long_path(), marked(), read_table() (+8 more)

### Community 75 - "ReviewedBuild"
Cohesion: 0.17
Nodes (13): ensure_reviewed(), Applied, ReviewedBuild, apply_lines(), Level, Error, Info, record() (+5 more)

### Community 76 - "task.rs"
Cohesion: 0.21
Nodes (13): check_args(), conhost(), escape(), schtasks(), system32(), tag(), task_xml(), TaskScheduler (+5 more)

### Community 77 - "fake_agents.rs"
Cohesion: 0.21
Nodes (18): assert_first_apply(), calls(), codex_add_plain(), codex_and_hermes_against_fake_clis(), CODEX_FIXTURE, codex_servers(), codex_text(), ENV_REF (+10 more)

### Community 78 - "systemd.rs"
Cohesion: 0.23
Nodes (11): exec_line(), frozen_path_note(), long_path_with_spaces_and_parentheses_is_one_quoted_word(), quote(), service_runs_check_with_frozen_path(), service_text(), status_compares_exec_start(), systemctl() (+3 more)

### Community 79 - "applog.rs"
Cohesion: 0.15
Nodes (14): Admit, Drop, Log, core_line(), error(), Limiter, MAX_BYTES, MAX_LINE (+6 more)

### Community 80 - "package.json"
Cohesion: 0.12
Nodes (17): devDependencies, @fontsource/ibm-plex-mono@^5.3.0, @fontsource/ibm-plex-sans@^5.3.0, @fontsource/space-grotesk@^5.3.0, vite@^8.4.1, name, private, scripts (+9 more)

### Community 81 - "fake_agent.rs"
Cohesion: 0.23
Nodes (17): agy(), catalog(), clone(), codex(), codex_entry(), codex_plugin(), env_dir(), hermes() (+9 more)

### Community 82 - "test-installed-cli.ps1"
Cohesion: 0.22
Nodes (15): Check(), Check-NoWindow(), Invoke-Agsync(), Restore-Env(), Set-EnvVar(), Set-Sandbox(), Test-Hook(), Test-RealScheduler() (+7 more)

### Community 83 - "Adapter"
Cohesion: 0.06
Nodes (19): Adapter, AGENTS, boxed(), Detect, is_proxy(), leftovers(), NAME, only_a_stdio_entry_running_1mcp_is_the_proxy() (+11 more)

### Community 84 - "FakeElement"
Cohesion: 0.21
Nodes (17): file_path(), file_values(), file_values_are_those_of_secrets_env_and_of_the_environment_for_its_names(), applied(), dirs(), nothing_set_and_nothing_applied_is_an_empty_table(), references(), Row (+9 more)

### Community 85 - "Watched"
Cohesion: 0.18
Nodes (7): mcp_spec(), needed_builds(), Resolved, SkillSource, Watched, still_at_sha(), Watch

### Community 86 - "import_cache.rs"
Cohesion: 0.28
Nodes (17): read_remote(), age(), corrupt_entry_is_a_miss(), entry(), evict(), evicts_only_old_entries(), hit_marks_use_at_most_once_a_day(), load() (+9 more)

### Community 87 - "checklog.rs"
Cohesion: 0.16
Nodes (32): a_crlf_log_gives_the_time_of_the_last_event(), a_date_past_the_year_9999_has_no_text(), a_failed_check_with_a_multi_line_error_still_gives_its_time(), a_line_of_the_check_log_never_holds_a_secret(), a_line_with_a_malformed_time_is_not_an_event(), a_log_with_only_an_error_through_write_gives_a_time(), a_multi_line_error_in_the_current_log_wins_over_the_rotated_one(), a_single_error_line_gives_its_time() (+24 more)

### Community 88 - "attributes"
Cohesion: 0.13
Nodes (14): description, label, options, placeholder, render, body, attributes, id (+6 more)

### Community 89 - "with"
Cohesion: 0.12
Nodes (17): with, body_path, cache, cache-dependency-path, fail_on_unmatched_files, fetch-depth, fetch-tags, files (+9 more)

### Community 90 - "init_golden.rs"
Cohesion: 0.21
Nodes (16): ASKED_OUT, init_questions_output_is_stable(), init_silent_update_output_is_stable(), init_unreachable_repo_output_is_stable(), init_without_a_tty_output_is_stable(), init_without_answers_output_is_stable(), names(), NO_ANSWER_ERR (+8 more)

### Community 91 - "doctor.rs"
Cohesion: 0.27
Nodes (4): Lock, open(), second_taker_is_refused_until_release(), take_within()

### Community 92 - "secret/file.rs"
Cohesion: 0.19
Nodes (16): restrict(), create_private(), file_is_private_and_round_trips(), is_private(), list(), names(), private_dir(), private_dir_covers_files_copied_in() (+8 more)

### Community 93 - "tests/init.rs"
Cohesion: 0.22
Nodes (12): codex_env(), init_applies_without_asking_when_agsync_yaml_sets_silent_update(), init_silent_update_applies_without_a_tty(), init_silent_update_reports_failures_and_keeps_state_consistent(), init_silent_update_with_nothing_pending_ends_normally(), init_with_profiles_asks_only_for_the_url(), init_with_url_asks_only_for_profiles_and_keeps_the_ref(), init_without_a_tty_skips_the_first_apply() (+4 more)

### Community 94 - "reapply.rs"
Cohesion: 0.30
Nodes (11): changed_secrets(), items(), keep_only(), Outcome, Applied, Declined, plan(), Planned (+3 more)

### Community 95 - "doctor_saude.rs"
Cohesion: 0.25
Nodes (8): a_no_keeps_the_old_value_pending_and_a_yes_rewrites_only_the_users(), Answer, answer(), codex_config(), enter(), NEW, OLD, YAML

### Community 96 - "apply_golden.rs"
Cohesion: 0.18
Nodes (13): apply(), apply_output_is_stable(), BROKEN, BROKEN_MCP, BUILT, CLEANED, CODEX_FIXTURE, FIRST (+5 more)

### Community 97 - "tests/legacy/linux.rs"
Cohesion: 0.22
Nodes (7): active(), APM_HINT, BASHRC, Fake, systemctl(), Units, vars()

### Community 98 - "tests/opencode.rs"
Cohesion: 0.15
Nodes (12): CONFIG, entry_hash(), Hermes, home_dir(), legacy_hermes_folder_is_only_flagged_on_windows(), legacy_home(), native(), reads_one_entry() (+4 more)

### Community 99 - "selected"
Cohesion: 0.30
Nodes (4): Merge, Remotes<'a>, Import, is_local_marketplace()

### Community 100 - "Action"
Cohesion: 0.18
Nodes (17): decide(), drift_on_an_entry_still_as_written_is_a_secret_change(), entry_gone_from_yaml_is_removed(), key_and_written_hash_are_compared_separately(), manual_drift_is_overwritten(), manual_entries_outside_state_are_never_touched(), name_clash_with_manual_entry_is_conflict_unless_adopt(), new_entry_is_added() (+9 more)

### Community 101 - "version"
Cohesion: 0.40
Nodes (5): version, version, name, outputs, runs-on

### Community 102 - "test-windows-installer.ps1"
Cohesion: 0.43
Nodes (13): Check(), Get-MachinePath(), Get-RawPath(), Get-UserPath(), Set-NewPath(), Test-AgsyncOnPath(), Test-Data(), Test-HasEntry() (+5 more)

### Community 103 - "toast.rs"
Cohesion: 0.35
Nodes (10): a_secret_nobody_uses_is_only_saved(), a_user_edited_by_hand_is_left_for_apply(), codex_config(), NEW, OLD, set(), setup(), without_a_tty_it_names_the_users_and_leaves_the_pending_news() (+2 more)

### Community 104 - "cleanup.rs"
Cohesion: 0.35
Nodes (11): clean_caches(), clean(), clean_removes_stale_dirs_and_empty_names(), pair(), remove(), rule_keeps_only_pairs_in_state(), stale(), tracked() (+3 more)

### Community 105 - "app_update/tests.rs"
Cohesion: 0.12
Nodes (27): download(), Downloaded, signature_refused(), a_latest_json_that_is_not_json_is_refused_without_downloading(), a_latest_json_with_no_newer_version_says_so(), a_latest_json_without_this_platform_is_refused(), a_missing_app_file_fails_the_download_and_says_nothing_was_replaced(), a_release_without_latest_json_says_so() (+19 more)

### Community 106 - "jobs"
Cohesion: 0.11
Nodes (18): name, needs, uses, concurrency, cancel-in-progress, group, env, GIT_CLIFF_VERSION (+10 more)

### Community 107 - "include"
Cohesion: 0.15
Nodes (13): name, needs, runs-on, strategy, asset, binary, bundles, cli (+5 more)

### Community 108 - "env"
Cohesion: 0.22
Nodes (20): steps, steps, CHECK_JSONSCHEMA, PATCHELF, TAURI_SIGNING_PRIVATE_KEY, TAURI_SIGNING_PRIVATE_KEY_PASSWORD, WINGET_TOKEN, steps (+12 more)

### Community 109 - "Manifest"
Cohesion: 0.36
Nodes (6): names(), check_agents(), check_git_url(), check_name(), check_ref(), Manifest

### Community 110 - "schedule/mod.rs"
Cohesion: 0.58
Nodes (8): is_link(), link(), refused_symlink_falls_back_to_copy(), refused_symlink_falls_back_to_junction_then_copy(), set_failing(), setup(), skill_repo(), skill_text()

### Community 111 - "body"
Cohesion: 0.17
Nodes (11): description, label, body, attributes, id, type, validations, description (+3 more)

### Community 112 - "test-merge-pr.sh"
Cohesion: 0.20
Nodes (11): expect(), expect_log(), GH_CALLS, GH_MERGE_STATE, GH_PR_STATE, GH_REPLIES, GH_TOKEN, MERGE_PR_ATTEMPTS (+3 more)

### Community 113 - "mcp.rs"
Cohesion: 0.05
Nodes (21): Context, ApmDir, leftover(), describe_hides_values(), json_matches_claude_shape(), keys(), YAML, default_config() (+13 more)

### Community 114 - "redact"
Cohesion: 0.31
Nodes (8): redact(), redact_comes_before_any_cut_so_nothing_is_left_at_the_cut(), redact_leaves_short_resolved_values_alone_but_masks_a_short_file_value(), redact_masks_the_userinfo_of_a_url(), redact_masks_what_was_resolved_from_the_file_and_from_the_environment(), redact_takes_the_longest_value_first(), redact_with(), resolve()

### Community 115 - "skills.rs"
Cohesion: 0.26
Nodes (9): active_names(), entries(), lists_copies_and_foreign_links_but_not_agsync_links(), print(), skill_dirs(), profile_selection(), selected(), diff_view() (+1 more)

### Community 116 - "Chamoouske.agsync.installer.yaml"
Cohesion: 0.18
Nodes (10): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerType, ManifestType, ManifestVersion (+2 more)

### Community 117 - "linux_schedule_chain.rs"
Cohesion: 0.35
Nodes (9): Cleanup, cron_has(), long_dirs(), probe(), read_crontab(), restore_crontab(), set_path(), systemd_then_cron_then_nothing() (+1 more)

### Community 118 - "tests/legacy/windows.rs"
Cohesion: 0.29
Nodes (9): APM_HINT, create_task(), escape(), Fake, pings(), powershell(), schtasks(), user_var() (+1 more)

### Community 119 - "stale.rs"
Cohesion: 0.21
Nodes (16): SkillSrc, a_changed_value_names_the_secret_and_the_items(), a_secret_removed_from_the_file_is_no_news(), an_old_state_without_prints_is_no_news(), file(), key(), stale(), state_with() (+8 more)

### Community 120 - "desktop"
Cohesion: 0.20
Nodes (10): run, defaults, name, needs, runs-on, strategy, desktop, shell (+2 more)

### Community 121 - "winget"
Cohesion: 0.20
Nodes (12): GH_TOKEN, VERSION, winget, env, env, env, env, environment (+4 more)

### Community 122 - "git"
Cohesion: 0.10
Nodes (41): claude_missing(), git(), end_to_end_with_real_claude(), ENV_SECRET, FILE_SECRET, HELLO, SECRET, yaml() (+33 more)

### Community 123 - "tests/hook.rs"
Cohesion: 0.43
Nodes (6): hook_prints_pending_and_starts_an_overdue_check(), median(), median_extra_millis(), run_millis(), setup(), wait_for()

### Community 124 - "prompt_golden.rs"
Cohesion: 0.25
Nodes (8): APPLY_NO_TTY, APPLY_YES, confirmation_output_is_stable(), HOOK_NO_TTY, PLAN, run(), setup(), UNINSTALL_NO_TTY

### Community 125 - "publish"
Cohesion: 0.25
Nodes (8): publish, permissions, contents, if, name, needs, permissions, runs-on

### Community 126 - "test-manifests.sh"
Cohesion: 0.32
Nodes (6): AGSYNC_PACKAGING_DIR, AGSYNC_RELEASE_BASE_URL, expect(), reset(), test-manifests.sh script, update-manifests.sh script

### Community 127 - "src/init.rs"
Cohesion: 0.19
Nodes (13): FirstApply, Applied, Failed, NoTty, Unreachable, first_apply(), init(), print_access() (+5 more)

### Community 128 - "merge-pr.sh"
Cohesion: 0.52
Nodes (6): fail(), finish_merged_or_auto(), log_state(), pr_field(), run_merge(), merge-pr.sh script

### Community 130 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 131 - "test-patchelf-keep-sidecar.sh"
Cohesion: 0.47
Nodes (5): CALLS, check(), REAL_PATCHELF, test-patchelf-keep-sidecar.sh script, via_parent()

### Community 132 - "Confirm"
Cohesion: 0.12
Nodes (13): print_event(), reapply_users(), secret_list(), secret_set(), main(), an_empty_answer_is_yes_when_yes_is_the_default(), ask(), from_flag() (+5 more)

### Community 133 - "Notifier"
Cohesion: 0.14
Nodes (9): detect(), Host, Native, FileNotifier, for_this_machine(), Notifier, system(), TerminalOnly (+1 more)

### Community 134 - "test-user-path.ps1"
Cohesion: 0.70
Nodes (4): Expect(), Get-TestPath(), Invoke-UserPath(), Set-TestPath()

### Community 135 - "check-manifests.sh"
Cohesion: 0.83
Nodes (3): fail(), field(), check-manifests.sh script

### Community 136 - "test-check-bundles.sh"
Cohesion: 0.83
Nodes (3): expect(), make_bundles(), test-check-bundles.sh script

### Community 137 - "test-deb-prerm.sh"
Cohesion: 0.83
Nodes (3): check(), run(), test-deb-prerm.sh script

### Community 138 - "notices_golden.rs"
Cohesion: 0.39
Nodes (7): hook_prints_pending_and_new_version(), lines(), notices_serialize_to_json(), other_commands_warn_first(), PENDING, setup(), UPDATE

### Community 145 - "legacy.rs"
Cohesion: 0.29
Nodes (11): backup_dir(), CODEX, HERMES, init_with_tdd(), migrate_legacy_backs_up_and_removes_the_old_setup(), OPENCODE, plant_agents(), plant_home() (+3 more)

### Community 161 - "agsync-core"
Cohesion: 0.67
Nodes (3): agsync, agsync-core, agsync-desktop

### Community 162 - "src/uninstall.rs"
Cohesion: 0.42
Nodes (8): delete_local_state(), print_plan(), purge_dir(), purge_keeps_the_folder_of_the_binary(), remove_agent(), remove_entries(), step(), uninstall()

### Community 163 - "install_scripts.rs"
Cohesion: 0.11
Nodes (24): ASSET, install(), install_ps1_downloads_checks_installs_and_extends_the_user_path(), install_sh(), install_sh_downloads_checks_installs_and_extends_the_path(), NEXT, PathVar, powershell() (+16 more)

### Community 164 - "report_golden.rs"
Cohesion: 0.31
Nodes (7): CODEX_FIXTURE, DIFF, normalize(), setup(), source(), STATUS, status_and_diff_output_is_stable()

### Community 166 - "manifests"
Cohesion: 0.25
Nodes (8): manifests, environment, if, name, needs, permissions, runs-on, pull-requests

### Community 167 - "find"
Cohesion: 0.39
Nodes (11): current(), candidates(), extensions(), find(), find_all(), finds_git_and_not_nonsense(), foreign(), identity() (+3 more)

### Community 168 - "src/apply.rs"
Cohesion: 0.31
Nodes (8): InitPlan, Ready, Skipped, apply(), finish(), init_apply(), print_note(), write()

### Community 170 - "test-check-release-ref.sh"
Cohesion: 0.83
Nodes (3): expect(), expect_output(), test-check-release-ref.sh script

### Community 171 - "init_probe.rs"
Cohesion: 0.35
Nodes (9): a_reachable_repo_with_a_valid_yaml_says_its_commit_and_profiles(), a_repo_without_yaml_is_invalid_not_unreachable(), a_yaml_that_does_not_validate_is_said_with_its_error(), an_unreachable_repo_gives_the_git_output_without_the_token(), dirs(), machine(), repo(), saving_needs_a_url_and_valid_profiles() (+1 more)

### Community 172 - "secret_set.rs"
Cohesion: 0.38
Nodes (5): DOCTOR, doctor_output_is_stable(), normalize(), setup(), YAML

### Community 173 - "Leftover"
Cohesion: 0.25
Nodes (9): Leftover, manual_commands(), migrate_legacy(), print_commands(), print_found(), System, system(), TEST_NAME_VAR (+1 more)

### Community 174 - "var_name"
Cohesion: 0.40
Nodes (3): var_name(), user_var(), Windows

### Community 175 - "src/hook.rs"
Cohesion: 0.31
Nodes (6): detach(), check_overdue(), hook(), modified(), older_than(), start_check()

### Community 177 - "Machine"
Cohesion: 0.17
Nodes (13): Access, Reachable, Unreachable, check_access(), Probe, probe(), unreachable(), Yaml (+5 more)

### Community 178 - "redaction.rs"
Cohesion: 0.29
Nodes (3): enter(), No, run_returns_each_step_as_data()

### Community 180 - "on"
Cohesion: 0.40
Nodes (5): on, push, workflow_dispatch, branches, paths-ignore

### Community 181 - "Mcp"
Cohesion: 0.50
Nodes (3): unlisted_secret(), Mcp, Source

### Community 186 - "tests/rollback.rs"
Cohesion: 0.13
Nodes (23): fake_bin(), enter(), the_assistant_schedules_the_cli_and_hooks_only_the_marked_shells(), a_clean_apply_after_partial_ones_keeps_the_last_clean_commit_as_previous(), a_first_ever_partial_apply_leaves_nothing_to_roll_back(), args(), broken_yaml(), checkouts() (+15 more)

### Community 187 - "test-check-master-pr.sh"
Cohesion: 0.70
Nodes (4): expect(), expect_output(), expect_raw(), test-check-master-pr.sh script

### Community 188 - "test-updater-manifest.sh"
Cohesion: 0.90
Nodes (4): check(), expect(), field(), test-updater-manifest.sh script

### Community 192 - "write_atomic"
Cohesion: 0.16
Nodes (9): copy(), two_files_with_the_same_label_keep_two_backups(), COUNTER, creates_and_replaces(), failed_rename_keeps_destination_contents_and_reports_target(), failed_rename_leaves_no_tmp(), write_atomic(), write_then_rename() (+1 more)

### Community 193 - "command"
Cohesion: 0.21
Nodes (10): graphical(), needs_a_display(), NotifySend, var(), command(), echo_and_exit(), every_spawn_in_core_goes_through_command(), has_console_window() (+2 more)

### Community 194 - "schedule.rs"
Cohesion: 0.53
Nodes (3): Guard, real_task_is_created_checked_and_deleted(), unique_name()

## Knowledge Gaps
- **126 isolated node(s):** `agsync`, `Skipped`, `Ready`, `BuildStarted`, `BuildDone` (+121 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 959 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **28 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Env` connect `Env` to `mcp_source`, `notices_golden.rs`, `tests/update.rs`, `legacy.rs`, `rollback_reviewed.rs`, `tests/check.rs`, `install_scripts.rs`, `report_golden.rs`, `tests/opencode.rs`, `init_probe.rs`, `secret_set.rs`, `secret_reapply.rs`, `TempDir`, `redaction.rs`, `install_scripts.rs`, `tests/rollback.rs`, `path_with`, `schedule.rs`, `fake_bin`, `sources.rs`, `fake_agents.rs`, `init_golden.rs`, `tests/init.rs`, `doctor_saude.rs`, `apply_golden.rs`, `tests/legacy/linux.rs`, `toast.rs`, `schedule/mod.rs`, `linux_schedule_chain.rs`, `tests/legacy/windows.rs`, `git`, `tests/hook.rs`, `prompt_golden.rs`?**
  _High betweenness centrality (0.076) - this node is a cross-community bridge._
- **Are the 74 inferred relationships involving `git()` (e.g. with `setup()` and `setup()`) actually correct?**
  _`git()` has 74 INFERRED edges - model-reasoned connections that need verification._
- **What connects `agsync`, `Skipped`, `Ready` to the rest of the system?**
  _126 weakly-connected nodes found - possible missing edges._
- **Should `systray.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11553030303030302 - nodes in this community are weakly interconnected._
- **Why does `Dirs` connect `Dirs` to `systray.rs`, `tray/tests.rs`, `source.rs`, `agsync-core/src/init.rs`, `self_update.rs`, `apply/tests.rs`, `agsync-core/src/rollback.rs`, `Confirm`, `agsync-core/src/apply.rs`, `agsync-core/src/report.rs`, `applog/tests.rs`, `src/uninstall.rs`, `src/apply.rs`, `init_probe.rs`, `agsync-desktop/src/main.rs`, `Leftover`, `key.rs`, `src/hook.rs`, `Machine`, `secret_reapply.rs`, `Status`, `shell/mod.rs`, `retention.rs`, `panel.rs`, `Report`, `history.rs`, `ReviewedBuild`, `applog.rs`, `FakeElement`, `Watched`, `checklog.rs`, `doctor.rs`, `reapply.rs`, `doctor_saude.rs`, `cleanup.rs`, `mcp.rs`, `skills.rs`, `src/init.rs`?**
  _High betweenness centrality (0.061) - this node is a cross-community bridge._
- **Are the 55 inferred relationships involving `path_with()` (e.g. with `setup()` and `setup()`) actually correct?**
  _`path_with()` has 55 INFERRED edges - model-reasoned connections that need verification._
- **Should `tray/tests.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09789288849868305 - nodes in this community are weakly interconnected._