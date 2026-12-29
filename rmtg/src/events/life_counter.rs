use crate::assets::AssetManager;
use crate::events::hover::NoBoxSelect;
use crate::events::select_drag::{IgnoreSelectableObject, SelectDragTarget, SelectableObject};
use crate::keybinds::Keybind;
use crate::mat::{MAT_DELTA_X, MAT_DELTA_Z};
use crate::pile::Pile;
use crate::spatial::Spatial;
use crate::{CARD_THICKNESS, WORLD_FONT_SIZE};
use avian3d::parry::glamx::Vec2;
use avian3d::prelude::{Collider, RigidBody};
use bevy::color::Srgba;
use bevy::input::ButtonInput;
use bevy::math::Vec3;
use bevy::mesh::Mesh3d;
use bevy::pbr::MeshMaterial3d;
use bevy::prelude::Transform;
use bevy_ecs::bundle::Bundle;
use bevy_ecs::component::Component;
use bevy_ecs::entity::{Entity, EntityHashMap, EntityHashSet};
use bevy_ecs::event::Event;
use bevy_ecs::hierarchy::{ChildOf, Children};
use bevy_ecs::observer::On;
use bevy_ecs::query::Without;
use bevy_ecs::relationship::RelatedSpawner;
use bevy_ecs::resource::Resource;
use bevy_ecs::spawn::{Spawn, SpawnRelated as _, SpawnWith};
use bevy_ecs::system::{Commands, In, Query, Res, ResMut};
use bevy_p2p::bitcode;
use bevy_p2p::bitcode::{Decode, Encode};
use bevy_p2p::iroh::EndpointId;
use bevy_query_fn_macro::query_fn;
use bevy_rich_text3d::{Text3d, Text3dStyling, TextAnchor};
use enum_map::{Enum, EnumMap};
use enumset::EnumSet;
use importer::card::{Player, SubCard};
use importer::combat_damage::CombatData;
#[derive(Enum, Clone, Copy, PartialEq, Eq, Hash, Encode, Decode)]
pub enum CommanderCounter {
    None,
    First(Player),
    Second(Player),
}
impl CommanderCounter {
    pub fn peer(self) -> Option<Player> {
        Some(match self {
            CommanderCounter::None => return None,
            CommanderCounter::First(peer) | CommanderCounter::Second(peer) => peer,
        })
    }
    pub fn val(self) -> u8 {
        match self {
            CommanderCounter::None => 0,
            CommanderCounter::First(p) | CommanderCounter::Second(p) => p.val(),
        }
    }
}
#[derive(Component, Encode, Decode, Clone, Copy)]
pub struct LifeCounter {
    pub life: i64,
    pub commander: CommanderCounter,
}
#[derive(Event)]
pub struct NewLifeCount {
    pub peer: Player,
    pub commander: CommanderCounter,
    pub life: i64,
}
#[derive(Event)]
pub struct NewExpectedDamage {
    pub peer: Player,
}
#[derive(Resource, Default)]
pub struct ExpectedDamage {
    pub peers: EnumMap<Player, CombatState>,
}
#[derive(Default)]
pub struct CombatState {
    pub state: EntityHashMap<EntityHashSet>,
}
impl CombatState {
    pub fn sum<'a>(&self, get: impl Fn(Entity) -> &'a SubCard) -> CombatData {
        let mut data = CombatData::default();
        for (&attacker, defenders) in &self.state {
            let mut list = defenders.iter().map(|&e| get(e)).collect::<Vec<_>>();
            data = data + CombatData::get(get(attacker), &mut list).unwrap();
        }
        data
    }
}
#[query_fn]
pub fn update_expected_damage(
    counters: Query<(&Player, &Children, &LifeCounter)>,
    children: Query<&Children, Without<LifeCounter>>,
    mut expected: ResMut<ExpectedDamage>,
    piles: Query<&Pile>,
    targets: Query<&SelectDragTarget>,
    mut commands: Commands,
) {
    let mut some = false;
    for counter in counters {
        if counter.life_counter.commander != CommanderCounter::None {
            continue;
        }
        let state = &mut expected.peers[*counter.player];
        let old = state.state.clone();
        state.state.clear();
        for child in counter.children {
            if let Ok(target) = targets.get(*child)
                && let Ok(pile) = piles.get(target.source)
                && pile.len() == 1
                && pile.first().can_be_in_combat()
            {
                let mut set = EntityHashSet::new();
                for card_child in children.get(target.source).unwrap() {
                    if let Ok(card_target) = targets.get(*card_child)
                        && let Ok(blocker_pile) = piles.get(card_target.source)
                        && blocker_pile.len() == 1
                        && blocker_pile.first().can_be_in_combat()
                    {
                        set.insert(card_target.source);
                    }
                }
                state.state.insert(target.source, set);
            }
        }
        some |= state.state != old;
    }
    if some {
        for peer in Player::iter() {
            commands.trigger(NewExpectedDamage { peer });
        }
    }
}
#[query_fn]
pub fn on_expected_damage(
    event: On<NewExpectedDamage>,
    counters: Query<(&Player, &Children, &LifeCounter)>,
    mut texts: Query<(&mut CombatDamageText, &mut Text3d)>,
    expected: Res<ExpectedDamage>,
    piles: Query<&Pile>,
) {
    let counter = counters
        .iter()
        .find(|c| *c.player == event.peer && c.life_counter.commander.peer().is_none())
        .unwrap();
    let mut text = texts.get_mut(counter.children[1]).unwrap();
    let data = expected.peers[event.peer].sum(|e| piles.get(e).unwrap().first());
    let total = expected
        .peers
        .values()
        .map(|d| d.sum(|e| piles.get(e).unwrap().first()).lifegain[event.peer])
        .sum::<u64>();
    let delta = total.strict_cast::<i64>() - data.damage;
    text.combat_damage_text.delta = delta;
    *text.text3d = Text3d::new(delta.to_string());
}
#[query_fn]
pub fn update_lifetotal(
    on: On<NewLifeCount>,
    mut counters: Query<(&mut LifeCounter, &Player, &Children)>,
    mut texts: Query<&mut Text3d>,
) {
    let mut counter = counters
        .iter_mut()
        .find(|c| *c.player == on.peer && c.life_counter.commander == on.commander)
        .unwrap();
    counter.life_counter.life = on.life;
    let mut text = texts.get_mut(counter.children[0]).unwrap();
    *text = Text3d::new(on.life.to_string());
}
#[derive(Component, Default)]
pub struct CombatDamageText {
    pub delta: i64,
}
impl LifeCounter {
    pub fn bundle(peer: Player, commander: CommanderCounter, assets: &AssetManager) -> impl Bundle {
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
        let (mut x, mut z) = match commander {
            CommanderCounter::None => (MAT_DELTA_X / 2.0, MAT_DELTA_Z / 2.0),
            CommanderCounter::First(Player::Zero) => {
                (7.0 * MAT_DELTA_X / 4.0, 3.0 * MAT_DELTA_Z / 4.0)
            }
            CommanderCounter::First(Player::One) => (7.0 * MAT_DELTA_X / 4.0, MAT_DELTA_Z / 4.0),
            CommanderCounter::First(Player::Two) => (5.0 * MAT_DELTA_X / 4.0, MAT_DELTA_Z / 4.0),
            CommanderCounter::First(Player::Three) => {
                (5.0 * MAT_DELTA_X / 4.0, 3.0 * MAT_DELTA_Z / 4.0)
            }
            CommanderCounter::Second(Player::Zero) => {
                (3.0 * MAT_DELTA_Z / 4.0, 7.0 * MAT_DELTA_X / 4.0)
            }
            CommanderCounter::Second(Player::One) => (MAT_DELTA_Z / 4.0, 7.0 * MAT_DELTA_X / 4.0),
            CommanderCounter::Second(Player::Two) => (MAT_DELTA_Z / 4.0, 5.0 * MAT_DELTA_X / 4.0),
            CommanderCounter::Second(Player::Three) => {
                (3.0 * MAT_DELTA_Z / 4.0, 5.0 * MAT_DELTA_X / 4.0)
            }
            _ => todo!(),
        };
        if rev_x {
            x = -x;
        }
        if rev_z {
            z = -z;
        }
        let mult = if matches!(commander, CommanderCounter::None) {
            1.0
        } else {
            0.5
        };
        let mesh = assets.text_mesh.mesh.clone();
        let life = if commander.peer().is_some() { 0 } else { 40 };
        (
            peer,
            Self { life, commander },
            NoBoxSelect,
            Mesh3d(assets.meshes.square.clone()),
            MeshMaterial3d(assets.outlines.players[commander.peer().unwrap_or(peer)].clone()),
            Collider::cuboid(1.0, 1.0, CARD_THICKNESS / 64.0),
            RigidBody::Static,
            Transform::from_translation(Vec3::new(x, 0.0, z))
                .with_scale(Vec3::splat(MAT_DELTA_X * mult))
                .looking_to(Vec3::NEG_Y, if rev_z { Vec3::Z } else { Vec3::NEG_Z }),
            Children::spawn((
                Spawn((
                    Transform::from_xyz(0.0, 0.0, CARD_THICKNESS / 64.0),
                    Text3d::new(life.to_string()),
                    Mesh3d::default(),
                    MeshMaterial3d(assets.text_mesh.mesh.clone()),
                    Text3dStyling {
                        size: WORLD_FONT_SIZE,
                        anchor: TextAnchor::CENTER,
                        color: Srgba::BLACK,
                        world_scale: Some(Vec2::splat(0.5)),
                        ..Text3dStyling::default()
                    },
                )),
                SpawnWith(move |parent: &mut RelatedSpawner<ChildOf>| {
                    if commander.peer().is_none() {
                        parent.spawn((
                            peer,
                            CombatDamageText::default(),
                            Collider::cuboid(1.0, 1.0 / 5.0, CARD_THICKNESS / 32.0),
                            RigidBody::Static,
                            NoBoxSelect,
                            IgnoreSelectableObject,
                            Transform::from_xyz(0.0, -1.0 / 3.0, CARD_THICKNESS / 64.0),
                            Text3d::new(0.to_string()),
                            Mesh3d::default(),
                            MeshMaterial3d(mesh),
                            Text3dStyling {
                                size: WORLD_FONT_SIZE,
                                anchor: TextAnchor::CENTER,
                                color: Srgba::BLACK,
                                world_scale: Some(Vec2::splat(0.25)),
                                ..Text3dStyling::default()
                            },
                        ));
                    }
                }),
            )),
        )
    }
}
pub fn startup_life_counters(mut commands: Commands, assets: AssetManager) {
    for peer in EnumSet::<Player>::all() {
        if peer.val() >= 4 {
            continue;
        }
        commands.spawn((
            LifeCounter::bundle(peer, CommanderCounter::None, &assets),
            SelectableObject,
        ));
        for commander in EnumSet::<Player>::all() {
            if commander.val() >= 4 {
                continue;
            }
            commands.spawn(LifeCounter::bundle(
                peer,
                CommanderCounter::First(commander),
                &assets,
            ));
            commands.spawn(LifeCounter::bundle(
                peer,
                CommanderCounter::Second(commander),
                &assets,
            ));
        }
    }
}
#[query_fn]
pub fn life_counter_button(
    spatial: Spatial,
    counters: Query<(&LifeCounter, &Player)>,
    combat_damage: Query<&CombatDamageText>,
    parents: Query<&ChildOf>,
    keybinds: Res<ButtonInput<Keybind>>,
    mut commands: Commands,
) {
    let increment = keybinds.just_pressed(Keybind::Increase);
    let decrement = keybinds.just_pressed(Keybind::Decrease);
    if !(increment ^ decrement) {
        return;
    }
    let Some((hit, _, _)) = spatial.ray() else {
        return;
    };
    let (delta, counter) = match (counters.get(hit.entity), combat_damage.get(hit.entity)) {
        (Ok(counter), Err(_)) => (1, counter),
        (Err(_), Ok(counter)) => (
            counter.delta,
            counters.get(parents.get(hit.entity).unwrap().0).unwrap(),
        ),
        _ => {
            return;
        }
    };
    let life = if increment {
        counter.life_counter.life + delta
    } else {
        counter.life_counter.life - delta
    };
    commands.trigger(NewLifeCount {
        peer: *counter.player,
        commander: counter.life_counter.commander,
        life,
    });
}
#[query_fn]
pub fn set_life_counter(In((peer, player, counter)): In<(EndpointId, Player, LifeCounter)>) {
    //TODO
    _ = (peer, player, counter);
}
