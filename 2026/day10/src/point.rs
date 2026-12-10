use std::collections::HashSet;

const NEIBHBOURS: [(i32, i32); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub struct Point {
    pub row: i32,
    pub col: i32,
}

impl Point {
    pub fn new<T: Into<i32>>(row: T, col: T) -> Self {
        Point {
            row: row.into(),
            col: col.into(),
        }
    }
    pub fn get_neighbours(&self, paths: &HashSet<Point>) -> Vec<Point> {
        let mut neighbours = Vec::new();
        for (r, c) in NEIBHBOURS {
            let point = Point {
                row: self.row + r,
                col: self.col + c,
            };

            if paths.contains(&point) {
                neighbours.push(point);
            }
        }
        neighbours
    }
}
