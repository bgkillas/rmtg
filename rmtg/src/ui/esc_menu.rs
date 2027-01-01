use crate::events::clipboard::{ClipboardEvent, GetClipboard};
use crate::keybinds::Keybind;
use crate::net::Msg;
use crate::spatial::Spatial;
use crate::ui::buttons::button;
use crate::ui::menu::{Menu, SetMenu};
use crate::ui::right_click::{RemoveRightClickMenu, RightClickMenu};
use crate::{ALPN, FONT_HEIGHT, FONT_SIZE};
use bevy::app::AppExit;
use bevy::clipboard::Clipboard;
use bevy::color::Color;
use bevy::input::ButtonInput;
use bevy::log::warn;
use bevy::prelude::{BackgroundColor, Component, FlexDirection, Resource, Text, Visibility};
use bevy::text::{FontSize, TextFont};
use bevy::ui::{Node, PositionType, Val};
use bevy::ui_widgets::{Activate, observe};
use bevy_ecs::bundle::Bundle;
use bevy_ecs::children;
use bevy_ecs::entity::Entity;
use bevy_ecs::hierarchy::Children;
use bevy_ecs::message::MessageWriter;
use bevy_ecs::observer::On;
use bevy_ecs::prelude::{Single, With};
use bevy_ecs::system::{Commands, If, Local, Query, Res, ResMut};
use bevy_p2p::events::{Binded, ConnectFailed, PeerConnected, PeerDisconnected};
use bevy_p2p::iroh::EndpointId;
use bevy_p2p::iroh_res::{IrohBind, IrohConnect, IrohResource, IrohUnbind};
use bevy_query_fn_macro::query_fn;
use rustc_hash::FxBuildHasher;
use std::collections::HashMap;
use std::time::Instant;
#[derive(Component)]
pub struct EscMenu;
#[derive(Component)]
pub struct ConnectionPanel;
#[derive(Component, Clone, Copy)]
pub struct ConnectionPanelPeer {
    pub peer: EndpointId,
    pub connected: bool,
}
impl EscMenu {
    #[must_use]
    pub fn bundle() -> impl Bundle {
        (
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..Node::default()
            },
            Self,
            Visibility::Hidden,
            BackgroundColor(Color::srgba_u8(0, 0, 0, 128)),
            children![
                (
                    Node {
                        flex_direction: FlexDirection::Column,
                        flex_shrink: 0.0,
                        width: Val::Percent(25.0),
                        height: Val::Percent(50.0),
                        left: Val::Percent(37.5),
                        top: Val::Percent(25.0),
                        position_type: PositionType::Absolute,
                        ..Node::default()
                    },
                    Visibility::Inherited,
                    children![
                        (button("Copy Endpoint"), observe(on_copy)),
                        (button("Connect To Clipboard"), observe(on_connect)),
                        (button("Disconnect"), observe(on_disconnect)),
                        (button("Moxfield Deck List"), observe(on_moxfield_deck_list)),
                        (button("Import Deck"), observe(on_deck_import)),
                        (button("Save States"), observe(on_save_states)),
                        (button("Exit"), observe(on_exit)),
                    ]
                ),
                (
                    ConnectionPanel,
                    Node {
                        width: Val::Percent(25.0),
                        height: Val::Percent(100.0),
                        left: Val::Percent(0.0),
                        top: Val::Percent(0.0),
                        position_type: PositionType::Absolute,
                        flex_direction: FlexDirection::Column,
                        flex_shrink: 0.0,
                        ..Node::default()
                    },
                    Visibility::Inherited,
                )
            ],
        )
    }
}
impl ConnectionPanelPeer {
    #[must_use]
    pub fn new(peer: EndpointId) -> Self {
        Self {
            peer,
            connected: false,
        }
    }
    #[must_use]
    pub fn connected(mut self) -> Self {
        self.connected = true;
        self
    }
    pub fn bundle(self) -> impl Bundle {
        (
            self,
            Node {
                height: Val::Px(FONT_HEIGHT * 1.5),
                min_height: Val::Px(FONT_HEIGHT * 1.5),
                ..Node::default()
            },
            Visibility::Inherited,
            children![(
                Node { ..Node::default() },
                Visibility::Inherited,
                Text::new(format!("{}: ?", self.peer.fmt_short())),
                TextFont {
                    font_size: FontSize::Px(FONT_SIZE / 2.0),
                    ..TextFont::default()
                },
            )],
        )
    }
}
#[query_fn]
pub fn update_connection_panel(
    peers: Query<(&ConnectionPanelPeer, &Children)>,
    mut texts: Query<&mut Text>,
    net: If<Res<IrohResource<Msg>>>,
    mut time: Local<u8>,
    mut is_last_time: Local<Option<Instant>>,
    mut last_bytes: Local<HashMap<EndpointId, (u64, u64), FxBuildHasher>>,
) {
    *time += 1;
    if *time != 20 {
        return;
    }
    *time = 0;
    let Some(last_time) = &mut *is_last_time else {
        *is_last_time = Some(Instant::now());
        return;
    };
    let time = Instant::now().duration_since(*last_time);
    for peer in peers {
        if !peer.connection_panel_peer.connected {
            continue;
        }
        let Some((conn, path)) = net
            .inner
            .blocking_lock()
            .stats(peer.connection_panel_peer.peer)
        else {
            continue;
        };
        let mut text = texts.get_mut(peer.children[0]).unwrap();
        let (rx, tx) = last_bytes
            .entry(peer.connection_panel_peer.peer)
            .or_default();
        text.0 = format!(
            "{}: rtt: {:.2}ms,\nrx: {:.2}kb/s, tx: {:.2}kb/s",
            peer.connection_panel_peer.peer.fmt_short(),
            path.rtt.as_millis_f64(),
            (conn.udp_rx.bytes - *rx) as f64 / time.as_secs_f64() / 1000.0,
            (conn.udp_tx.bytes - *tx) as f64 / time.as_secs_f64() / 1000.0,
        );
        *rx = conn.udp_rx.bytes;
        *tx = conn.udp_tx.bytes;
    }
    *last_time = Instant::now();
}
#[query_fn]
pub fn esc_on_failed(
    event: On<ConnectFailed>,
    query: Query<(Entity, &ConnectionPanelPeer)>,
    mut commands: Commands,
) {
    for ent in query {
        if ent.connection_panel_peer.peer == event.peer {
            commands.entity(ent.entity).despawn();
            break;
        }
    }
}
#[query_fn]
pub fn esc_on_attempt(
    event: On<IrohConnect>,
    ent: Single<Entity, With<ConnectionPanel>>,
    mut commands: Commands,
) {
    commands
        .entity(*ent)
        .with_child(ConnectionPanelPeer::new(event.peer).bundle());
}
#[query_fn]
pub fn esc_on_connect(
    event: On<PeerConnected>,
    query: Query<&mut ConnectionPanelPeer>,
    mut commands: Commands,
    ent: Single<Entity, With<ConnectionPanel>>,
) {
    let mut some = false;
    for mut panel in query {
        if panel.peer == event.peer {
            panel.connected = true;
            some = true;
            break;
        }
    }
    if !some {
        commands
            .entity(*ent)
            .with_child(ConnectionPanelPeer::new(event.peer).connected().bundle());
    }
}
#[query_fn]
pub fn esc_on_disconnect(
    event: On<PeerDisconnected>,
    query: Query<(Entity, &ConnectionPanelPeer)>,
    mut commands: Commands,
) {
    for ent in query {
        if ent.connection_panel_peer.peer == event.peer {
            commands.entity(ent.entity).despawn();
            break;
        }
    }
}
#[derive(Resource, Default)]
pub struct CopyOnSpawn;
fn on_save_states(_: On<Activate>, mut commands: Commands) {
    commands.trigger(SetMenu::new(Menu::SaveStateSlider));
}
fn on_copy(
    _: On<Activate>,
    mut commands: Commands,
    iroh: Option<Res<IrohResource<Msg>>>,
    tried: Option<Res<CopyOnSpawn>>,
    mut clipboard: ResMut<Clipboard>,
) {
    if let Some(inner) = iroh {
        if let Err(e) = clipboard.set_text(inner.my_id.to_string()) {
            warn!("{e:?}");
        }
    } else if tried.is_none() {
        commands.init_resource::<CopyOnSpawn>();
        commands.trigger(IrohBind::new(ALPN));
    }
}
fn on_moxfield_deck_list(_: On<Activate>, mut commands: Commands) {
    commands.trigger(SetMenu::new(Menu::Moxfield));
}
fn on_deck_import(_: On<Activate>, mut commands: Commands, spatial: Spatial) {
    let Some((_, pos, _)) = spatial.ray() else {
        return;
    };
    commands.trigger(GetClipboard::text(ClipboardEvent::ImportDeck(pos)));
}
pub fn on_iroh_bind_copy(
    _: On<Binded>,
    _: If<Res<CopyOnSpawn>>,
    mut commands: Commands,
    iroh: Res<IrohResource<Msg>>,
    mut clipboard: ResMut<Clipboard>,
) {
    commands.remove_resource::<CopyOnSpawn>();
    if let Err(e) = clipboard.set_text(iroh.my_id.to_string()) {
        warn!("{e:?}");
    }
}
fn on_connect(_: On<Activate>, mut commands: Commands) {
    commands.trigger(GetClipboard::text(ClipboardEvent::ConnectToEndpoint));
}
fn on_disconnect(_: On<Activate>, mut commands: Commands) {
    commands.trigger(IrohUnbind);
}
fn on_exit(_: On<Activate>, mut writer: MessageWriter<AppExit>) {
    writer.write(AppExit::Success);
}
#[query_fn]
pub fn toggle_esc_menu(
    keybinds: Res<ButtonInput<Keybind>>,
    menu: Res<Menu>,
    mut commands: Commands,
    right_menu: Option<Single<(), With<RightClickMenu>>>,
) {
    if keybinds.just_pressed(Keybind::Menu) {
        if right_menu.is_some() {
            commands.trigger(RemoveRightClickMenu);
        }
        commands.trigger(SetMenu::new(match *menu {
            Menu::World => Menu::Esc,
            Menu::Side | Menu::Counter | Menu::Moxfield | Menu::Esc | Menu::SaveStateSlider => {
                Menu::World
            }
        }));
    }
}
