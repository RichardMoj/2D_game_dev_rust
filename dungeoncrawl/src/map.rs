use crate::prelude::*;
const NUM_TILES: usize = (SCREEN_WIDTH * SCREEN_HEIGHT) as usize;

#[derive(Copy, Clone, PartialEq)]
pub enum TileType {
    Wall,
    Floor,
}

pub struct Map {
    pub tiles: Vec<TileType>,
}

pub fn map_idx(x: i32, y: i32) -> usize {
    (y * SCREEN_WIDTH + x) as usize
}

impl Map {
    pub fn new() -> Self {
        Self {
            tiles: vec![TileType::Floor; NUM_TILES],
        }
    }

    fn valid_exit(&self, location: Point, delta: Point) -> Option<usize> {
        let destination = location + delta;

        if self.in_bounds(destination) {
            if self.enter_tile(destination) {
                let idx = self.point2d_to_index(destination);
                Some(idx)
            } else {
                None
            }
        } else {
            None
        }
    }

    // returns true if the point is inside the map bounds
    pub fn bounds_check(&self, point: Point) -> bool {
        point.x >= 0 && point.x < SCREEN_WIDTH && point.y >= 0 && point.y < SCREEN_HEIGHT
    }

    pub fn enter_tile(&self, point: Point) -> bool {
        let idx = map_idx(point.x, point.y);
        self.bounds_check(point) && self.tiles[idx] == TileType::Floor
    }

    // returns an error if the point is outside the map bounds
    // or the converted index of an x,y pair
    pub fn try_idx(&self, point: Point) -> Option<usize> {
        if !self.bounds_check(point) {
            None
        } else {
            Some(map_idx(point.x, point.y))
        }
    }
}

impl Algorithm2D for Map {
    fn in_bounds(&self, pos: Point) -> bool {
        self.in_bounds(pos)
    }

    fn dimensions(&self) -> Point {
        Point::new(SCREEN_WIDTH, SCREEN_HEIGHT)
    }
}
