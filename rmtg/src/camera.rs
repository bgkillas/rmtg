use crate::focus::Focus;
use crate::keybinds::Keybind;
use crate::mat::{MAT_DELTA_Z, MAT_EDGE_Z, MAT_X};
use crate::net::Peers;
use crate::spatial::Spatial;
use crate::ui::menu::Menu;
use crate::{CARD_HEIGHT, CARD_THICKNESS, MAT_WIDTH, START_Y, W};
use bevy::camera::Camera3d;
use bevy::input::ButtonInput;
use bevy::input::mouse::{
    AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollPixelsPerLine, MouseScrollUnit,
};
use bevy::math::{Dir3, EulerRot, Quat, Vec2, Vec3};
use bevy::prelude::{InfinitePlane3d, Res, Transform};
use bevy::time::Time;
use bevy::window::Window;
use bevy_ecs::component::Component;
use bevy_ecs::query::With;
use bevy_ecs::system::{ParamSet, Single};
use bevy_query_fn_macro::query_fn;
use importer::card::Player;
use std::f32::consts::PI;

#[derive(Component, Default)]
pub struct CameraVelocity {
    pub vec: Vec3,
}
#[query_fn]
pub fn camera_translation(
    keybinds: Res<ButtonInput<Keybind>>,
    mouse_motion: Res<AccumulatedMouseScroll>,
    focus: Focus,
    peers: Res<Peers>,
    time: Res<Time>,
    mut spatial: ParamSet<(
        Spatial,
        Single<(&mut Transform, &mut CameraVelocity), With<Camera3d>>,
    )>,
) {
    let Some(ray) = spatial.p0().cam_center_ray() else {
        return;
    };
    let mut camera = spatial.p1();
    camera.camera_velocity.vec = Vec3::splat(0.0);
    let Some(ray_time) = ray.intersect_plane(Vec3::default(), InfinitePlane3d { normal: Dir3::Y })
    else {
        return;
    };
    let scale = MAT_WIDTH * time.delta_secs() * ray_time.max(CARD_HEIGHT) / W * 2.0;
    let fast_scale = scale * 2.0;
    let mut apply = |keybind: Keybind, fun: fn(&Transform) -> Dir3, scale: f32| {
        if keybinds.pressed(keybind) {
            let trans = fun(&camera.transform).as_vec3() * scale;
            let mut norm = trans.normalize();
            norm.y = 0.0;
            let abs = norm.length();
            if abs != 0.0 {
                let delta = norm * trans.length() / abs;
                camera.transform.translation += delta;
                camera.camera_velocity.vec += delta;
            }
        }
    };
    apply(Keybind::Up, Transform::forward, scale);
    apply(Keybind::Left, Transform::left, scale);
    apply(Keybind::Right, Transform::right, scale);
    apply(Keybind::Down, Transform::back, scale);
    apply(Keybind::UpFast, Transform::forward, fast_scale);
    apply(Keybind::LeftFast, Transform::left, fast_scale);
    apply(Keybind::RightFast, Transform::right, fast_scale);
    apply(Keybind::DownFast, Transform::back, fast_scale);
    camera.camera_velocity.vec /= time.delta_secs();
    if mouse_motion.delta.y != 0.0 && !focus.mouse_lock(Menu::view_world()) {
        let mut translate = camera.transform.forward().as_vec3() * MAT_WIDTH * mouse_motion.delta.y
            / 1024.0
            * ray_time.max(CARD_HEIGHT)
            / W
            * 2.0;
        if mouse_motion.unit == MouseScrollUnit::Line {
            translate *= *MouseScrollPixelsPerLine::default();
        }
        if camera.transform.translation.y + translate.y <= 0.0 {
            camera.transform.translation += ray.direction * (ray_time / 2.0);
        } else {
            camera.transform.translation += translate;
        }
    }
    let epsilon = Vec3::splat(2.0 * CARD_THICKNESS);
    camera.transform.translation = camera.transform.translation.clamp(
        Vec3::new(-W, 0.0, -W) + epsilon,
        Vec3::new(W, 2.0 * W, W) - epsilon,
    );
    if keybinds.just_pressed(Keybind::Reset) {
        *camera.transform = default_cam_pos(peers.my_id.unwrap_or_default());
    }
}
#[must_use]
pub fn default_cam_pos(n: Player) -> Transform {
    let (rev_x, rev_z) = match n {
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
    let x = if rev_x { -MAT_X } else { MAT_X };
    let z = if rev_z { -MAT_EDGE_Z } else { MAT_EDGE_Z };
    let zeroz = if rev_z { -MAT_DELTA_Z } else { MAT_DELTA_Z };
    Transform::from_xyz(x, START_Y, z).looking_at(Vec3::new(x, 0.0, zeroz), Vec3::Y)
}
pub fn camera_rotation(
    keybinds: Res<ButtonInput<Keybind>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    mut spatial: ParamSet<(Spatial, Single<&mut Transform, With<Camera3d>>)>,
    window: Single<&Window>,
) {
    if keybinds.pressed(Keybind::Rotate) && mouse_motion.delta != Vec2::ZERO {
        let Some(ray) = spatial.p0().cam_center_ray() else {
            return;
        };
        let mut camera = spatial.p1();
        let delta_yaw = -mouse_motion.delta.x / window.width() * 2.0 * PI;
        let delta_pitch = -mouse_motion.delta.y / window.height() * 2.0 * PI;
        let (yaw, pitch, roll) = camera.rotation.to_euler(EulerRot::YXZ);
        let new_yaw = yaw + delta_yaw;
        let new_pitch = (pitch + delta_pitch)
            .max((-PI / 2.0).next_up())
            .min(-PI / 8.0);
        camera.rotation = Quat::from_euler(EulerRot::YXZ, new_yaw, new_pitch, roll);
        let Some(time) = ray.intersect_plane(Vec3::default(), InfinitePlane3d { normal: Dir3::Y })
        else {
            return;
        };
        let orig = camera.translation + ray.direction * time;
        camera.translation = orig - camera.rotation * Dir3::NEG_Z * time;
    }
}
