use crate::camera_indicator::move_camera;
use crate::events::hand::set_hand;
use crate::events::hover::select_hovered;
use crate::events::life_counter::{LifeCounter, set_life_counter};
use crate::events::ping_drag::{
    add_player_select_drag, player_select_drag, remove_player_select_drag,
};
use crate::events::save_states::{PileState, SaveState, set_save_state};
use crate::keybinds::Keybind;
use crate::pile::{Pile, set_pile_state, spawn_pile};
use crate::shapes::{Shape, spawn_shape};
use crate::spatial::Spatial;
use crate::ui::chat::net_msg;
use avian3d::prelude::{AngularVelocity, LinearVelocity, Sleeping};
use bevy::input::ButtonInput;
use bevy::log::info;
use bevy::math::Vec3;
use bevy::prelude::{Component, Resource, Transform};
use bevy_ecs::entity::Entity;
use bevy_ecs::lifecycle::{Insert, Remove};
use bevy_ecs::observer::On;
use bevy_ecs::query::{With, Without};
use bevy_ecs::system::{Commands, In, Local, Query, Res, ResMut};
use bevy_p2p::bitcode::{self, Decode, Encode};
use bevy_p2p::events::{Binded, ConnectFailed, PeerConnected, PeerDisconnected};
use bevy_p2p::iroh::EndpointId;
use bevy_p2p::iroh_res::{Compression, IrohResource};
use bevy_p2p::message::{Message, Messages, Net};
use bevy_query_fn_macro::query_fn;
use importer::card::Player;
use importer::coder::DataCoder;
use rand::rngs::StdRng;
use rand::{Rng as _, make_rng};
use rustc_hash::FxBuildHasher;
use std::collections::{HashMap, HashSet};
#[derive(Encode, Decode)]
pub enum Msg {
    Camera {
        #[bitcode(with = "DataCoder<Vec3>")]
        camera: Vec3,
        #[bitcode(with = "DataCoder<Vec3>")]
        cursor: Vec3,
        ping: bool,
    },
    Chat {
        message: Box<str>,
    },
    Shape {
        global_id: GlobalId,
        shape: Shape,
        #[bitcode(with = "DataCoder<Transform>")]
        transform: Transform,
    },
    Pile {
        global_id: GlobalId,
        pile: Pile,
        #[bitcode(with = "DataCoder<Transform>")]
        transform: Transform,
    },
    Request {
        global_id: GlobalId,
    },
    RequestOwnership {
        global_id: GlobalId,
    },
    Hand {
        player: Player,
        list: Box<[GlobalId]>,
    },
    SelectPlayer {
        player: Player,
    },
    SelectDrag {
        from: GlobalId,
        #[bitcode(with = "DataCoder<Option<Vec3>>")]
        to: Option<Vec3>,
    },
    AddSelectDrag {
        from: GlobalId,
        to: GlobalId,
    },
    RemoveSelectDrag {
        from: GlobalId,
        to: GlobalId,
    },
    SelectHovered {
        entities: Box<[GlobalId]>,
    },
    SetPileState {
        global_id: GlobalId,
        state: PileState,
    },
    SaveState {
        state: SaveState,
    },
    SetTransforms {
        #[bitcode(
            with = "crate::coder::DataCoderBox<(GlobalId, Transform, LinearVelocity, AngularVelocity)>"
        )]
        reposition: Box<[(GlobalId, Transform, LinearVelocity, AngularVelocity)]>,
        exists: Box<[GlobalId]>,
    },
    LifeCounter {
        player: Player,
        counter: LifeCounter,
    },
}
#[query_fn]
pub fn net_update(
    net: Net<Msg>,
    spatial: Spatial,
    keybinds: Res<ButtonInput<Keybind>>,
    transforms: Query<
        (
            &GlobalId,
            &Transform,
            &LinearVelocity,
            &AngularVelocity,
            Option<&Sleeping>,
        ),
        With<OwnedObject>,
    >,
    map: Res<GlobalIdMap>,
    peers: Res<Peers>,
    mut lasts: Local<HashMap<GlobalId, bool, FxBuildHasher>>,
    mut last_peer: Local<usize>,
) {
    if net.iroh.is_none() {
        lasts.clear();
        return;
    }
    if let Some((_, cursor, _)) = spatial.ray() {
        let camera = spatial.camera.transform.translation;
        net.broadcast(
            Compression::None,
            Msg::Camera {
                camera,
                cursor,
                ping: keybinds.pressed(Keybind::Ping),
            },
        );
    }
    let mut reposition = Vec::new();
    let mut exists = Vec::new();
    let last_len = lasts.len();
    lasts.retain(|k, _| map.map.contains_key(k));
    let some_removed = last_len != lasts.len();
    for ent in transforms {
        let was_stopped = lasts.entry(*ent.global_id).or_default();
        //TODO ensure physics does not change on clients, likely not meant to be dynamic
        if ent.sleeping.is_none() || !*was_stopped {
            *was_stopped = ent.sleeping.is_some();
            reposition.push((
                *ent.global_id,
                *ent.transform,
                *ent.linear_velocity,
                *ent.angular_velocity,
            ));
        } else {
            exists.push(*ent.global_id);
        }
    }
    if !reposition.is_empty()
        || some_removed
        || last_len != lasts.len()
        || peers.endpoint_to_id.len() > *last_peer
    {
        net.broadcast(
            Compression::None,
            Msg::SetTransforms {
                reposition: reposition.into_boxed_slice(),
                exists: exists.into_boxed_slice(),
            },
        );
    }
    *last_peer = peers.endpoint_to_id.len();
}
#[derive(Resource, Default)]
pub struct DelayedMessages {
    pub messages: Vec<Message<Msg>>,
}
pub fn receive_message(
    mut reader: ResMut<Messages<Msg>>,
    mut delayed: ResMut<DelayedMessages>,
    mut commands: Commands,
) {
    fn run_msg(msg: Message<Msg>, commands: &mut Commands) {
        match msg.message {
            Msg::Camera {
                camera,
                cursor,
                ping,
            } => {
                commands.run_system_cached_with(move_camera, (msg.peer, camera, cursor, ping));
            }
            Msg::Shape {
                global_id,
                shape,
                transform,
            } => {
                commands
                    .run_system_cached_with(spawn_shape, (msg.peer, global_id, shape, transform));
            }
            Msg::Pile {
                global_id,
                pile,
                transform,
            } => {
                commands.run_system_cached_with(spawn_pile, (msg.peer, global_id, pile, transform));
            }
            Msg::SetTransforms { reposition, exists } => {
                commands
                    .run_system_cached_with(set_object_transforms, (msg.peer, reposition, exists));
            }
            Msg::LifeCounter { player, counter } => {
                commands.run_system_cached_with(set_life_counter, (msg.peer, player, counter));
            }
            Msg::Request { global_id } => {
                commands.run_system_cached_with(request_object, (msg.peer, global_id));
            }
            Msg::RequestOwnership { global_id } => {
                commands.run_system_cached_with(request_ownership, (msg.peer, global_id));
            }
            Msg::Hand { player, list } => {
                commands.run_system_cached_with(set_hand, (msg.peer, player, list));
            }
            Msg::SelectPlayer { player } => {
                commands.run_system_cached_with(select_player, (msg.peer, player));
            }
            Msg::SelectDrag { from, to } => {
                commands.run_system_cached_with(player_select_drag, (msg.peer, from, to));
            }
            Msg::AddSelectDrag { from, to } => {
                commands.run_system_cached_with(add_player_select_drag, (msg.peer, from, to));
            }
            Msg::RemoveSelectDrag { from, to } => {
                commands.run_system_cached_with(remove_player_select_drag, (msg.peer, from, to));
            }
            Msg::SetPileState { global_id, state } => {
                commands.run_system_cached_with(set_pile_state, (msg.peer, global_id, state));
            }
            Msg::SaveState { state } => {
                commands.run_system_cached_with(set_save_state, (msg.peer, state));
            }
            Msg::Chat { message } => {
                commands.run_system_cached_with(net_msg, (msg.peer, message));
            }
            Msg::SelectHovered { entities } => {
                commands.run_system_cached_with(select_hovered, (msg.peer, entities));
            }
        }
    }
    for msg in reader.messages.drain(..) {
        run_msg(msg, &mut commands);
    }
    for msg in delayed.messages.drain(..) {
        run_msg(msg, &mut commands);
    }
}
#[query_fn]
pub fn set_object_transforms(
    In((peer, reposition, exist)): In<(
        EndpointId,
        Box<[(GlobalId, Transform, LinearVelocity, AngularVelocity)]>,
        Box<[GlobalId]>,
    )>,
    map: Res<GlobalIdMap>,
    mut query: Query<(&mut Transform, &mut LinearVelocity, &mut AngularVelocity)>,
    net: Net<Msg>,
    mut wait: ResMut<WaitRequest>,
    to_remove: Query<(Entity, &GlobalId, &Endpoint), Without<OwnedObject>>,
    mut commands: Commands,
) {
    for &global_id in &exist {
        if !map.map.contains_key(&global_id) && wait.map.insert((peer, global_id)) {
            net.send(peer, Compression::None, Msg::Request { global_id });
        }
    }
    let mut exist_map: HashSet<GlobalId, FxBuildHasher> = exist.into_iter().collect();
    for (global_id, transform, linear_velocity, angular_velocity) in reposition {
        exist_map.insert(global_id);
        let Some(&ent) = map.map.get(&global_id) else {
            if wait.map.insert((peer, global_id)) {
                net.send(peer, Compression::None, Msg::Request { global_id });
            }
            continue;
        };
        let mut obj = query.get_mut(ent).unwrap();
        *obj.transform = transform;
        *obj.linear_velocity = linear_velocity;
        *obj.angular_velocity = angular_velocity;
    }
    for ent in to_remove {
        if ent.endpoint.peer != peer {
            break;
        }
        if !exist_map.contains(ent.global_id) {
            commands.entity(ent.entity).despawn();
        }
    }
}
#[query_fn]
pub fn request_object(
    In((peer, global_id)): In<(EndpointId, GlobalId)>,
    map: Res<GlobalIdMap>,
    piles: Query<&Pile, With<OwnedObject>>,
    shapes: Query<&Shape, With<OwnedObject>>,
    transforms: Query<&Transform, With<OwnedObject>>,
    net: Net<Msg>,
) {
    let Some(&ent) = map.map.get(&global_id) else {
        return;
    };
    let &transform = transforms.get(ent).unwrap();
    if let Ok(pile) = piles.get(ent).cloned() {
        net.send(
            peer,
            Compression::None,
            Msg::Pile {
                global_id,
                pile,
                transform,
            },
        );
    } else if let Ok(&shape) = shapes.get(ent) {
        net.send(
            peer,
            Compression::None,
            Msg::Shape {
                global_id,
                shape,
                transform,
            },
        );
    }
}
#[query_fn]
pub fn request_ownership(In((peer, global_id)): In<(EndpointId, GlobalId)>, map: Res<GlobalIdMap>) {
    //TODO
    _ = (peer, global_id);
    _ = map;
}
#[query_fn]
pub fn select_player(In((peer, player)): In<(EndpointId, Player)>, mut peers: ResMut<Peers>) {
    peers.endpoint_to_id.insert(peer, player);
}
pub fn global_id_insert(
    on: On<Insert<GlobalId>>,
    global: Query<&GlobalId>,
    mut map: ResMut<GlobalIdMap>,
) {
    map.map.insert(*global.get(on.entity).unwrap(), on.entity);
}
pub fn global_id_remove(
    on: On<Remove<GlobalId>>,
    global: Query<&GlobalId>,
    mut map: ResMut<GlobalIdMap>,
) {
    map.map.remove(global.get(on.entity).unwrap());
}
#[derive(Resource, Default)]
pub struct GlobalIdMap {
    pub map: HashMap<GlobalId, Entity, FxBuildHasher>,
}
#[derive(Resource, Default)]
pub struct WaitRequest {
    pub map: HashSet<(EndpointId, GlobalId), FxBuildHasher>,
}
#[derive(Component, Clone, Copy, Encode, Decode, Hash, Eq, PartialEq)]
pub struct GlobalId {
    pub id: u64,
}
#[derive(Component, Clone, Copy, Encode, Decode, Hash, Eq, PartialEq)]
pub struct OwnedObject;
impl Default for GlobalId {
    fn default() -> Self {
        let mut rng = make_rng::<StdRng>();
        Self { id: rng.next_u64() }
    }
}
#[derive(Component, Clone, Copy)]
pub struct Endpoint {
    pub peer: EndpointId,
}
impl From<EndpointId> for Endpoint {
    fn from(peer: EndpointId) -> Self {
        Self { peer }
    }
}
#[derive(Resource, Default)]
pub struct Peers {
    pub my_endpoint: Option<EndpointId>,
    pub my_id: Player,
    pub endpoint_to_id: HashMap<EndpointId, Player, FxBuildHasher>,
}
pub fn connect_failed(event: On<ConnectFailed>) {
    info!("{} failed", event.peer.fmt_short());
}
pub fn on_connect(event: On<PeerConnected>, mut peers: ResMut<Peers>) {
    info!("{} connect", event.peer.fmt_short());
    peers.endpoint_to_id.insert(event.peer, Player::None);
}
pub fn on_disconnect(event: On<PeerDisconnected>, mut peers: ResMut<Peers>) {
    info!("{} disconnect", event.peer.fmt_short());
    peers.endpoint_to_id.remove(&event.peer);
}
pub fn on_iroh_bind(_: On<Binded>, iroh: Res<IrohResource<Msg>>, mut peers: ResMut<Peers>) {
    peers.my_endpoint = Some(iroh.my_id);
    let id = peers.my_id;
    peers.endpoint_to_id.insert(iroh.my_id, id);
}
