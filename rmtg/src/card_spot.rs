use bevy::prelude::{Component, Entity};
use bevy_query_fn_macro::query_fn;

#[derive(Debug, PartialEq, Clone)]
pub enum SpotType {
    CommanderMain,
    CommanderAlt,
    Exile,
    Main,
    Graveyard,
}
#[derive(Component, Clone, Debug)]
pub struct CardSpot {
    pub spot_type: SpotType,
    pub ent: Option<Entity>,
}
impl CardSpot {
    #[must_use]
    pub fn new(spot_type: SpotType) -> Self {
        Self {
            spot_type,
            ent: None,
        }
    }
}
#[query_fn]
pub fn add_to_card_spot() {
    //TODO
}
