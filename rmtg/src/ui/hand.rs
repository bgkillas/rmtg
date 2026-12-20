use crate::focus::Hover;
use crate::{IMAGE_HEIGHT, IMAGE_WIDTH};
use bevy::prelude::{Color, Visibility};
use bevy::ui::{BackgroundColor, Node, Val};
use bevy_ecs::bundle::Bundle;
use bevy_ecs::component::Component;
use bevy_ecs::entity::Entity;
use bevy_ecs::query::With;
use bevy_ecs::system::Single;
use bevy_query_fn_macro::query_fn;

const NAME_HEIGHT: f32 = HEIGHT / 10.0;
const HAND_OVERLAP: usize = 4;
const WIDTH: f32 = 50.0;
const HEIGHT: f32 = WIDTH / HAND_OVERLAP as f32 * IMAGE_HEIGHT / IMAGE_WIDTH;
#[derive(Component)]
pub struct HandUi;
#[derive(Component)]
pub struct HandUiCard;
impl HandUi {
    pub fn bundle() -> impl Bundle {
        (
            Self,
            Visibility::Visible,
            BackgroundColor(Color::srgba_u8(0, 0, 0, 64)),
            Node {
                width: Val::Percent(WIDTH),
                height: Val::Percent(HEIGHT),
                left: Val::Percent(50.0 - WIDTH / 2.0),
                top: Val::Percent(100.0 - NAME_HEIGHT),
                ..Node::default()
            },
        )
    }
}
#[query_fn]
pub fn update_hand_ui_height(mut hand: Single<(Entity, &mut Node), With<HandUi>>, hover: Hover) {
    if hover.get() == Some(hand.entity) {
        hand.node.top = Val::Percent(100.0 - HEIGHT);
    } else {
        hand.node.top = Val::Percent(100.0 - NAME_HEIGHT);
    }
}
