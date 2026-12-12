-- Columns referenced by Settings::get()/Settings::update() but never added by a migration.
-- Defaults mirror the unwrap_or(...) fallbacks in packages/app-lib/src/state/settings.rs.

ALTER TABLE settings ADD COLUMN sync_features_across_devices INTEGER NOT NULL DEFAULT 1;
ALTER TABLE settings ADD COLUMN show_files_tab_in_instances INTEGER NOT NULL DEFAULT 1;
ALTER TABLE settings ADD COLUMN show_worlds_tab_in_instances INTEGER NOT NULL DEFAULT 1;
ALTER TABLE settings ADD COLUMN show_screenshots_tab_in_instances INTEGER NOT NULL DEFAULT 1;
ALTER TABLE settings ADD COLUMN show_skin_selector_in_sidebar INTEGER NOT NULL DEFAULT 1;
ALTER TABLE settings ADD COLUMN show_jump_in INTEGER NOT NULL DEFAULT 1;
ALTER TABLE settings ADD COLUMN always_show_copy_details INTEGER NOT NULL DEFAULT 0;
ALTER TABLE settings ADD COLUMN hide_installed_modpacks INTEGER NOT NULL DEFAULT 0;
ALTER TABLE settings ADD COLUMN advanced_filters_collapsed INTEGER NOT NULL DEFAULT 1;
ALTER TABLE settings ADD COLUMN dismissed_photosensitivity_filter_warning INTEGER NOT NULL DEFAULT 0;
ALTER TABLE settings ADD COLUMN friends_active_collapsed INTEGER NOT NULL DEFAULT 0;
ALTER TABLE settings ADD COLUMN friends_online_collapsed INTEGER NOT NULL DEFAULT 0;
ALTER TABLE settings ADD COLUMN friends_offline_collapsed INTEGER NOT NULL DEFAULT 1;
ALTER TABLE settings ADD COLUMN friends_pending_collapsed INTEGER NOT NULL DEFAULT 1;
ALTER TABLE settings ADD COLUMN refocus_on_game_close INTEGER NOT NULL DEFAULT 0;
ALTER TABLE settings ADD COLUMN compact_instance_cards INTEGER NOT NULL DEFAULT 0;
ALTER TABLE settings ADD COLUMN show_play_time INTEGER NOT NULL DEFAULT 1;
ALTER TABLE settings ADD COLUMN warn_on_unknown_modpacks INTEGER NOT NULL DEFAULT 1;
ALTER TABLE settings ADD COLUMN skip_non_essential_warnings INTEGER NOT NULL DEFAULT 0;
