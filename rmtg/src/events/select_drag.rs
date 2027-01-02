use crate::assets::AssetManager;
use crate::events::hover::HoveredObject;
use crate::events::ping_drag::{DragObject, MoveDragObject};
use crate::keybinds::Keybind;
use crate::spatial::Spatial;
use avian3d::prelude::Collider;
use bevy::input::ButtonInput;
use bevy::prelude::Transform;
use bevy_ecs::component::Component;
use bevy_ecs::entity::Entity;
use bevy_ecs::event::Event;
use bevy_ecs::lifecycle::{Add, Remove};
use bevy_ecs::observer::On;
use bevy_ecs::query::{With, Without};
use bevy_ecs::system::{Commands, Query, Res};
use bevy_query_fn_macro::query_fn;
//TODO
#[derive(Event)]
pub struct AddSelectDrag {
    pub source: Entity,
    pub target: Entity,
}
//TODO
#[derive(Event)]
pub struct RemoveSelectDrag {
    pub source: Entity,
    pub target: Entity,
}
#[derive(Component)]
pub struct SelectDrag {
    pub source: Entity,
    pub target: Entity,
    pub source_identifier: Entity,
    pub target_identifier: Entity,
}
#[derive(Component)]
pub struct SelectDragSource {
    pub master: Entity,
    pub target: Entity,
}
#[derive(Component)]
pub struct SelectDragTarget {
    pub master: Entity,
    pub source: Entity,
}
#[derive(Component)]
pub struct SelectableObject;
#[derive(Component)]
pub struct IgnoreSelectableObject;
#[derive(Component)]
pub struct MaybeDragSource {
    pub source: Entity,
}
#[query_fn]
pub fn on_add_select_drag(
    event: On<Add<SelectDrag>>,
    mut drags: Query<&mut SelectDrag>,
    mut commands: Commands,
) {
    let mut drag = drags.get_mut(event.entity).unwrap();
    let source = commands
        .spawn(SelectDragSource {
            master: event.entity,
            target: drag.target,
        })
        .id();
    let target = commands
        .spawn(SelectDragTarget {
            master: event.entity,
            source: drag.source,
        })
        .id();
    drag.source_identifier = source;
    drag.target_identifier = target;
    commands.entity(drag.source).add_child(source);
    commands.entity(drag.target).add_child(target);
    commands.trigger(AddSelectDrag {
        source: drag.source,
        target: drag.target,
    });
}
#[query_fn]
pub fn on_remove_select_drag(
    event: On<Remove<SelectDrag>>,
    drags: Query<&SelectDrag>,
    mut commands: Commands,
) {
    let drag = drags.get(event.entity).unwrap();
    commands.entity(drag.source_identifier).try_despawn();
    commands.entity(drag.target_identifier).try_despawn();
    commands.trigger(RemoveSelectDrag {
        source: drag.source,
        target: drag.target,
    });
}
#[query_fn]
pub fn on_remove_select_drag_source(
    event: On<Remove<SelectDragSource>>,
    drags: Query<&SelectDragSource>,
    mut commands: Commands,
) {
    let drag = drags.get(event.entity).unwrap();
    commands.entity(drag.master).try_despawn();
}
#[query_fn]
pub fn on_remove_select_drag_target(
    event: On<Remove<SelectDragTarget>>,
    drags: Query<&SelectDragTarget>,
    mut commands: Commands,
) {
    let drag = drags.get(event.entity).unwrap();
    commands.entity(drag.master).try_despawn();
}
#[query_fn]
pub fn update_select_drags(
    drags: Query<(Entity, &SelectDrag)>,
    transforms: Query<(&Transform, &Collider)>,
    mut commands: Commands,
) {
    for drag in drags {
        let [q1, q2] = transforms
            .get_many([drag.select_drag.source, drag.select_drag.target])
            .unwrap();
        let (to, _) = q2.collider.project_point(
            q2.transform.translation,
            q2.transform.rotation,
            q1.transform.translation,
            true,
        );
        commands.trigger(MoveDragObject::new(
            drag.entity,
            q1.transform.translation,
            to,
        ));
    }
}
#[query_fn]
pub fn update_select_maybe_drags(
    drags: Query<(Entity, &MaybeDragSource)>,
    transforms: Query<&Transform>,
    mut commands: Commands,
    spatial: Spatial,
) {
    let Some((_, target, _)) = spatial.ray() else {
        return;
    };
    for drag in drags {
        let t1 = transforms.get(drag.maybe_drag_source.source).unwrap();
        commands.trigger(MoveDragObject::new(drag.entity, t1.translation, target));
    }
}
#[derive(Component)]
pub struct TempSelect;
#[query_fn]
pub fn add_select_drags(
    mut commands: Commands,
    keybinds: Res<ButtonInput<Keybind>>,
    hovered: Query<Entity, With<HoveredObject>>,
    can_select: Query<(), With<SelectableObject>>,
    cant_select: Query<(), With<IgnoreSelectableObject>>,
    assets: AssetManager,
    maybe_drags: Query<(Entity, &MaybeDragSource)>,
    select_drags: Query<(Entity, &SelectDrag), With<TempSelect>>,
    select_drags_non_temp: Query<(Entity, &SelectDrag), Without<TempSelect>>,
    spatial: Spatial,
) {
    if keybinds.just_pressed(Keybind::SelectDrag) {
        for entity in hovered {
            if !can_select.contains(entity) {
                return;
            }
            commands.spawn((
                MaybeDragSource { source: entity },
                DragObject::empty(&assets),
            ));
        }
    } else if keybinds.just_released(Keybind::SelectDrag) {
        for ping in maybe_drags {
            commands.entity(ping.entity).despawn();
        }
        for temp in select_drags {
            commands.entity(temp.entity).remove::<TempSelect>();
        }
    } else if let Some((hit, _, _)) = spatial.ray_with(|e| !cant_select.contains(e)) {
        for temp in select_drags {
            if hit.entity == temp.select_drag.target {
                continue;
            }
            commands.entity(temp.entity).despawn();
            if let Some(old) = select_drags_non_temp.iter().find(|s| {
                s.select_drag.source == temp.select_drag.source
                    && s.select_drag.target == temp.select_drag.target
            }) {
                commands.entity(old.entity).insert(TempSelect);
            } else if can_select.contains(hit.entity) {
                commands.spawn((
                    SelectDrag {
                        source: temp.select_drag.source,
                        target: hit.entity,
                        source_identifier: Entity::PLACEHOLDER,
                        target_identifier: Entity::PLACEHOLDER,
                    },
                    TempSelect,
                    DragObject::empty(&assets),
                ));
            } else {
                commands.spawn((
                    MaybeDragSource {
                        source: temp.select_drag.source,
                    },
                    DragObject::empty(&assets),
                ));
            }
        }
        if !can_select.contains(hit.entity) {
            return;
        }
        for drag in maybe_drags {
            if drag.maybe_drag_source.source == hit.entity {
                continue;
            }
            commands.entity(drag.entity).despawn();
            if let Some(old) = select_drags_non_temp.iter().find(|s| {
                s.select_drag.source == drag.maybe_drag_source.source
                    && s.select_drag.target == hit.entity
            }) {
                commands.entity(old.entity).insert(TempSelect);
            } else {
                commands.spawn((
                    SelectDrag {
                        source: drag.maybe_drag_source.source,
                        target: hit.entity,
                        source_identifier: Entity::PLACEHOLDER,
                        target_identifier: Entity::PLACEHOLDER,
                    },
                    TempSelect,
                    DragObject::empty(&assets),
                ));
            }
        }
    }
}
