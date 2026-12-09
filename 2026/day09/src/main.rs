use std::collections::HashMap;

// ------------------------------------------------------------------ Tile ----
#[derive(PartialEq, Eq)]
enum Tile {
    Obstruction,
    Damaged,
    Verti,
    Horiz,
    TopRight,
    TopLeft,
    BotRight,
    BotLeft,
}

// ----------------------------------------------------------------- Point ----
#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
struct Point {
    row: i32,
    col: i32,
}

impl Point {
    fn neighbour_row(&self, row: i32) -> Point {
        Point {
            row: self.row + row,
            col: self.col,
        }
    }
    fn neighbour_col(&self, col: i32) -> Point {
        Point {
            row: self.row,
            col: self.col + col,
        }
    }
}

// ------------------------------------------------------------------ Main ----
fn main() {
    let input = "input.txt";
    // let input = "input_example.txt";
    // let input = "input_example_2.txt";
    // let input = "input_example_3.txt";

    let input = std::fs::read_to_string(input).unwrap();

    let mut board: HashMap<Point, Tile> = input
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.char_indices().map(move |(col, letter)| {
                (
                    Point {
                        row: row as i32,
                        col: col as i32,
                    },
                    match letter {
                        '#' => Tile::Obstruction,
                        '.' => Tile::Damaged,
                        '|' => Tile::Verti,
                        '-' => Tile::Horiz,
                        'L' => Tile::TopRight,
                        'J' => Tile::TopLeft,
                        'F' => Tile::BotRight,
                        _ => Tile::BotLeft,
                    },
                )
            })
        })
        .collect();
    display(&board);

    let width = board.keys().max_by_key(|pt| pt.col).unwrap().col;
    let height = board.keys().max_by_key(|pt| pt.row).unwrap().row;

    // ------------------------------------------------------------------------
    // ------------------------------------------------------------------------
    // ------------------------------------------------------------------------

    loop {
        let mut has_been_updated = false;

        for row in 0..=height {
            for col in 0..=width {
                let point = Point { row, col };

                // if let Some(tile) =
                if board.get(&point).is_some_and(|t| *t == Tile::Damaged) {
                    match neighbours_values(&mut board, point) {
                        // Top - Right - Bot - Left
                        (2, 2, _, _)
                        | (2, 1, 0, 0)
                        | (1, 2, 0, 0)
                        | (1, 1, 0, 0) => {
                            board
                                .entry(point)
                                .and_modify(|t| *t = Tile::TopRight);
                            has_been_updated = true;
                        }
                        (2, _, 2, _)
                        | (2, 0, 1, 0)
                        | (1, 0, 2, 0)
                        | (1, 0, 1, 0) => {
                            board.entry(point).and_modify(|t| *t = Tile::Verti);
                            has_been_updated = true;
                        }
                        (2, _, _, 2)
                        | (2, 0, 0, 1)
                        | (1, 0, 0, 2)
                        | (1, 0, 0, 1) => {
                            board
                                .entry(point)
                                .and_modify(|t| *t = Tile::TopLeft);
                            has_been_updated = true;
                        }
                        (_, 2, _, 2)
                        | (0, 2, 0, 1)
                        | (0, 1, 0, 2)
                        | (0, 1, 0, 1) => {
                            board.entry(point).and_modify(|t| *t = Tile::Horiz);
                            has_been_updated = true;
                        }
                        (_, 2, 2, _)
                        | (0, 2, 1, 0)
                        | (0, 1, 2, 0)
                        | (0, 1, 1, 0) => {
                            board
                                .entry(point)
                                .and_modify(|t| *t = Tile::BotRight);
                            has_been_updated = true;
                        }
                        (_, _, 2, 2)
                        | (0, 0, 2, 1)
                        | (0, 0, 1, 2)
                        | (0, 0, 1, 1) => {
                            board
                                .entry(point)
                                .and_modify(|t| *t = Tile::BotLeft);
                            has_been_updated = true;
                        }
                        (_, _, _, _) => {}
                    }
                }
            }
        }
        if !has_been_updated {
            break;
        }
    }

    display(&board);
    println!(
        "Nb to found: {}",
        board.values().filter(|t| **t == Tile::Damaged).count()
    );
    // --

    let time: i64 = board.iter().fold(0, |acc, (pt, tile)| {
        acc + (match tile {
            Tile::Verti => 2,
            Tile::Horiz => 3,
            Tile::BotRight => 5,
            Tile::BotLeft => 7,
            Tile::TopRight => 11,
            Tile::TopLeft => 13,
            _ => 0,
        } * (1 + pt.row as i64 + pt.col as i64 * 1000))
    });

    println!("Part one: {}", time);
}

// ----------------------------------------------------------------------------
/// (top, right, bot, left)
/// 0 -> blocked
/// 1 -> damaged
/// 2 -> direct connection
fn neighbours_values(
    board: &mut HashMap<Point, Tile>,
    point: Point,
) -> (u8, u8, u8, u8) {
    let (mut top, mut right, mut bot, mut left) = (0, 0, 0, 0);

    if let Some(t) = board.get(&point.neighbour_row(-1)) {
        top = match *t {
            Tile::Damaged => 1,
            Tile::Verti => 2,
            Tile::BotLeft | Tile::BotRight => 2,
            _ => 0,
        };
    }

    if let Some(r) = board.get(&point.neighbour_col(1)) {
        right = match *r {
            Tile::Damaged => 1,
            Tile::Horiz => 2,
            Tile::TopLeft | Tile::BotLeft => 2,
            _ => 0,
        };
    }
    if let Some(b) = board.get(&point.neighbour_row(1)) {
        bot = match *b {
            Tile::Damaged => 1,
            Tile::Verti => 2,
            Tile::TopLeft | Tile::TopRight => 2,
            _ => 0,
        };
    }

    if let Some(l) = board.get(&point.neighbour_col(-1)) {
        left = match *l {
            Tile::Damaged => 1,
            Tile::Horiz => 2,
            Tile::TopRight | Tile::BotRight => 2,
            _ => 0,
        };
    }

    // println!("for point {:?} -> {:?}", point, (top, right, bot, left));
    (top, right, bot, left)
}

// ----------------------------------------------------------------------------
// ----------------------------------------------------------------------------
#[allow(dead_code)]
fn display(board: &HashMap<Point, Tile>) {
    let width = board.keys().max_by_key(|pt| pt.col).unwrap().col;
    let height = board.keys().max_by_key(|pt| pt.row).unwrap().row;

    for row in 0..height + 1 {
        for col in 0..width + 1 {
            if let Some(tile) = board.get(&Point { row, col }) {
                let c = match tile {
                    Tile::Obstruction => '█',
                    Tile::Damaged => '·',
                    Tile::Verti => '│',
                    Tile::Horiz => '─',
                    Tile::TopRight => '└',
                    Tile::TopLeft => '┘',
                    Tile::BotRight => '┌',
                    Tile::BotLeft => '┐',
                };

                print!("{}", c);
            } else {
                print!("X");
            }
        }
        println!();
    }
}
