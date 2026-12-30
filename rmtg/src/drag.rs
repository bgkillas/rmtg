use crate::events::gravity::NewGravity;
use crate::events::hand::InHand;
use crate::events::hover::{BoxSelect, HoveredObject};
use crate::keybinds::Keybind;
use crate::physics::{GRAVITY, LIN_DAMPING, WorldLayer};
use crate::spatial::Spatial;
use crate::startup::wall_aabb;
use crate::{CARD_THICKNESS, CARD_WIDTH};
use avian3d::prelude::{
    Collider, CollisionLayers, LayerMask, LinearDamping, LinearVelocity, SleepingDisabled,
};
use bevy::input::ButtonInput;
use bevy::math::{Dir3, Vec3};
use bevy::prelude::{
    Commands, Component, Entity, InfinitePlane3d, Local, Query, Res, Transform, With,
};
use bevy::time::{Fixed, Time};
use bevy_ecs::lifecycle::{Insert, Remove};
use bevy_ecs::observer::On;
use bevy_ecs::query::Without;
use bevy_ecs::system::Single;
use bevy_query_fn_macro::query_fn;

#[derive(Component, Clone, Debug)]
pub struct Dragging {
    pub pos: Vec3,
}
#[query_fn]
pub fn on_drag(event: On<Insert<Dragging>>, mut commands: Commands) {
    commands.trigger(NewGravity::new(event.entity, 0.0));
    commands.entity(event.entity).insert((
        LinearDamping(0.0),
        CollisionLayers::NONE,
        SleepingDisabled,
    ));
}
#[query_fn]
pub fn stop_drag(event: On<Remove<Dragging>>, in_hand: Query<&InHand>, mut commands: Commands) {
    if event.trigger().new_archetype.is_none() {
        return;
    }
    if let Ok(hand) = in_hand.get(event.entity) {
        commands.entity(event.entity).insert(*hand);
        return;
    }
    commands.trigger(NewGravity::new(event.entity, GRAVITY));
    commands
        .entity(event.entity)
        .remove::<SleepingDisabled>()
        .insert((
            LinearDamping(LIN_DAMPING),
            CollisionLayers::new(WorldLayer::Default, LayerMask::ALL),
        ));
}
#[query_fn]
pub fn drag_fixed(
    hovered_entities: Query<(&Transform, &Dragging, &mut LinearVelocity)>,
    time: Res<Time<Fixed>>,
) {
    for mut ent in hovered_entities {
        let delta =
            Vec3::from(wall_aabb().closest_point(ent.dragging.pos)) - ent.transform.translation;
        ent.linear_velocity.0 = delta / (time.delta_secs() * 4.0);
    }
}
#[query_fn]
pub fn drag(
    box_select: Option<Single<(), With<BoxSelect>>>,
    mut hovered_entities: Query<
        (
            Entity,
            &Transform,
            &mut LinearVelocity,
            Option<&mut Dragging>,
        ),
        With<HoveredObject>,
    >,
    mut velocity: Query<&mut LinearVelocity, Without<HoveredObject>>,
    mut commands: Commands,
    keybinds: Res<ButtonInput<Keybind>>,
    spatial: Spatial,
    mut last: Local<Vec3>,
    last_ents: Query<Entity, With<Dragging>>,
    colliders: Query<&Collider>,
    in_hand: Query<&InHand>,
) {
    if box_select.is_some() {
        let Some((_, pos, _)) = spatial.ray() else {
            return;
        };
        *last = pos;
        return;
    }
    if hovered_entities.is_empty() {
        let Some((_, pos, _)) = spatial.ray() else {
            return;
        };
        *last = pos;
        for ent in last_ents {
            if let Ok(mut query) = velocity.get_mut(ent) {
                query.y = 0.0;
                commands.entity(ent).remove::<Dragging>();
            }
        }
        return;
    }
    if keybinds.just_pressed(Keybind::Select) {
        let Some((_, pos, _)) = spatial.ray() else {
            return;
        };
        *last = pos;
        for ent in last_ents {
            commands.entity(ent).remove::<Dragging>();
        }
    }
    if keybinds.pressed(Keybind::Select) || keybinds.pressed(Keybind::Draw) {
        let Some(ray) = spatial.cam_ray() else {
            return;
        };
        let Some(delta) = ray.intersect_plane(*last, InfinitePlane3d::new(Dir3::Y)) else {
            return;
        };
        let pos = ray.origin + ray.direction * delta;
        let delta = pos - *last;
        for hovered in hovered_entities {
            let target = if let Some(mut target) = hovered.dragging {
                if keybinds.just_pressed(Keybind::Select) {
                    continue;
                }
                target.pos += delta;
                target.pos
            } else if keybinds.just_pressed(Keybind::Select) {
                let mut pos = hovered.transform.translation + delta;
                let collider = colliders.get(hovered.entity).unwrap();
                pos.y += CARD_WIDTH
                    - spatial
                        .to_bottom(collider, *hovered.transform, &|e| {
                            e != hovered.entity && !in_hand.contains(e)
                        })
                        .unwrap_or(0.0);
                commands.entity(hovered.entity).insert(Dragging { pos });
                pos
            } else {
                continue;
            };
            let delta =
                Vec3::from(wall_aabb().closest_point(target)) - hovered.transform.translation;
            if delta.y <= CARD_THICKNESS / 8.0 {
                commands
                    .entity(hovered.entity)
                    .insert(CollisionLayers::new(WorldLayer::Default, LayerMask::ALL));
            }
        }
        *last = pos;
    } else {
        for ent in last_ents {
            if let Ok(mut query) = hovered_entities.get_mut(ent) {
                query.linear_velocity.y = 0.0;
            }
            if let Ok(mut query) = velocity.get_mut(ent) {
                query.y = 0.0;
            }
            commands.entity(ent).remove::<Dragging>();
        }
    }
}
