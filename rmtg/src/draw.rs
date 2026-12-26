use crate::CARD_WIDTH;
use crate::drag::Dragging;
use crate::events::hand::InHand;
use crate::events::hover::{AddHover, HoveredObject, RemoveHover};
use crate::events::repaint::Repaint;
use crate::keybinds::{Keybind, NumericKeybind};
use crate::net::Peers;
use crate::pile::Pile;
use crate::spatial::Spatial;
use bevy::input::ButtonInput;
use bevy::prelude::Transform;
use bevy_ecs::entity::Entity;
use bevy_ecs::query::With;
use bevy_ecs::system::{Commands, Query, Res};
use bevy_query_fn_macro::query_fn;
#[query_fn]
pub fn update_draw(
    keybinds: Res<ButtonInput<Keybind>>,
    mut hovered: Query<(&mut Pile, &Transform, Entity), With<HoveredObject>>,
    spatial: Spatial,
    mut commands: Commands,
) {
    if !keybinds.just_pressed(Keybind::Draw) {
        return;
    }
    let Some((_, mut pos, _)) = spatial.ray() else {
        return;
    };
    pos.y += CARD_WIDTH / 2.0;
    let mut cards = Vec::new();
    let count = hovered.count();
    for mut pile in &mut hovered {
        if pile.pile.len() == 1 {
            if count == 1 {
                commands.entity(pile.entity).insert(Dragging { pos });
                break;
            }
            commands.entity(pile.entity).despawn();
        } else {
            commands.trigger(Repaint::new(pile.entity));
            commands.trigger(RemoveHover {
                entity: pile.entity,
            });
        }
        let card = pile.pile.take_card(pile.transform.rotation);
        cards.push(card);
    }
    if cards.is_empty() {
        return;
    }
    let ent = commands
        .spawn((
            Pile::new(cards).bundle(),
            Transform::from_translation(pos),
            Dragging { pos },
        ))
        .id();
    commands.trigger(AddHover::new(ent, HoveredObject { held: false }));
}
#[query_fn]
pub fn draw_to_hand(
    keybinds: Res<ButtonInput<Keybind>>,
    numeric: NumericKeybind,
    mut hovered: Query<(&mut Pile, &Transform, Entity), With<HoveredObject>>,
    mut commands: Commands,
    peers: Res<Peers>,
) {
    if !keybinds.just_pressed(Keybind::DrawN) {
        return;
    }
    let num = numeric.get_numeric();
    for mut pile in &mut hovered {
        if pile.pile.len() <= num {
            commands.entity(pile.entity).despawn();
        } else {
            commands.trigger(Repaint::new(pile.entity));
            commands.trigger(RemoveHover {
                entity: pile.entity,
            });
        }
        for _ in 0..num.min(pile.pile.len()) {
            let card = pile.pile.take_card(pile.transform.rotation);
            commands.spawn((
                Pile::new(vec![card]).bundle(),
                InHand {
                    peer: peers.my_id.unwrap_or_default(),
                },
            ));
        }
    }
}
