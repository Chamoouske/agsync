# Graph Report - per-115-mask-shell  (2026-12-09)

## Corpus Check
- 257 files · ~184,530 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 14 file(s) not represented in the graph (top: (none) 7, .toml 2, .manifest 1)

## Summary
- 3827 nodes · 9698 edges · 194 communities (164 shown, 30 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 723 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `9ba53840`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- git.rs
- tray/tests.rs
- tests/update.rs
- doctor.rs
- agsync-core/src/init.rs
- self_update.rs
- apply/tests.rs
- agsync-core/src/rollback.rs
- systray.rs
- primeiro-uso.js
- revisao.js
- sources.rs
- codex.rs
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
- json_config.rs
- rollback_reviewed.rs
- src/legacy/windows.rs
- agent/antigravity.rs
- mock.js
- PluginSpec
- src/report.rs
- snapshot_cache.rs
- applog/tests.rs
- tests/check.rs
- tauri.conf.json
- tests/antigravity.rs
- secret/mod.rs
- historico.js
- tests/opencode.rs
- link.rs
- invoke
- main.js
- Leftover
- agsync-desktop/src/main.rs
- hermes.rs
- Cmd
- fake_bin
- env
- path
- TempDir
- schedule/mod.rs
- compose.rs
- source.rs
- check
- shell/mod.rs
- bandeja.js
- el
- promote
- sync
- src/legacy/linux.rs
- secret_reapply.rs
- path_with
- report/view.rs
- state.rs
- panel.rs
- resolved.rs
- pending.rs
- deliver.rs
- updates
- steps
- linux_real.rs
- src/check.rs
- Bash
- cron.rs
- src/update.rs
- task.rs
- fake_agents.rs
- systemd.rs
- applog.rs
- package.json
- fake_agent.rs
- test-installed-cli.ps1
- Adapter
- secret/view.rs
- command
- import_cache.rs
- checklog.rs
- attributes
- with
- init_golden.rs
- hint
- secret/file.rs
- tests/init.rs
- reapply.rs
- read_dacl
- apply_golden.rs
- tests/legacy/linux.rs
- doctor_saude.rs
- Import
- plan.rs
- version
- test-windows-installer.ps1
- Scheduler
- cleanup.rs
- app_update/tests.rs
- jobs
- include
- env
- Manifest
- stale.rs
- body
- test-merge-pr.sh
- tray.rs
- McpSpec
- Action
- Chamoouske.agsync.installer.yaml
- linux_schedule_chain.rs
- tests/legacy/windows.rs
- src/hook.rs
- desktop
- winget
- git
- host/wsl.rs
- prompt_golden.rs
- publish
- test-manifests.sh
- src/init.rs
- merge-pr.sh
- plugin.rs
- contact_links
- test-patchelf-keep-sidecar.sh
- src/prompt.rs
- pathbuf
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
- link_fallback.rs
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
- toast.rs
- skills.rs
- report_golden.rs
- home
- manifests
- find
- Confirm
- selected
- test-check-release-ref.sh
- init_probe.rs
- Machine
- Mcp
- Context
- command
- json
- Task
- tests/hook.rs
- check-release-ref.sh
- on
- tmp.rs
- apm.rs
- block.rs
- ref_node_assert
- var_name
- rollback_golden.rs
- test-check-master-pr.sh
- test-updater-manifest.sh
- notify_send.rs
- check-master-pr.sh
- updater-manifest.sh
- schedule.rs
- .text

## God Nodes (most connected - your core abstractions)
1. `Env` - 180 edges
2. `git()` - 123 edges
3. `Dirs` - 107 edges
4. `el()` - 104 edges
5. `path_with()` - 92 edges
6. `fake_bin()` - 71 edges
7. `McpSpec` - 59 edges
8. `TempDir` - 50 edges
9. `Manifest` - 44 edges
10. `Confirm` - 42 edges

## Surprising Connections (you probably didn't know these)
- `unreadable_imports_fail_with_origin()` --references--> `fail`  [INFERRED]
  crates/agsync-core/src/compose.rs → .github/workflows/docs.yml
- `substitute()` --references--> `value`  [INFERRED]
  crates/agsync-core/src/secret/mod.rs → .github/ISSUE_TEMPLATE/bug.yml
- `saving_needs_a_url_and_valid_profiles()` --calls--> `save_new()`  [INFERRED]
  tests/init_probe.rs → crates/agsync-core/src/init.rs
- `saving_writes_a_new_machine_and_never_overwrites_one()` --calls--> `save_new()`  [INFERRED]
  tests/init_probe.rs → crates/agsync-core/src/init.rs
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

## Communities (194 total, 30 thin omitted)

### Community 0 - "git.rs"
Cohesion: 0.14
Nodes (30): git_repo(), a_network_timeout_says_the_remote_did_not_answer(), cached_snapshot_survives_close(), checkout(), clone_fallback_checks_head(), clone_ref(), fetch_sha(), git() (+22 more)

### Community 1 - "tray/tests.rs"
Cohesion: 0.15
Nodes (47): load(), a_broken_machine_toml_is_a_problem(), a_corrupt_pending_json_is_ignored(), a_corrupt_update_json_does_not_hide_pending_changes(), a_corrupt_update_json_is_no_news(), a_deb_install_never_updates_itself_and_keeps_the_installer_flag(), a_machine_with_nothing_found_is_up_to_date(), a_machine_without_machine_toml_is_offered_the_setup() (+39 more)

### Community 2 - "tests/update.rs"
Cohesion: 0.19
Nodes (33): agsync_copy(), ASSET, check_records_a_new_version_and_notifies_once(), corrupt_update_json_is_ignored_by_hook_and_doctor(), CURRENT, failed_notification_is_retried_by_the_next_check(), fake_scoop(), hook_ignores_a_recorded_version_that_is_not_newer() (+25 more)

### Community 3 - "doctor.rs"
Cohesion: 0.22
Nodes (22): check_agents(), check_backups(), check_config_repo(), check_git(), check_items(), check_private(), check_remote(), check_schedule() (+14 more)

### Community 4 - "agsync-core/src/init.rs"
Cohesion: 0.13
Nodes (26): init_confirm(), init_plan(), InitPlan, Ready, Skipped, silent_update_never_skips_confirming_an_imported_build(), check_access(), first_apply() (+18 more)

### Community 5 - "self_update.rs"
Cohesion: 0.09
Nodes (41): ELSEWHERE, from_scoop(), from_winget(), none_or_one_is_no_warning(), off_windows_no_windows_package_manager_is_named(), paths(), removal(), SCOOP (+33 more)

### Community 6 - "apply/tests.rs"
Cohesion: 0.06
Nodes (60): a_build_that_moved_since_the_review_is_refused_naming_it(), a_build_the_review_never_showed_is_refused_naming_it(), a_build_whose_commands_changed_at_the_same_sha_is_refused_naming_it(), a_changed_secret_is_reapplied_and_the_written_print_follows_it(), a_changed_secret_on_a_hand_edited_entry_is_still_manual_drift(), a_first_ever_partial_apply_records_no_commit(), a_hand_edit_that_only_touches_the_secret_value_is_manual_drift(), a_held_skill_is_not_removed_and_stays_tracked() (+52 more)

### Community 7 - "agsync-core/src/rollback.rs"
Cohesion: 0.16
Nodes (15): ensure_reviewed(), ReviewedBuild, a_rollback_runs_only_between_the_commits_the_user_reviewed(), ensure_reviewed(), forget_watch(), ForgetOnYes, plan_view(), Planned (+7 more)

### Community 8 - "systray.rs"
Cohesion: 0.10
Nodes (22): error(), main(), panel(), EVERY, image(), install(), menu(), on_item() (+14 more)

### Community 9 - "primeiro-uso.js"
Cohesion: 0.11
Nodes (43): addProfiles(), formErrors(), hookSummary(), lastStep(), normalizeProfile(), probeSummary(), schedulerNote(), scheduleSummary() (+35 more)

### Community 10 - "revisao.js"
Cohesion: 0.10
Nodes (55): agentsWithChanges(), canAdopt(), changes(), closing(), conflicts(), countChanges(), describe(), isEmpty() (+47 more)

### Community 11 - "sources.rs"
Cohesion: 0.23
Nodes (11): arg0(), built(), checkout(), ENV_SECRET, FILE_SECRET, git_skill_paths_share_one_source(), git_sources_secrets_cleanup_and_doctor(), PROBE_JS (+3 more)

### Community 12 - "codex.rs"
Cohesion: 0.11
Nodes (20): cli_args(), cli_only_when_no_env_var_is_passed_through(), Codex, CONFIG, entry_hash(), file_edit_keeps_the_rest_and_round_trips(), Headers, insert_map() (+12 more)

### Community 13 - "Claude"
Cohesion: 0.10
Nodes (8): Cache, Claude, InstalledPlugin, MarketplaceEntry, reads_one_entry_without_type_as_stdio(), reads_servers_and_skills_without_cli(), hash_value(), read_hash_ignores_defaults_and_extra_fields()

### Community 14 - "painel.js"
Cohesion: 0.13
Nodes (38): ago(), alerts(), clock(), counters(), describeCheck(), invalid(), ITEM_STATUS, itemStatus() (+30 more)

### Community 15 - "deploy"
Cohesion: 0.05
Nodes (41): name, runs-on, steps, concurrency, cancel-in-progress, group, environment, if (+33 more)

### Community 16 - "agsync-core/src/apply.rs"
Cohesion: 0.15
Nodes (29): AfterClean, apply_agent(), apply_mcp(), apply_plugin(), apply_skill(), failed(), managed_plugins(), Event (+21 more)

### Community 17 - "steps"
Cohesion: 0.05
Nodes (40): run, defaults, name, runs-on, steps, strategy, BASE_REF, PATCHELF (+32 more)

### Community 18 - "Env"
Cohesion: 0.07
Nodes (23): Env, backup_dir(), CODEX, HERMES, init_with_tdd(), migrate_legacy_backs_up_and_removes_the_old_setup(), OPENCODE, plant_agents() (+15 more)

### Community 19 - "agent/opencode.rs"
Cohesion: 0.10
Nodes (21): run(), add_args(), config_dir(), cut_keeps_comments_and_other_entries(), entry_hash(), env_syntax_round_trips(), FILES, from_native() (+13 more)

### Community 20 - "Dirs"
Cohesion: 0.09
Nodes (13): Lock, open(), second_taker_is_refused_until_release(), take_within(), Dirs, delete_local_state(), print_plan(), purge_dir() (+5 more)

### Community 21 - "manifest.rs"
Cohesion: 0.10
Nodes (22): check_paths_entry(), check_relative(), checks_skill_md_exists(), err(), every_git_field_rejects_options_and_credentials(), FULL, git_paths_become_one_skill_per_folder(), git_paths_checks_each_folder() (+14 more)

### Community 22 - "saude-segredos.js"
Cohesion: 0.11
Nodes (36): askBefore(), askReplace(), clearMessages(), content(), define, draw(), failure, fieldError() (+28 more)

### Community 23 - "agsync-core/src/report.rs"
Cohesion: 0.11
Nodes (21): agent_targeting(), targets(), agents(), claude_config_dir_elsewhere_is_not_seen_by_opencode(), diff_view(), duplicate_items(), Inputs, needed_builds() (+13 more)

### Community 24 - "json_config.rs"
Cohesion: 0.20
Nodes (12): creates_a_missing_or_blank_file(), entries_round_trip_with_the_url_key(), entry(), entry_hash(), FIXTURE, input(), JsonConfig, parse() (+4 more)

### Community 25 - "rollback_reviewed.rs"
Cohesion: 0.23
Nodes (22): Untouched, a_reviewed_rollback_applies_the_previous_commit_and_records_it(), a_reviewed_rollback_is_refused_when_only_the_target_differs(), a_reviewed_rollback_is_refused_when_the_history_moved_after_the_review(), a_reviewed_rollback_whose_previous_commit_cannot_be_read_is_refused(), a_reviewed_rollback_without_a_previous_commit_is_refused_with_nothing_written(), an_applied_reviewed_rollback_serializes_with_the_applied_result_under_its_key(), codex_config() (+14 more)

### Community 26 - "src/legacy/windows.rs"
Cohesion: 0.09
Nodes (6): broadcast_environment_change(), command_line(), delete_user_var(), kill_trees(), process_ids(), system32()

### Community 27 - "agent/antigravity.rs"
Cohesion: 0.12
Nodes (7): Antigravity, entry_hash(), installed_plugin_needs_the_mark_of_the_same_spec(), MARK, reads_and_writes_mcp_config_without_cli(), to_spec(), URL_KEY

### Community 28 - "mock.js"
Cohesion: 0.11
Nodes (33): agents, appliedAt, apply(), asStatus, checkNow(), commands, done, health() (+25 more)

### Community 29 - "PluginSpec"
Cohesion: 0.12
Nodes (10): add_args(), add_args_pass_ref_only_when_given(), AddedMarketplace, Codex, Installed, Marketplace, marketplaces(), PluginList (+2 more)

### Community 30 - "src/report.rs"
Cohesion: 0.23
Nodes (16): AgentChanges, ChangeView, DiffView, StatusView, detail_note(), diff(), imported_items_name_their_origin(), manual() (+8 more)

### Community 31 - "snapshot_cache.rs"
Cohesion: 0.05
Nodes (81): applied_items(), backup(), backup_path(), backups(), BackupView, check_line(), CheckLevel, Error (+73 more)

### Community 32 - "applog/tests.rs"
Cohesion: 0.14
Nodes (27): clean(), path(), a_clean_apply_is_one_info_line(), a_git_error_that_quotes_the_repo_url_does_not_leak_its_credential(), a_line_has_time_level_and_text(), a_missing_secrets_file_is_no_secrets(), a_secret_at_the_cut_is_masked_before_cutting_not_left_in_half(), a_secret_of_secrets_env_that_the_core_resolved_is_masked_under_any_name() (+19 more)

### Community 34 - "tests/check.rs"
Cohesion: 0.25
Nodes (17): a_changed_secret_is_news_at_the_same_commit_and_named_without_its_value(), a_changed_secret_is_shown_apart_from_drift_and_reapplied_without_conflict(), a_changed_secret_on_an_entry_edited_by_hand_stays_manual_drift(), a_lost_key_makes_every_item_with_a_secret_pending_and_apply_settles_it(), an_old_state_without_prints_is_no_news_until_the_next_apply(), busy_lock_makes_check_quiet_and_apply_wait(), check_records_news_once_and_apply_clears_it(), DB_YAML (+9 more)

### Community 35 - "tauri.conf.json"
Cohesion: 0.05
Nodes (39): app, security, windows, withGlobalTauri, cwd, script, cwd, script (+31 more)

### Community 36 - "tests/antigravity.rs"
Cohesion: 0.27
Nodes (10): antigravity_gets_mcps_skills_and_plugins(), config(), FIXTURE, gemini_dir(), last_call(), REF, SECRET, servers() (+2 more)

### Community 37 - "secret/mod.rs"
Cohesion: 0.10
Nodes (33): a_failure_in_an_event_never_quotes_a_token(), a_command_masks_what_was_resolved_and_keeps_the_shell_code(), a_command_shows_shell_code_between_scheme_and_at_as_it_is(), a_command_still_masks_a_credential_of_a_url(), a_log_line_masks_a_password_with_shell_characters(), env_wins_over_file(), file_values(), file_values_are_those_of_secrets_env_and_of_the_environment_for_its_names() (+25 more)

### Community 38 - "historico.js"
Cohesion: 0.15
Nodes (30): stamp(), backupsPanel(), checksPanel(), content(), draw(), errorView(), loadingView(), message() (+22 more)

### Community 39 - "tests/opencode.rs"
Cohesion: 0.10
Nodes (26): count(), end_to_end_with_real_claude(), ENV_SECRET, FILE_SECRET, HELLO, SECRET, yaml(), config_text() (+18 more)

### Community 40 - "link.rs"
Cohesion: 0.07
Nodes (50): cache_then_link_then_clear(), clear(), copy_dir(), copy_mode_is_a_full_copy(), copy_refuses_link_loop(), copy_refuses_link_outside(), ensure_cache(), forced_to_fail() (+42 more)

### Community 41 - "invoke"
Cohesion: 0.11
Nodes (30): ./erro.js?banner, build(), counts, describeFailure(), dismiss(), failureKey(), install(), isNoise() (+22 more)

### Community 42 - "main.js"
Cohesion: 0.14
Nodes (26): restore(), announceScreen(), head(), learnConfigured(), load(), main, nav, placeholder() (+18 more)

### Community 43 - "Leftover"
Cohesion: 0.25
Nodes (9): Leftover, manual_commands(), migrate_legacy(), print_commands(), print_found(), System, system(), TEST_NAME_VAR (+1 more)

### Community 44 - "agsync-desktop/src/main.rs"
Cohesion: 0.07
Nodes (45): info(), location(), apply(), apply_reviewed(), ask_cli(), check_now(), cli(), CLI (+37 more)

### Community 45 - "hermes.rs"
Cohesion: 0.13
Nodes (14): CONFIG, entry_hash(), Hermes, home_dir(), legacy_hermes_folder_is_only_flagged_on_windows(), legacy_home(), native(), reads_one_entry() (+6 more)

### Community 46 - "Cmd"
Cohesion: 0.08
Nodes (25): Cli, Cmd, Apply, Check, Diff, Doctor, Hook, Init (+17 more)

### Community 47 - "fake_bin"
Cohesion: 0.19
Nodes (20): fake_bin(), DOCTOR, doctor_output_is_stable(), normalize(), setup(), YAML, a_clean_apply_after_partial_ones_keeps_the_last_clean_commit_as_previous(), a_first_ever_partial_apply_leaves_nothing_to_roll_back() (+12 more)

### Community 48 - "env"
Cohesion: 0.06
Nodes (30): env, name, runs-on, steps, concurrency, cancel-in-progress, group, GH_REPO (+22 more)

### Community 49 - "path"
Cohesion: 0.17
Nodes (4): copy(), two_files_with_the_same_label_keep_two_backups(), creates_and_replaces(), write_atomic()

### Community 50 - "TempDir"
Cohesion: 0.23
Nodes (18): desired(), git_items_use_checkout_and_sha(), held_sources_are_left_out(), linked_skill_with_trailing_slash_is_held(), mcp_with_missing_secret_is_held(), names(), remote_skill_with_missing_checkout_is_held_alone(), selects_by_profile_and_agent() (+10 more)

### Community 51 - "schedule/mod.rs"
Cohesion: 0.12
Nodes (24): schedule(), schedule_exe(), Scheduling, scheduling(), Failed, Scheduled, current_exe(), current_frozen_path() (+16 more)

### Community 52 - "compose.rs"
Cohesion: 0.28
Nodes (17): command(), compose_yaml(), Composed, content_matches_the_ref_not_head(), excludes_only_that_origin(), imported_git_skill_clashing_with_mcp_source_is_dropped(), imported_local_paths_are_skipped(), imported_mcps_read_only_allowed_secrets() (+9 more)

### Community 53 - "source.rs"
Cohesion: 0.17
Nodes (17): a_failing_build_keeps_its_exit_line_and_the_error_names_the_log(), build(), build_failure_leaves_checkout_unbuilt_and_names_log(), build_id(), build_ok_marks_and_logs(), BUILT_MARK, copy_redacted(), echo_var() (+9 more)

### Community 54 - "check"
Cohesion: 0.09
Nodes (25): name, runs-on, steps, strategy, CHECK_JSONSCHEMA, jobs, check, manifests (+17 more)

### Community 55 - "shell/mod.rs"
Cohesion: 0.17
Nodes (19): all(), backup(), Candidate, candidates(), Hooked, AlreadyThere, Declined, Failed (+11 more)

### Community 56 - "bandeja.js"
Cohesion: 0.15
Nodes (26): content(), draw(), errorView(), ICONS, icons(), megabytes(), updateAsked(), updateDialog() (+18 more)

### Community 57 - "el"
Cohesion: 0.19
Nodes (24): fixLabel(), fixOf(), levelOf(), LEVELS, reinstallSummary(), summary(), el(), agoNode() (+16 more)

### Community 58 - "promote"
Cohesion: 0.07
Nodes (26): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, promote, name (+18 more)

### Community 59 - "sync"
Cohesion: 0.07
Nodes (26): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, sync, name (+18 more)

### Community 60 - "src/legacy/linux.rs"
Cohesion: 0.15
Nodes (11): ExportLine, has_export(), is_export(), Linux, only_the_export_line_goes(), unit_dir(), Units, units() (+3 more)

### Community 61 - "secret_reapply.rs"
Cohesion: 0.11
Nodes (16): a_no_keeps_the_old_value_pending_and_a_yes_rewrites_only_the_users(), Answer, answer(), codex_config(), enter(), NEW, OLD, YAML (+8 more)

### Community 62 - "path_with"
Cohesion: 0.19
Nodes (23): path_with(), a_wrapper_next_to_agsync_in_the_same_folder_is_not_another_install(), agsync_in(), agsync_lines(), doctor(), make_executable(), one_agsync_in_path_adds_nothing(), one_folder_listed_twice_is_still_one_agsync() (+15 more)

### Community 63 - "report/view.rs"
Cohesion: 0.18
Nodes (17): Origins, a_build_escapes_bidi_in_its_repo_ref_and_origin(), a_build_escapes_every_bidi_character_of_its_commands(), a_build_escapes_invisible_and_line_breaking_characters_of_its_commands(), a_build_escapes_lookalike_and_blank_looking_characters_of_its_commands(), a_build_masks_a_credential_url_and_escapes_bidi_in_the_same_command(), a_build_never_shows_a_token_in_its_repo_commands_or_origin(), a_build_shows_bidi_and_control_characters_of_its_commands_escaped() (+9 more)

### Community 64 - "state.rs"
Cohesion: 0.14
Nodes (12): a_failed_re_apply_or_rollback_keeps_the_rollback_target(), a_new_commit_keeps_the_one_before_as_previous(), a_partial_apply_makes_the_last_clean_commit_the_rollback_target(), keys(), LinkMode, Copy, Junction, Symlink (+4 more)

### Community 65 - "panel.rs"
Cohesion: 0.14
Nodes (38): embed(), main(), AgentView, detect_agents(), items(), ItemStatus, Changed, Manual (+30 more)

### Community 66 - "resolved.rs"
Cohesion: 0.23
Nodes (8): mcp_spec(), Fetched, mcp_source(), McpSource, Resolved, SkillSource, checkout_dir(), ensure_checkout()

### Community 67 - "pending.rs"
Cohesion: 0.10
Nodes (22): Build, changes(), changes_text(), different_changed_secrets_are_new_news(), Found, Changes, Invalid, line_number_from_either_message() (+14 more)

### Community 68 - "deliver.rs"
Cohesion: 0.19
Nodes (18): an_entry_without_refs_has_no_prints(), codex_keeps_refs_only_in_its_native_spots(), env_only_secrets_are_never_printed(), env_refs_stay_for_expanding_agents_and_file_values_are_written(), ENV_VAR, KeepsRef, McpWant, missing_hint() (+10 more)

### Community 69 - "updates"
Cohesion: 0.09
Nodes (21): update-types, update-types, include, prefix, actions-minor-patch, cargo-minor-patch, npm-minor-patch, update-types (+13 more)

### Community 70 - "steps"
Cohesion: 0.09
Nodes (21): name, runs-on, steps, BASE_SHA, HEAD_SHA, PR_TITLE, jobs, check (+13 more)

### Community 71 - "linux_real.rs"
Cohesion: 0.15
Nodes (16): apply_uses_private_modes_symlinks_and_sh(), codex_env(), dirs_of(), hook_runs_in_real_interactive_bash_zsh_and_fish(), mode(), notification_daemon_running(), notify_send_shows_a_real_notification(), source_repo() (+8 more)

### Community 72 - "src/check.rs"
Cohesion: 0.16
Nodes (15): a_busy_lock_is_reported_not_run(), check(), check_in(), check_outcome(), mark_success(), Outcome, Busy, Done (+7 more)

### Community 73 - "Bash"
Cohesion: 0.17
Nodes (4): Bash, posix_body(), sh_quote(), Zsh

### Community 74 - "cron.rs"
Cohesion: 0.23
Nodes (17): comment(), cron_line(), every(), exec_line(), line_only_runs_the_script(), long_path(), marked(), read_table() (+9 more)

### Community 75 - "src/update.rs"
Cohesion: 0.13
Nodes (17): a_recorded_version_is_news_only_over_the_version_given(), clear(), highest_semver_tag_wins(), highest_tag(), latest(), line(), load(), number() (+9 more)

### Community 76 - "task.rs"
Cohesion: 0.21
Nodes (13): check_args(), conhost(), escape(), schtasks(), system32(), tag(), task_xml(), TaskScheduler (+5 more)

### Community 77 - "fake_agents.rs"
Cohesion: 0.21
Nodes (18): assert_first_apply(), calls(), codex_add_plain(), codex_and_hermes_against_fake_clis(), CODEX_FIXTURE, codex_servers(), codex_text(), ENV_REF (+10 more)

### Community 78 - "systemd.rs"
Cohesion: 0.24
Nodes (10): exec_line(), long_path_with_spaces_and_parentheses_is_one_quoted_word(), quote(), service_runs_check_with_frozen_path(), service_text(), status_compares_exec_start(), systemctl(), Systemd (+2 more)

### Community 79 - "applog.rs"
Cohesion: 0.12
Nodes (19): Applied, Admit, Drop, Log, apply_lines(), Level, Error, Info (+11 more)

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
Cohesion: 0.07
Nodes (9): Adapter, AGENTS, boxed(), Detect, is_proxy(), leftovers(), NAME, only_a_stdio_entry_running_1mcp_is_the_proxy() (+1 more)

### Community 84 - "secret/view.rs"
Cohesion: 0.24
Nodes (15): file_path(), applied(), dirs(), nothing_set_and_nothing_applied_is_an_empty_table(), references(), Row, rows_join_the_file_and_the_yaml_and_say_who_asks(), set() (+7 more)

### Community 85 - "command"
Cohesion: 0.15
Nodes (10): command(), echo_and_exit(), every_spawn_in_core_goes_through_command(), has_console_window(), output_and_exit_code_are_kept(), sources(), body_quotes_the_path(), DOCUMENTS_VAR (+2 more)

### Community 86 - "import_cache.rs"
Cohesion: 0.28
Nodes (17): read_remote(), age(), corrupt_entry_is_a_miss(), entry(), evict(), evicts_only_old_entries(), hit_marks_use_at_most_once_a_day(), load() (+9 more)

### Community 87 - "checklog.rs"
Cohesion: 0.20
Nodes (19): a_date_past_the_year_9999_has_no_text(), a_line_of_the_check_log_never_holds_a_secret(), append(), civil(), formats_utc_dates(), last_event(), last_time(), MAX_BYTES (+11 more)

### Community 88 - "attributes"
Cohesion: 0.13
Nodes (14): description, label, options, placeholder, render, body, attributes, id (+6 more)

### Community 89 - "with"
Cohesion: 0.12
Nodes (17): with, body_path, cache, cache-dependency-path, fail_on_unmatched_files, fetch-depth, fetch-tags, files (+9 more)

### Community 90 - "init_golden.rs"
Cohesion: 0.21
Nodes (16): ASKED_OUT, init_questions_output_is_stable(), init_silent_update_output_is_stable(), init_unreachable_repo_output_is_stable(), init_without_a_tty_output_is_stable(), init_without_answers_output_is_stable(), names(), NO_ANSWER_ERR (+8 more)

### Community 91 - "hint"
Cohesion: 0.33
Nodes (7): a_timeout_gets_no_tls_or_auth_hint(), hint(), hints_for_tls_and_auth(), ssh_failure_shows_the_agent_hint_once(), ssh_hint(), timeout_hint(), timeout_hint_knows_git_and_ssh_timeouts()

### Community 92 - "secret/file.rs"
Cohesion: 0.18
Nodes (15): restrict(), restrict_dir(), create_private(), file_is_private_and_round_trips(), list(), names(), private_dir(), private_dir_covers_files_copied_in() (+7 more)

### Community 93 - "tests/init.rs"
Cohesion: 0.22
Nodes (12): codex_env(), init_applies_without_asking_when_agsync_yaml_sets_silent_update(), init_silent_update_applies_without_a_tty(), init_silent_update_reports_failures_and_keeps_state_consistent(), init_silent_update_with_nothing_pending_ends_normally(), init_with_profiles_asks_only_for_the_url(), init_with_url_asks_only_for_profiles_and_keeps_the_ref(), init_without_a_tty_skips_the_first_apply() (+4 more)

### Community 94 - "reapply.rs"
Cohesion: 0.30
Nodes (11): changed_secrets(), items(), keep_only(), Outcome, Applied, Declined, plan(), Planned (+3 more)

### Community 95 - "read_dacl"
Cohesion: 0.19
Nodes (9): is_private(), only_user(), only_user_allowed(), owner_only(), protected(), read_dacl(), token_user(), user_sid() (+1 more)

### Community 96 - "apply_golden.rs"
Cohesion: 0.18
Nodes (13): apply(), apply_output_is_stable(), BROKEN, BROKEN_MCP, BUILT, CLEANED, CODEX_FIXTURE, FIRST (+5 more)

### Community 97 - "tests/legacy/linux.rs"
Cohesion: 0.22
Nodes (7): active(), APM_HINT, BASHRC, Fake, systemctl(), Units, vars()

### Community 98 - "doctor_saude.rs"
Cohesion: 0.17
Nodes (12): Check, Fix, Schedule, Secret, Level, Info, Ok, Problem (+4 more)

### Community 99 - "Import"
Cohesion: 0.39
Nodes (4): Merge, Import, Imports, is_local_marketplace()

### Community 100 - "plan.rs"
Cohesion: 0.24
Nodes (16): decide(), drift_on_an_entry_still_as_written_is_a_secret_change(), entry_gone_from_yaml_is_removed(), key_and_written_hash_are_compared_separately(), manual_drift_is_overwritten(), manual_entries_outside_state_are_never_touched(), name_clash_with_manual_entry_is_conflict_unless_adopt(), new_entry_is_added() (+8 more)

### Community 101 - "version"
Cohesion: 0.40
Nodes (5): version, version, name, outputs, runs-on

### Community 102 - "test-windows-installer.ps1"
Cohesion: 0.43
Nodes (13): Check(), Get-MachinePath(), Get-RawPath(), Get-UserPath(), Set-NewPath(), Test-AgsyncOnPath(), Test-Data(), Test-HasEntry() (+5 more)

### Community 103 - "Scheduler"
Cohesion: 0.14
Nodes (8): Cron, FileScheduler, Linux, Scheduler, Status, Current, Missing, Other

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

### Community 110 - "stale.rs"
Cohesion: 0.47
Nodes (10): Secrets, a_changed_value_names_the_secret_and_the_items(), a_secret_removed_from_the_file_is_no_news(), an_old_state_without_prints_is_no_news(), file(), key(), stale(), state_with() (+2 more)

### Community 111 - "body"
Cohesion: 0.17
Nodes (11): description, label, body, attributes, id, type, validations, description (+3 more)

### Community 112 - "test-merge-pr.sh"
Cohesion: 0.20
Nodes (11): expect(), expect_log(), GH_CALLS, GH_MERGE_STATE, GH_PR_STATE, GH_REPLIES, GH_TOKEN, MERGE_PR_ATTEMPTS (+3 more)

### Community 113 - "tray.rs"
Cohesion: 0.17
Nodes (12): Action, Health, Panel, Quit, Review, Setup, Update, Item (+4 more)

### Community 114 - "McpSpec"
Cohesion: 0.11
Nodes (15): keeps_ref(), describe_hides_values(), dir_is_replaced_in_command_args_and_env_only(), json_matches_claude_shape(), keys(), McpSpec, Http, Stdio (+7 more)

### Community 115 - "Action"
Cohesion: 0.13
Nodes (11): TOKEN, Action, Add, Adopt, Conflict, Forget, Keep, Overwrite (+3 more)

### Community 116 - "Chamoouske.agsync.installer.yaml"
Cohesion: 0.18
Nodes (10): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerType, ManifestType, ManifestVersion (+2 more)

### Community 117 - "linux_schedule_chain.rs"
Cohesion: 0.35
Nodes (9): Cleanup, cron_has(), long_dirs(), probe(), read_crontab(), restore_crontab(), set_path(), systemd_then_cron_then_nothing() (+1 more)

### Community 118 - "tests/legacy/windows.rs"
Cohesion: 0.29
Nodes (9): APM_HINT, create_task(), escape(), Fake, pings(), powershell(), schtasks(), user_var() (+1 more)

### Community 119 - "src/hook.rs"
Cohesion: 0.27
Nodes (7): detach(), last_success(), check_overdue(), hook(), modified(), older_than(), start_check()

### Community 120 - "desktop"
Cohesion: 0.20
Nodes (10): run, defaults, name, needs, runs-on, strategy, desktop, shell (+2 more)

### Community 121 - "winget"
Cohesion: 0.20
Nodes (12): GH_TOKEN, VERSION, winget, env, env, env, env, environment (+4 more)

### Community 122 - "git"
Cohesion: 0.10
Nodes (38): claude_missing(), fixture_git(), git(), text(), transient(), commit_team(), git_runs(), imported_manifest_is_fetched_once_per_commit() (+30 more)

### Community 123 - "host/wsl.rs"
Cohesion: 0.24
Nodes (9): detects_wsl_from_release_or_variable(), doctor_says_wsl_uses_the_linux_home(), is_wsl(), mount_root(), never_notifies(), reads_the_automount_root(), windows_drives_are_foreign(), Wsl (+1 more)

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
Cohesion: 0.11
Nodes (19): Access, Reachable, Unreachable, FirstApply, Applied, Failed, NoTty, Unreachable (+11 more)

### Community 128 - "merge-pr.sh"
Cohesion: 0.52
Nodes (6): fail(), finish_merged_or_auto(), log_state(), pr_field(), run_merge(), merge-pr.sh script

### Community 129 - "plugin.rs"
Cohesion: 0.33
Nodes (9): clone_url_expands_github_shorthand_only(), hash_is_stable_and_has_no_secret(), local_key(), local_marketplace_has_no_ref_in_description(), opencode_package_uses_git_plus_and_ref(), repo_key(), repo_keys_compare_urls_and_shorthand(), same_repo() (+1 more)

### Community 130 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 131 - "test-patchelf-keep-sidecar.sh"
Cohesion: 0.47
Nodes (5): CALLS, check(), REAL_PATCHELF, test-patchelf-keep-sidecar.sh script, via_parent()

### Community 132 - "src/prompt.rs"
Cohesion: 0.13
Nodes (11): print_event(), reapply_users(), secret_list(), secret_set(), an_empty_answer_is_yes_when_yes_is_the_default(), ask(), Terminal, terminal_question_reads_one_line() (+3 more)

### Community 133 - "pathbuf"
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

### Community 145 - "link_fallback.rs"
Cohesion: 0.58
Nodes (8): is_link(), link(), refused_symlink_falls_back_to_copy(), refused_symlink_falls_back_to_junction_then_copy(), set_failing(), setup(), skill_repo(), skill_text()

### Community 161 - "agsync-core"
Cohesion: 0.67
Nodes (3): agsync, agsync-core, agsync-desktop

### Community 162 - "toast.rs"
Cohesion: 0.17
Nodes (8): AUMID, escape(), real_toast(), TAG, Toast, toast_xml(), xml_escapes_text(), xml_escapes_title_and_quotes_and_is_well_formed()

### Community 163 - "skills.rs"
Cohesion: 0.52
Nodes (6): active_names(), entries(), lists_copies_and_foreign_links_but_not_agsync_links(), print(), skill_dirs(), read_manifest()

### Community 164 - "report_golden.rs"
Cohesion: 0.31
Nodes (7): CODEX_FIXTURE, DIFF, normalize(), setup(), source(), STATUS, status_and_diff_output_is_stable()

### Community 165 - "home"
Cohesion: 0.21
Nodes (6): default_config(), default_data(), env_dir(), home(), Fish, fish_quote()

### Community 166 - "manifests"
Cohesion: 0.25
Nodes (8): manifests, environment, if, name, needs, permissions, runs-on, pull-requests

### Community 167 - "find"
Cohesion: 0.32
Nodes (13): current(), missing_requires(), requires_lookup(), candidates(), extensions(), find(), find_all(), finds_git_and_not_nonsense() (+5 more)

### Community 168 - "Confirm"
Cohesion: 0.11
Nodes (19): answer(), Confirm, confirm(), confirm_follows_the_fake_answer(), confirm_without_answer_names_the_yes_flag(), Fake, yes_answers_without_asking(), Yes (+11 more)

### Community 169 - "selected"
Cohesion: 0.27
Nodes (6): compose(), Owners, Remotes, Remotes<'a>, profile_selection(), selected()

### Community 170 - "test-check-release-ref.sh"
Cohesion: 0.83
Nodes (3): expect(), expect_output(), test-check-release-ref.sh script

### Community 171 - "init_probe.rs"
Cohesion: 0.35
Nodes (9): a_reachable_repo_with_a_valid_yaml_says_its_commit_and_profiles(), a_repo_without_yaml_is_invalid_not_unreachable(), a_yaml_that_does_not_validate_is_said_with_its_error(), an_unreachable_repo_gives_the_git_output_without_the_token(), dirs(), machine(), repo(), saving_needs_a_url_and_valid_profiles() (+1 more)

### Community 172 - "Machine"
Cohesion: 0.33
Nodes (3): default_interval(), Machine, round_trip_and_defaults()

### Community 173 - "Mcp"
Cohesion: 0.50
Nodes (3): unlisted_secret(), Mcp, Source

### Community 174 - "Context"
Cohesion: 0.22
Nodes (6): Context, Desired, skill_hash(), SkillSrc, Want, state_key()

### Community 175 - "command"
Cohesion: 0.09
Nodes (18): enter(), the_assistant_schedules_the_cli_and_hooks_only_the_marked_shells(), enter(), FILE_SECRET, machine(), no_output_carries_a_token_or_a_secret(), OTHER_TOKEN, TOKEN (+10 more)

### Community 178 - "tests/hook.rs"
Cohesion: 0.43
Nodes (6): hook_prints_pending_and_starts_an_overdue_check(), median(), median_extra_millis(), run_millis(), setup(), wait_for()

### Community 180 - "on"
Cohesion: 0.40
Nodes (5): on, push, workflow_dispatch, branches, paths-ignore

### Community 181 - "tmp.rs"
Cohesion: 0.27
Nodes (3): COUNTER, remove(), removed_on_drop_and_close()

### Community 183 - "block.rs"
Cohesion: 0.38
Nodes (9): appends_once_and_replaces_in_place(), BEGIN, END, has_block(), line_start(), removal_restores_the_rest_exactly(), split(), with_block() (+1 more)

### Community 185 - "var_name"
Cohesion: 0.40
Nodes (3): var_name(), user_var(), Windows

### Community 186 - "rollback_golden.rs"
Cohesion: 0.38
Nodes (6): manifest(), NO_PREVIOUS, NO_TTY, rollback(), rollback_output_is_stable(), YES

### Community 187 - "test-check-master-pr.sh"
Cohesion: 0.70
Nodes (4): expect(), expect_output(), expect_raw(), test-check-master-pr.sh script

### Community 188 - "test-updater-manifest.sh"
Cohesion: 0.90
Nodes (4): check(), expect(), field(), test-updater-manifest.sh script

### Community 189 - "notify_send.rs"
Cohesion: 0.53
Nodes (4): graphical(), needs_a_display(), NotifySend, var()

### Community 192 - "schedule.rs"
Cohesion: 0.53
Nodes (3): Guard, real_task_is_created_checked_and_deleted(), unique_name()

## Knowledge Gaps
- **124 isolated node(s):** `agsync`, `Skipped`, `Ready`, `BuildStarted`, `BuildDone` (+119 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 937 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **30 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Env` connect `Env` to `tests/update.rs`, `notices_golden.rs`, `sources.rs`, `link_fallback.rs`, `rollback_reviewed.rs`, `tests/check.rs`, `tests/antigravity.rs`, `report_golden.rs`, `tests/opencode.rs`, `link.rs`, `init_probe.rs`, `fake_bin`, `command`, `TempDir`, `tests/hook.rs`, `rollback_golden.rs`, `secret_reapply.rs`, `path_with`, `schedule.rs`, `linux_real.rs`, `fake_agents.rs`, `init_golden.rs`, `tests/init.rs`, `apply_golden.rs`, `tests/legacy/linux.rs`, `doctor_saude.rs`, `linux_schedule_chain.rs`, `tests/legacy/windows.rs`, `git`, `prompt_golden.rs`, `src/init.rs`?**
  _High betweenness centrality (0.067) - this node is a cross-community bridge._
- **Are the 73 inferred relationships involving `git()` (e.g. with `setup()` and `setup()`) actually correct?**
  _`git()` has 73 INFERRED edges - model-reasoned connections that need verification._
- **What connects `agsync`, `Skipped`, `Ready` to the rest of the system?**
  _124 weakly-connected nodes found - possible missing edges._
- **Should `git.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.14264264264264265 - nodes in this community are weakly interconnected._
- **Why does `TempDir` connect `TempDir` to `git.rs`, `tray/tests.rs`, `apply/tests.rs`, `codex.rs`, `Claude`, `Env`, `agent/opencode.rs`, `json_config.rs`, `agent/antigravity.rs`, `snapshot_cache.rs`, `applog/tests.rs`, `link.rs`, `hermes.rs`, `compose.rs`, `source.rs`, `tmp.rs`, `panel.rs`, `src/check.rs`, `secret/view.rs`, `import_cache.rs`, `secret/file.rs`, `cleanup.rs`, `stale.rs`, `git`?**
  _High betweenness centrality (0.057) - this node is a cross-community bridge._
- **Are the 54 inferred relationships involving `path_with()` (e.g. with `setup()` and `setup()`) actually correct?**
  _`path_with()` has 54 INFERRED edges - model-reasoned connections that need verification._
- **Should `tray/tests.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.14856711915535445 - nodes in this community are weakly interconnected._