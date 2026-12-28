#![expect(incomplete_features)]
#![feature(array_try_map)]
#![feature(gca_min_const_items)]
#![feature(extern_item_impls)]
#![feature(extern_item_default_impls)]
#![feature(type_alias_impl_trait)]
#![feature(alloc_slice_into_array)]
#![feature(arc_is_unique)]
#![feature(integer_casts)]
#![feature(generic_atomic)]
#![cfg_attr(test, feature(test))]
extern crate core;
pub mod card;
pub mod image;
use bevy::log::warn;
pub use reqwest;
use std::fmt::Debug;
pub use uuid;
pub mod card_cache;
pub mod circle;
pub mod coder;
pub mod combat_damage;
#[cfg(test)]
mod combat_damage_tests;
#[cfg(test)]
mod image_bench;
pub mod importer;
pub mod moxfield;
#[cfg(test)]
mod moxfield_tests;
pub mod oracle_card;
pub mod scryfall;
#[cfg(test)]
mod scryfall_tests;
pub const CARD_CORNER_RADIUS: f32 = 1.0 / 20.0;
#[eii(app_name)]
pub fn app_name() -> &'static str {
    "com.github.bgkillas.importer"
}
pub fn warn_if<T, E: Debug>(val: Result<T, E>) -> Option<T> {
    match val {
        Ok(v) => Some(v),
        Err(e) => {
            warn!("{e:?}");
            None
        }
    }
}
