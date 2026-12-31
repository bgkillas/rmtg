use crate::camera_indicator::move_camera;
use crate::events::hand::set_hand;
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
use avian3d::prelude::{AngularVelocity, LinearVelocity};
use bevy::input::ButtonInput;
use bevy::log::info;
use bevy::math::Vec3;
use bevy::prelude::{Component, Resource, Transform};
use bevy_ecs::entity::Entity;
use bevy_ecs::lifecycle::{Insert, Remove};
use bevy_ecs::observer::On;
use bevy_ecs::query::With;
use bevy_ecs::system::{Commands, In, Query, Res, ResMut};
use bevy_p2p::bitcode::{self, Decode, Encode};
use bevy_p2p::events::{ConnectFailed, PeerConnected, PeerDisconnected};
use bevy_p2p::iroh::EndpointId;
use bevy_p2p::iroh_res::Compression;
use bevy_p2p::message::{Messages, Net};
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
    },
    Pile {
        global_id: GlobalId,
        pile: Pile,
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
    SetPileState {
        global_id: GlobalId,
        state: PileState,
    },
    SaveState {
        state: SaveState,
    },
    Kill {
        global_id: GlobalId,
    },
    SetTransform {
        global_id: GlobalId,
        #[bitcode(with = "DataCoder<Transform>")]
        transform: Transform,
        #[bitcode(with = "crate::coder::DataCoder<LinearVelocity>")]
        linear_velocity: LinearVelocity,
        #[bitcode(with = "crate::coder::DataCoder<AngularVelocity>")]
        angular_velocity: AngularVelocity,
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
        (&GlobalId, &Transform, &LinearVelocity, &AngularVelocity),
        With<OwnedObject>,
    >,
) {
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
    for ent in transforms {
        net.broadcast(
            Compression::None,
            Msg::SetTransform {
                global_id: *ent.global_id,
                transform: *ent.transform,
                linear_velocity: *ent.linear_velocity,
                angular_velocity: *ent.angular_velocity,
            },
        );
    }
}
pub fn receive_message(mut reader: ResMut<Messages<Msg>>, mut commands: Commands) {
    for msg in reader.messages.drain(..) {
        match msg.message {
            Msg::Camera {
                camera,
                cursor,
                ping,
            } => {
                commands.run_system_cached_with(move_camera, (msg.peer, camera, cursor, ping));
            }
            Msg::Shape { global_id, shape } => {
                commands.run_system_cached_with(spawn_shape, (msg.peer, global_id, shape));
            }
            Msg::Pile { global_id, pile } => {
                commands.run_system_cached_with(spawn_pile, (msg.peer, global_id, pile));
            }
            Msg::SetTransform {
                global_id,
                transform,
                linear_velocity,
                angular_velocity,
            } => {
                commands.run_system_cached_with(
                    set_object_transform,
                    (
                        msg.peer,
                        global_id,
                        transform,
                        linear_velocity,
                        angular_velocity,
                    ),
                );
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
            Msg::Kill { global_id } => {
                commands.run_system_cached_with(kill_object, (msg.peer, global_id));
            }
        }
    }
}
#[query_fn]
pub fn set_object_transform(
    In((peer, global_id, transform, linear_velocity, angular_velocity)): In<(
        EndpointId,
        GlobalId,
        Transform,
        LinearVelocity,
        AngularVelocity,
    )>,
    map: Res<GlobalIdMap>,
    mut query: Query<(&mut Transform, &mut LinearVelocity, &mut AngularVelocity)>,
    net: Net<Msg>,
    mut wait: ResMut<WaitRequest>,
) {
    let Some(&ent) = map.map.get(&global_id) else {
        if wait.map.insert((peer, global_id)) {
            net.send(peer, Compression::None, Msg::Request { global_id });
        }
        return;
    };
    let mut obj = query.get_mut(ent).unwrap();
    *obj.transform = transform;
    *obj.linear_velocity = linear_velocity;
    *obj.angular_velocity = angular_velocity;
}
#[query_fn]
pub fn request_object(
    In((peer, global_id)): In<(EndpointId, GlobalId)>,
    map: Res<GlobalIdMap>,
    piles: Query<&Pile, With<OwnedObject>>,
    shapes: Query<&Shape, With<OwnedObject>>,
    net: Net<Msg>,
) {
    let Some(&ent) = map.map.get(&global_id) else {
        return;
    };
    if let Ok(pile) = piles.get(ent).cloned() {
        net.send(peer, Compression::None, Msg::Pile { global_id, pile });
    } else if let Ok(&shape) = shapes.get(ent) {
        net.send(peer, Compression::None, Msg::Shape { global_id, shape });
    }
}
#[query_fn]
pub fn request_ownership(In((peer, global_id)): In<(EndpointId, GlobalId)>) {
    //TODO
    _ = (peer, global_id);
}
#[query_fn]
pub fn kill_object(In((peer, global_id)): In<(EndpointId, GlobalId)>) {
    //TODO
    _ = (peer, global_id);
}
#[query_fn]
pub fn select_player(In((peer, player)): In<(EndpointId, Player)>) {
    //TODO
    _ = (peer, player);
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
    pub my_endpoint: Option<Endpoint>,
    pub my_id: Option<Player>,
    pub endpoint_to_id: HashMap<EndpointId, Player, FxBuildHasher>,
}
pub fn connect_failed(event: On<ConnectFailed>) {
    info!("{} failed", event.peer.fmt_short());
}
pub fn on_connect(event: On<PeerConnected>) {
    info!("{} connect", event.peer.fmt_short());
}
pub fn on_disconnect(event: On<PeerDisconnected>) {
    info!("{} disconnect", event.peer.fmt_short());
}
