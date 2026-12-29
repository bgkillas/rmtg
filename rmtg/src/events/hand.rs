use crate::drag::Dragging;
use crate::events::gravity::NewGravity;
use crate::mat::{MAT_DELTA_X, MAT_EDGE_Z};
use crate::net::GlobalId;
use crate::physics::{GRAVITY, WorldLayer};
use crate::pile::Pile;
use crate::spatial::Spatial;
use crate::{CARD_HEIGHT, CARD_THICKNESS, CARD_WIDTH, MAT_WIDTH};
use avian3d::prelude::{
    AngularVelocity, ColliderAabb, CollisionLayers, LayerMask, LinearVelocity, SleepingDisabled,
};
use bevy::math::{Dir3, Vec3};
use bevy::prelude::Transform;
use bevy_ecs::bundle::Bundle;
use bevy_ecs::component::Component;
use bevy_ecs::entity::{Entity, EntityHashSet};
use bevy_ecs::lifecycle::{Insert, Remove};
use bevy_ecs::observer::On;
use bevy_ecs::query::With;
use bevy_ecs::system::{Commands, In, Query};
use bevy_p2p::iroh::EndpointId;
use bevy_query_fn_macro::query_fn;
use importer::card::Player;

const HAND_OVERLAP: usize = 9;
#[derive(Component)]
pub struct Hand {
    pub collider: ColliderAabb,
    pub children: Vec<Entity>,
}
#[derive(Component, Copy, Clone)]
pub struct InHand {
    pub peer: Player,
}
#[derive(Component, Copy, Clone)]
pub struct InHandWait;
pub fn hand_transform(peer: Player) -> Transform {
    let (rev_x, rev_z) = match peer {
        Player::Zero => (false, false),
        Player::One => (true, false),
        Player::Two => (true, true),
        Player::Three => (false, true),
        Player::None
        | Player::Spectator
        | Player::Four
        | Player::Five
        | Player::Six
        | Player::Seven => todo!(),
    };
    let mut x = MAT_DELTA_X + MAT_WIDTH / 2.0;
    let mut z = MAT_EDGE_Z + CARD_HEIGHT / 2.0;
    if rev_x {
        x = -x;
    }
    if rev_z {
        z = -z;
    }
    let mut t = Transform::from_xyz(x, CARD_HEIGHT / 4.0, z);
    if rev_z {
        t.look_to(Dir3::Z, Dir3::Y);
    }
    t
}
impl Hand {
    pub fn bundle(peer: Player) -> impl Bundle {
        let collider = ColliderAabb::new(
            hand_transform(peer).translation,
            Vec3::new(4.0 * CARD_WIDTH, CARD_HEIGHT, CARD_HEIGHT / 4.0),
        );
        (
            Self {
                collider,
                children: Vec::with_capacity(128),
            },
            peer,
        )
    }
}
#[query_fn]
pub fn hand_startup(mut commands: Commands) {
    commands.spawn(Hand::bundle(Player::Zero));
    commands.spawn(Hand::bundle(Player::One));
    commands.spawn(Hand::bundle(Player::Two));
    commands.spawn(Hand::bundle(Player::Three));
}
#[query_fn]
pub fn add_to_hand(
    event: On<Insert<InHand>>,
    cards: Query<&InHand>,
    mut hands: Query<(&mut Hand, &Player)>,
    mut vels: Query<(&mut LinearVelocity, &mut AngularVelocity, &Transform)>,
    mut commands: Commands,
    dragging: Query<(), With<Dragging>>,
) {
    let card = cards.get(event.entity).unwrap();
    let mut hand = hands.iter_mut().find(|q| *q.player == card.peer).unwrap();
    let mut vel = vels.get_mut(event.entity).unwrap();
    if !hand.hand.children.contains(&event.entity) {
        if dragging.contains(event.entity) {
            let hand_transform = hand_transform(*hand.player);
            let i = get_pos(
                hand.hand.children.len() + 1,
                (hand_transform.rotation.inverse()
                    * (vel.transform.translation - hand_transform.translation))
                    .x,
            );
            hand.hand.children.insert(i, event.entity);
        } else {
            hand.hand.children.push(event.entity);
        }
    }
    vel.linear_velocity.0 = Vec3::splat(0.0);
    vel.angular_velocity.0 = Vec3::splat(0.0);
    commands.entity(event.entity).insert((
        CollisionLayers::new(WorldLayer::Default, LayerMask::NONE),
        SleepingDisabled,
    ));
    commands.trigger(NewGravity::new(event.entity, 0.0));
}
#[query_fn]
pub fn remove_from_hand(
    event: On<Remove<InHand>>,
    cards: Query<&InHand>,
    mut hands: Query<(&mut Hand, &Player)>,
    mut commands: Commands,
) {
    let card = cards.get(event.entity).unwrap();
    let mut hand = hands.iter_mut().find(|q| *q.player == card.peer).unwrap();
    hand.hand.children.retain(|&e| e != event.entity);
    if event.trigger().new_archetype.is_none() {
        return;
    }
    commands
        .entity(event.entity)
        .insert(CollisionLayers::new(WorldLayer::Default, LayerMask::ALL))
        .remove::<SleepingDisabled>();
    commands.trigger(NewGravity::new(event.entity, GRAVITY));
}
fn to_pos(total: usize, current: usize) -> Transform {
    let mut delta = Vec3::splat(0.0);
    if total != 1 {
        let p = current as f32 / (total - 1) as f32 - 0.5;
        delta.y = p * total as f32 * CARD_THICKNESS / 3.0;
        delta.x = if total > HAND_OVERLAP {
            p * (HAND_OVERLAP - 1) as f32 * CARD_WIDTH
        } else {
            (current as f32 - (total - 1) as f32 / 2.0) * CARD_WIDTH
        };
    }
    Transform::from_translation(delta)
}
fn get_pos(total: usize, x: f32) -> usize {
    if total > HAND_OVERLAP {
        ((x / ((HAND_OVERLAP - 1) as f32 * CARD_WIDTH) + 0.5) * (total - 1) as f32).round() as usize
    } else {
        (x / CARD_WIDTH + (total - 1) as f32 / 2.0).round() as usize
    }
    .min(total - 1)
}
#[query_fn]
pub fn update_hand(
    mut hands: Query<(&mut Hand, &Player)>,
    mut transforms: Query<&mut Transform>,
    dragging: Query<(), With<Dragging>>,
) {
    for mut hand in hands.iter_mut() {
        let hand_transform = hand_transform(*hand.player);
        for (i, &ent) in hand.hand.children.iter().enumerate() {
            if !dragging.contains(ent) {
                continue;
            }
            let t = transforms.get(ent).unwrap();
            let j = get_pos(
                hand.hand.children.len(),
                (hand_transform.rotation.inverse() * (t.translation - hand_transform.translation))
                    .x,
            );
            if i != j {
                hand.hand.children.swap(i, j);
                break;
            }
        }
        for (i, &ent) in hand.hand.children.iter().enumerate() {
            if dragging.contains(ent) {
                continue;
            }
            let mut t = transforms.get_mut(ent).unwrap();
            *t = hand_transform * to_pos(hand.hand.children.len(), i);
        }
    }
}
#[query_fn]
pub fn add_near_to_hand(
    hands: Query<(&Hand, &Player)>,
    piles: Query<&Pile>,
    wait: Query<(), With<InHandWait>>,
    mut commands: Commands,
    spatial: Spatial,
) {
    let mut set = EntityHashSet::default();
    for hand in hands {
        set.clear();
        spatial
            .spatial
            .aabb_intersections_with_aabb_callback(hand.hand.collider, |ent| {
                if let Ok(pile) = piles.get(ent)
                    && pile.len() == 1
                {
                    set.insert(ent);
                    if !hand.hand.children.contains(&ent) {
                        commands.entity(ent).insert(InHand { peer: *hand.player });
                    }
                }
                true
            });
        for card in &hand.hand.children {
            if !set.contains(card) {
                if wait.contains(*card) {
                    commands.entity(*card).remove::<InHandWait>();
                } else {
                    commands.entity(*card).remove::<InHand>();
                }
            }
        }
    }
}
#[query_fn]
pub fn set_hand(In((peer, player, list)): In<(EndpointId, Player, Box<[GlobalId]>)>) {
    //TODO
    _ = (peer, player, list);
}
