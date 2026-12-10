use crate::point::Point;
use colored::Colorize;
use std::collections::HashMap;

pub type Lake = HashMap<Point, char>;

pub fn new_lake(input: &str) -> HashMap<Point, char> {
    input
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.char_indices().map(move |(col, letter)| {
                (
                    Point {
                        row: row as i32,
                        col: col as i32,
                    },
                    letter,
                )
            })
        })
        .collect()
}

pub fn display_lake(lake: &Lake, bfs: &HashMap<Point, u32>) {
    let width = lake.keys().max_by_key(|pt| pt.col).unwrap().col;
    let height = lake.keys().max_by_key(|pt| pt.row).unwrap().row;

    for row in 0..height + 1 {
        for col in 0..width + 1 {
            let point = Point::new(row, col);

            if let Some(v) = bfs.get(&point) {
                print!("{}", v % 10);
            } else if let Some(c) = lake.get(&point) {
                // s.push(*c);
                let to_print = String::from(*c);

                print!(
                    "{}",
                    match c {
                        '#' => to_print.blue(),
                        '@' => to_print.green(),
                        'S' => to_print.red(),
                        _ => to_print.bright_black(),
                    }
                );
            }
        }
        println!();
    }
}
