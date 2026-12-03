use colored::Colorize;
use std::collections::HashSet;

const TREE: u8 = b'#';

#[derive(PartialEq, Eq, Hash)]
struct Point {
    r: i32,
    c: i32,
}

fn main() {
    let input = "input.txt";
    // let input = "input_example.txt";

    let forest: HashSet<Point> = std::fs::read(input)
        .unwrap()
        .split(|c| *c == 10)
        .enumerate()
        .fold(HashSet::new(), |mut acc, (r, row)| {
            let coordinates: HashSet<Point> = row
                .iter()
                .enumerate()
                .filter(|(_, col)| **col == TREE)
                .map(|(c, _)| Point {
                    r: r as i32,
                    c: c as i32,
                })
                .collect();

            acc.extend(coordinates);
            acc
        });

    display(&forest);

    // Part one --
    let counter = forest.iter().fold(0, |acc, tree| {
        acc + forest
            .iter()
            .filter(|t| t.r == tree.r && t.c > tree.c)
            .filter(|candidate| is_there_square(&forest, tree, candidate))
            .count()
    });

    println!("Part one: {}", counter);

    // Part two --
    let counter = forest.iter().fold(0, |acc, tree| {
        acc + forest
            .iter()
            .filter(|t| t.r >= tree.r && t.c > tree.c)
            .filter(|candidate| is_there_square(&forest, tree, candidate))
            .count()
    });

    println!("Part two: {}", counter);
}

fn is_there_square(forest: &HashSet<Point>, tree: &Point, candidate: &Point) -> bool {
    let dist_row = candidate.r - tree.r;
    let dist_col = candidate.c - tree.c;

    let bot_lef = Point {
        r: tree.r + dist_col,
        c: tree.c - dist_row,
    };
    let bot_right = Point {
        r: candidate.r + dist_col,
        c: candidate.c - dist_row,
    };

    forest.contains(&bot_lef) && forest.contains(&bot_right)
}

fn display(forest: &HashSet<Point>) {
    let max_row = forest.iter().max_by_key(|pt| pt.r).unwrap().r;
    let max_col = forest.iter().max_by_key(|pt| pt.c).unwrap().c;

    for r in 0..=max_row {
        for c in 0..=max_col {
            let pt = Point { r, c };

            if forest.contains(&pt) {
                print!("{}", "#".green());
            } else {
                print!("{}", ".".bright_black());
            }
        }
        println!();
    }
}
