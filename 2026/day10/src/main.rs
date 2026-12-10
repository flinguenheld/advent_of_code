mod lake;
mod point;

use std::collections::{HashMap, HashSet, VecDeque};

use crate::{
    lake::{Lake, display_lake},
    point::Point,
};

fn main() {
    let input = "input.txt";
    // let input = "input_example.txt";

    let input = std::fs::read_to_string(input).unwrap();

    // Create lakes --
    let mut lakes: Vec<Lake> = Vec::new();
    for group in input.split("\n\n") {
        // println!("{}", group);
        let lake = lake::new_lake(group);

        // println!("{}", lake::to_str());
        display_lake(&lake, &HashMap::new());
        lakes.push(lake);
    }

    // Get paths --
    let mut total: u64 = 1;
    for lake in lakes.iter() {
        let mut total_lake = 0;

        for robot in lake.iter().filter(|(_, v)| **v == '@') {
            let bfs = get_bfs(lake, *robot.0);

            // println!("{:?}", bfs);

            display_lake(lake, &bfs);
            // println!("{:?}", bfs);
            // println!("{}", lake.bfs_to_str(&bfs));

            for shelter in lake.iter().filter(|(_, v)| **v == 'S') {
                if let Some(price) = bfs.get(shelter.0) {
                    println!("youhou {}", price);
                    total_lake += price;
                    break;
                }
            }
        }
        total *= total_lake as u64;
    }

    println!("Part one: {}", total);
}

fn get_bfs(lake: &Lake, robot: Point) -> HashMap<Point, u32> {
    let mut queue: VecDeque<Point> = VecDeque::from(vec![robot]);
    let mut temp: HashMap<Point, u32> = HashMap::from([(robot, 0)]);

    // println!("before paths founds: {:?}", lake);
    let paths: HashSet<Point> = lake
        .iter()
        .filter(|(_, v)| **v == '.' || **v == 'S')
        .map(|(pt, _)| *pt)
        .collect();

    // println!("paths founds: {:?}", paths);

    // --
    while let Some(pt) = queue.pop_front() {
        let current_price = *temp.get_mut(&pt).unwrap();

        for neighbour in pt.get_neighbours(&paths) {
            if !temp.contains_key(&neighbour) {
                temp.insert(neighbour, current_price + 1);
                queue.push_back(neighbour);
            }
        }
    }
    temp
}
