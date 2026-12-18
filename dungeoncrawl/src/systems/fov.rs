use crate::prelude::*;

#[system]
#[write_component(FieldOfView)]
#[read_component(Point)]
pub fn fov(ecs: &mut SubWorld, #[resource] map: &Map) {
    let mut query = <(&Point, &mut FieldOfView)>::query();

    query
        .iter_mut(ecs)
        .filter(|(_, fov)| fov.is_dirty)
        .for_each(|(pos, fov)| {
            fov.visible_tiles = field_of_view_set(*pos, fov.radius, map);
            fov.is_dirty = false;
        });
}
