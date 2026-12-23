use crate::assets::AssetManager;
use crate::drag::Dragging;
use crate::events::hand::{Hand, InHand, InHandWait};
use crate::events::hover::{AddHover, HoverableUi, HoveredObject, RemoveHover};
use crate::events::move_up::MoveUp;
use crate::events::repaint::Repaint;
use crate::focus::Hover;
use crate::net::{Peer, Peers};
use crate::pile::{ImageCard, Pile};
use crate::spatial::Spatial;
use crate::{CARD_WIDTH, IMAGE_HEIGHT, IMAGE_WIDTH, PLAYER};
use bevy::input::ButtonInput;
use bevy::picking::hover::Hovered;
use bevy::prelude::{ImageNode, MouseButton, Transform, Visibility};
use bevy::ui::{
    BackgroundColor, GlobalZIndex, Node, PositionType, Pressed, RelativeCursorPosition, Val, ZIndex,
};
use bevy::ui_widgets::{Button, observe};
use bevy::window::Window;
use bevy_ecs::bundle::Bundle;
use bevy_ecs::component::Component;
use bevy_ecs::entity::{Entity, EntityHashSet};
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::lifecycle::{Add, Remove};
use bevy_ecs::observer::On;
use bevy_ecs::query::{With, Without};
use bevy_ecs::system::{Commands, Local, Query, Res, Single};
use bevy_query_fn_macro::query_fn;
use importer::card::SubCard;
const NAME_HEIGHT: f32 = 0.125;
const HAND_OVERLAP: usize = 5;
const WIDTH: f32 = 50.0;
const HEIGHT: f32 = (IMAGE_HEIGHT / IMAGE_WIDTH) * WIDTH / HAND_OVERLAP as f32;
#[derive(Component, Default)]
pub struct HandUi {
    pub children: Vec<Entity>,
    pub full: bool,
}
#[derive(Component)]
pub struct HandUiCard {
    pub entity: Entity,
}
#[derive(Component)]
pub struct HandHold;
impl HandUi {
    pub fn bundle() -> impl Bundle {
        (
            Self::default(),
            Visibility::Visible,
            Node {
                width: Val::Percent(WIDTH),
                height: Val::Percent(HEIGHT),
                left: Val::Percent(50.0 - WIDTH / 2.0),
                top: Val::Percent(100.0 - HEIGHT * NAME_HEIGHT),
                ..Node::default()
            },
            GlobalZIndex(1),
            RelativeCursorPosition::default(),
            HoverableUi,
        )
    }
}
#[query_fn]
pub fn update_hand_ui_height(
    mut hand: Single<(Entity, &mut Node, &mut HandUi)>,
    parents: Query<&ChildOf>,
    hover: Hover,
    window: Single<&Window>,
) {
    let aspect = window.width() / window.height();
    if hover.get() == Some(hand.entity)
        || hover.get().and_then(|e| parents.get(e).map(|c| c.0).ok()) == Some(hand.entity)
    {
        hand.node.top = Val::Percent(100.0 - HEIGHT * aspect);
        hand.hand_ui.full = true;
    } else {
        hand.node.top = Val::Percent(100.0 - HEIGHT * NAME_HEIGHT * aspect);
        hand.hand_ui.full = false;
    }
    hand.node.height = Val::Percent(HEIGHT * aspect);
}
#[query_fn]
pub fn update_hand_ui(
    mut hand: Single<(&mut HandUi, Entity)>,
    hands: Query<(&Hand, &Peer)>,
    hand_card: Query<(&HandUiCard, Entity)>,
    piles: Query<&Pile>,
    peers: Res<Peers>,
    mut commands: Commands,
    assets: AssetManager,
) {
    let hand_obj = hands
        .iter()
        .find(|h| *h.peer == peers.my_id.unwrap_or_default())
        .unwrap();
    let hand_obj_hash = EntityHashSet::from_iter(hand_obj.hand.children.iter().copied());
    let hand_hash = EntityHashSet::from_iter(hand.hand_ui.children.iter().copied());
    if hand_obj_hash != hand_hash {
        for card in hand_card {
            if !hand_obj_hash.contains(&card.hand_ui_card.entity) {
                commands.entity(card.entity).despawn();
            }
        }
        commands.entity(hand.entity).with_children(|parent| {
            for &entity in hand_obj_hash.difference(&hand_hash) {
                let pile = piles.get(entity).unwrap();
                parent.spawn(hand_ui_card_bundle(entity, pile.first(), &assets));
            }
        });
        hand.hand_ui.children.clone_from(&hand_obj.hand.children);
    } else if hand.hand_ui.children != hand_obj.hand.children {
        hand.hand_ui.children.clone_from(&hand_obj.hand.children);
    }
}
fn hand_ui_card_bundle(entity: Entity, card: &SubCard, assets: &AssetManager) -> impl Bundle {
    (
        HandUiCard { entity },
        Node {
            height: Val::Percent(100.0),
            width: Val::Percent(100.0 / HAND_OVERLAP as f32),
            position_type: PositionType::Absolute,
            ..Node::default()
        },
        ImageCard::from(card).with_entity(entity),
        card.image_node(assets.card.back_image.clone()),
        ZIndex(0),
        Button,
        Hovered::default(),
        RelativeCursorPosition::default(),
        HoverableUi,
        observe(on_hand_pressed),
        observe(on_hand_unpressed),
    )
}
fn to_pos(total: usize, current: usize) -> f32 {
    let card_width = 1.0 / HAND_OVERLAP as f32;
    if total > HAND_OVERLAP {
        let p = current as f32 / (total - 1) as f32 - 0.5;
        return 0.5 + p * (HAND_OVERLAP - 1) as f32 * card_width - card_width / 2.0;
    }
    0.5 + (current as f32 - total as f32 / 2.0) * card_width
}
fn get_pos(total: usize, x: f32) -> usize {
    if total == 0 {
        return 0;
    }
    let card_width = 1.0 / HAND_OVERLAP as f32;
    if total > HAND_OVERLAP {
        (((x - 0.5 + card_width / 2.0) / ((HAND_OVERLAP - 1) as f32 * card_width) + 0.5)
            * (total - 1) as f32)
            .round() as usize
    } else {
        ((x - 0.5) / card_width + total as f32 / 2.0).round() as usize
    }
    .min(total - 1)
}
#[query_fn]
pub fn set_card_hand_ui(
    hand: Single<(&HandUi, &RelativeCursorPosition)>,
    cards: Query<(&HandUiCard, &mut Node, &mut ZIndex, &Hovered)>,
) {
    let to_hover = hand
        .relative_cursor_position
        .normalized
        .map(|f| f + 0.5)
        .filter(|&f| f.x >= 0.0 && hand.hand_ui.full)
        .map(|f| {
            get_pos(
                hand.hand_ui.children.len(),
                f.x - 1.0 / (2.0 * HAND_OVERLAP as f32),
            )
        });
    for mut card in cards {
        let pos = hand
            .hand_ui
            .children
            .iter()
            .position(|&e| e == card.hand_ui_card.entity)
            .unwrap();
        card.z_index.0 = if to_hover == Some(pos) {
            i32::MAX
        } else {
            i32::try_from(pos).unwrap()
        };
        card.node.left = Val::Percent(100.0 * to_pos(hand.hand_ui.children.len(), pos));
    }
}
pub fn on_hand_pressed(event: On<Add<Pressed>>, mut commands: Commands) {
    commands
        .entity(event.entity)
        .insert((HandHold, BackgroundColor(PLAYER[0])));
}
pub fn on_hand_unpressed(event: On<Remove<Pressed>>, mut commands: Commands) {
    if event.trigger().new_archetype.is_none() {
        return;
    }
    commands
        .entity(event.entity)
        .remove::<(HandHold, BackgroundColor)>();
}
#[query_fn]
pub fn move_card_hand_ui(
    mut hands: Query<(&mut Hand, &Peer)>,
    hand_ui: Single<&HandUi>,
    card: Single<(&HandUiCard, &RelativeCursorPosition, Entity), With<HandHold>>,
    mut transforms: Query<&mut Transform, With<Pile>>,
    peers: Res<Peers>,
    mut wait: Local<bool>,
    mut commands: Commands,
    spatial: Spatial,
    mouse: Res<ButtonInput<MouseButton>>,
) {
    if mouse.just_released(MouseButton::Left) {
        commands.entity(card.entity).remove::<Pressed>();
    }
    if *wait {
        *wait = false;
        return;
    }
    let mut hand = hands
        .iter_mut()
        .find(|h| *h.peer == peers.my_id.unwrap_or_default())
        .unwrap();
    let card_index = hand
        .hand
        .children
        .iter()
        .position(|&e| e == card.hand_ui_card.entity)
        .unwrap();
    if hand_ui.full {
        let Some(pos) = card.relative_cursor_position.normalized else {
            return;
        };
        let delta = pos.x / HAND_OVERLAP as f32;
        let card_pos = to_pos(hand.hand.children.len(), card_index);
        let new_index = get_pos(hand.hand.children.len(), delta + card_pos);
        if card_index != new_index {
            *wait = true;
            hand.hand.children.swap(card_index, new_index);
        }
    } else {
        let Some((_, _, mut pos)) = spatial.ray() else {
            return;
        };
        pos.y += CARD_WIDTH;
        let ent = hand.hand.children[card_index];
        let mut transform = transforms.get_mut(ent).unwrap();
        transform.translation = pos;
        commands.trigger(AddHover::new(ent, HoveredObject { held: false }));
        commands.entity(ent).insert(Dragging { pos });
        commands.trigger(MoveUp::new(ent));
        commands.entity(card.entity).remove::<Pressed>();
    }
}
#[query_fn]
pub fn add_to_hand_ui(
    hovered: Single<(Entity, &Pile), (With<HoveredObject>, Without<InHand>)>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut hand_ui: Single<(&mut HandUi, &RelativeCursorPosition, Entity)>,
    mut hands: Query<(&mut Hand, &Peer)>,
    peers: Res<Peers>,
    assets: AssetManager,
    mut commands: Commands,
) {
    let mut hand = hands
        .iter_mut()
        .find(|h| *h.peer == peers.my_id.unwrap_or_default())
        .unwrap();
    if hovered.pile.len() != 1
        || !mouse.pressed(MouseButton::Left)
        || !hand_ui.hand_ui.full
        || hand.hand.children != hand_ui.hand_ui.children
    {
        return;
    }
    let Some(pos) = hand_ui.relative_cursor_position.normalized else {
        return;
    };
    let card_pos = get_pos(hand_ui.hand_ui.children.len() + 1, 0.5 + pos.x);
    hand.hand.children.insert(card_pos, hovered.entity);
    hand_ui.hand_ui.children.insert(card_pos, hovered.entity);
    commands.trigger(RemoveHover::new(hovered.entity));
    commands
        .entity(hovered.entity)
        .remove::<Dragging>()
        .insert((
            InHand {
                peer: peers.my_id.unwrap_or_default(),
            },
            InHandWait,
        ));
    commands.entity(hand_ui.entity).with_children(|p| {
        p.spawn(hand_ui_card_bundle(
            hovered.entity,
            hovered.pile.first(),
            &assets,
        ))
        .insert(Pressed);
    });
}
#[query_fn]
pub fn repaint_hand_ui(
    on: On<Repaint>,
    hand_ui: Single<&mut HandUi>,
    mut cards: Query<(&HandUiCard, &mut ImageCard, &mut ImageNode)>,
    piles: Query<&Pile>,
    assets: AssetManager,
) {
    if !hand_ui.children.contains(&on.entity) {
        return;
    }
    let Some(mut card) = cards
        .iter_mut()
        .find(|c| c.hand_ui_card.entity == on.entity)
    else {
        return;
    };
    let pile = piles.get(on.entity).unwrap();
    *card.image_card = ImageCard::from(pile.first()).with_entity(on.entity);
    *card.image_node = pile.first().image_node(assets.card.back_image.clone());
}
