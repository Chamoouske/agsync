# Graph Report - doliolid  (2026-12-07)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 3667 nodes · 9391 edges · 162 communities (137 shown, 25 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 696 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `48f2ca97`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Community 0
- Community 1
- Community 2
- Community 3
- Community 4
- Community 5
- Community 6
- Community 7
- Community 8
- Community 9
- Community 10
- Community 11
- Community 12
- Community 13
- Community 14
- Community 15
- Community 16
- Community 17
- Community 18
- Community 19
- Community 20
- Community 21
- Community 22
- Community 23
- Community 24
- Community 25
- Community 26
- Community 27
- Community 28
- Community 29
- Community 30
- Community 31
- Community 32
- Community 34
- Community 35
- Community 36
- Community 37
- Community 38
- Community 39
- Community 40
- Community 41
- Community 42
- Community 43
- Community 44
- Community 45
- Community 46
- Community 47
- Community 48
- Community 49
- Community 50
- Community 51
- Community 52
- Community 53
- Community 54
- Community 55
- Community 56
- Community 57
- Community 58
- Community 59
- Community 60
- Community 61
- Community 62
- Community 63
- Community 64
- Community 65
- Community 66
- Community 67
- Community 68
- Community 69
- Community 70
- Community 71
- Community 72
- Community 73
- Community 74
- Community 75
- Community 76
- Community 77
- Community 78
- Community 79
- Community 80
- Community 81
- Community 82
- Community 83
- Community 84
- Community 85
- Community 86
- Community 87
- Community 88
- Community 89
- Community 90
- Community 91
- Community 92
- Community 93
- Community 94
- Community 95
- Community 96
- Community 97
- Community 98
- Community 99
- Community 100
- Community 101
- Community 102
- Community 103
- Community 104
- Community 105
- Community 106
- Community 107
- Community 108
- Community 109
- Community 110
- Community 111
- Community 112
- Community 113
- Community 114
- Community 115
- Community 116
- Community 117
- Community 118
- Community 119
- Community 120
- Community 121
- Community 122
- Community 123
- Community 124
- Community 125
- Community 126
- Community 127
- Community 128
- Community 129
- Community 130
- Community 131
- Community 132
- Community 133
- Community 134
- Community 135
- Community 136
- Community 137
- Community 138
- Community 139
- Community 140
- Community 141
- Community 142
- Community 143
- Community 144
- Community 145
- Community 147
- Community 149
- Community 150
- Community 151
- Community 152
- Community 153
- Community 154
- Community 155
- Community 156
- Community 157
- Community 161

## God Nodes (most connected - your core abstractions)
1. `Env` - 180 edges
2. `git()` - 123 edges
3. `Dirs` - 107 edges
4. `el()` - 104 edges
5. `path_with()` - 91 edges
6. `fake_bin()` - 71 edges
7. `McpSpec` - 59 edges
8. `TempDir` - 50 edges
9. `Manifest` - 44 edges
10. `Confirm` - 42 edges

## Surprising Connections (you probably didn't know these)
- `unreadable_imports_fail_with_origin()` --references--> `fail`  [INFERRED]
  crates/agsync-core/src/compose.rs → .github/workflows/docs.yml
- `run_reviewed()` --calls--> `refused()`  [INFERRED]
  crates/agsync-core/src/rollback.rs → tests/rollback_reviewed.rs
- `fixes()` --references--> `Fix`  [EXTRACTED]
  tests/secret_saude.rs → crates/agsync-core/src/doctor.rs
- `print_event()` --references--> `Event`  [EXTRACTED]
  src/apply.rs → crates/agsync-core/src/apply/outcome.rs
- `Env` --references--> `TempDir`  [EXTRACTED]
  tests/common/mod.rs → crates/agsync-core/src/tmp.rs

## Import Cycles
- 1-file cycle: `crates/agsync-desktop/src/main.rs -> crates/agsync-desktop/src/main.rs`
- 1-file cycle: `crates/agsync-core/src/self_update.rs -> crates/agsync-core/src/self_update.rs`
- 2-file cycle: `crates/agsync-core/src/report.rs -> crates/agsync-core/src/report/view.rs -> crates/agsync-core/src/report.rs`
- 2-file cycle: `crates/agsync-core/src/desired.rs -> crates/agsync-core/src/hash.rs -> crates/agsync-core/src/desired.rs`
- 2-file cycle: `crates/agsync-core/src/desired.rs -> crates/agsync-core/src/state.rs -> crates/agsync-core/src/desired.rs`
- 2-file cycle: `crates/agsync-core/src/pending.rs -> crates/agsync-desktop/src/tray.rs -> crates/agsync-core/src/pending.rs`
- 3-file cycle: `crates/agsync-core/src/desired.rs -> crates/agsync-core/src/resolved.rs -> crates/agsync-core/src/paths.rs -> crates/agsync-core/src/desired.rs`
- 3-file cycle: `crates/agsync-core/src/desired.rs -> crates/agsync-core/src/resolved.rs -> crates/agsync-core/src/source.rs -> crates/agsync-core/src/desired.rs`
- 3-file cycle: `crates/agsync-core/src/desired.rs -> crates/agsync-core/src/plugin.rs -> crates/agsync-core/src/state.rs -> crates/agsync-core/src/desired.rs`
- 3-file cycle: `crates/agsync-core/src/desired.rs -> crates/agsync-core/src/plugin.rs -> crates/agsync-core/src/hash.rs -> crates/agsync-core/src/desired.rs`
- 3-file cycle: `crates/agsync-core/src/deliver.rs -> crates/agsync-core/src/hash.rs -> crates/agsync-core/src/desired.rs -> crates/agsync-core/src/deliver.rs`
- 3-file cycle: `crates/agsync-core/src/deliver.rs -> crates/agsync-core/src/secret/key.rs -> crates/agsync-core/src/desired.rs -> crates/agsync-core/src/deliver.rs`
- 3-file cycle: `crates/agsync-core/src/deliver.rs -> crates/agsync-core/src/state.rs -> crates/agsync-core/src/desired.rs -> crates/agsync-core/src/deliver.rs`
- 3-file cycle: `crates/agsync-core/src/agent/codex.rs -> crates/agsync-core/src/desired.rs -> crates/agsync-core/src/deliver.rs -> crates/agsync-core/src/agent/codex.rs`
- 4-file cycle: `crates/agsync-core/src/agent/backup.rs -> crates/agsync-core/src/desired.rs -> crates/agsync-core/src/deliver.rs -> crates/agsync-core/src/agent/codex.rs -> crates/agsync-core/src/agent/backup.rs`
- 4-file cycle: `crates/agsync-core/src/agent/codex.rs -> crates/agsync-core/src/hash.rs -> crates/agsync-core/src/desired.rs -> crates/agsync-core/src/deliver.rs -> crates/agsync-core/src/agent/codex.rs`
- 5-file cycle: `crates/agsync-core/src/agent/codex.rs -> crates/agsync-core/src/agent/mod.rs -> crates/agsync-core/src/state.rs -> crates/agsync-core/src/desired.rs -> crates/agsync-core/src/deliver.rs -> crates/agsync-core/src/agent/codex.rs`
- 5-file cycle: `crates/agsync-core/src/agent/codex.rs -> crates/agsync-core/src/plugin.rs -> crates/agsync-core/src/state.rs -> crates/agsync-core/src/desired.rs -> crates/agsync-core/src/deliver.rs -> crates/agsync-core/src/agent/codex.rs`
- 5-file cycle: `crates/agsync-core/src/agent/codex.rs -> crates/agsync-core/src/plugin.rs -> crates/agsync-core/src/hash.rs -> crates/agsync-core/src/desired.rs -> crates/agsync-core/src/deliver.rs -> crates/agsync-core/src/agent/codex.rs`
- 5-file cycle: `crates/agsync-core/src/agent/codex.rs -> crates/agsync-desktop/src/tray.rs -> crates/agsync-core/src/paths.rs -> crates/agsync-core/src/desired.rs -> crates/agsync-core/src/deliver.rs -> crates/agsync-core/src/agent/codex.rs`

## Communities (162 total, 25 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.05
Nodes (78): Check, check_agents(), check_backups(), check_config_repo(), check_git(), check_items(), check_private(), check_remote() (+70 more)

### Community 1 - "Community 1"
Cohesion: 0.06
Nodes (74): EVERY, image(), install(), menu(), on_item(), open(), read(), redraw() (+66 more)

### Community 2 - "Community 2"
Cohesion: 0.05
Nodes (59): detect(), Host, Native, detects_wsl_from_release_or_variable(), doctor_says_wsl_uses_the_linux_home(), is_wsl(), mount_root(), never_notifies() (+51 more)

### Community 3 - "Community 3"
Cohesion: 0.06
Nodes (59): embed(), main(), AgentView, detect_agents(), items(), ItemStatus, Changed, Manual (+51 more)

### Community 4 - "Community 4"
Cohesion: 0.05
Nodes (57): Access, Reachable, Unreachable, check_access(), first_apply(), FirstApply, Applied, Failed (+49 more)

### Community 5 - "Community 5"
Cohesion: 0.05
Nodes (58): ELSEWHERE, from_scoop(), from_winget(), none_or_one_is_no_warning(), off_windows_no_windows_package_manager_is_named(), paths(), removal(), SCOOP (+50 more)

### Community 6 - "Community 6"
Cohesion: 0.09
Nodes (42): a_build_that_moved_since_the_review_is_refused_naming_it(), a_build_the_review_never_showed_is_refused_naming_it(), a_changed_secret_is_reapplied_and_the_written_print_follows_it(), a_changed_secret_on_a_hand_edited_entry_is_still_manual_drift(), a_first_ever_partial_apply_records_no_commit(), a_hand_edit_that_only_touches_the_secret_value_is_manual_drift(), a_held_skill_is_not_removed_and_stays_tracked(), a_partial_apply_keeps_the_last_clean_commit() (+34 more)

### Community 7 - "Community 7"
Cohesion: 0.05
Nodes (38): init_confirm(), init_plan(), InitPlan, Ready, Skipped, Applied, silent_update_never_skips_confirming_an_imported_build(), write_first() (+30 more)

### Community 8 - "Community 8"
Cohesion: 0.07
Nodes (48): ReviewedBuild, error(), info(), record(), record_applied(), apply(), apply_reviewed(), ask_cli() (+40 more)

### Community 9 - "Community 9"
Cohesion: 0.10
Nodes (56): addProfiles(), formErrors(), hookSummary(), lastStep(), normalizeProfile(), probeSummary(), schedulerNote(), scheduleSummary() (+48 more)

### Community 10 - "Community 10"
Cohesion: 0.11
Nodes (52): agentsWithChanges(), canAdopt(), changes(), closing(), conflicts(), countChanges(), describe(), isEmpty() (+44 more)

### Community 11 - "Community 11"
Cohesion: 0.09
Nodes (46): claude_missing(), git(), commit_team(), git_runs(), imported_manifest_is_fetched_once_per_commit(), imports_follow_profiles_and_the_imported_branch(), team_repo(), team_yaml() (+38 more)

### Community 12 - "Community 12"
Cohesion: 0.09
Nodes (20): cli_args(), cli_only_when_no_env_var_is_passed_through(), Codex, CONFIG, entry_hash(), file_edit_keeps_the_rest_and_round_trips(), Headers, insert_map() (+12 more)

### Community 13 - "Community 13"
Cohesion: 0.11
Nodes (6): Cache, Claude, InstalledPlugin, MarketplaceEntry, reads_one_entry_without_type_as_stdio(), reads_servers_and_skills_without_cli()

### Community 14 - "Community 14"
Cohesion: 0.13
Nodes (38): pill(), ago(), alerts(), clock(), counters(), describeCheck(), invalid(), ITEM_STATUS (+30 more)

### Community 15 - "Community 15"
Cohesion: 0.05
Nodes (41): name, runs-on, steps, concurrency, cancel-in-progress, group, environment, if (+33 more)

### Community 16 - "Community 16"
Cohesion: 0.11
Nodes (31): AfterClean, apply_agent(), apply_mcp(), apply_plugin(), apply_skill(), failed(), managed_plugins(), Event (+23 more)

### Community 17 - "Community 17"
Cohesion: 0.05
Nodes (40): run, defaults, name, runs-on, steps, strategy, BASE_REF, PATCHELF (+32 more)

### Community 18 - "Community 18"
Cohesion: 0.08
Nodes (12): Env, fixture_git(), text(), transient(), CODEX_FIXTURE, DIFF, normalize(), setup() (+4 more)

### Community 19 - "Community 19"
Cohesion: 0.11
Nodes (17): add_args(), config_dir(), cut_keeps_comments_and_other_entries(), entry_hash(), env_syntax_round_trips(), FILES, from_native(), JSONC (+9 more)

### Community 20 - "Community 20"
Cohesion: 0.08
Nodes (19): detach(), last_success(), check_overdue(), hook(), modified(), older_than(), start_check(), Lock (+11 more)

### Community 21 - "Community 21"
Cohesion: 0.09
Nodes (25): agent_targeting(), check_paths_entry(), check_relative(), checks_skill_md_exists(), err(), every_git_field_rejects_options_and_credentials(), FULL, git_paths_become_one_skill_per_folder() (+17 more)

### Community 22 - "Community 22"
Cohesion: 0.10
Nodes (35): askBefore(), askReplace(), clearMessages(), define, failure, fieldError(), form(), formState (+27 more)

### Community 23 - "Community 23"
Cohesion: 0.10
Nodes (26): active_names(), entries(), lists_copies_and_foreign_links_but_not_agsync_links(), print(), skill_dirs(), profile_selection(), selected(), agents() (+18 more)

### Community 24 - "Community 24"
Cohesion: 0.09
Nodes (28): a_failure_in_an_event_never_quotes_a_token(), TOKEN, Action, Add, Adopt, Conflict, Forget, Keep (+20 more)

### Community 25 - "Community 25"
Cohesion: 0.12
Nodes (24): ASSET, install(), install_ps1_downloads_checks_installs_and_extends_the_user_path(), install_sh(), install_sh_downloads_checks_installs_and_extends_the_path(), NEXT, PathVar, powershell() (+16 more)

### Community 26 - "Community 26"
Cohesion: 0.07
Nodes (9): broadcast_environment_change(), command_line(), delete_user_var(), kill_trees(), process_ids(), system32(), Task, UserVar (+1 more)

### Community 27 - "Community 27"
Cohesion: 0.11
Nodes (10): Antigravity, entry_hash(), installed_plugin_needs_the_mark_of_the_same_spec(), MARK, reads_and_writes_mcp_config_without_cli(), to_spec(), URL_KEY, json() (+2 more)

### Community 28 - "Community 28"
Cohesion: 0.11
Nodes (33): agents, appliedAt, apply(), asStatus, checkNow(), commands, done, health() (+25 more)

### Community 29 - "Community 29"
Cohesion: 0.12
Nodes (10): add_args(), add_args_pass_ref_only_when_given(), AddedMarketplace, Codex, Installed, Marketplace, marketplaces(), PluginList (+2 more)

### Community 30 - "Community 30"
Cohesion: 0.13
Nodes (24): Origins, a_build_never_shows_a_token_in_its_repo_commands_or_origin(), a_build_without_a_secret_is_shown_as_it_is(), AgentChanges, BuildView, ChangeView, DiffView, job() (+16 more)

### Community 31 - "Community 31"
Cohesion: 0.15
Nodes (30): age(), checks_out_once_per_url_and_sha(), COMMITTED, committed_at(), dir_age(), entry(), evict(), evicts_only_old_entries() (+22 more)

### Community 32 - "Community 32"
Cohesion: 0.13
Nodes (30): apply_lines(), clean(), path(), a_clean_apply_is_one_info_line(), a_git_error_that_quotes_the_repo_url_does_not_leak_its_credential(), a_line_has_time_level_and_text(), a_missing_secrets_file_is_no_secrets(), a_secret_at_the_cut_is_masked_before_cutting_not_left_in_half() (+22 more)

### Community 34 - "Community 34"
Cohesion: 0.12
Nodes (24): open(), a_changed_secret_is_news_at_the_same_commit_and_named_without_its_value(), a_changed_secret_is_shown_apart_from_drift_and_reapplied_without_conflict(), a_changed_secret_on_an_entry_edited_by_hand_stays_manual_drift(), a_lost_key_makes_every_item_with_a_secret_pending_and_apply_settles_it(), an_old_state_without_prints_is_no_news_until_the_next_apply(), busy_lock_makes_check_quiet_and_apply_wait(), check_records_news_once_and_apply_clears_it() (+16 more)

### Community 35 - "Community 35"
Cohesion: 0.06
Nodes (32): app, security, windows, withGlobalTauri, cwd, script, cwd, script (+24 more)

### Community 36 - "Community 36"
Cohesion: 0.15
Nodes (27): cache_then_link_then_clear(), clear(), copy_dir(), copy_mode_is_a_full_copy(), copy_refuses_link_loop(), copy_refuses_link_outside(), ensure_cache(), forced_to_fail() (+19 more)

### Community 37 - "Community 37"
Cohesion: 0.12
Nodes (25): env_wins_over_file(), finds_refs(), lookup_remembers_every_value_it_hands_out_whichever_the_source(), MASK, mask_userinfo(), MIN_USED_LEN, parse(), parses_env_file() (+17 more)

### Community 38 - "Community 38"
Cohesion: 0.16
Nodes (29): stamp(), backupsPanel(), checksPanel(), content(), draw(), loadingView(), message(), mountHistory() (+21 more)

### Community 39 - "Community 39"
Cohesion: 0.10
Nodes (26): count(), end_to_end_with_real_claude(), ENV_SECRET, FILE_SECRET, HELLO, SECRET, yaml(), config_text() (+18 more)

### Community 40 - "Community 40"
Cohesion: 0.16
Nodes (30): path(), backup_path(), a_backup_folder_is_found_by_its_name_too(), a_backup_is_found_only_by_its_plain_name(), a_backup_name_that_exists_only_outside_the_backups_folder_is_refused(), a_backup_name_with_a_stream_or_a_root_is_refused(), a_backup_without_millis_in_its_name_is_dated_by_its_time(), a_cache_entry_of_another_repo_gives_no_date() (+22 more)

### Community 41 - "Community 41"
Cohesion: 0.13
Nodes (24): build(), counts, describeFailure(), dismiss(), failureKey(), install(), isNoise(), mount() (+16 more)

### Community 42 - "Community 42"
Cohesion: 0.13
Nodes (27): restore(), announceScreen(), head(), learnConfigured(), load(), main, nav, placeholder() (+19 more)

### Community 43 - "Community 43"
Cohesion: 0.11
Nodes (16): is_proxy(), leftovers(), NAME, only_a_stdio_entry_running_1mcp_is_the_proxy(), ProxyEntry, ApmDir, leftover(), Leftover (+8 more)

### Community 44 - "Community 44"
Cohesion: 0.09
Nodes (18): echo_and_exit(), every_spawn_in_core_goes_through_command(), has_console_window(), output_and_exit_code_are_kept(), sources(), enter(), the_assistant_schedules_the_cli_and_hooks_only_the_marked_shells(), enter() (+10 more)

### Community 45 - "Community 45"
Cohesion: 0.15
Nodes (12): CONFIG, entry_hash(), Hermes, home_dir(), legacy_hermes_folder_is_only_flagged_on_windows(), legacy_home(), native(), reads_one_entry() (+4 more)

### Community 46 - "Community 46"
Cohesion: 0.08
Nodes (25): Cli, Cmd, Apply, Check, Diff, Doctor, Hook, Init (+17 more)

### Community 47 - "Community 47"
Cohesion: 0.17
Nodes (22): fake_bin(), a_clean_apply_after_partial_ones_keeps_the_last_clean_commit_as_previous(), a_first_ever_partial_apply_leaves_nothing_to_roll_back(), args(), broken_yaml(), checkouts(), codex_args(), enter() (+14 more)

### Community 48 - "Community 48"
Cohesion: 0.23
Nodes (22): Untouched, a_reviewed_rollback_applies_the_previous_commit_and_records_it(), a_reviewed_rollback_is_refused_when_only_the_target_differs(), a_reviewed_rollback_is_refused_when_the_history_moved_after_the_review(), a_reviewed_rollback_whose_previous_commit_cannot_be_read_is_refused(), a_reviewed_rollback_without_a_previous_commit_is_refused_with_nothing_written(), an_applied_reviewed_rollback_serializes_with_the_applied_result_under_its_key(), codex_config() (+14 more)

### Community 49 - "Community 49"
Cohesion: 0.11
Nodes (8): copy(), two_files_with_the_same_label_keep_two_backups(), creates_and_replaces(), write_atomic(), Context, Fish, fish_quote(), COUNTER

### Community 50 - "Community 50"
Cohesion: 0.18
Nodes (20): desired(), git_items_use_checkout_and_sha(), held_sources_are_left_out(), linked_skill_with_trailing_slash_is_held(), mcp_with_missing_secret_is_held(), names(), remote_skill_with_missing_checkout_is_held_alone(), selects_by_profile_and_agent() (+12 more)

### Community 51 - "Community 51"
Cohesion: 0.13
Nodes (19): current_exe(), FileScheduler, current_frozen_path(), describe(), for_this_machine(), frozen_path(), frozen_path_keeps_existing_dirs_of_this_os_once(), install() (+11 more)

### Community 52 - "Community 52"
Cohesion: 0.21
Nodes (20): command(), compose(), compose_yaml(), Composed, content_matches_the_ref_not_head(), excludes_only_that_origin(), imported_git_skill_clashing_with_mcp_source_is_dropped(), imported_local_paths_are_skipped() (+12 more)

### Community 53 - "Community 53"
Cohesion: 0.16
Nodes (18): a_failing_build_keeps_its_exit_line_and_the_error_names_the_log(), build(), build_failure_leaves_checkout_unbuilt_and_names_log(), build_id(), build_ok_marks_and_logs(), BUILT_MARK, copy_redacted(), echo_var() (+10 more)

### Community 54 - "Community 54"
Cohesion: 0.09
Nodes (25): name, runs-on, steps, strategy, CHECK_JSONSCHEMA, jobs, check, manifests (+17 more)

### Community 55 - "Community 55"
Cohesion: 0.17
Nodes (19): all(), backup(), Candidate, candidates(), Hooked, AlreadyThere, Declined, Failed (+11 more)

### Community 56 - "Community 56"
Cohesion: 0.17
Nodes (21): content(), draw(), ICONS, icons(), updateAsked(), updateDialog(), forgetAsked(), iconsPanel() (+13 more)

### Community 57 - "Community 57"
Cohesion: 0.19
Nodes (21): fixLabel(), fixOf(), levelOf(), LEVELS, reinstallSummary(), summary(), agoNode(), content() (+13 more)

### Community 58 - "Community 58"
Cohesion: 0.08
Nodes (24): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, promote, name (+16 more)

### Community 59 - "Community 59"
Cohesion: 0.08
Nodes (24): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, sync, name (+16 more)

### Community 60 - "Community 60"
Cohesion: 0.13
Nodes (13): ExportLine, has_export(), is_export(), Linux, only_the_export_line_goes(), unit_dir(), Units, units() (+5 more)

### Community 61 - "Community 61"
Cohesion: 0.11
Nodes (16): a_no_keeps_the_old_value_pending_and_a_yes_rewrites_only_the_users(), Answer, answer(), codex_config(), enter(), NEW, OLD, YAML (+8 more)

### Community 62 - "Community 62"
Cohesion: 0.22
Nodes (20): path_with(), DOCTOR, doctor_output_is_stable(), normalize(), setup(), YAML, a_wrapper_next_to_agsync_in_the_same_folder_is_not_another_install(), agsync_in() (+12 more)

### Community 63 - "Community 63"
Cohesion: 0.16
Nodes (22): applied_items(), backup(), backups(), BackupView, check_line(), CheckLevel, Error, Info (+14 more)

### Community 64 - "Community 64"
Cohesion: 0.14
Nodes (14): AGENTS, Detect, names(), a_failed_re_apply_or_rollback_keeps_the_rollback_target(), a_new_commit_keeps_the_one_before_as_previous(), a_partial_apply_makes_the_last_clean_commit_the_rollback_target(), keys(), LinkMode (+6 more)

### Community 65 - "Community 65"
Cohesion: 0.20
Nodes (12): creates_a_missing_or_blank_file(), entries_round_trip_with_the_url_key(), entry(), entry_hash(), FIXTURE, input(), JsonConfig, parse() (+4 more)

### Community 66 - "Community 66"
Cohesion: 0.12
Nodes (10): describe_hides_values(), dir_is_replaced_in_command_args_and_env_only(), hash_value(), json_matches_claude_shape(), keys(), McpSpec, Http, Stdio (+2 more)

### Community 67 - "Community 67"
Cohesion: 0.15
Nodes (15): ensure_reviewed(), Inputs, a_rollback_runs_only_between_the_commits_the_user_reviewed(), ensure_reviewed(), forget_watch(), ForgetOnYes, plan_view(), Planned (+7 more)

### Community 68 - "Community 68"
Cohesion: 0.19
Nodes (18): an_entry_without_refs_has_no_prints(), codex_keeps_refs_only_in_its_native_spots(), env_only_secrets_are_never_printed(), env_refs_stay_for_expanding_agents_and_file_values_are_written(), ENV_VAR, KeepsRef, McpWant, missing_hint() (+10 more)

### Community 69 - "Community 69"
Cohesion: 0.09
Nodes (21): update-types, update-types, include, prefix, actions-minor-patch, cargo-minor-patch, npm-minor-patch, update-types (+13 more)

### Community 70 - "Community 70"
Cohesion: 0.09
Nodes (21): name, runs-on, steps, BASE_SHA, HEAD_SHA, PR_TITLE, jobs, check (+13 more)

### Community 71 - "Community 71"
Cohesion: 0.15
Nodes (16): apply_uses_private_modes_symlinks_and_sh(), codex_env(), dirs_of(), hook_runs_in_real_interactive_bash_zsh_and_fish(), mode(), notification_daemon_running(), notify_send_shows_a_real_notification(), source_repo() (+8 more)

### Community 72 - "Community 72"
Cohesion: 0.21
Nodes (18): assert_first_apply(), calls(), codex_add_plain(), codex_and_hermes_against_fake_clis(), CODEX_FIXTURE, codex_servers(), codex_text(), ENV_REF (+10 more)

### Community 73 - "Community 73"
Cohesion: 0.13
Nodes (8): default_config(), default_data(), env_dir(), home(), Bash, posix_body(), sh_quote(), Zsh

### Community 74 - "Community 74"
Cohesion: 0.24
Nodes (17): command(), comment(), cron_line(), every(), exec_line(), line_only_runs_the_script(), long_path(), marked() (+9 more)

### Community 75 - "Community 75"
Cohesion: 0.16
Nodes (10): Fetched, mcp_source(), McpSource, Resolved, SkillSource, Watched, checkout_dir(), ensure_checkout() (+2 more)

### Community 76 - "Community 76"
Cohesion: 0.21
Nodes (13): check_args(), conhost(), escape(), schtasks(), system32(), tag(), task_xml(), TaskScheduler (+5 more)

### Community 77 - "Community 77"
Cohesion: 0.16
Nodes (15): antigravity_gets_mcps_skills_and_plugins(), config(), FIXTURE, gemini_dir(), last_call(), REF, SECRET, servers() (+7 more)

### Community 78 - "Community 78"
Cohesion: 0.23
Nodes (11): exec_line(), frozen_path_note(), long_path_with_spaces_and_parentheses_is_one_quoted_word(), quote(), service_runs_check_with_frozen_path(), service_text(), status_compares_exec_start(), systemctl() (+3 more)

### Community 79 - "Community 79"
Cohesion: 0.13
Nodes (14): Admit, Drop, Log, Level, Error, Info, Limiter, location() (+6 more)

### Community 80 - "Community 80"
Cohesion: 0.12
Nodes (17): devDependencies, @fontsource/ibm-plex-mono@^5.3.0, @fontsource/ibm-plex-sans@^5.3.0, @fontsource/space-grotesk@^5.3.0, vite@^8.4.1, name, private, scripts (+9 more)

### Community 81 - "Community 81"
Cohesion: 0.29
Nodes (17): agy(), catalog(), clone(), codex(), codex_entry(), codex_plugin(), env_dir(), hermes() (+9 more)

### Community 82 - "Community 82"
Cohesion: 0.22
Nodes (15): Check(), Check-NoWindow(), Invoke-Agsync(), Restore-Env(), Set-EnvVar(), Set-Sandbox(), Test-Hook(), Test-RealScheduler() (+7 more)

### Community 84 - "Community 84"
Cohesion: 0.19
Nodes (18): a_line_of_the_check_log_never_holds_a_secret(), file_path(), file_values(), file_values_are_those_of_secrets_env_and_of_the_environment_for_its_names(), applied(), dirs(), nothing_set_and_nothing_applied_is_an_empty_table(), references() (+10 more)

### Community 85 - "Community 85"
Cohesion: 0.15
Nodes (8): graphical(), needs_a_display(), NotifySend, var(), body_quotes_the_path(), DOCUMENTS_VAR, PowerShell, ps_quote()

### Community 86 - "Community 86"
Cohesion: 0.28
Nodes (17): read_remote(), age(), corrupt_entry_is_a_miss(), entry(), evict(), evicts_only_old_entries(), hit_marks_use_at_most_once_a_day(), load() (+9 more)

### Community 87 - "Community 87"
Cohesion: 0.19
Nodes (16): a_date_past_the_year_9999_has_no_text(), append(), civil(), formats_utc_dates(), last_event(), last_time(), MAX_BYTES, MAX_SECS (+8 more)

### Community 88 - "Community 88"
Cohesion: 0.23
Nodes (11): a_broken_key_file_is_replaced(), BLOCK, from_hex(), hex(), hmac_matches_rfc_4231_case_2(), hmac_sha256(), Key, key_is_created_once_private_and_reused() (+3 more)

### Community 89 - "Community 89"
Cohesion: 0.12
Nodes (17): with, body_path, cache, cache-dependency-path, fail_on_unmatched_files, fetch-depth, fetch-tags, files (+9 more)

### Community 90 - "Community 90"
Cohesion: 0.21
Nodes (16): ASKED_OUT, init_questions_output_is_stable(), init_silent_update_output_is_stable(), init_unreachable_repo_output_is_stable(), init_without_a_tty_output_is_stable(), init_without_answers_output_is_stable(), names(), NO_ANSWER_ERR (+8 more)

### Community 91 - "Community 91"
Cohesion: 0.25
Nodes (14): a_busy_lock_is_reported_not_run(), check(), check_in(), check_outcome(), mark_success(), Outcome, Busy, Done (+6 more)

### Community 92 - "Community 92"
Cohesion: 0.22
Nodes (13): restrict(), create_private(), file_is_private_and_round_trips(), list(), names(), restrict(), SecretEntry, set() (+5 more)

### Community 93 - "Community 93"
Cohesion: 0.22
Nodes (12): codex_env(), init_applies_without_asking_when_agsync_yaml_sets_silent_update(), init_silent_update_applies_without_a_tty(), init_silent_update_reports_failures_and_keeps_state_consistent(), init_silent_update_with_nothing_pending_ends_normally(), init_with_profiles_asks_only_for_the_url(), init_with_url_asks_only_for_profiles_and_keeps_the_ref(), init_without_a_tty_skips_the_first_apply() (+4 more)

### Community 94 - "Community 94"
Cohesion: 0.30
Nodes (11): changed_secrets(), items(), keep_only(), Outcome, Applied, Declined, plan(), Planned (+3 more)

### Community 95 - "Community 95"
Cohesion: 0.13
Nodes (14): description, label, options, placeholder, render, body, attributes, id (+6 more)

### Community 96 - "Community 96"
Cohesion: 0.18
Nodes (13): apply(), apply_output_is_stable(), BROKEN, BROKEN_MCP, BUILT, CLEANED, CODEX_FIXTURE, FIRST (+5 more)

### Community 97 - "Community 97"
Cohesion: 0.22
Nodes (7): active(), APM_HINT, BASHRC, Fake, systemctl(), Units, vars()

### Community 98 - "Community 98"
Cohesion: 0.29
Nodes (9): APM_HINT, create_task(), escape(), Fake, pings(), powershell(), schtasks(), user_var() (+1 more)

### Community 99 - "Community 99"
Cohesion: 0.34
Nodes (4): Merge, Remotes<'a>, Import, is_local_marketplace()

### Community 100 - "Community 100"
Cohesion: 0.23
Nodes (4): Desired, skill_hash(), SkillSrc, Want

### Community 101 - "Community 101"
Cohesion: 0.14
Nodes (14): name, uses, jobs, ci, version, winget, version, name (+6 more)

### Community 102 - "Community 102"
Cohesion: 0.43
Nodes (13): Check(), Get-MachinePath(), Get-RawPath(), Get-UserPath(), Set-NewPath(), Test-AgsyncOnPath(), Test-Data(), Test-HasEntry() (+5 more)

### Community 103 - "Community 103"
Cohesion: 0.19
Nodes (9): is_private(), only_user(), only_user_allowed(), owner_only(), protected(), read_dacl(), token_user(), user_sid() (+1 more)

### Community 104 - "Community 104"
Cohesion: 0.35
Nodes (11): clean_caches(), clean(), clean_removes_stale_dirs_and_empty_names(), pair(), remove(), rule_keeps_only_pairs_in_state(), stale(), tracked() (+3 more)

### Community 105 - "Community 105"
Cohesion: 0.19
Nodes (6): Cron, Linux, Status, Current, Missing, Other

### Community 106 - "Community 106"
Cohesion: 0.15
Nodes (12): concurrency, cancel-in-progress, group, env, GIT_CLIFF_VERSION, TAURI_CLI_VERSION, name, on (+4 more)

### Community 107 - "Community 107"
Cohesion: 0.15
Nodes (13): name, needs, runs-on, strategy, asset, binary, bundles, cli (+5 more)

### Community 108 - "Community 108"
Cohesion: 0.36
Nodes (13): steps, steps, steps, steps, id, if, name, run (+5 more)

### Community 109 - "Community 109"
Cohesion: 0.47
Nodes (5): check_agents(), check_git_url(), check_name(), check_ref(), Manifest

### Community 110 - "Community 110"
Cohesion: 0.47
Nodes (10): Secrets, a_changed_value_names_the_secret_and_the_items(), a_secret_removed_from_the_file_is_no_news(), an_old_state_without_prints_is_no_news(), file(), key(), stale(), state_with() (+2 more)

### Community 111 - "Community 111"
Cohesion: 0.17
Nodes (11): description, label, body, attributes, id, type, validations, description (+3 more)

### Community 112 - "Community 112"
Cohesion: 0.20
Nodes (11): expect(), expect_log(), GH_CALLS, GH_MERGE_STATE, GH_PR_STATE, GH_REPLIES, GH_TOKEN, MERGE_PR_ATTEMPTS (+3 more)

### Community 113 - "Community 113"
Cohesion: 0.29
Nodes (11): backup_dir(), CODEX, HERMES, init_with_tdd(), migrate_legacy_backs_up_and_removes_the_old_setup(), OPENCODE, plant_agents(), plant_home() (+3 more)

### Community 114 - "Community 114"
Cohesion: 0.25
Nodes (7): keeps_ref(), RefSpot, Arg, Command, Env, Header, Url

### Community 115 - "Community 115"
Cohesion: 0.33
Nodes (9): clone_url_expands_github_shorthand_only(), hash_is_stable_and_has_no_secret(), local_key(), local_marketplace_has_no_ref_in_description(), opencode_package_uses_git_plus_and_ref(), repo_key(), repo_keys_compare_urls_and_shorthand(), same_repo() (+1 more)

### Community 116 - "Community 116"
Cohesion: 0.18
Nodes (10): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerType, ManifestType, ManifestVersion (+2 more)

### Community 117 - "Community 117"
Cohesion: 0.35
Nodes (9): Cleanup, cron_has(), long_dirs(), probe(), read_crontab(), restore_crontab(), set_path(), systemd_then_cron_then_nothing() (+1 more)

### Community 118 - "Community 118"
Cohesion: 0.35
Nodes (10): a_secret_nobody_uses_is_only_saved(), a_user_edited_by_hand_is_left_for_apply(), codex_config(), NEW, OLD, set(), setup(), without_a_tty_it_names_the_users_and_leaves_the_pending_news() (+2 more)

### Community 119 - "Community 119"
Cohesion: 0.38
Nodes (9): appends_once_and_replaces_in_place(), BEGIN, END, has_block(), line_start(), removal_restores_the_rest_exactly(), split(), with_block() (+1 more)

### Community 120 - "Community 120"
Cohesion: 0.20
Nodes (10): run, defaults, name, needs, runs-on, strategy, desktop, shell (+2 more)

### Community 121 - "Community 121"
Cohesion: 0.31
Nodes (9): CHECK_JSONSCHEMA, GH_TOKEN, PATCHELF, VERSION, WINGET_TOKEN, env, env, env (+1 more)

### Community 122 - "Community 122"
Cohesion: 0.58
Nodes (8): is_link(), link(), refused_symlink_falls_back_to_copy(), refused_symlink_falls_back_to_junction_then_copy(), set_failing(), setup(), skill_repo(), skill_text()

### Community 123 - "Community 123"
Cohesion: 0.39
Nodes (7): hook_prints_pending_and_new_version(), lines(), notices_serialize_to_json(), other_commands_warn_first(), PENDING, setup(), UPDATE

### Community 124 - "Community 124"
Cohesion: 0.25
Nodes (8): APPLY_NO_TTY, APPLY_YES, confirmation_output_is_stable(), HOOK_NO_TTY, PLAN, run(), setup(), UNINSTALL_NO_TTY

### Community 125 - "Community 125"
Cohesion: 0.25
Nodes (8): publish, permissions, contents, if, name, needs, permissions, runs-on

### Community 126 - "Community 126"
Cohesion: 0.32
Nodes (6): AGSYNC_PACKAGING_DIR, AGSYNC_RELEASE_BASE_URL, expect(), reset(), test-manifests.sh script, update-manifests.sh script

### Community 127 - "Community 127"
Cohesion: 0.29
Nodes (7): manifests, if, name, needs, permissions, runs-on, pull-requests

### Community 128 - "Community 128"
Cohesion: 0.52
Nodes (6): fail(), finish_merged_or_auto(), log_state(), pr_field(), run_merge(), merge-pr.sh script

### Community 129 - "Community 129"
Cohesion: 0.38
Nodes (6): manifest(), NO_PREVIOUS, NO_TTY, rollback(), rollback_output_is_stable(), YES

### Community 130 - "Community 130"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 131 - "Community 131"
Cohesion: 0.47
Nodes (5): CALLS, check(), REAL_PATCHELF, test-patchelf-keep-sidecar.sh script, via_parent()

### Community 132 - "Community 132"
Cohesion: 0.53
Nodes (3): Guard, real_task_is_created_checked_and_deleted(), unique_name()

### Community 133 - "Community 133"
Cohesion: 0.40
Nodes (4): unlisted_secret(), mcp_spec(), Mcp, Source

### Community 134 - "Community 134"
Cohesion: 0.70
Nodes (4): Expect(), Get-TestPath(), Invoke-UserPath(), Set-TestPath()

### Community 135 - "Community 135"
Cohesion: 0.83
Nodes (3): fail(), field(), check-manifests.sh script

### Community 136 - "Community 136"
Cohesion: 0.83
Nodes (3): expect(), make_bundles(), test-check-bundles.sh script

### Community 137 - "Community 137"
Cohesion: 0.83
Nodes (3): check(), run(), test-deb-prerm.sh script

### Community 138 - "Community 138"
Cohesion: 0.67
Nodes (3): restrict_dir(), private_dir(), private_dir_covers_files_copied_in()

## Knowledge Gaps
- **123 isolated node(s):** `Schedule`, `Info`, `Ok`, `Problem`, `Warn` (+118 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 884 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **25 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Dirs` connect `Community 20` to `Community 0`, `Community 1`, `Community 3`, `Community 4`, `Community 5`, `Community 6`, `Community 7`, `Community 8`, `Community 16`, `Community 23`, `Community 32`, `Community 34`, `Community 40`, `Community 43`, `Community 51`, `Community 55`, `Community 61`, `Community 63`, `Community 67`, `Community 73`, `Community 75`, `Community 79`, `Community 84`, `Community 87`, `Community 91`, `Community 94`, `Community 104`?**
  _High betweenness centrality (0.063) - this node is a cross-community bridge._
- **Are the 73 inferred relationships involving `git()` (e.g. with `setup()` and `setup()`) actually correct?**
  _`git()` has 73 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Schedule`, `Info`, `Ok` to the rest of the system?**
  _123 weakly-connected nodes found - possible missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.05414141414141414 - nodes in this community are weakly interconnected._
- **Why does `Env` connect `Community 18` to `Community 0`, `Community 129`, `Community 2`, `Community 4`, `Community 132`, `Community 11`, `Community 25`, `Community 34`, `Community 39`, `Community 44`, `Community 47`, `Community 48`, `Community 50`, `Community 61`, `Community 62`, `Community 71`, `Community 72`, `Community 77`, `Community 90`, `Community 93`, `Community 96`, `Community 97`, `Community 98`, `Community 113`, `Community 117`, `Community 118`, `Community 122`, `Community 123`, `Community 124`?**
  _High betweenness centrality (0.058) - this node is a cross-community bridge._
- **Are the 53 inferred relationships involving `path_with()` (e.g. with `setup()` and `setup()`) actually correct?**
  _`path_with()` has 53 INFERRED edges - model-reasoned connections that need verification._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.05970790378006873 - nodes in this community are weakly interconnected._