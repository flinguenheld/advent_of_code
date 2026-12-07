use std::collections::{HashMap, HashSet};

fn main() {
    // let input = "input_example.txt";
    let input = "input.txt";

    let (one, two, to_find) = if input.contains("example") {
        ((11, 20), (10, 22), 7)
    } else {
        ((47, 30), (29, 59), 2026)
    };

    // ------------------------------------------------------------ Inupt -----
    let mut all_lights: HashSet<u32> = HashSet::new();
    let input: HashMap<u32, Vec<u32>> = std::fs::read_to_string(input)
        .unwrap()
        .lines()
        .map(|line| {
            let (left, right) = line.split_once("-").unwrap();

            let key = left.parse::<u32>().unwrap();
            let values: Vec<u32> = right
                .split(",")
                .map(|v| v.parse::<u32>().unwrap())
                .collect();

            all_lights.insert(key);
            all_lights.extend(&values);

            (key, values)
        })
        .collect();

    // ----------------------------- Get lights with all their neighbours -----
    let mut lights: HashMap<u32, HashSet<u32>> = HashMap::new();
    for lg in all_lights.iter() {
        let mut ngb: HashSet<u32> = HashSet::new();
        if let Some(from_key) = input.get(lg) {
            ngb.extend(from_key);
        }

        for (k, v) in input.iter() {
            if v.contains(lg) {
                ngb.insert(*k);
            }
        }

        lights.insert(*lg, ngb);
    }

    // -------------------------------------------------------- Corners ? -----
    let corners: Vec<u32> = lights
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| *k)
        .collect();

    // ------------------------------------------------------------- Grid -----
    let grid = build_grid(&lights, &corners);

    // --------------------------------------------------------- Part one -----
    let half = grid.len() / 2;
    println!("Part one: {}", grid[half][half]);

    // --------------------------------------------------------- Part two -----
    let coordinates = get_coordinates(&grid, 1);
    let diff_r = one.0 - coordinates.0;
    let diff_c = one.1 - coordinates.1;

    let one_got = (coordinates.0 + diff_r, coordinates.1 + diff_c);
    let coordinates = get_coordinates(&grid, 2);
    let two_got = (coordinates.0 + diff_r, coordinates.1 + diff_c);

    if one == one_got && two == two_got {
        let coord = get_coordinates(&grid, to_find);
        let coord = (coord.0 + diff_r, coord.1 + diff_c);
        println!("Part two: {},{}", coord.0, coord.1);
    } else {
        println!("Part two: Wrong rotation! Relaunch!");
    }
}

fn get_coordinates(grid: &[Vec<u32>], value: u32) -> (i32, i32) {
    for (r, row) in grid.iter().enumerate() {
        for (c, col) in row.iter().enumerate() {
            if *col == value {
                return (r as i32, c as i32);
            }
        }
    }
    (0, 0)
}

fn build_grid(lights: &HashMap<u32, HashSet<u32>>, corners: &[u32]) -> Vec<Vec<u32>> {
    let mut current = *corners.first().unwrap();
    let mut grid: Vec<Vec<u32>> = vec![vec![current]];
    let mut done: HashSet<u32> = HashSet::from([current]);

    // First row --
    loop {
        let next = lights
            .iter()
            .filter(|(l, _)| !done.contains(l))
            .find(|(_, v)| v.len() <= 3 && v.contains(&current))
            .unwrap();

        current = *next.0;
        grid.last_mut().unwrap().push(current);
        done.insert(current);

        if corners.contains(&current) {
            break;
        }
    }

    // --
    loop {
        let mut new_row = Vec::new();
        for current in grid.last().unwrap().iter() {
            let bottom = lights
                .iter()
                // .filter(|(l, _)| grid.iter().all(|r| !r.contains(l)))
                .filter(|(l, _)| !done.contains(l))
                .find(|(_, v)| v.contains(current))
                .unwrap();
            new_row.push(*bottom.0);
            done.insert(*bottom.0);
        }

        if new_row.iter().any(|l| corners.contains(l)) {
            grid.push(new_row);
            break;
        }
        grid.push(new_row);
    }

    grid
}

#[allow(dead_code)]
fn display(grid: &[Vec<u32>]) {
    for row in grid.iter() {
        for col in row.iter() {
            print!("{:>5} ", col);
        }
        println!();
    }
}
