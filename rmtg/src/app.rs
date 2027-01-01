use crate::camera::{camera_rotation, camera_translation};
use crate::card_spot::add_to_card_spot;
use crate::drag::{drag, drag_fixed};
use crate::draw::{draw_to_hand, update_draw};
use crate::events::add_events;
use crate::events::clipboard::{PollClipboard, poll_clipboards};
use crate::events::clone::{CloneObjs, update_clone};
use crate::events::delete::do_delete;
use crate::events::flip::trigger_flip;
use crate::events::hand::{add_near_to_hand, hand_startup, update_hand};
use crate::events::hover::{update_box_select, update_hover};
use crate::events::life_counter::{
    ExpectedDamage, life_counter_button, startup_life_counters, update_expected_damage,
};
use crate::events::pile_merge::{DelayPileMerge, delayed_pile_merge, merge_hover};
use crate::events::ping_drag::update_ping_drag;
use crate::events::repaint::CardGlobalIdMap;
use crate::events::roll::{do_roll, update_rolling};
use crate::events::save_states::{SaveStates, update_save_states};
use crate::events::scale::update_scale;
use crate::events::scroll::{
    Scroll, ScrollToContentSize, scroll, scroll_to_content_size, send_scroll_events,
};
use crate::events::select_drag::{
    add_select_drags, update_select_drags, update_select_maybe_drags,
};
use crate::events::tap::trigger_tap;
use crate::events::transform::trigger_transform;
use crate::focus::update_focus;
use crate::keybinds::{FocusState, Keybind, KeybindsList, MenuState, update_keybinds};
use crate::mat::create_mats;
use crate::net::{
    DelayedMessages, GlobalIdMap, Msg, Peers, WaitRequest, net_update, receive_message,
};
use crate::pile::register_cards;
use crate::spatial::{Cursor, update_cursor};
use crate::startup::{spawn_objects, startup};
use crate::ui::alt_menu::{RotateUi, on_ui_rotate, update_alt_menu};
use crate::ui::esc_menu::{toggle_esc_menu, update_connection_panel};
use crate::ui::hand::{
    add_to_hand_ui, move_card_hand_ui, set_card_hand_ui, update_hand_ui, update_hand_ui_height,
};
use crate::ui::menu::Menu;
use crate::ui::moxfield::startup_moxfield;
use crate::ui::right_click::trigger_right_click_menu;
use crate::ui::side::{
    DelayedHoveredMessage, activate_side_menu, move_cards_in, move_cards_out,
    on_side_delayed_hover, update_side_search,
};
use crate::ui::tasks::update_tasks_counter;
use crate::ui::text_box::text_submission;
use crate::{APP_NAME, FONT, PHYSICS_SCALE, USER_AGENT};
use avian3d::PhysicsPlugins;
use bevy::DefaultPlugins;
use bevy::app::{
    App, AppExit, FixedUpdate, PluginGroup as _, PostUpdate, PreUpdate, Startup, TaskPoolOptions,
    TaskPoolPlugin, TaskPoolThreadAssignmentPolicy, Update,
};
use bevy::asset::{AssetMetaCheck, AssetPlugin};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs as _;
#[cfg(feature = "colliders")]
use bevy::gizmos::AppGizmoBuilder as _;
use bevy::image::{ImageFilterMode, ImagePlugin, ImageSamplerDescriptor};
use bevy::input::{ButtonInput, InputSystems};
use bevy::settings::SettingsPlugin;
use bevy::ui::UiSystems;
use bevy::window::{Window, WindowPlugin};
use bevy_p2p::plugin::P2PPlugin;
use bevy_rich_text3d::{LoadFonts, Text3dPlugin};
use importer::scryfall::CACHE;
#[must_use]
pub fn app_run() -> AppExit {
    _ = *CACHE;
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "rmtg".to_owned(),
                    resizable: true,
                    fit_canvas_to_parent: true,
                    #[cfg(feature = "fps")]
                    present_mode: bevy::window::PresentMode::Immediate,
                    ..Window::default()
                }),
                ..WindowPlugin::default()
            })
            .set(AssetPlugin {
                meta_check: AssetMetaCheck::Never,
                ..AssetPlugin::default()
            })
            .set(ImagePlugin {
                default_sampler: ImageSamplerDescriptor {
                    mag_filter: ImageFilterMode::Linear,
                    min_filter: ImageFilterMode::Linear,
                    mipmap_filter: ImageFilterMode::Linear,
                    anisotropy_clamp: 16,
                    ..ImageSamplerDescriptor::default()
                },
            })
            .set(TaskPoolPlugin {
                task_pool_options: TaskPoolOptions {
                    min_total_threads: 1,
                    max_total_threads: usize::MAX,
                    io: TaskPoolThreadAssignmentPolicy {
                        min_threads: 2,
                        max_threads: 2,
                        percent: 0.25,
                        on_thread_spawn: None,
                        on_thread_destroy: None,
                    },
                    async_compute: TaskPoolThreadAssignmentPolicy {
                        min_threads: 2,
                        max_threads: 2,
                        percent: 0.25,
                        on_thread_spawn: None,
                        on_thread_destroy: None,
                    },
                    compute: TaskPoolThreadAssignmentPolicy {
                        min_threads: 1,
                        max_threads: usize::MAX,
                        percent: 1.0,
                        on_thread_spawn: None,
                        on_thread_destroy: None,
                    },
                },
            }),
    );
    app.add_plugins(PhysicsPlugins::default().with_length_unit(PHYSICS_SCALE));
    app.add_plugins(SettingsPlugin::new(APP_NAME));
    app.add_plugins(P2PPlugin::<Msg>::new(
        #[cfg(feature = "steam")]
        crate::STEAM_APP_ID,
    ));
    app.add_plugins(Text3dPlugin::default());
    #[cfg(not(feature = "fps"))]
    app.add_plugins(bevy_framepace::FramepacePlugin);
    #[cfg(feature = "fps")]
    app.add_plugins(bevy::dev_tools::fps_overlay::FpsOverlayPlugin::default());
    #[cfg(feature = "colliders")]
    app.add_plugins(avian3d::debug_render::PhysicsDebugPlugin);
    #[cfg(feature = "colliders")]
    app.insert_gizmo_config(
        avian3d::debug_render::PhysicsGizmos {
            axis_lengths: None,
            collider_color: Some(bevy::color::Color::srgba_u8(0, 0, 0, 127)),
            sleeping_color_multiplier: None,
            ..avian3d::debug_render::PhysicsGizmos::default()
        },
        bevy::gizmos::config::GizmoConfig::default(),
    );
    app.insert_resource(LoadFonts {
        font_embedded: vec![FONT],
        ..LoadFonts::default()
    });
    app.init_resource::<Menu>();
    app.init_resource::<KeybindsList>();
    app.init_resource::<Peers>();
    app.init_resource::<Client>();
    app.init_resource::<Cursor>();
    app.init_resource::<ButtonInput<Keybind>>();
    app.init_resource::<PollClipboard>();
    app.init_resource::<CloneObjs>();
    app.init_resource::<CardGlobalIdMap>();
    app.init_resource::<GlobalIdMap>();
    app.init_resource::<DelayedMessages>();
    app.init_resource::<WaitRequest>();
    app.init_resource::<ExpectedDamage>();
    app.init_resource::<SaveStates>();
    app.init_resource::<MenuState>();
    app.init_resource::<FocusState>();
    app.add_message::<Scroll>();
    app.add_message::<ScrollToContentSize>();
    app.add_message::<DelayPileMerge>();
    app.add_message::<DelayedHoveredMessage>();
    app.add_message::<RotateUi>();
    add_events(&mut app);
    app.add_systems(
        Startup,
        (
            startup,
            spawn_objects,
            create_mats,
            hand_startup,
            startup_moxfield,
            startup_life_counters,
        )
            .chain(),
    );
    app.add_systems(
        PreUpdate,
        (delayed_pile_merge, update_cursor, update_keybinds).after(InputSystems),
    );
    app.add_systems(
        Update,
        (
            (update_focus, toggle_esc_menu, activate_side_menu).chain(),
            on_side_delayed_hover,
            move_cards_out,
            move_cards_in,
            update_side_search,
            update_ping_drag,
            (camera_rotation, camera_translation).chain(),
            (
                (update_box_select, update_hover).chain(),
                (
                    (do_roll, update_rolling).chain(),
                    (
                        add_select_drags,
                        update_select_drags,
                        update_select_maybe_drags,
                        update_expected_damage,
                    )
                        .chain(),
                    life_counter_button,
                    do_delete,
                    update_clone,
                    update_scale,
                    trigger_tap,
                    trigger_flip,
                    trigger_transform,
                    merge_hover,
                    (
                        add_near_to_hand,
                        draw_to_hand,
                        add_to_hand_ui,
                        update_hand,
                        update_hand_ui_height,
                        update_hand_ui,
                        set_card_hand_ui,
                        (drag, update_draw).chain(),
                    )
                        .chain(),
                ),
            )
                .chain(),
            text_submission,
            send_scroll_events,
            trigger_right_click_menu,
            update_alt_menu,
            add_to_card_spot,
        )
            .chain(),
    );
    app.add_systems(
        PostUpdate,
        (
            (
                (scroll, scroll_to_content_size).chain(),
                on_ui_rotate,
                move_card_hand_ui,
            )
                .after(UiSystems::Layout),
            update_save_states,
        ),
    );
    app.add_systems(
        FixedUpdate,
        (
            (net_update, receive_message).chain(),
            update_connection_panel,
            poll_clipboards,
            register_cards,
            update_tasks_counter,
            drag_fixed,
        ),
    );
    app.run()
}
#[derive(Resource)]
pub struct Client {
    pub client: importer::reqwest::Client,
}
impl Default for Client {
    fn default() -> Self {
        Self {
            client: importer::reqwest::Client::builder()
                .user_agent(USER_AGENT)
                .build()
                .unwrap(),
        }
    }
}
