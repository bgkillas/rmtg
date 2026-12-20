use crate::assets::AssetManager;
use crate::events::hand::Hand;
use crate::focus::Hover;
use crate::net::{Peer, Peers};
use crate::pile::{ImageCard, Pile};
use crate::{IMAGE_HEIGHT, IMAGE_WIDTH};
use bevy::prelude::{Color, Visibility};
use bevy::ui::{BackgroundColor, Node, Val, ZIndex};
use bevy_ecs::bundle::Bundle;
use bevy_ecs::component::Component;
use bevy_ecs::entity::Entity;
use bevy_ecs::hierarchy::{ChildOf, Children};
use bevy_ecs::query::With;
use bevy_ecs::system::{Commands, Query, Res, Single};
use bevy_query_fn_macro::query_fn;
use importer::card::Handles;
use rustc_hash::FxBuildHasher;
use std::collections::HashSet;
const NAME_HEIGHT: f32 = HEIGHT / 10.0;
const HAND_OVERLAP: usize = 2;
const WIDTH: f32 = 50.0;
const HEIGHT: f32 = WIDTH / HAND_OVERLAP as f32 * IMAGE_HEIGHT / IMAGE_WIDTH;
#[derive(Component, Default)]
pub struct HandUi {
    pub children: Vec<Entity>,
}
#[derive(Component)]
pub struct HandUiCard {
    pub entity: Entity,
}
impl HandUi {
    pub fn bundle() -> impl Bundle {
        (
            Self::default(),
            Visibility::Visible,
            BackgroundColor(Color::srgba_u8(0, 0, 0, 64)),
            Node {
                width: Val::Percent(WIDTH),
                height: Val::Percent(HEIGHT),
                left: Val::Percent(50.0 - WIDTH / 2.0),
                top: Val::Percent(100.0 - NAME_HEIGHT),
                ..Node::default()
            },
        )
    }
}
#[query_fn]
pub fn update_hand_ui_height(
    mut hand: Single<(Entity, &mut Node), With<HandUi>>,
    parents: Query<&ChildOf>,
    hover: Hover,
) {
    if hover.get() == Some(hand.entity)
        || hover.get().and_then(|e| parents.get(e).map(|c| c.0).ok()) == Some(hand.entity)
    {
        hand.node.top = Val::Percent(100.0 - HEIGHT);
    } else {
        hand.node.top = Val::Percent(100.0 - NAME_HEIGHT);
    }
}
#[query_fn]
pub fn update_hand_ui(
    mut hand: Single<(&mut HandUi, Option<&Children>, Entity)>,
    hands: Query<(&Hand, &Peer)>,
    hand_card: Query<&HandUiCard>,
    piles: Query<&Pile>,
    peers: Res<Peers>,
    mut commands: Commands,
    assets: AssetManager,
) {
    let hand_obj = hands
        .iter()
        .find(|h| *h.peer == peers.my_id.unwrap_or_default())
        .unwrap();
    let hand_obj_hash =
        HashSet::<Entity, FxBuildHasher>::from_iter(hand_obj.hand.children.iter().copied());
    let hand_hash =
        HashSet::<Entity, FxBuildHasher>::from_iter(hand.hand_ui.children.iter().copied());
    if hand_obj_hash != hand_hash {
        if let Some(children) = hand.children {
            for &child in children {
                let card = hand_card.get(child).unwrap();
                if !hand_obj_hash.contains(&card.entity) {
                    commands.entity(child).despawn();
                }
            }
        }
        commands.entity(hand.entity).with_children(|parent| {
            for &entity in hand_obj_hash.difference(&hand_hash) {
                let pile = piles.get(entity).unwrap();
                let card = pile.first();
                parent.spawn((
                    HandUiCard { entity },
                    Node { ..Node::default() },
                    ImageCard {
                        id: card.data.id,
                        quality: card.quality,
                        transformed: card.attributes.transformed,
                        back_handle: card.back_handles().map(Handles::image),
                        global_id: card.global_id,
                    },
                    ZIndex(0),
                    card.image_node(assets.card.back_image.clone()),
                ));
            }
        });
        hand.hand_ui.children.clone_from(&hand_obj.hand.children);
    }
}
#[query_fn]
pub fn move_hand_ui(hand: Single<(Entity, &mut Node), With<HandUi>>) {}
