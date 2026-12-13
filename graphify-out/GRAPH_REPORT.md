# Graph Report - per-117-winget  (2026-12-13)

## Corpus Check
- 276 files · ~202,891 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 15 file(s) not represented in the graph (top: (none) 7, .toml 3, .manifest 1)

## Summary
- 4093 nodes · 10302 edges · 196 communities (163 shown, 33 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 779 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `67bf82cf`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- checklog.rs
- tray/tests.rs
- link.rs
- snapshot_cache.rs
- quit/tests.rs
- self_update.rs
- app_update.rs
- Event
- history/tests.rs
- el
- revisao.js
- Confirm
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
- tests/plugins.rs
- rollback_reviewed.rs
- src/legacy/windows.rs
- json_config.rs
- mock.js
- PluginSpec
- src/report.rs
- FakeElement
- applog/tests.rs
- tests/check.rs
- tauri.conf.json
- startup/tests.rs
- secret/mod.rs
- primeiro-uso.test.js
- tests/opencode.rs
- historico.js
- ./erro.js?banner
- main.js
- src/check.rs
- agsync-desktop/src/main.rs
- src/init.rs
- Cmd
- state.rs
- env
- secret_reapply.rs
- TempDir
- task.rs
- compose.rs
- tests/init.rs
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
- Version
- pending.rs
- doctor.rs
- source.rs
- deliver.rs
- updates
- steps
- linux_real.rs
- systemd.rs
- tests/update.rs
- command
- history.rs
- agsync_path.rs
- fake_agents.rs
- schedule/mod.rs
- applog.rs
- style.test.js
- fake_agent.rs
- test-installed-cli.ps1
- Adapter
- secret/view.rs
- read_dacl
- import_cache.rs
- apply/tests.rs
- attributes
- with
- init_golden.rs
- Leftover
- secret/file.rs
- Leftover
- reapply.rs
- Manifest
- apply_golden.rs
- tests/legacy/linux.rs
- hermes.rs
- selected
- plan.rs
- version
- test-windows-installer.ps1
- secret_set.rs
- cleanup.rs
- app_update/tests.rs
- jobs
- include
- env
- tests/hook.rs
- prompt_golden.rs
- body
- test-merge-pr.sh
- Machine
- command
- skills.rs
- Chamoouske.agsync.installer.yaml
- linux_schedule_chain.rs
- tests/legacy/windows.rs
- Codex
- desktop
- winget
- toast.rs
- src/hook.rs
- ref_node_assert
- publish
- test-manifests.sh
- Context
- merge-pr.sh
- .skill_source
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
- key.rs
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
- super
- painel.test.js
- report_golden.rs
- command
- manifests
- home
- src/apply.rs
- Hermes
- test-check-release-ref.sh
- init_probe.rs
- private_dir
- dom-de-teste.js
- init_steps.rs
- plugin.rs
- saude.test.js
- legacy.rs
- secret_saude.rs
- check-release-ref.sh
- on
- RefSpot
- stale.rs
- home
- json
- backup.rs
- fake_bin
- test-check-master-pr.sh
- test-updater-manifest.sh
- tests/antigravity.rs
- check-master-pr.sh
- updater-manifest.sh
- Mcp
- find
- agsync-core/src/init.rs
- var_name

## God Nodes (most connected - your core abstractions)
1. `Env` - 182 edges
2. `git()` - 126 edges
3. `el()` - 109 edges
4. `Dirs` - 100 edges
5. `path_with()` - 94 edges
6. `fake_bin()` - 73 edges
7. `McpSpec` - 59 edges
8. `TempDir` - 52 edges
9. `Manifest` - 44 edges
10. `Confirm` - 42 edges

## Surprising Connections (you probably didn't know these)
- `unreadable_imports_fail_with_origin()` --references--> `fail`  [INFERRED]
  crates/agsync-core/src/compose.rs → .github/workflows/docs.yml
- `the_limit_of_check_lines_counts_both_files()` --calls--> `lines()`  [INFERRED]
  crates/agsync-core/src/history/tests.rs → tests/notices_golden.rs
- `saving_needs_a_url_and_valid_profiles()` --calls--> `save_new()`  [INFERRED]
  tests/init_probe.rs → crates/agsync-core/src/init.rs
- `saving_writes_a_new_machine_and_never_overwrites_one()` --calls--> `save_new()`  [INFERRED]
  tests/init_probe.rs → crates/agsync-core/src/init.rs
- `init_apply()` --calls--> `yes_or()`  [INFERRED]
  src/apply.rs → crates/agsync-core/src/prompt.rs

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

## Communities (196 total, 33 thin omitted)

### Community 0 - "checklog.rs"
Cohesion: 0.16
Nodes (32): a_crlf_log_gives_the_time_of_the_last_event(), a_date_past_the_year_9999_has_no_text(), a_failed_check_with_a_multi_line_error_still_gives_its_time(), a_line_of_the_check_log_never_holds_a_secret(), a_line_with_a_malformed_time_is_not_an_event(), a_log_with_only_an_error_through_write_gives_a_time(), a_multi_line_error_in_the_current_log_wins_over_the_rotated_one(), a_single_error_line_gives_its_time() (+24 more)

### Community 1 - "tray/tests.rs"
Cohesion: 0.05
Nodes (79): ask_quit(), EVERY, image(), install(), menu(), on_item(), open(), quit() (+71 more)

### Community 2 - "link.rs"
Cohesion: 0.06
Nodes (52): cache_then_link_then_clear(), clear(), copy_dir(), copy_mode_is_a_full_copy(), copy_refuses_link_loop(), copy_refuses_link_outside(), ensure_cache(), forced_to_fail() (+44 more)

### Community 3 - "snapshot_cache.rs"
Cohesion: 0.15
Nodes (30): age(), checks_out_once_per_url_and_sha(), COMMITTED, committed_at(), dir_age(), entry(), evict(), evicts_only_old_entries() (+22 more)

### Community 4 - "quit/tests.rs"
Cohesion: 0.09
Nodes (9): Applying, APPLYING, Quit, AfterApply, Ask, Now, Running, State (+1 more)

### Community 5 - "self_update.rs"
Cohesion: 0.12
Nodes (29): a_binary_under_scoop_apps_was_installed_by_scoop(), curl(), curl_gets_https_or_file_and_nothing_else(), DEFENDER_GUIDE, download(), expected_hash(), finds_the_hash_with_or_without_star(), from_scoop() (+21 more)

### Community 6 - "app_update.rs"
Cohesion: 0.14
Nodes (15): ASK_TIMEOUT, download(), Downloaded, FOUND, look(), LOOK_EVERY, newer(), next_look() (+7 more)

### Community 7 - "Event"
Cohesion: 0.09
Nodes (30): ensure_reviewed(), Applied, Event, BackupFailed, BuildDone, BuildFailed, BuildStarted, Cleaned (+22 more)

### Community 8 - "history/tests.rs"
Cohesion: 0.16
Nodes (29): backup_path(), a_backup_folder_is_found_by_its_name_too(), a_backup_is_found_only_by_its_plain_name(), a_backup_name_that_exists_only_outside_the_backups_folder_is_refused(), a_backup_name_with_a_stream_or_a_root_is_refused(), a_backup_without_millis_in_its_name_is_dated_by_its_time(), a_cache_entry_of_another_repo_gives_no_date(), a_date_past_the_clock_is_left_out_instead_of_failing() (+21 more)

### Community 9 - "el"
Cohesion: 0.10
Nodes (45): addProfiles(), formErrors(), hookSummary(), lastStep(), normalizeProfile(), probeSummary(), schedulerNote(), scheduleSummary() (+37 more)

### Community 10 - "revisao.js"
Cohesion: 0.10
Nodes (55): agentsWithChanges(), canAdopt(), changes(), closing(), conflicts(), countChanges(), describe(), isEmpty() (+47 more)

### Community 11 - "Confirm"
Cohesion: 0.13
Nodes (12): answer(), Confirm, confirm(), confirm_follows_the_fake_answer(), confirm_without_answer_names_the_yes_flag(), Fake, yes_answers_without_asking(), Yes (+4 more)

### Community 12 - "codex.rs"
Cohesion: 0.15
Nodes (18): cli_args(), cli_only_when_no_env_var_is_passed_through(), CONFIG, entry_hash(), file_edit_keeps_the_rest_and_round_trips(), Headers, insert_map(), native() (+10 more)

### Community 13 - "Claude"
Cohesion: 0.10
Nodes (8): Cache, Claude, InstalledPlugin, MarketplaceEntry, reads_one_entry_without_type_as_stdio(), reads_servers_and_skills_without_cli(), hash_value(), read_hash_ignores_defaults_and_extra_fields()

### Community 14 - "painel.js"
Cohesion: 0.12
Nodes (44): el(), pill(), withHidden(), ago(), alerts(), appliedStamp(), clock(), counters() (+36 more)

### Community 15 - "deploy"
Cohesion: 0.05
Nodes (41): name, runs-on, steps, concurrency, cancel-in-progress, group, environment, if (+33 more)

### Community 16 - "agsync-core/src/apply.rs"
Cohesion: 0.19
Nodes (22): AfterClean, apply_agent(), apply_mcp(), apply_plugin(), apply_skill(), failed(), managed_plugins(), Outcome (+14 more)

### Community 17 - "steps"
Cohesion: 0.05
Nodes (40): run, defaults, name, runs-on, steps, strategy, BASE_REF, PATCHELF (+32 more)

### Community 18 - "Env"
Cohesion: 0.09
Nodes (13): Env, fixture_git(), text(), transient(), is_link(), link(), refused_symlink_falls_back_to_copy(), refused_symlink_falls_back_to_junction_then_copy() (+5 more)

### Community 19 - "agent/opencode.rs"
Cohesion: 0.10
Nodes (18): run(), add_args(), config_dir(), cut_keeps_comments_and_other_entries(), entry_hash(), env_syntax_round_trips(), FILES, from_native() (+10 more)

### Community 20 - "Dirs"
Cohesion: 0.11
Nodes (11): second_taker_is_refused_until_release(), take_within(), Dirs, delete_local_state(), print_plan(), purge_dir(), purge_keeps_the_folder_of_the_binary(), remove_agent() (+3 more)

### Community 21 - "manifest.rs"
Cohesion: 0.09
Nodes (23): check_paths_entry(), check_relative(), checks_skill_md_exists(), err(), every_git_field_rejects_options_and_credentials(), FULL, git_paths_become_one_skill_per_folder(), git_paths_checks_each_folder() (+15 more)

### Community 22 - "saude-segredos.js"
Cohesion: 0.10
Nodes (39): askBefore(), askReplace(), clearMessages(), content(), define, draw(), failure, fieldError() (+31 more)

### Community 23 - "agsync-core/src/report.rs"
Cohesion: 0.11
Nodes (21): agent_targeting(), targets(), agents(), claude_config_dir_elsewhere_is_not_seen_by_opencode(), diff_view(), duplicate_items(), Inputs, needed_builds() (+13 more)

### Community 24 - "tests/plugins.rs"
Cohesion: 0.09
Nodes (46): claude_missing(), git(), commit_team(), git_runs(), imported_manifest_is_fetched_once_per_commit(), imports_follow_profiles_and_the_imported_branch(), team_repo(), team_yaml() (+38 more)

### Community 25 - "rollback_reviewed.rs"
Cohesion: 0.21
Nodes (22): Untouched, a_reviewed_rollback_applies_the_previous_commit_and_records_it(), a_reviewed_rollback_is_refused_when_only_the_target_differs(), a_reviewed_rollback_is_refused_when_the_history_moved_after_the_review(), a_reviewed_rollback_whose_previous_commit_cannot_be_read_is_refused(), a_reviewed_rollback_without_a_previous_commit_is_refused_with_nothing_written(), an_applied_reviewed_rollback_serializes_with_the_applied_result_under_its_key(), codex_config() (+14 more)

### Community 26 - "src/legacy/windows.rs"
Cohesion: 0.07
Nodes (8): broadcast_environment_change(), command_line(), delete_user_var(), kill_trees(), process_ids(), system32(), Task, UserVar

### Community 27 - "json_config.rs"
Cohesion: 0.07
Nodes (25): Antigravity, entry_hash(), installed_plugin_needs_the_mark_of_the_same_spec(), MARK, reads_and_writes_mcp_config_without_cli(), to_spec(), URL_KEY, creates_a_missing_or_blank_file() (+17 more)

### Community 28 - "mock.js"
Cohesion: 0.11
Nodes (34): agents, appliedAt, apply(), asStatus, autostartSet(), checkNow(), commands, done (+26 more)

### Community 29 - "PluginSpec"
Cohesion: 0.13
Nodes (10): add_args(), add_args_pass_ref_only_when_given(), AddedMarketplace, Codex, Installed, Marketplace, marketplaces(), PluginList (+2 more)

### Community 30 - "src/report.rs"
Cohesion: 0.23
Nodes (16): AgentChanges, ChangeView, DiffView, detail_note(), diff(), imported_items_name_their_origin(), manual(), origin_note() (+8 more)

### Community 32 - "applog/tests.rs"
Cohesion: 0.13
Nodes (30): apply_lines(), clean(), path(), a_clean_apply_is_one_info_line(), a_git_error_that_quotes_the_repo_url_does_not_leak_its_credential(), a_line_has_time_level_and_text(), a_missing_secrets_file_is_no_secrets(), a_secret_at_the_cut_is_masked_before_cutting_not_left_in_half() (+22 more)

### Community 34 - "tests/check.rs"
Cohesion: 0.23
Nodes (19): a_changed_secret_is_news_at_the_same_commit_and_named_without_its_value(), a_changed_secret_is_shown_apart_from_drift_and_reapplied_without_conflict(), a_changed_secret_on_an_entry_edited_by_hand_stays_manual_drift(), a_check_at_the_same_commit_rewrites_an_unreadable_pending_file(), a_lost_key_makes_every_item_with_a_secret_pending_and_apply_settles_it(), an_old_state_without_prints_is_no_news_until_the_next_apply(), busy_lock_makes_check_quiet_and_apply_wait(), check_records_news_once_and_apply_clears_it() (+11 more)

### Community 35 - "tauri.conf.json"
Cohesion: 0.05
Nodes (39): app, security, windows, withGlobalTauri, cwd, script, cwd, script (+31 more)

### Community 36 - "startup/tests.rs"
Cohesion: 0.11
Nodes (23): desktop_entry_on(), desktop_turned_off(), entry(), is_on(), set(), gnome_turns_it_off_with_its_own_key(), kde_turns_it_off_with_hidden(), spaces_around_the_equal_sign_and_crlf_still_count() (+15 more)

### Community 37 - "secret/mod.rs"
Cohesion: 0.09
Nodes (35): a_command_masks_what_was_resolved_and_keeps_the_shell_code(), a_command_shows_shell_code_between_scheme_and_at_as_it_is(), a_command_still_masks_a_credential_of_a_url(), a_log_line_masks_a_password_with_shell_characters(), env_wins_over_file(), file_values(), file_values_are_those_of_secrets_env_and_of_the_environment_for_its_names(), finds_refs() (+27 more)

### Community 38 - "primeiro-uso.test.js"
Cohesion: 0.17
Nodes (7): settle(), answers, fillAndTest(), invalid, reachable, screen, unreachable

### Community 39 - "tests/opencode.rs"
Cohesion: 0.10
Nodes (27): count(), end_to_end_with_real_claude(), ENV_SECRET, FILE_SECRET, HELLO, SECRET, yaml(), config_text() (+19 more)

### Community 40 - "historico.js"
Cohesion: 0.14
Nodes (31): stamp(), backupsPanel(), checksPanel(), content(), draw(), errorView(), loadingView(), message() (+23 more)

### Community 41 - "./erro.js?banner"
Cohesion: 0.12
Nodes (26): button(), ./erro.js?banner, build(), counts, describeFailure(), dismiss(), failureKey(), install() (+18 more)

### Community 42 - "main.js"
Cohesion: 0.14
Nodes (26): restore(), announceScreen(), head(), learnConfigured(), load(), main, nav, placeholder() (+18 more)

### Community 43 - "src/check.rs"
Cohesion: 0.26
Nodes (12): a_busy_lock_is_reported_not_run(), check(), check_in(), check_outcome(), mark_success(), Outcome, Busy, Done (+4 more)

### Community 44 - "agsync-desktop/src/main.rs"
Cohesion: 0.08
Nodes (45): StatusView, error(), info(), location(), app_exe(), autostart(), autostart_set(), check_now() (+37 more)

### Community 45 - "src/init.rs"
Cohesion: 0.17
Nodes (16): Access, Reachable, Unreachable, FirstApply, Applied, Failed, NoTty, Unreachable (+8 more)

### Community 46 - "Cmd"
Cohesion: 0.06
Nodes (38): collect(), HEARD, line(), lines_reach_the_sink_in_order_with_their_stream(), err!, out!, set_sink(), Sink (+30 more)

### Community 47 - "state.rs"
Cohesion: 0.12
Nodes (14): AGENTS, Detect, a_failed_re_apply_or_rollback_keeps_the_rollback_target(), a_new_commit_keeps_the_one_before_as_previous(), a_partial_apply_makes_the_last_clean_commit_the_rollback_target(), keys(), LinkMode, Copy (+6 more)

### Community 48 - "env"
Cohesion: 0.06
Nodes (30): env, name, runs-on, steps, concurrency, cancel-in-progress, group, GH_REPO (+22 more)

### Community 49 - "secret_reapply.rs"
Cohesion: 0.25
Nodes (8): a_no_keeps_the_old_value_pending_and_a_yes_rewrites_only_the_users(), Answer, answer(), codex_config(), enter(), NEW, OLD, YAML

### Community 50 - "TempDir"
Cohesion: 0.18
Nodes (20): desired(), git_items_use_checkout_and_sha(), held_sources_are_left_out(), linked_skill_with_trailing_slash_is_held(), mcp_with_missing_secret_is_held(), names(), remote_skill_with_missing_checkout_is_held_alone(), selects_by_profile_and_agent() (+12 more)

### Community 51 - "task.rs"
Cohesion: 0.21
Nodes (13): check_args(), conhost(), escape(), schtasks(), system32(), tag(), task_xml(), TaskScheduler (+5 more)

### Community 52 - "compose.rs"
Cohesion: 0.28
Nodes (17): command(), compose_yaml(), Composed, content_matches_the_ref_not_head(), excludes_only_that_origin(), imported_git_skill_clashing_with_mcp_source_is_dropped(), imported_local_paths_are_skipped(), imported_mcps_read_only_allowed_secrets() (+9 more)

### Community 53 - "tests/init.rs"
Cohesion: 0.22
Nodes (12): codex_env(), init_applies_without_asking_when_agsync_yaml_sets_silent_update(), init_silent_update_applies_without_a_tty(), init_silent_update_reports_failures_and_keeps_state_consistent(), init_silent_update_with_nothing_pending_ends_normally(), init_with_profiles_asks_only_for_the_url(), init_with_url_asks_only_for_profiles_and_keeps_the_ref(), init_without_a_tty_skips_the_first_apply() (+4 more)

### Community 54 - "check"
Cohesion: 0.09
Nodes (25): name, runs-on, steps, strategy, CHECK_JSONSCHEMA, jobs, check, manifests (+17 more)

### Community 55 - "shell/mod.rs"
Cohesion: 0.12
Nodes (28): appends_once_and_replaces_in_place(), BEGIN, END, has_block(), line_start(), removal_restores_the_rest_exactly(), split(), with_block() (+20 more)

### Community 56 - "bandeja.js"
Cohesion: 0.14
Nodes (30): content(), draw(), errorView(), ICONS, icons(), megabytes(), updateAsked(), updateDialog() (+22 more)

### Community 57 - "saude.js"
Cohesion: 0.15
Nodes (26): FAILURES, fixLabel(), fixOf(), levelOf(), LEVELS, reinstallSummary(), summary(), banner() (+18 more)

### Community 58 - "promote"
Cohesion: 0.07
Nodes (26): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, promote, name (+18 more)

### Community 59 - "sync"
Cohesion: 0.07
Nodes (26): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, sync, name (+18 more)

### Community 60 - "src/legacy/linux.rs"
Cohesion: 0.14
Nodes (12): ExportLine, has_export(), is_export(), Linux, only_the_export_line_goes(), unit_dir(), Units, units() (+4 more)

### Community 61 - "retention.rs"
Cohesion: 0.14
Nodes (24): describe_hides_values(), dir_is_replaced_in_command_args_and_env_only(), json_matches_claude_shape(), keys(), YAML, a_backups_failure_still_prunes_the_logs_and_is_reported(), a_file_and_a_folder_of_the_same_label_are_counted_apart(), a_folder_in_logs_named_like_a_build_log_is_kept() (+16 more)

### Community 62 - "path_with"
Cohesion: 0.17
Nodes (24): path_with(), DOCTOR, doctor_output_is_stable(), normalize(), setup(), YAML, a_wrapper_next_to_agsync_in_the_same_folder_is_not_another_install(), agsync_in() (+16 more)

### Community 63 - "report/view.rs"
Cohesion: 0.19
Nodes (17): Origins, a_build_escapes_bidi_in_its_repo_ref_and_origin(), a_build_escapes_every_bidi_character_of_its_commands(), a_build_escapes_invisible_and_line_breaking_characters_of_its_commands(), a_build_escapes_lookalike_and_blank_looking_characters_of_its_commands(), a_build_masks_a_credential_url_and_escapes_bidi_in_the_same_command(), a_build_never_shows_a_token_in_its_repo_commands_or_origin(), a_build_shows_bidi_and_control_characters_of_its_commands_escaped() (+9 more)

### Community 64 - "Version"
Cohesion: 0.08
Nodes (17): a_failure_in_an_event_never_quotes_a_token(), TOKEN, highest_semver_tag_wins(), highest_tag(), latest(), number(), RELEASES_URL, RELEASES_VAR (+9 more)

### Community 65 - "pending.rs"
Cohesion: 0.05
Nodes (69): embed(), main(), AgentView, detect_agents(), items(), ItemStatus, Changed, Manual (+61 more)

### Community 66 - "doctor.rs"
Cohesion: 0.06
Nodes (71): a_timeout_gets_no_tls_or_auth_hint(), Check, check_agents(), check_backups(), check_config_repo(), check_git(), check_items(), check_private() (+63 more)

### Community 67 - "source.rs"
Cohesion: 0.17
Nodes (19): a_failing_build_keeps_its_exit_line_and_the_error_names_the_log(), build(), build_failure_leaves_checkout_unbuilt_and_names_log(), build_id(), build_ok_marks_and_logs(), BUILT_MARK, checkout_dir(), copy_redacted() (+11 more)

### Community 68 - "deliver.rs"
Cohesion: 0.18
Nodes (19): an_entry_without_refs_has_no_prints(), codex_keeps_refs_only_in_its_native_spots(), env_only_secrets_are_never_printed(), env_refs_stay_for_expanding_agents_and_file_values_are_written(), ENV_VAR, KeepsRef, McpWant, missing_hint() (+11 more)

### Community 69 - "updates"
Cohesion: 0.09
Nodes (21): update-types, update-types, include, prefix, actions-minor-patch, cargo-minor-patch, npm-minor-patch, update-types (+13 more)

### Community 70 - "steps"
Cohesion: 0.09
Nodes (21): name, runs-on, steps, BASE_SHA, HEAD_SHA, PR_TITLE, jobs, check (+13 more)

### Community 71 - "linux_real.rs"
Cohesion: 0.15
Nodes (16): apply_uses_private_modes_symlinks_and_sh(), codex_env(), dirs_of(), hook_runs_in_real_interactive_bash_zsh_and_fish(), mode(), notification_daemon_running(), notify_send_shows_a_real_notification(), source_repo() (+8 more)

### Community 72 - "systemd.rs"
Cohesion: 0.24
Nodes (10): exec_line(), long_path_with_spaces_and_parentheses_is_one_quoted_word(), quote(), service_runs_check_with_frozen_path(), service_text(), status_compares_exec_start(), systemctl(), Systemd (+2 more)

### Community 73 - "tests/update.rs"
Cohesion: 0.22
Nodes (31): a_leftover_update_json_is_ignored_by_hook_status_and_doctor(), agsync_copy(), ASSET, check_neither_records_nor_notifies_a_new_version(), check_with_a_leftover_update_json_leaves_it_alone_and_stays_quiet(), CURRENT, fake_scoop(), make_executable() (+23 more)

### Community 74 - "command"
Cohesion: 0.23
Nodes (17): comment(), cron_line(), every(), exec_line(), line_only_runs_the_script(), long_path(), marked(), read_table() (+9 more)

### Community 75 - "history.rs"
Cohesion: 0.16
Nodes (21): applied_items(), backup(), backups(), BackupView, check_line(), CheckLevel, Error, Info (+13 more)

### Community 76 - "agsync_path.rs"
Cohesion: 0.27
Nodes (13): ELSEWHERE, from_scoop(), from_winget(), none_or_one_is_no_warning(), off_windows_no_windows_package_manager_is_named(), paths(), removal(), SCOOP (+5 more)

### Community 77 - "fake_agents.rs"
Cohesion: 0.21
Nodes (18): assert_first_apply(), calls(), codex_add_plain(), codex_and_hermes_against_fake_clis(), CODEX_FIXTURE, codex_servers(), codex_text(), ENV_REF (+10 more)

### Community 78 - "schedule/mod.rs"
Cohesion: 0.08
Nodes (23): current_exe(), Cron, FileScheduler, Linux, current_frozen_path(), describe(), for_this_machine(), frozen_path() (+15 more)

### Community 79 - "applog.rs"
Cohesion: 0.12
Nodes (15): Admit, Drop, Log, core_line(), Level, Error, Info, Limiter (+7 more)

### Community 80 - "style.test.js"
Cohesion: 0.08
Nodes (26): devDependencies, @fontsource/ibm-plex-mono@^5.3.0, @fontsource/ibm-plex-sans@^5.3.0, @fontsource/space-grotesk@^5.3.0, vite@^8.4.1, name, private, scripts (+18 more)

### Community 81 - "fake_agent.rs"
Cohesion: 0.29
Nodes (17): agy(), catalog(), clone(), codex(), codex_entry(), codex_plugin(), env_dir(), hermes() (+9 more)

### Community 82 - "test-installed-cli.ps1"
Cohesion: 0.22
Nodes (15): Check(), Check-NoWindow(), Invoke-Agsync(), Restore-Env(), Set-EnvVar(), Set-Sandbox(), Test-Hook(), Test-RealScheduler() (+7 more)

### Community 84 - "secret/view.rs"
Cohesion: 0.24
Nodes (15): file_path(), applied(), dirs(), nothing_set_and_nothing_applied_is_an_empty_table(), references(), Row, rows_join_the_file_and_the_yaml_and_say_who_asks(), set() (+7 more)

### Community 85 - "read_dacl"
Cohesion: 0.19
Nodes (9): is_private(), only_user(), only_user_allowed(), owner_only(), protected(), read_dacl(), token_user(), user_sid() (+1 more)

### Community 86 - "import_cache.rs"
Cohesion: 0.28
Nodes (17): read_remote(), age(), corrupt_entry_is_a_miss(), entry(), evict(), evicts_only_old_entries(), hit_marks_use_at_most_once_a_day(), load() (+9 more)

### Community 87 - "apply/tests.rs"
Cohesion: 0.08
Nodes (52): a_build_that_moved_since_the_review_is_refused_naming_it(), a_build_the_review_never_showed_is_refused_naming_it(), a_build_whose_commands_changed_at_the_same_sha_is_refused_naming_it(), a_changed_secret_is_reapplied_and_the_written_print_follows_it(), a_changed_secret_on_a_hand_edited_entry_is_still_manual_drift(), a_clean_apply_keeps_only_the_newest_copies_of_each_label(), a_first_ever_partial_apply_records_no_commit(), a_hand_edit_that_only_touches_the_secret_value_is_manual_drift() (+44 more)

### Community 88 - "attributes"
Cohesion: 0.11
Nodes (17): substitute(), substitutes_known_refs_only(), description, label, options, placeholder, render, value (+9 more)

### Community 89 - "with"
Cohesion: 0.12
Nodes (17): with, body_path, cache, cache-dependency-path, fail_on_unmatched_files, fetch-depth, fetch-tags, files (+9 more)

### Community 90 - "init_golden.rs"
Cohesion: 0.21
Nodes (16): ASKED_OUT, init_questions_output_is_stable(), init_silent_update_output_is_stable(), init_unreachable_repo_output_is_stable(), init_without_a_tty_output_is_stable(), init_without_answers_output_is_stable(), names(), NO_ANSWER_ERR (+8 more)

### Community 91 - "Leftover"
Cohesion: 0.17
Nodes (11): ApmDir, leftover(), Leftover, manual_commands(), migrate_legacy(), print_commands(), print_found(), System (+3 more)

### Community 92 - "secret/file.rs"
Cohesion: 0.22
Nodes (13): restrict(), create_private(), file_is_private_and_round_trips(), list(), names(), restrict(), SecretEntry, set() (+5 more)

### Community 93 - "Leftover"
Cohesion: 0.28
Nodes (5): is_proxy(), leftovers(), NAME, only_a_stdio_entry_running_1mcp_is_the_proxy(), ProxyEntry

### Community 94 - "reapply.rs"
Cohesion: 0.30
Nodes (11): changed_secrets(), items(), keep_only(), Outcome, Applied, Declined, plan(), Planned (+3 more)

### Community 95 - "Manifest"
Cohesion: 0.36
Nodes (6): names(), check_agents(), check_git_url(), check_name(), check_ref(), Manifest

### Community 96 - "apply_golden.rs"
Cohesion: 0.18
Nodes (13): apply(), apply_output_is_stable(), BROKEN, BROKEN_MCP, BUILT, CLEANED, CODEX_FIXTURE, FIRST (+5 more)

### Community 97 - "tests/legacy/linux.rs"
Cohesion: 0.22
Nodes (7): active(), APM_HINT, BASHRC, Fake, systemctl(), Units, vars()

### Community 98 - "hermes.rs"
Cohesion: 0.24
Nodes (11): CONFIG, entry_hash(), home_dir(), legacy_hermes_folder_is_only_flagged_on_windows(), legacy_home(), native(), reads_one_entry(), reads_yaml_entries_and_builds_json_for_config_set() (+3 more)

### Community 99 - "selected"
Cohesion: 0.20
Nodes (9): compose(), Merge, Owners, Remotes, Remotes<'a>, Import, profile_selection(), selected() (+1 more)

### Community 100 - "plan.rs"
Cohesion: 0.12
Nodes (26): Action, Add, Adopt, Conflict, Forget, Keep, Overwrite, Remove (+18 more)

### Community 101 - "version"
Cohesion: 0.40
Nodes (5): version, version, name, outputs, runs-on

### Community 102 - "test-windows-installer.ps1"
Cohesion: 0.32
Nodes (20): Check(), Get-MachinePath(), Get-MsiEntries(), Get-NsisVersion(), Get-RawPath(), Get-UserPath(), Measure-Entry(), Set-NewPath() (+12 more)

### Community 103 - "secret_set.rs"
Cohesion: 0.27
Nodes (13): a_secret_nobody_uses_is_only_saved(), a_user_edited_by_hand_is_left_for_apply(), an_unreadable_pending_file_is_replaced_by_a_format_1_file_without_a_tty(), codex_config(), FUTURE, NEW, OLD, set() (+5 more)

### Community 104 - "cleanup.rs"
Cohesion: 0.35
Nodes (11): clean_caches(), clean(), clean_removes_stale_dirs_and_empty_names(), pair(), remove(), rule_keeps_only_pairs_in_state(), stale(), tracked() (+3 more)

### Community 105 - "app_update/tests.rs"
Cohesion: 0.16
Nodes (26): a_latest_json_that_is_not_json_is_refused_without_downloading(), a_latest_json_with_no_newer_version_says_so(), a_latest_json_without_this_platform_is_refused(), a_missing_app_file_fails_the_download_and_says_nothing_was_replaced(), a_newer_version_in_latest_json_is_found(), a_release_without_latest_json_fails_the_ask(), a_release_without_latest_json_says_so(), a_signature_that_is_not_a_signature_is_refused() (+18 more)

### Community 106 - "jobs"
Cohesion: 0.11
Nodes (18): name, needs, uses, concurrency, cancel-in-progress, group, env, GIT_CLIFF_VERSION (+10 more)

### Community 107 - "include"
Cohesion: 0.15
Nodes (13): name, needs, runs-on, strategy, asset, binary, bundles, cli (+5 more)

### Community 108 - "env"
Cohesion: 0.22
Nodes (20): steps, steps, CHECK_JSONSCHEMA, PATCHELF, TAURI_SIGNING_PRIVATE_KEY, TAURI_SIGNING_PRIVATE_KEY_PASSWORD, WINGET_TOKEN, steps (+12 more)

### Community 109 - "tests/hook.rs"
Cohesion: 0.14
Nodes (16): open(), hook_prints_pending_and_starts_an_overdue_check(), hook_with_a_corrupt_or_future_pending_file_prints_nothing_and_exits_zero(), median(), median_extra_millis(), run_millis(), setup(), wait_for() (+8 more)

### Community 110 - "prompt_golden.rs"
Cohesion: 0.25
Nodes (8): APPLY_NO_TTY, APPLY_YES, confirmation_output_is_stable(), HOOK_NO_TTY, PLAN, run(), setup(), UNINSTALL_NO_TTY

### Community 111 - "body"
Cohesion: 0.17
Nodes (11): description, label, body, attributes, id, type, validations, description (+3 more)

### Community 112 - "test-merge-pr.sh"
Cohesion: 0.20
Nodes (11): expect(), expect_log(), GH_CALLS, GH_MERGE_STATE, GH_PR_STATE, GH_REPLIES, GH_TOKEN, MERGE_PR_ATTEMPTS (+3 more)

### Community 113 - "Machine"
Cohesion: 0.23
Nodes (9): check_access(), Probe, probe(), unreachable(), Yaml, Invalid, Valid, Machine (+1 more)

### Community 114 - "command"
Cohesion: 0.11
Nodes (13): enter(), the_assistant_schedules_the_cli_and_hooks_only_the_marked_shells(), enter(), FILE_SECRET, machine(), no_output_carries_a_token_or_a_secret(), OTHER_TOKEN, TOKEN (+5 more)

### Community 115 - "skills.rs"
Cohesion: 0.52
Nodes (6): active_names(), entries(), lists_copies_and_foreign_links_but_not_agsync_links(), print(), skill_dirs(), read_manifest()

### Community 116 - "Chamoouske.agsync.installer.yaml"
Cohesion: 0.15
Nodes (12): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, ProductCode, InstallerType, ManifestType (+4 more)

### Community 117 - "linux_schedule_chain.rs"
Cohesion: 0.21
Nodes (12): Cleanup, cron_has(), long_dirs(), probe(), read_crontab(), restore_crontab(), set_path(), systemd_then_cron_then_nothing() (+4 more)

### Community 118 - "tests/legacy/windows.rs"
Cohesion: 0.29
Nodes (9): APM_HINT, create_task(), escape(), Fake, pings(), powershell(), schtasks(), user_var() (+1 more)

### Community 120 - "desktop"
Cohesion: 0.20
Nodes (10): run, defaults, name, needs, runs-on, strategy, desktop, shell (+2 more)

### Community 121 - "winget"
Cohesion: 0.20
Nodes (12): GH_TOKEN, VERSION, winget, env, env, env, env, environment (+4 more)

### Community 122 - "toast.rs"
Cohesion: 0.17
Nodes (8): AUMID, escape(), real_toast(), TAG, Toast, toast_xml(), xml_escapes_text(), xml_escapes_title_and_quotes_and_is_well_formed()

### Community 123 - "src/hook.rs"
Cohesion: 0.16
Nodes (8): detach(), last_success(), check_overdue(), hook(), modified(), older_than(), start_check(), COUNTER

### Community 125 - "publish"
Cohesion: 0.25
Nodes (8): publish, permissions, contents, if, name, needs, permissions, runs-on

### Community 126 - "test-manifests.sh"
Cohesion: 0.29
Nodes (7): AGSYNC_PACKAGING_DIR, AGSYNC_RELEASE_BASE_URL, expect(), reset(), test-manifests.sh script, update-manifests.sh script, sha_of()

### Community 127 - "Context"
Cohesion: 0.22
Nodes (7): Context, Desired, mcp_spec(), skill_hash(), SkillSrc, Want, state_key()

### Community 128 - "merge-pr.sh"
Cohesion: 0.52
Nodes (6): fail(), finish_merged_or_auto(), log_state(), pr_field(), run_merge(), merge-pr.sh script

### Community 129 - ".skill_source"
Cohesion: 0.30
Nodes (5): Fetched, mcp_source(), McpSource, Resolved, SkillSource

### Community 130 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 131 - "test-patchelf-keep-sidecar.sh"
Cohesion: 0.47
Nodes (5): CALLS, check(), REAL_PATCHELF, test-patchelf-keep-sidecar.sh script, via_parent()

### Community 132 - "src/prompt.rs"
Cohesion: 0.14
Nodes (12): print_event(), secret_list(), secret_set(), main(), an_empty_answer_is_yes_when_yes_is_the_default(), ask(), from_flag(), Terminal (+4 more)

### Community 133 - "pathbuf"
Cohesion: 0.10
Nodes (18): detect(), Host, Native, detects_wsl_from_release_or_variable(), doctor_says_wsl_uses_the_linux_home(), is_wsl(), mount_root(), never_notifies() (+10 more)

### Community 134 - "test-user-path.ps1"
Cohesion: 0.70
Nodes (4): Expect(), Get-TestPath(), Invoke-UserPath(), Set-TestPath()

### Community 135 - "check-manifests.sh"
Cohesion: 0.60
Nodes (4): check_published(), fail(), field(), check-manifests.sh script

### Community 136 - "test-check-bundles.sh"
Cohesion: 0.83
Nodes (3): expect(), make_bundles(), test-check-bundles.sh script

### Community 137 - "test-deb-prerm.sh"
Cohesion: 0.83
Nodes (3): check(), run(), test-deb-prerm.sh script

### Community 138 - "notices_golden.rs"
Cohesion: 0.39
Nodes (6): hook_prints_pending_and_no_new_version(), lines(), other_commands_warn_first(), PENDING, setup(), UPDATE

### Community 145 - "key.rs"
Cohesion: 0.28
Nodes (9): a_broken_key_file_is_replaced(), BLOCK, from_hex(), hex(), hmac_matches_rfc_4231_case_2(), hmac_sha256(), key_is_created_once_private_and_reused(), LEN (+1 more)

### Community 161 - "agsync-core"
Cohesion: 0.67
Nodes (3): agsync, agsync-core, agsync-desktop

### Community 162 - "super"
Cohesion: 0.16
Nodes (4): default_interval(), Watched, still_at_sha(), Watch

### Community 163 - "painel.test.js"
Cohesion: 0.48
Nodes (5): checkAnswer, checked(), settle(), show(), times()

### Community 164 - "report_golden.rs"
Cohesion: 0.31
Nodes (7): CODEX_FIXTURE, DIFF, normalize(), setup(), source(), STATUS, status_and_diff_output_is_stable()

### Community 165 - "command"
Cohesion: 0.11
Nodes (14): graphical(), needs_a_display(), NotifySend, var(), command(), echo_and_exit(), every_spawn_in_core_goes_through_command(), has_console_window() (+6 more)

### Community 166 - "manifests"
Cohesion: 0.25
Nodes (8): manifests, environment, if, name, needs, permissions, runs-on, pull-requests

### Community 167 - "home"
Cohesion: 0.14
Nodes (4): Bash, posix_body(), sh_quote(), Zsh

### Community 168 - "src/apply.rs"
Cohesion: 0.22
Nodes (11): init_confirm(), init_plan(), InitPlan, Ready, Skipped, silent_update_never_skips_confirming_an_imported_build(), apply(), finish() (+3 more)

### Community 170 - "test-check-release-ref.sh"
Cohesion: 0.83
Nodes (3): expect(), expect_output(), test-check-release-ref.sh script

### Community 171 - "init_probe.rs"
Cohesion: 0.35
Nodes (9): a_reachable_repo_with_a_valid_yaml_says_its_commit_and_profiles(), a_repo_without_yaml_is_invalid_not_unreachable(), a_yaml_that_does_not_validate_is_said_with_its_error(), an_unreachable_repo_gives_the_git_output_without_the_token(), dirs(), machine(), repo(), saving_needs_a_url_and_valid_profiles() (+1 more)

### Community 172 - "private_dir"
Cohesion: 0.67
Nodes (3): restrict_dir(), private_dir(), private_dir_covers_files_copied_in()

### Community 173 - "dom-de-teste.js"
Cohesion: 0.31
Nodes (3): answering(), installDom(), calls

### Community 174 - "init_steps.rs"
Cohesion: 0.25
Nodes (3): enter(), No, run_returns_each_step_as_data()

### Community 175 - "plugin.rs"
Cohesion: 0.29
Nodes (9): clone_url_expands_github_shorthand_only(), hash_is_stable_and_has_no_secret(), local_key(), local_marketplace_has_no_ref_in_description(), opencode_package_uses_git_plus_and_ref(), repo_key(), repo_keys_compare_urls_and_shorthand(), same_repo() (+1 more)

### Community 176 - "saude.test.js"
Cohesion: 0.20
Nodes (5): answers, doctor, logged, main, withFix

### Community 177 - "legacy.rs"
Cohesion: 0.29
Nodes (11): backup_dir(), CODEX, HERMES, init_with_tdd(), migrate_legacy_backs_up_and_removes_the_old_setup(), OPENCODE, plant_agents(), plant_home() (+3 more)

### Community 178 - "secret_saude.rs"
Cohesion: 0.21
Nodes (8): enter(), fixes(), FROM_ENV, NEXT, row(), secrets_are_listed_and_set_and_no_value_reaches_the_window(), VALUE, YAML

### Community 180 - "on"
Cohesion: 0.40
Nodes (5): on, push, workflow_dispatch, branches, paths-ignore

### Community 181 - "RefSpot"
Cohesion: 0.25
Nodes (7): keeps_ref(), RefSpot, Arg, Command, Env, Header, Url

### Community 182 - "stale.rs"
Cohesion: 0.53
Nodes (10): a_changed_value_names_the_secret_and_the_items(), a_secret_removed_from_the_file_is_no_news(), an_old_state_without_prints_is_no_news(), file(), key(), Stale, stale(), state_with() (+2 more)

### Community 183 - "home"
Cohesion: 0.46
Nodes (4): default_config(), default_data(), env_dir(), home()

### Community 186 - "fake_bin"
Cohesion: 0.15
Nodes (25): fake_bin(), a_clean_apply_after_partial_ones_keeps_the_last_clean_commit_as_previous(), a_first_ever_partial_apply_leaves_nothing_to_roll_back(), args(), broken_yaml(), checkouts(), codex_args(), manifest() (+17 more)

### Community 187 - "test-check-master-pr.sh"
Cohesion: 0.70
Nodes (4): expect(), expect_output(), expect_raw(), test-check-master-pr.sh script

### Community 188 - "test-updater-manifest.sh"
Cohesion: 0.90
Nodes (4): check(), expect(), field(), test-updater-manifest.sh script

### Community 189 - "tests/antigravity.rs"
Cohesion: 0.17
Nodes (15): antigravity_gets_mcps_skills_and_plugins(), config(), FIXTURE, gemini_dir(), last_call(), REF, SECRET, servers() (+7 more)

### Community 192 - "Mcp"
Cohesion: 0.50
Nodes (3): unlisted_secret(), Mcp, Source

### Community 194 - "find"
Cohesion: 0.18
Nodes (15): current(), Fish, fish_quote(), missing_requires(), requires_lookup(), candidates(), extensions(), find() (+7 more)

### Community 197 - "agsync-core/src/init.rs"
Cohesion: 0.17
Nodes (22): first_apply(), Hook, hook(), Failed, NoTty, Offered, Options, Outcome (+14 more)

## Knowledge Gaps
- **129 isolated node(s):** `agsync`, `Skipped`, `Ready`, `BuildStarted`, `BuildDone` (+124 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 1027 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **33 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Dirs` connect `Dirs` to `checklog.rs`, `.skill_source`, `tray/tests.rs`, `src/prompt.rs`, `Event`, `history/tests.rs`, `agsync-core/src/apply.rs`, `agsync-core/src/report.rs`, `applog/tests.rs`, `src/apply.rs`, `src/check.rs`, `agsync-desktop/src/main.rs`, `src/init.rs`, `init_probe.rs`, `secret_reapply.rs`, `secret_saude.rs`, `home`, `shell/mod.rs`, `retention.rs`, `pending.rs`, `doctor.rs`, `agsync-core/src/init.rs`, `history.rs`, `schedule/mod.rs`, `applog.rs`, `secret/view.rs`, `apply/tests.rs`, `Leftover`, `reapply.rs`, `cleanup.rs`, `tests/hook.rs`, `Machine`, `skills.rs`, `src/hook.rs`?**
  _High betweenness centrality (0.057) - this node is a cross-community bridge._
- **Are the 75 inferred relationships involving `git()` (e.g. with `setup()` and `setup()`) actually correct?**
  _`git()` has 75 INFERRED edges - model-reasoned connections that need verification._
- **What connects `agsync`, `Skipped`, `Ready` to the rest of the system?**
  _129 weakly-connected nodes found - possible missing edges._
- **Should `tray/tests.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05414488424197162 - nodes in this community are weakly interconnected._
- **Why does `Env` connect `Env` to `link.rs`, `notices_golden.rs`, `tests/plugins.rs`, `rollback_reviewed.rs`, `tests/check.rs`, `report_golden.rs`, `tests/opencode.rs`, `init_probe.rs`, `init_steps.rs`, `legacy.rs`, `TempDir`, `secret_reapply.rs`, `secret_saude.rs`, `tests/init.rs`, `fake_bin`, `tests/antigravity.rs`, `path_with`, `doctor.rs`, `linux_real.rs`, `tests/update.rs`, `fake_agents.rs`, `init_golden.rs`, `apply_golden.rs`, `tests/legacy/linux.rs`, `secret_set.rs`, `tests/hook.rs`, `prompt_golden.rs`, `command`, `linux_schedule_chain.rs`, `tests/legacy/windows.rs`?**
  _High betweenness centrality (0.046) - this node is a cross-community bridge._
- **Are the 55 inferred relationships involving `path_with()` (e.g. with `setup()` and `setup()`) actually correct?**
  _`path_with()` has 55 INFERRED edges - model-reasoned connections that need verification._
- **Should `link.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06351236146632566 - nodes in this community are weakly interconnected._