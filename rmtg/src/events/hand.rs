use crate::events::gravity::NewGravity;
use crate::mat::{MAT_DELTA_X, MAT_EDGE_Z};
use crate::net::Peer;
use crate::physics::{GRAVITY, WorldLayer};
use crate::pile::Pile;
use crate::spatial::Spatial;
use crate::{CARD_HEIGHT, CARD_WIDTH, MAT_BAR, MAT_WIDTH};
use avian3d::prelude::{
    AngularVelocity, ColliderAabb, CollisionLayers, LayerMask, LinearVelocity, SleepingDisabled,
};
use bevy::math::Vec3;
use bevy_ecs::bundle::Bundle;
use bevy_ecs::component::Component;
use bevy_ecs::entity::Entity;
use bevy_ecs::lifecycle::{Insert, Remove};
use bevy_ecs::observer::On;
use bevy_ecs::system::{Commands, Query};
use bevy_query_fn_macro::query_fn;
use rustc_hash::FxBuildHasher;
use std::collections::HashSet;

#[derive(Component)]
pub struct Hand {
    pub collider: ColliderAabb,
    pub children: Vec<Entity>,
}
#[derive(Component, Copy, Clone)]
pub struct InHand {
    pub peer: Peer,
}
impl Hand {
    pub fn bundle(peer: Peer) -> impl Bundle {
        let (rev_x, rev_z) = match peer {
            Peer::Zero => (false, false),
            Peer::One => (true, false),
            Peer::Two => (true, true),
            Peer::Three => (false, true),
        };
        let width = MAT_WIDTH - 3.0 * MAT_BAR - CARD_WIDTH;
        let mut x = MAT_DELTA_X + MAT_BAR + width / 2.0;
        let mut z = MAT_EDGE_Z + CARD_HEIGHT / 2.0;
        if rev_x {
            x = -x;
        }
        if rev_z {
            z = -z;
        }
        let collider = ColliderAabb::new(
            Vec3::new(x, CARD_HEIGHT, z),
            Vec3::new(width / 3.0, CARD_HEIGHT, CARD_HEIGHT / 4.0),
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
    commands.spawn(Hand::bundle(Peer::Zero));
    commands.spawn(Hand::bundle(Peer::One));
    commands.spawn(Hand::bundle(Peer::Two));
    commands.spawn(Hand::bundle(Peer::Three));
}
#[query_fn]
pub fn add_to_hand(
    event: On<Insert<InHand>>,
    cards: Query<&InHand>,
    mut hands: Query<(&mut Hand, &Peer)>,
    mut vels: Query<(&mut LinearVelocity, &mut AngularVelocity)>,
    mut commands: Commands,
) {
    let card = cards.get(event.entity).unwrap();
    let mut hand = hands.iter_mut().find(|q| *q.peer == card.peer).unwrap();
    if !hand.hand.children.contains(&event.entity) {
        hand.hand.children.push(event.entity);
    }
    let mut vel = vels.get_mut(event.entity).unwrap();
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
    mut hands: Query<(&mut Hand, &Peer)>,
    mut commands: Commands,
) {
    let card = cards.get(event.entity).unwrap();
    let mut hand = hands.iter_mut().find(|q| *q.peer == card.peer).unwrap();
    hand.hand.children.retain(|e| *e != event.entity);
    if event.trigger().new_archetype.is_none() {
        return;
    }
    commands
        .entity(event.entity)
        .insert((CollisionLayers::new(WorldLayer::Default, LayerMask::ALL),))
        .remove::<SleepingDisabled>();
    commands.trigger(NewGravity::new(event.entity, GRAVITY));
}
#[query_fn]
pub fn update_hand(hands: Query<(&Hand, &Peer)>) {
    for hand in hands {
        _ = hand;
        //TODO
    }
}
#[query_fn]
pub fn add_near_to_hand(
    hands: Query<(&Hand, &Peer)>,
    piles: Query<&Pile>,
    mut commands: Commands,
    spatial: Spatial,
) {
    let mut set = HashSet::<Entity, FxBuildHasher>::default();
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
                        commands.entity(ent).insert(InHand { peer: *hand.peer });
                    }
                }
                true
            });
        for card in &hand.hand.children {
            if !set.contains(card) {
                commands.entity(*card).remove::<InHand>();
            }
        }
    }
}
