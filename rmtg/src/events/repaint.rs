use crate::CARD_THICKNESS;
use crate::assets::AssetManager;
use crate::pile::Pile;
use avian3d::prelude::Collider;
use bevy::math::Vec3;
use bevy::mesh::Mesh3d;
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::prelude::{Children, Entity, EntityEvent, On, Query, Resource, Transform};
use bevy_ecs::component::Component;
use bevy_ecs::lifecycle::Add;
use bevy_ecs::prelude::Remove;
use bevy_ecs::query::With;
use bevy_ecs::system::{Commands, ResMut};
use bevy_query_fn_macro::query_fn;
use importer::uuid::Uuid;
use rustc_hash::FxBuildHasher;
use std::collections::HashMap;
#[derive(EntityEvent)]
pub struct Repaint {
    pub entity: Entity,
}
#[derive(Resource, Default)]
pub struct GlobalIdMap {
    pub map: HashMap<Uuid, Entity, FxBuildHasher>,
}
impl Repaint {
    #[must_use]
    pub fn new(entity: Entity) -> Self {
        Self { entity }
    }
}
pub const OUTLINES_START: usize = 3;
pub const SELECT_DRAG_START: usize = 6;
pub fn on_pile_added(
    on: On<Add<Pile>>,
    piles: Query<&Pile>,
    mut commands: Commands,
    asset: AssetManager,
    mut global_map: ResMut<GlobalIdMap>,
) {
    let pile = piles.get(on.entity).unwrap();
    for card in pile {
        global_map.map.insert(card.global_id, on.entity);
    }
    commands.entity(on.entity).with_children(|parent| {
        parent.spawn(pile.up(&asset));
        parent.spawn(pile.down(&asset));
        parent.spawn(pile.sides(&asset));
        parent.spawn(pile.outline(
            &asset,
            Transform::from_xyz(0.0, pile.thickness() / 2.0, 0.0),
        ));
        parent.spawn(pile.outline(
            &asset,
            Transform::from_xyz(0.0, -pile.thickness() / 2.0, 0.0),
        ));
        parent.spawn(pile.side_outline(&asset));
    });
    commands.trigger(Repaint::new(on.entity));
}
pub fn on_pile_removed(
    on: On<Remove<Pile>>,
    piles: Query<&Pile>,
    mut global_map: ResMut<GlobalIdMap>,
) {
    let pile = piles.get(on.entity).unwrap();
    if matches!(pile, Pile::Empty) {
        return;
    }
    for card in pile {
        global_map.map.remove(&card.global_id);
    }
}
#[derive(Component)]
pub struct CardLine;
#[query_fn]
pub fn on_repaint(
    on: On<Repaint>,
    mut decks: Query<(&Pile, &Children, &mut Collider)>,
    mut transforms: Query<&mut Transform>,
    mut top: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut commands: Commands,
    assets: AssetManager,
    mut global_map: ResMut<GlobalIdMap>,
    card_lines: Query<(), With<CardLine>>,
) {
    let mut pile = decks.get_mut(on.entity).unwrap();
    global_map.map.retain(|_, ent| *ent != on.entity);
    for card in pile.pile {
        global_map.map.insert(card.global_id, on.entity);
    }
    *pile.collider = pile.pile.collider();
    let mut mat = top.get_mut(pile.children[0]).unwrap();
    if let Some(new) = pile.pile.first().face_handles() {
        mat.0 = new.material();
    }
    let [
        mut up,
        mut down,
        mut side,
        mut outline_up,
        mut outline_down,
        mut side_outline,
    ] = transforms
        .get_many_mut([
            pile.children[0],
            pile.children[1],
            pile.children[2],
            pile.children[3],
            pile.children[4],
            pile.children[5],
        ])
        .unwrap();
    pile.pile.reposition_up(&mut up);
    pile.pile.reposition_down(&mut down);
    pile.pile.reposition_side(&mut side);
    pile.pile.reposition_up(&mut outline_up);
    pile.pile.reposition_down(&mut outline_down);
    pile.pile.reposition_side(&mut side_outline);
    if pile.children.len() - SELECT_DRAG_START != pile.pile.len() - 1 {
        for &ent in &pile.children[SELECT_DRAG_START..] {
            if card_lines.contains(ent) {
                commands.entity(ent).despawn();
            }
        }
        commands.entity(on.entity).with_children(|parent| {
            for i in 1..pile.pile.height_count() {
                parent.spawn((
                    CardLine,
                    Transform::from_xyz(
                        0.0,
                        (i as f32 - pile.pile.height_count() as f32 / 2.0) * CARD_THICKNESS,
                        0.0,
                    )
                    .with_scale(Vec3::new(
                        1.0 + 1.0 / 4096.0,
                        1.0 / 4.0,
                        1.0 + 1.0 / 4096.0,
                    )),
                    Mesh3d(assets.card.side.clone()),
                    MeshMaterial3d(assets.card.inbetween_color.clone()),
                ));
            }
        });
    }
}
