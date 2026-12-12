//! Orvale's shared pieces: the version, the settings file, and the Orvale look tokens.
//! The launcher (`orvale_launcher`) and the game (`terrane_app`) both use this crate.
//! It has no graphics code. Its one dependency is `terrane_core`, for the fine-voxel types the sprite templates
//! use, so any renderer can use its values.
pub mod armour_model;
pub mod bed_edits;
pub mod beds;
pub mod biome_entry;
pub mod biome_names;
pub mod block_art;
pub mod block_info;
pub mod blocks;
pub mod breaking;
pub mod buttons;
pub mod calendar;
pub mod carpentry;
pub mod catalog;
pub mod changelog;
pub mod character;
pub mod character_fx;
pub mod chat_palette;
pub mod combat_moves;
pub mod commands;
pub mod companion_forge;
pub mod containers;
pub mod crash_report;
pub mod creatures;
pub mod crops;
pub mod door_edits;
pub mod doors;
pub mod equipment_forge;
pub mod farming;
pub mod gameplay;
pub mod glyphs;
pub mod graphics_preset;
pub mod ground;
pub mod health;
pub mod history;
pub mod hub;
pub mod icon;
pub mod ids;
pub mod item_forge;
pub mod item_look;
pub mod logs;
pub mod memory;
pub mod mining;
pub mod mode;
pub mod models;
pub mod notice;
pub mod palette;
pub mod panes;
pub mod patch_notes;
pub mod placement;
pub mod profile_page;
pub mod save;
pub mod sea_props;
pub mod seasons;
pub mod settings;
pub mod sky_look;
pub mod sleep;
pub mod sound;
pub mod sprites;
pub mod stairs;
pub mod start_error;
pub mod stats;
pub mod sword_ability;
pub mod talisman_forge;
pub mod taskbar;
pub mod theme;
pub mod tier_card;
pub mod update;
pub mod updates;
pub mod version;
pub mod village;
pub mod waypoint;

/// The world border: the world ends this many blocks from spawn (the origin) on x and on z. The square is
/// 50,000 blocks wide. Nothing past it generates, streams, or is reachable, and the maps stop at its edge.
pub const WORLD_HALF: i32 = 25_000;
