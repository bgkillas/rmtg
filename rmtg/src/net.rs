use crate::camera_indicator::move_camera;
use crate::events::hand::set_hand;
use crate::events::life_counter::{LifeCounter, set_life_counter};
use crate::events::ping_drag::{
    add_player_select_drag, player_select_drag, remove_player_select_drag,
};
use crate::keybinds::Keybind;
use crate::pile::{Pile, spawn_pile};
use crate::shapes::{Shape, spawn_shape};
use crate::spatial::Spatial;
use avian3d::prelude::{AngularVelocity, LinearVelocity};
use bevy::input::ButtonInput;
use bevy::log::info;
use bevy::math::Vec3;
use bevy::prelude::{Component, PopulatedMessageReader, Resource, Transform};
use bevy_ecs::observer::On;
use bevy_ecs::system::{Commands, In, Res};
use bevy_p2p::bitcode::{self, Decode, Encode};
use bevy_p2p::events::{ConnectFailed, PeerConnected, PeerDisconnected};
use bevy_p2p::iroh::EndpointId;
use bevy_p2p::iroh_res::Compression;
use bevy_p2p::message::{MessageReceived, Net};
use bevy_query_fn_macro::query_fn;
use bimap::BiHashMap;
use enum_map::{Enum, EnumMap};
use enumset::EnumSetType;
use importer::card::Player;
use importer::coder::DataCoder;
use rand::RngExt as _;
use rand::rngs::StdRng;
use rustc_hash::FxBuildHasher;

#[derive(Encode, Decode)]
pub enum Msg {
    Camera {
        #[bitcode(with = "DataCoder<Vec3>")]
        camera: Vec3,
        #[bitcode(with = "DataCoder<Vec3>")]
        cursor: Vec3,
        ping: bool,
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
    Transform {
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
pub fn net_update(net: Net<Msg>, spatial: Spatial, keybinds: Res<ButtonInput<Keybind>>) {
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
}
pub fn receive_message(
    mut reader: PopulatedMessageReader<MessageReceived<Msg>>,
    mut commands: Commands,
) {
    for msg in reader.read() {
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
            Msg::Pile {
                global_id,
                ref pile,
            } => {
                commands.run_system_cached_with(spawn_pile, (msg.peer, global_id, pile.clone()));
            }
            Msg::Transform {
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
            Msg::Hand { player, ref list } => {
                commands.run_system_cached_with(set_hand, (msg.peer, player, list.clone()));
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
) {
    //TODO
    _ = (
        peer,
        global_id,
        transform,
        linear_velocity,
        angular_velocity,
    );
}
#[query_fn]
pub fn request_object(In((peer, global_id)): In<(EndpointId, GlobalId)>) {
    //TODO
    _ = (peer, global_id);
}
#[query_fn]
pub fn request_ownership(In((peer, global_id)): In<(EndpointId, GlobalId)>) {
    //TODO
    _ = (peer, global_id);
}
#[query_fn]
pub fn select_player(In((peer, player)): In<(EndpointId, Player)>) {
    //TODO
    _ = (peer, player);
}
#[derive(Component, Clone, Copy, Encode, Decode)]
pub struct GlobalId {
    pub id: u64,
}
impl Default for GlobalId {
    fn default() -> Self {
        let mut rng = rand::make_rng::<StdRng>();
        let id = rng.random();
        Self { id }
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
#[derive(Enum, EnumSetType, Component, Default, Debug, Hash, Encode, Decode)]
pub enum Peer {
    #[default]
    Zero,
    One,
    Two,
    Three,
}
impl Peer {
    pub fn iter() -> impl Iterator<Item = Self> {
        [Self::Zero, Self::One, Self::Two, Self::Three].into_iter()
    }
    pub fn new(id: usize) -> Self {
        match id {
            0 => Peer::Zero,
            1 => Peer::One,
            2 => Peer::Two,
            3 => Peer::Three,
            _ => unreachable!(),
        }
    }
}
#[derive(Resource, Default)]
pub struct Peers {
    pub my_endpoint: Option<Endpoint>,
    pub my_id: Option<Peer>,
    pub peer_to_id: BiHashMap<Peer, EndpointId, FxBuildHasher, FxBuildHasher>,
    pub peer_to_player: BiEnumMap<Peer, Player>,
}
impl Default for BiEnumMap<Peer, Player> {
    fn default() -> Self {
        Self {
            left: EnumMap::from_array([Player::Zero, Player::One, Player::Two, Player::Three]),
            right: EnumMap::from_array([Peer::Zero, Peer::One, Peer::Two, Peer::Three]),
        }
    }
}
pub struct BiEnumMap<A: Enum + Copy, B: Enum + Copy> {
    left: EnumMap<A, B>,
    right: EnumMap<B, A>,
}
impl<A: Enum + Copy, B: Enum + Copy> BiEnumMap<A, B> {
    pub fn get_by_left(&self, left: A) -> B {
        self.left[left]
    }
    pub fn get_by_right(&self, right: B) -> A {
        self.right[right]
    }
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
