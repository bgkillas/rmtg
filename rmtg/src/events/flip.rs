use crate::events::hover::HoveredObject;
use crate::keybinds::Keybind;
use crate::pile::Pile;
use bevy::input::ButtonInput;
use bevy::prelude::Transform;
use bevy_ecs::change_detection::Res;
use bevy_ecs::entity::Entity;
use bevy_ecs::event::Event;
use bevy_ecs::prelude::{Query, With};
use bevy_ecs::system::Commands;
use bevy_query_fn_macro::query_fn;
use std::f32::consts::PI;
#[query_fn]
pub fn trigger_flip(
    hovered: Query<(Entity, &mut Transform), (With<HoveredObject>, With<Pile>)>,
    keybinds: Res<ButtonInput<Keybind>>,
    mut commands: Commands,
) {
    if keybinds.just_pressed(Keybind::Flip) {
        for mut obj in hovered {
            obj.transform.rotate_local_z(PI);
            commands.trigger(Flip::new(obj.entity));
        }
    }
}
#[derive(Event)]
pub struct Flip {
    pub entity: Entity,
}
impl Flip {
    pub fn new(entity: Entity) -> Self {
        Self { entity }
    }
}
