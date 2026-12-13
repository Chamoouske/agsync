# Graph Report - mako  (2026-12-13)

## Corpus Check
- 277 files · ~205,140 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 15 file(s) not represented in the graph (top: (none) 7, .toml 3, .manifest 1)

## Summary
- 4123 nodes · 10390 edges · 204 communities (171 shown, 33 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 792 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `4bf1f5a0`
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
- command
- agsync-core/src/rollback.rs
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
- snapshot_cache.rs
- command
- history.rs
- tests/update.rs
- fake_agents.rs
- schedule/mod.rs
- applog.rs
- style.test.js
- fake_agent.rs
- test-installed-cli.ps1
- Adapter
- secret/view.rs
- systray.rs
- import_cache.rs
- apply/tests.rs
- attributes
- with
- init_golden.rs
- Leftover
- secret/file.rs
- history/tests.rs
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
- tests/antigravity.rs
- body
- test-merge-pr.sh
- Action
- toast.rs
- agsync_path.rs
- Chamoouske.agsync.installer.yaml
- linux_schedule_chain.rs
- tests/legacy/windows.rs
- quit/tests.rs
- desktop
- winget
- toast.rs
- style.test.js
- ref_node_assert
- publish
- test-manifests.sh
- stale.rs
- merge-pr.sh
- btreemap
- contact_links
- test-patchelf-keep-sidecar.sh
- src/prompt.rs
- pathbuf
- test-user-path.ps1
- check-manifests.sh
- test-check-bundles.sh
- test-deb-prerm.sh
- Machine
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
- linux_schedule.rs
- test-check-release-ref.sh
- init_probe.rs
- read_dacl
- Leftover
- init_steps.rs
- prompt_golden.rs
- saude.test.js
- RefSpot
- secret_saude.rs
- check-release-ref.sh
- on
- RefSpot
- stale.rs
- redact
- Cli
- backup.rs
- fake_bin
- test-check-master-pr.sh
- test-updater-manifest.sh
- home
- check-master-pr.sh
- updater-manifest.sh
- Mcp
- Task
- notices_golden.rs
- apm.rs
- command
- agsync-core/src/init.rs
- schedule.rs
- Status
- backup.rs
- json
- var_name
- hint

## God Nodes (most connected - your core abstractions)
1. `Env` - 183 edges
2. `git()` - 126 edges
3. `el()` - 109 edges
4. `Dirs` - 100 edges
5. `path_with()` - 94 edges
6. `fake_bin()` - 73 edges
7. `McpSpec` - 59 edges
8. `TempDir` - 54 edges
9. `Manifest` - 44 edges
10. `Confirm` - 42 edges

## Surprising Connections (you probably didn't know these)
- `unreadable_imports_fail_with_origin()` --references--> `fail`  [INFERRED]
  crates/agsync-core/src/compose.rs → .github/workflows/docs.yml
- `substitute()` --references--> `value`  [INFERRED]
  crates/agsync-core/src/secret/mod.rs → .github/ISSUE_TEMPLATE/bug.yml
- `the_limit_of_check_lines_counts_both_files()` --calls--> `lines()`  [INFERRED]
  crates/agsync-core/src/history/tests.rs → tests/notices_golden.rs
- `saving_needs_a_url_and_valid_profiles()` --calls--> `save_new()`  [INFERRED]
  tests/init_probe.rs → crates/agsync-core/src/init.rs
- `saving_writes_a_new_machine_and_never_overwrites_one()` --calls--> `save_new()`  [INFERRED]
  tests/init_probe.rs → crates/agsync-core/src/init.rs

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

## Communities (204 total, 33 thin omitted)

### Community 0 - "checklog.rs"
Cohesion: 0.16
Nodes (32): a_crlf_log_gives_the_time_of_the_last_event(), a_date_past_the_year_9999_has_no_text(), a_failed_check_with_a_multi_line_error_still_gives_its_time(), a_line_of_the_check_log_never_holds_a_secret(), a_line_with_a_malformed_time_is_not_an_event(), a_log_with_only_an_error_through_write_gives_a_time(), a_multi_line_error_in_the_current_log_wins_over_the_rotated_one(), a_single_error_line_gives_its_time() (+24 more)

### Community 1 - "tray/tests.rs"
Cohesion: 0.09
Nodes (59): Action, Health, Panel, Quit, Review, Setup, Update, installs_updates() (+51 more)

### Community 2 - "link.rs"
Cohesion: 0.07
Nodes (48): cache_then_link_then_clear(), clear(), copy_dir(), copy_mode_is_a_full_copy(), copy_refuses_link_loop(), copy_refuses_link_outside(), ensure_cache(), forced_to_fail() (+40 more)

### Community 3 - "snapshot_cache.rs"
Cohesion: 0.13
Nodes (31): a_network_timeout_says_the_remote_did_not_answer(), batch_mode_is_appended_to_the_users_ssh_command(), batch_mode_skips_ssh_that_is_not_openssh(), cached_snapshot_survives_close(), checkout(), clone_fallback_checks_head(), clone_ref(), fetch_sha() (+23 more)

### Community 4 - "quit/tests.rs"
Cohesion: 0.19
Nodes (8): Applying, APPLYING, Quit, AfterApply, Ask, Now, Running, State

### Community 5 - "self_update.rs"
Cohesion: 0.12
Nodes (32): a_binary_under_scoop_apps_was_installed_by_scoop(), curl(), curl_gets_https_or_file_and_nothing_else(), DEFENDER_GUIDE, download(), expected_hash(), finds_the_hash_with_or_without_star(), from_scoop() (+24 more)

### Community 6 - "app_update.rs"
Cohesion: 0.13
Nodes (15): ASK_TIMEOUT, download(), Downloaded, FOUND, look(), LOOK_EVERY, newer(), next_look() (+7 more)

### Community 7 - "command"
Cohesion: 0.13
Nodes (19): enter(), FILE_SECRET, machine(), no_output_carries_a_token_or_a_secret(), OTHER_TOKEN, TOKEN, YAML, BEGIN (+11 more)

### Community 8 - "agsync-core/src/rollback.rs"
Cohesion: 0.15
Nodes (15): ensure_reviewed(), Inputs, a_rollback_runs_only_between_the_commits_the_user_reviewed(), ensure_reviewed(), forget_watch(), ForgetOnYes, plan_view(), Planned (+7 more)

### Community 9 - "el"
Cohesion: 0.10
Nodes (47): addProfiles(), formErrors(), hookSummary(), lastStep(), normalizeProfile(), probeSummary(), schedulerNote(), scheduleSummary() (+39 more)

### Community 10 - "revisao.js"
Cohesion: 0.10
Nodes (56): agentsWithChanges(), canAdopt(), changes(), closing(), conflicts(), countChanges(), describe(), isEmpty() (+48 more)

### Community 11 - "Confirm"
Cohesion: 0.15
Nodes (12): init_plan(), write_first(), answer(), Confirm, confirm(), confirm_follows_the_fake_answer(), confirm_without_answer_names_the_yes_flag(), Fake (+4 more)

### Community 12 - "codex.rs"
Cohesion: 0.10
Nodes (19): cli_args(), cli_only_when_no_env_var_is_passed_through(), Codex, CONFIG, entry_hash(), file_edit_keeps_the_rest_and_round_trips(), Headers, insert_map() (+11 more)

### Community 13 - "Claude"
Cohesion: 0.10
Nodes (8): Cache, Claude, InstalledPlugin, MarketplaceEntry, reads_one_entry_without_type_as_stdio(), reads_servers_and_skills_without_cli(), hash_value(), read_hash_ignores_defaults_and_extra_fields()

### Community 14 - "painel.js"
Cohesion: 0.12
Nodes (46): el(), pill(), withHidden(), ago(), alerts(), appliedStamp(), clock(), counters() (+38 more)

### Community 15 - "deploy"
Cohesion: 0.05
Nodes (41): name, runs-on, steps, concurrency, cancel-in-progress, group, environment, if (+33 more)

### Community 16 - "agsync-core/src/apply.rs"
Cohesion: 0.13
Nodes (30): AfterClean, apply_agent(), apply_mcp(), apply_plugin(), apply_skill(), failed(), managed_plugins(), Event (+22 more)

### Community 17 - "steps"
Cohesion: 0.05
Nodes (40): run, defaults, name, runs-on, steps, strategy, BASE_REF, PATCHELF (+32 more)

### Community 18 - "Env"
Cohesion: 0.08
Nodes (21): Env, backup_dir(), CODEX, HERMES, init_with_tdd(), migrate_legacy_backs_up_and_removes_the_old_setup(), OPENCODE, plant_agents() (+13 more)

### Community 19 - "agent/opencode.rs"
Cohesion: 0.10
Nodes (20): run(), add_args(), config_dir(), cut_keeps_comments_and_other_entries(), entry_hash(), env_syntax_round_trips(), FILES, from_native() (+12 more)

### Community 20 - "Dirs"
Cohesion: 0.07
Nodes (20): detach(), last_success(), check_overdue(), hook(), modified(), older_than(), start_check(), Lock (+12 more)

### Community 21 - "manifest.rs"
Cohesion: 0.08
Nodes (28): unlisted_secret(), agent_targeting(), check_paths_entry(), check_relative(), checks_skill_md_exists(), err(), every_git_field_rejects_options_and_credentials(), FULL (+20 more)

### Community 22 - "saude-segredos.js"
Cohesion: 0.10
Nodes (38): askBefore(), askReplace(), clearMessages(), content(), define, draw(), failure, fieldError() (+30 more)

### Community 23 - "agsync-core/src/report.rs"
Cohesion: 0.15
Nodes (17): agents(), claude_config_dir_elsewhere_is_not_seen_by_opencode(), diff_view(), duplicate_items(), needed_builds(), plan_plugins(), plugin_also_declared_as_mcp_or_skill_is_warned_per_agent(), reach() (+9 more)

### Community 24 - "tests/plugins.rs"
Cohesion: 0.13
Nodes (28): claude_missing(), claude_plugins(), codex(), codex_marketplace_ref(), codex_version(), commit(), has_plugin(), market_yaml() (+20 more)

### Community 25 - "rollback_reviewed.rs"
Cohesion: 0.21
Nodes (22): Untouched, a_reviewed_rollback_applies_the_previous_commit_and_records_it(), a_reviewed_rollback_is_refused_when_only_the_target_differs(), a_reviewed_rollback_is_refused_when_the_history_moved_after_the_review(), a_reviewed_rollback_whose_previous_commit_cannot_be_read_is_refused(), a_reviewed_rollback_without_a_previous_commit_is_refused_with_nothing_written(), an_applied_reviewed_rollback_serializes_with_the_applied_result_under_its_key(), codex_config() (+14 more)

### Community 26 - "src/legacy/windows.rs"
Cohesion: 0.09
Nodes (6): broadcast_environment_change(), command_line(), delete_user_var(), kill_trees(), process_ids(), system32()

### Community 27 - "json_config.rs"
Cohesion: 0.12
Nodes (9): Antigravity, entry_hash(), installed_plugin_needs_the_mark_of_the_same_spec(), MARK, reads_and_writes_mcp_config_without_cli(), to_spec(), URL_KEY, entry_hash() (+1 more)

### Community 28 - "mock.js"
Cohesion: 0.11
Nodes (34): agents, appliedAt, apply(), asStatus, autostartSet(), checkNow(), commands, done (+26 more)

### Community 29 - "PluginSpec"
Cohesion: 0.12
Nodes (10): add_args(), add_args_pass_ref_only_when_given(), AddedMarketplace, Codex, Installed, Marketplace, marketplaces(), PluginList (+2 more)

### Community 30 - "src/report.rs"
Cohesion: 0.25
Nodes (16): AgentChanges, ChangeView, DiffView, StatusView, detail_note(), diff(), imported_items_name_their_origin(), manual() (+8 more)

### Community 32 - "applog/tests.rs"
Cohesion: 0.13
Nodes (30): apply_lines(), clean(), path(), a_clean_apply_is_one_info_line(), a_git_error_that_quotes_the_repo_url_does_not_leak_its_credential(), a_line_has_time_level_and_text(), a_missing_secrets_file_is_no_secrets(), a_secret_at_the_cut_is_masked_before_cutting_not_left_in_half() (+22 more)

### Community 34 - "tests/check.rs"
Cohesion: 0.14
Nodes (29): a_changed_secret_is_news_at_the_same_commit_and_named_without_its_value(), a_changed_secret_is_shown_apart_from_drift_and_reapplied_without_conflict(), a_changed_secret_on_an_entry_edited_by_hand_stays_manual_drift(), a_check_at_the_same_commit_rewrites_an_unreadable_pending_file(), a_lost_key_makes_every_item_with_a_secret_pending_and_apply_settles_it(), an_old_state_without_prints_is_no_news_until_the_next_apply(), busy_lock_makes_check_quiet_and_apply_wait(), check_records_news_once_and_apply_clears_it() (+21 more)

### Community 35 - "tauri.conf.json"
Cohesion: 0.05
Nodes (39): app, security, windows, withGlobalTauri, cwd, script, cwd, script (+31 more)

### Community 36 - "startup/tests.rs"
Cohesion: 0.08
Nodes (36): desktop_entry_on(), desktop_turned_off(), entry(), is_on(), login_exe(), set(), stable_exe(), a_scoop_app_already_under_current_keeps_its_path() (+28 more)

### Community 37 - "secret/mod.rs"
Cohesion: 0.09
Nodes (27): a_command_masks_what_was_resolved_and_keeps_the_shell_code(), a_command_shows_shell_code_between_scheme_and_at_as_it_is(), a_command_still_masks_a_credential_of_a_url(), a_log_line_masks_a_password_with_shell_characters(), env_wins_over_file(), finds_refs(), lookup_remembers_every_value_it_hands_out_whichever_the_source(), MASK (+19 more)

### Community 38 - "primeiro-uso.test.js"
Cohesion: 0.13
Nodes (10): answering(), installDom(), settle(), answers, fillAndTest(), invalid, reachable, screen (+2 more)

### Community 39 - "tests/opencode.rs"
Cohesion: 0.10
Nodes (27): count(), end_to_end_with_real_claude(), ENV_SECRET, FILE_SECRET, HELLO, SECRET, yaml(), config_text() (+19 more)

### Community 40 - "historico.js"
Cohesion: 0.14
Nodes (30): backupsPanel(), checksPanel(), content(), draw(), errorView(), loadingView(), message(), mountHistory() (+22 more)

### Community 41 - "./erro.js?banner"
Cohesion: 0.13
Nodes (26): ./erro.js?banner, build(), counts, describeFailure(), dismiss(), failureKey(), install(), isNoise() (+18 more)

### Community 42 - "main.js"
Cohesion: 0.15
Nodes (23): restore(), announceScreen(), head(), learnConfigured(), load(), main, nav, placeholder() (+15 more)

### Community 43 - "src/check.rs"
Cohesion: 0.26
Nodes (12): a_busy_lock_is_reported_not_run(), check(), check_in(), check_outcome(), mark_success(), Outcome, Busy, Done (+4 more)

### Community 44 - "agsync-desktop/src/main.rs"
Cohesion: 0.08
Nodes (46): Applied, ReviewedBuild, core_line(), info(), location(), record_applied(), app_exe(), apply() (+38 more)

### Community 45 - "src/init.rs"
Cohesion: 0.20
Nodes (13): FirstApply, Applied, Failed, NoTty, Unreachable, first_apply(), init(), print_access() (+5 more)

### Community 46 - "Cmd"
Cohesion: 0.06
Nodes (38): collect(), HEARD, line(), lines_reach_the_sink_in_order_with_their_stream(), err!, out!, set_sink(), Sink (+30 more)

### Community 47 - "state.rs"
Cohesion: 0.12
Nodes (14): SkillSrc, a_failed_re_apply_or_rollback_keeps_the_rollback_target(), a_new_commit_keeps_the_one_before_as_previous(), a_partial_apply_makes_the_last_clean_commit_the_rollback_target(), keys(), LinkMode, Copy, Junction (+6 more)

### Community 48 - "env"
Cohesion: 0.06
Nodes (30): env, name, runs-on, steps, concurrency, cancel-in-progress, group, GH_REPO (+22 more)

### Community 49 - "secret_reapply.rs"
Cohesion: 0.25
Nodes (8): a_no_keeps_the_old_value_pending_and_a_yes_rewrites_only_the_users(), Answer, answer(), codex_config(), enter(), NEW, OLD, YAML

### Community 50 - "TempDir"
Cohesion: 0.13
Nodes (26): Context, Desired, desired(), git_items_use_checkout_and_sha(), held_sources_are_left_out(), linked_skill_with_trailing_slash_is_held(), mcp_spec(), mcp_with_missing_secret_is_held() (+18 more)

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
Cohesion: 0.17
Nodes (19): all(), backup(), Candidate, candidates(), Hooked, AlreadyThere, Declined, Failed (+11 more)

### Community 56 - "bandeja.js"
Cohesion: 0.13
Nodes (32): content(), draw(), errorView(), ICONS, icons(), megabytes(), updateAsked(), updateDialog() (+24 more)

### Community 57 - "saude.js"
Cohesion: 0.16
Nodes (24): FAILURES, fixLabel(), fixOf(), levelOf(), LEVELS, reinstallSummary(), summary(), agoNode() (+16 more)

### Community 58 - "promote"
Cohesion: 0.07
Nodes (26): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, promote, name (+18 more)

### Community 59 - "sync"
Cohesion: 0.07
Nodes (26): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, sync, name (+18 more)

### Community 60 - "src/legacy/linux.rs"
Cohesion: 0.15
Nodes (11): ExportLine, has_export(), is_export(), Linux, only_the_export_line_goes(), unit_dir(), Units, units() (+3 more)

### Community 61 - "retention.rs"
Cohesion: 0.27
Nodes (19): a_backups_failure_still_prunes_the_logs_and_is_reported(), a_file_and_a_folder_of_the_same_label_are_counted_apart(), a_folder_in_logs_named_like_a_build_log_is_kept(), a_name_that_is_not_utf8_is_kept(), a_read_only_backup_is_still_pruned(), builds_of_one_source_at_different_commits_share_a_label(), cache_folders_are_pruned_per_name(), dirs() (+11 more)

### Community 62 - "path_with"
Cohesion: 0.17
Nodes (24): path_with(), DOCTOR, doctor_output_is_stable(), normalize(), setup(), YAML, a_wrapper_next_to_agsync_in_the_same_folder_is_not_another_install(), agsync_in() (+16 more)

### Community 63 - "report/view.rs"
Cohesion: 0.21
Nodes (18): Origins, a_build_escapes_bidi_in_its_repo_ref_and_origin(), a_build_escapes_every_bidi_character_of_its_commands(), a_build_escapes_invisible_and_line_breaking_characters_of_its_commands(), a_build_escapes_lookalike_and_blank_looking_characters_of_its_commands(), a_build_masks_a_credential_url_and_escapes_bidi_in_the_same_command(), a_build_never_shows_a_token_in_its_repo_commands_or_origin(), a_build_shows_bidi_and_control_characters_of_its_commands_escaped() (+10 more)

### Community 64 - "Version"
Cohesion: 0.15
Nodes (7): highest_semver_tag_wins(), highest_tag(), latest(), number(), RELEASES_URL, RELEASES_VAR, Version

### Community 65 - "pending.rs"
Cohesion: 0.05
Nodes (69): embed(), main(), AgentView, detect_agents(), items(), ItemStatus, Changed, Manual (+61 more)

### Community 66 - "doctor.rs"
Cohesion: 0.22
Nodes (22): check_agents(), check_backups(), check_config_repo(), check_git(), check_items(), check_private(), check_remote(), check_schedule() (+14 more)

### Community 67 - "source.rs"
Cohesion: 0.11
Nodes (22): Fetched, mcp_source(), McpSource, a_failing_build_keeps_its_exit_line_and_the_error_names_the_log(), build(), build_failure_leaves_checkout_unbuilt_and_names_log(), build_id(), build_ok_marks_and_logs() (+14 more)

### Community 68 - "deliver.rs"
Cohesion: 0.13
Nodes (21): an_entry_without_refs_has_no_prints(), codex_keeps_refs_only_in_its_native_spots(), env_only_secrets_are_never_printed(), env_refs_stay_for_expanding_agents_and_file_values_are_written(), ENV_VAR, KeepsRef, McpWant, missing_hint() (+13 more)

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

### Community 73 - "snapshot_cache.rs"
Cohesion: 0.15
Nodes (29): age(), checks_out_once_per_url_and_sha(), COMMITTED, committed_at(), dir_age(), entry(), evict(), evicts_only_old_entries() (+21 more)

### Community 74 - "command"
Cohesion: 0.23
Nodes (17): comment(), cron_line(), every(), exec_line(), line_only_runs_the_script(), long_path(), marked(), read_table() (+9 more)

### Community 75 - "history.rs"
Cohesion: 0.16
Nodes (21): applied_items(), backup(), backups(), BackupView, check_line(), CheckLevel, Error, Info (+13 more)

### Community 76 - "tests/update.rs"
Cohesion: 0.20
Nodes (37): a_leftover_update_json_is_ignored_by_hook_status_and_doctor(), agsync_copy(), agsync_copy_in(), ASSET, check_neither_records_nor_notifies_a_new_version(), check_with_a_leftover_update_json_leaves_it_alone_and_stays_quiet(), CURRENT, fake_scoop() (+29 more)

### Community 77 - "fake_agents.rs"
Cohesion: 0.21
Nodes (18): assert_first_apply(), calls(), codex_add_plain(), codex_and_hermes_against_fake_clis(), CODEX_FIXTURE, codex_servers(), codex_text(), ENV_REF (+10 more)

### Community 78 - "schedule/mod.rs"
Cohesion: 0.16
Nodes (16): current_exe(), current_frozen_path(), for_this_machine(), frozen_path(), frozen_path_keeps_existing_dirs_of_this_os_once(), install(), interval(), NAME (+8 more)

### Community 79 - "applog.rs"
Cohesion: 0.11
Nodes (18): Admit, Drop, Log, error(), Level, Error, Info, Limiter (+10 more)

### Community 80 - "style.test.js"
Cohesion: 0.15
Nodes (16): devDependencies, @fontsource/ibm-plex-mono@^5.3.0, @fontsource/ibm-plex-sans@^5.3.0, @fontsource/space-grotesk@^5.3.0, vite@^8.4.1, name, private, scripts (+8 more)

### Community 81 - "fake_agent.rs"
Cohesion: 0.29
Nodes (17): agy(), catalog(), clone(), codex(), codex_entry(), codex_plugin(), env_dir(), hermes() (+9 more)

### Community 82 - "test-installed-cli.ps1"
Cohesion: 0.22
Nodes (15): Check(), Check-NoWindow(), Invoke-Agsync(), Restore-Env(), Set-EnvVar(), Set-Sandbox(), Test-Hook(), Test-RealScheduler() (+7 more)

### Community 84 - "secret/view.rs"
Cohesion: 0.18
Nodes (19): profile_selection(), selected(), file_path(), file_values(), file_values_are_those_of_secrets_env_and_of_the_environment_for_its_names(), applied(), dirs(), nothing_set_and_nothing_applied_is_an_empty_table() (+11 more)

### Community 85 - "systray.rs"
Cohesion: 0.11
Nodes (22): ask_quit(), EVERY, image(), install(), menu(), on_item(), open(), quit() (+14 more)

### Community 86 - "import_cache.rs"
Cohesion: 0.28
Nodes (17): read_remote(), age(), corrupt_entry_is_a_miss(), entry(), evict(), evicts_only_old_entries(), hit_marks_use_at_most_once_a_day(), load() (+9 more)

### Community 87 - "apply/tests.rs"
Cohesion: 0.07
Nodes (54): init_confirm(), a_build_that_moved_since_the_review_is_refused_naming_it(), a_build_the_review_never_showed_is_refused_naming_it(), a_build_whose_commands_changed_at_the_same_sha_is_refused_naming_it(), a_changed_secret_is_reapplied_and_the_written_print_follows_it(), a_changed_secret_on_a_hand_edited_entry_is_still_manual_drift(), a_clean_apply_keeps_only_the_newest_copies_of_each_label(), a_first_ever_partial_apply_records_no_commit() (+46 more)

### Community 88 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, render, value, body, attributes (+7 more)

### Community 89 - "with"
Cohesion: 0.12
Nodes (17): with, body_path, cache, cache-dependency-path, fail_on_unmatched_files, fetch-depth, fetch-tags, files (+9 more)

### Community 90 - "init_golden.rs"
Cohesion: 0.21
Nodes (16): ASKED_OUT, init_questions_output_is_stable(), init_silent_update_output_is_stable(), init_unreachable_repo_output_is_stable(), init_without_a_tty_output_is_stable(), init_without_answers_output_is_stable(), names(), NO_ANSWER_ERR (+8 more)

### Community 91 - "Leftover"
Cohesion: 0.31
Nodes (7): manual_commands(), migrate_legacy(), print_commands(), System, system(), TEST_NAME_VAR, TEST_VAR_VAR

### Community 92 - "secret/file.rs"
Cohesion: 0.18
Nodes (15): restrict(), restrict_dir(), create_private(), file_is_private_and_round_trips(), list(), names(), private_dir(), private_dir_covers_files_copied_in() (+7 more)

### Community 93 - "history/tests.rs"
Cohesion: 0.16
Nodes (29): backup_path(), a_backup_folder_is_found_by_its_name_too(), a_backup_is_found_only_by_its_plain_name(), a_backup_name_that_exists_only_outside_the_backups_folder_is_refused(), a_backup_name_with_a_stream_or_a_root_is_refused(), a_backup_without_millis_in_its_name_is_dated_by_its_time(), a_cache_entry_of_another_repo_gives_no_date(), a_date_past_the_clock_is_left_out_instead_of_failing() (+21 more)

### Community 94 - "reapply.rs"
Cohesion: 0.19
Nodes (17): active_names(), entries(), lists_copies_and_foreign_links_but_not_agsync_links(), print(), skill_dirs(), read_manifest(), changed_secrets(), items() (+9 more)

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
Cohesion: 0.15
Nodes (12): CONFIG, entry_hash(), Hermes, home_dir(), legacy_hermes_folder_is_only_flagged_on_windows(), legacy_home(), native(), reads_one_entry() (+4 more)

### Community 99 - "selected"
Cohesion: 0.22
Nodes (7): compose(), Merge, Owners, Remotes, Remotes<'a>, Import, is_local_marketplace()

### Community 100 - "plan.rs"
Cohesion: 0.18
Nodes (17): decide(), drift_on_an_entry_still_as_written_is_a_secret_change(), entry_gone_from_yaml_is_removed(), key_and_written_hash_are_compared_separately(), manual_drift_is_overwritten(), manual_entries_outside_state_are_never_touched(), name_clash_with_manual_entry_is_conflict_unless_adopt(), new_entry_is_added() (+9 more)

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
Cohesion: 0.15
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
Cohesion: 0.39
Nodes (7): hook_prints_pending_and_starts_an_overdue_check(), hook_with_a_corrupt_or_future_pending_file_prints_nothing_and_exits_zero(), median(), median_extra_millis(), run_millis(), setup(), wait_for()

### Community 110 - "tests/antigravity.rs"
Cohesion: 0.17
Nodes (15): antigravity_gets_mcps_skills_and_plugins(), config(), FIXTURE, gemini_dir(), last_call(), REF, SECRET, servers() (+7 more)

### Community 111 - "body"
Cohesion: 0.17
Nodes (11): description, label, body, attributes, id, type, validations, description (+3 more)

### Community 112 - "test-merge-pr.sh"
Cohesion: 0.20
Nodes (11): expect(), expect_log(), GH_CALLS, GH_MERGE_STATE, GH_PR_STATE, GH_REPLIES, GH_TOKEN, MERGE_PR_ATTEMPTS (+3 more)

### Community 113 - "Action"
Cohesion: 0.12
Nodes (12): a_failure_in_an_event_never_quotes_a_token(), TOKEN, Action, Add, Adopt, Conflict, Forget, Keep (+4 more)

### Community 114 - "toast.rs"
Cohesion: 0.17
Nodes (8): AUMID, escape(), real_toast(), TAG, Toast, toast_xml(), xml_escapes_text(), xml_escapes_title_and_quotes_and_is_well_formed()

### Community 115 - "agsync_path.rs"
Cohesion: 0.27
Nodes (13): ELSEWHERE, from_scoop(), from_winget(), none_or_one_is_no_warning(), off_windows_no_windows_package_manager_is_named(), paths(), removal(), SCOOP (+5 more)

### Community 116 - "Chamoouske.agsync.installer.yaml"
Cohesion: 0.15
Nodes (12): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, ProductCode, InstallerType, ManifestType (+4 more)

### Community 117 - "linux_schedule_chain.rs"
Cohesion: 0.35
Nodes (9): Cleanup, cron_has(), long_dirs(), probe(), read_crontab(), restore_crontab(), set_path(), systemd_then_cron_then_nothing() (+1 more)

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
Cohesion: 0.23
Nodes (11): arg0(), built(), checkout(), ENV_SECRET, FILE_SECRET, git_skill_paths_share_one_source(), git_sources_secrets_cleanup_and_doctor(), PROBE_JS (+3 more)

### Community 123 - "style.test.js"
Cohesion: 0.16
Nodes (10): channel(), contrast(), css, dark, darkOwn, fieldRules, light, luminance() (+2 more)

### Community 125 - "publish"
Cohesion: 0.25
Nodes (8): publish, permissions, contents, if, name, needs, permissions, runs-on

### Community 126 - "test-manifests.sh"
Cohesion: 0.17
Nodes (10): scoop-manifest.sh script, AGSYNC_PACKAGING_DIR, AGSYNC_RELEASE_BASE_URL, expect(), publish(), reset(), test-manifests.sh script, sha() (+2 more)

### Community 127 - "stale.rs"
Cohesion: 0.34
Nodes (12): Key, prints_differ_by_key_name_and_value_and_never_hold_the_value(), a_changed_value_names_the_secret_and_the_items(), a_secret_removed_from_the_file_is_no_news(), an_old_state_without_prints_is_no_news(), file(), key(), Stale (+4 more)

### Community 128 - "merge-pr.sh"
Cohesion: 0.52
Nodes (6): fail(), finish_merged_or_auto(), log_state(), pr_field(), run_merge(), merge-pr.sh script

### Community 129 - "btreemap"
Cohesion: 0.10
Nodes (10): AGENTS, Detect, default_interval(), describe_hides_values(), json_matches_claude_shape(), keys(), YAML, Watched (+2 more)

### Community 130 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 131 - "test-patchelf-keep-sidecar.sh"
Cohesion: 0.47
Nodes (5): CALLS, check(), REAL_PATCHELF, test-patchelf-keep-sidecar.sh script, via_parent()

### Community 132 - "src/prompt.rs"
Cohesion: 0.12
Nodes (13): print_event(), reapply_users(), secret_list(), secret_set(), main(), an_empty_answer_is_yes_when_yes_is_the_default(), ask(), from_flag() (+5 more)

### Community 133 - "pathbuf"
Cohesion: 0.10
Nodes (18): detect(), Host, Native, detects_wsl_from_release_or_variable(), doctor_says_wsl_uses_the_linux_home(), is_wsl(), mount_root(), never_notifies() (+10 more)

### Community 134 - "test-user-path.ps1"
Cohesion: 0.70
Nodes (4): Expect(), Get-TestPath(), Invoke-UserPath(), Set-TestPath()

### Community 135 - "check-manifests.sh"
Cohesion: 0.67
Nodes (5): check_published(), fail(), field(), check-manifests.sh script, sum_of()

### Community 136 - "test-check-bundles.sh"
Cohesion: 0.83
Nodes (3): expect(), make_bundles(), test-check-bundles.sh script

### Community 137 - "test-deb-prerm.sh"
Cohesion: 0.83
Nodes (3): check(), run(), test-deb-prerm.sh script

### Community 145 - "key.rs"
Cohesion: 0.38
Nodes (9): appends_once_and_replaces_in_place(), BEGIN, END, has_block(), line_start(), removal_restores_the_rest_exactly(), split(), with_block() (+1 more)

### Community 161 - "agsync-core"
Cohesion: 0.67
Nodes (3): agsync, agsync-core, agsync-desktop

### Community 162 - "super"
Cohesion: 0.32
Nodes (13): current(), missing_requires(), requires_lookup(), candidates(), extensions(), find(), find_all(), finds_git_and_not_nonsense() (+5 more)

### Community 163 - "painel.test.js"
Cohesion: 0.48
Nodes (5): checkAnswer, checked(), settle(), show(), times()

### Community 164 - "report_golden.rs"
Cohesion: 0.31
Nodes (7): CODEX_FIXTURE, DIFF, normalize(), setup(), source(), STATUS, status_and_diff_output_is_stable()

### Community 165 - "command"
Cohesion: 0.15
Nodes (8): graphical(), needs_a_display(), NotifySend, var(), body_quotes_the_path(), DOCUMENTS_VAR, PowerShell, ps_quote()

### Community 166 - "manifests"
Cohesion: 0.25
Nodes (8): manifests, environment, if, name, needs, permissions, runs-on, pull-requests

### Community 167 - "home"
Cohesion: 0.14
Nodes (4): Bash, posix_body(), sh_quote(), Zsh

### Community 168 - "src/apply.rs"
Cohesion: 0.22
Nodes (10): InitPlan, Ready, Skipped, apply(), finish(), init_apply(), print_note(), write() (+2 more)

### Community 169 - "linux_schedule.rs"
Cohesion: 0.31
Nodes (11): cron_line_is_added_and_removed_next_to_other_lines(), crontab_list(), crontab_write(), CrontabGuard, probe(), real_check_absent(), systemctl(), systemd_user_timer_is_installed_runs_and_is_removed() (+3 more)

### Community 170 - "test-check-release-ref.sh"
Cohesion: 0.83
Nodes (3): expect(), expect_output(), test-check-release-ref.sh script

### Community 171 - "init_probe.rs"
Cohesion: 0.35
Nodes (9): a_reachable_repo_with_a_valid_yaml_says_its_commit_and_profiles(), a_repo_without_yaml_is_invalid_not_unreachable(), a_yaml_that_does_not_validate_is_said_with_its_error(), an_unreachable_repo_gives_the_git_output_without_the_token(), dirs(), machine(), repo(), saving_needs_a_url_and_valid_profiles() (+1 more)

### Community 172 - "read_dacl"
Cohesion: 0.19
Nodes (9): is_private(), only_user(), only_user_allowed(), owner_only(), protected(), read_dacl(), token_user(), user_sid() (+1 more)

### Community 173 - "Leftover"
Cohesion: 0.22
Nodes (7): is_proxy(), leftovers(), NAME, only_a_stdio_entry_running_1mcp_is_the_proxy(), ProxyEntry, Leftover, print_found()

### Community 174 - "init_steps.rs"
Cohesion: 0.25
Nodes (3): enter(), No, run_returns_each_step_as_data()

### Community 175 - "prompt_golden.rs"
Cohesion: 0.25
Nodes (8): APPLY_NO_TTY, APPLY_YES, confirmation_output_is_stable(), HOOK_NO_TTY, PLAN, run(), setup(), UNINSTALL_NO_TTY

### Community 176 - "saude.test.js"
Cohesion: 0.20
Nodes (5): answers, doctor, logged, main, withFix

### Community 177 - "RefSpot"
Cohesion: 0.25
Nodes (7): keeps_ref(), RefSpot, Arg, Command, Env, Header, Url

### Community 178 - "secret_saude.rs"
Cohesion: 0.33
Nodes (9): clone_url_expands_github_shorthand_only(), hash_is_stable_and_has_no_secret(), local_key(), local_marketplace_has_no_ref_in_description(), opencode_package_uses_git_plus_and_ref(), repo_key(), repo_keys_compare_urls_and_shorthand(), same_repo() (+1 more)

### Community 180 - "on"
Cohesion: 0.40
Nodes (5): on, push, workflow_dispatch, branches, paths-ignore

### Community 181 - "RefSpot"
Cohesion: 0.21
Nodes (8): enter(), fixes(), FROM_ENV, NEXT, row(), secrets_are_listed_and_set_and_no_value_reaches_the_window(), VALUE, YAML

### Community 182 - "stale.rs"
Cohesion: 0.17
Nodes (12): Check, Fix, Schedule, Secret, Level, Info, Ok, Problem (+4 more)

### Community 183 - "redact"
Cohesion: 0.31
Nodes (8): redact(), redact_comes_before_any_cut_so_nothing_is_left_at_the_cut(), redact_leaves_short_resolved_values_alone_but_masks_a_short_file_value(), redact_masks_the_userinfo_of_a_url(), redact_masks_what_was_resolved_from_the_file_and_from_the_environment(), redact_takes_the_longest_value_first(), redact_with(), resolve()

### Community 184 - "Cli"
Cohesion: 0.22
Nodes (8): ask_cli(), CLI, cli_info(), cli_version(), PANEL_ERROR, the_version_of_the_cli_is_read_from_its_version_line(), version_printed(), Cli

### Community 185 - "backup.rs"
Cohesion: 0.43
Nodes (6): COUNTER, creates_and_replaces(), failed_rename_keeps_destination_contents_and_reports_target(), failed_rename_leaves_no_tmp(), write_atomic(), write_then_rename()

### Community 186 - "fake_bin"
Cohesion: 0.11
Nodes (27): fake_bin(), enter(), the_assistant_schedules_the_cli_and_hooks_only_the_marked_shells(), a_clean_apply_after_partial_ones_keeps_the_last_clean_commit_as_previous(), a_first_ever_partial_apply_leaves_nothing_to_roll_back(), args(), broken_yaml(), checkouts() (+19 more)

### Community 187 - "test-check-master-pr.sh"
Cohesion: 0.70
Nodes (4): expect(), expect_output(), expect_raw(), test-check-master-pr.sh script

### Community 188 - "test-updater-manifest.sh"
Cohesion: 0.90
Nodes (4): check(), expect(), field(), test-updater-manifest.sh script

### Community 189 - "home"
Cohesion: 0.46
Nodes (4): default_config(), default_data(), env_dir(), home()

### Community 192 - "Mcp"
Cohesion: 0.21
Nodes (10): creates_a_missing_or_blank_file(), entries_round_trip_with_the_url_key(), entry(), FIXTURE, input(), JsonConfig, parse(), set_and_remove_keep_comments_and_other_entries() (+2 more)

### Community 194 - "notices_golden.rs"
Cohesion: 0.39
Nodes (6): hook_prints_pending_and_no_new_version(), lines(), other_commands_warn_first(), PENDING, setup(), UPDATE

### Community 196 - "command"
Cohesion: 0.48
Nodes (6): command(), echo_and_exit(), every_spawn_in_core_goes_through_command(), has_console_window(), output_and_exit_code_are_kept(), sources()

### Community 197 - "agsync-core/src/init.rs"
Cohesion: 0.13
Nodes (29): Access, Reachable, Unreachable, check_access(), first_apply(), Hook, hook(), Failed (+21 more)

### Community 198 - "schedule.rs"
Cohesion: 0.53
Nodes (3): Guard, real_task_is_created_checked_and_deleted(), unique_name()

### Community 199 - "Status"
Cohesion: 0.13
Nodes (9): Cron, FileScheduler, Linux, describe(), Scheduler, Status, Current, Missing (+1 more)

### Community 200 - "backup.rs"
Cohesion: 0.13
Nodes (5): copy(), two_files_with_the_same_label_keep_two_backups(), Fish, fish_quote(), COUNTER

### Community 202 - "var_name"
Cohesion: 0.40
Nodes (3): var_name(), user_var(), Windows

### Community 204 - "hint"
Cohesion: 0.33
Nodes (7): a_timeout_gets_no_tls_or_auth_hint(), hint(), hints_for_tls_and_auth(), ssh_failure_shows_the_agent_hint_once(), ssh_hint(), timeout_hint(), timeout_hint_knows_git_and_ssh_timeouts()

## Knowledge Gaps
- **129 isolated node(s):** `agsync`, `Skipped`, `Ready`, `BuildStarted`, `BuildDone` (+124 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 1030 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **33 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Env` connect `Env` to `command`, `tests/plugins.rs`, `rollback_reviewed.rs`, `tests/check.rs`, `report_golden.rs`, `tests/opencode.rs`, `linux_schedule.rs`, `init_probe.rs`, `init_steps.rs`, `prompt_golden.rs`, `secret_reapply.rs`, `TempDir`, `tests/init.rs`, `stale.rs`, `RefSpot`, `fake_bin`, `path_with`, `notices_golden.rs`, `schedule.rs`, `linux_real.rs`, `tests/update.rs`, `fake_agents.rs`, `init_golden.rs`, `apply_golden.rs`, `tests/legacy/linux.rs`, `secret_set.rs`, `tests/hook.rs`, `tests/antigravity.rs`, `linux_schedule_chain.rs`, `tests/legacy/windows.rs`, `toast.rs`?**
  _High betweenness centrality (0.051) - this node is a cross-community bridge._
- **Are the 75 inferred relationships involving `git()` (e.g. with `setup()` and `setup()`) actually correct?**
  _`git()` has 75 INFERRED edges - model-reasoned connections that need verification._
- **What connects `agsync`, `Skipped`, `Ready` to the rest of the system?**
  _129 weakly-connected nodes found - possible missing edges._
- **Should `tray/tests.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09207161125319693 - nodes in this community are weakly interconnected._
- **Why does `TempDir` connect `TempDir` to `checklog.rs`, `tray/tests.rs`, `link.rs`, `snapshot_cache.rs`, `codex.rs`, `Claude`, `Env`, `agent/opencode.rs`, `json_config.rs`, `applog/tests.rs`, `tests/check.rs`, `startup/tests.rs`, `src/check.rs`, `compose.rs`, `Mcp`, `pending.rs`, `source.rs`, `backup.rs`, `snapshot_cache.rs`, `secret/view.rs`, `import_cache.rs`, `apply/tests.rs`, `secret/file.rs`, `history/tests.rs`, `hermes.rs`, `cleanup.rs`, `stale.rs`?**
  _High betweenness centrality (0.041) - this node is a cross-community bridge._
- **Are the 55 inferred relationships involving `path_with()` (e.g. with `setup()` and `setup()`) actually correct?**
  _`path_with()` has 55 INFERRED edges - model-reasoned connections that need verification._
- **Should `link.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06746031746031746 - nodes in this community are weakly interconnected._