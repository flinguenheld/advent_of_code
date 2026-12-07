use std::collections::{HashMap, HashSet, VecDeque};

// const TARGET: &str = "SHOVEL";
const TARGET: &str = "X";

fn main() {
    let input = "input.txt";
    // let input = "input_example.txt";

    let mut done: HashMap<String, Point> = HashMap::new();
    let mut to_do: HashMap<String, Vec<Location>> = HashMap::new();

    for line in std::fs::read_to_string(input).unwrap().lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let name = fields[0].to_string();

        if fields[2] == "at" {
            done.insert(name, to_point(fields[3]));
        } else if fields[3] == "from" {
            let loc = Location::From {
                who: fields[4].to_string(),
                pt: to_point(fields[2]),
            };

            to_do
                .entry(name)
                .and_modify(|e| e.push(loc.clone()))
                .or_insert(vec![loc]);
        } else if fields[2] == "between" {
            let loc = Location::Between {
                a: fields[3].to_string(),
                b: fields[5].to_string(),
            };

            to_do
                .entry(name.clone())
                .and_modify(|e| e.push(loc.clone()))
                .or_insert(vec![loc]);

            // ------------------
            let loc = Location::Before {
                a: name.clone(),
                b: fields[5].to_string(),
            };

            to_do
                .entry(fields[3].to_string())
                .and_modify(|e| e.push(loc.clone()))
                .or_insert(vec![loc]);

            let loc = Location::After {
                a: fields[3].to_string(),
                b: name.clone(),
            };

            to_do
                .entry(fields[5].to_string())
                .and_modify(|e| e.push(loc.clone()))
                .or_insert(vec![loc]);

            // to_do.insert(
            //     name.clone(),
            //     Location::Between {
            //         a: fields[3].to_string(),
            //         b: fields[5].to_string(),
            //     },
            // );
            // to_do.insert(
            //     fields[3].to_string(),
            //     Location::Before {
            //         a: name.clone(),
            //         b: fields[5].to_string(),
            //     },
            // );
            // to_do.insert(
            //     fields[5].to_string(),
            //     Location::After {
            //         a: fields[3].to_string(),
            //         b: name,
            //     },
            // );
        }
    }
    println!("done length: {}", done.len());
    println!("todo length: {}", to_do.len());

    // ------------------------------------------------------------------------
    // ------------------------------------------------------------------------
    // ----------- REMOVE USELESS -- BUT IT WAS A TRAP ------------------------
    // ------------------------------------------------------------------------
    // println!("done length: {}", done.len());
    // println!("todo length: {}", to_do.len());
    //
    // let mut queue: VecDeque<String> = VecDeque::from([TARGET.to_string()]);
    // let mut useful: HashSet<String> = HashSet::from([TARGET.to_string()]);
    //
    // while let Some(target) = queue.pop_front() {
    //     if let Some(location) = to_do.get(&target) {
    //         match location {
    //             Location::From { who, pt: _ } => {
    //                 useful.insert(who.clone());
    //                 queue.push_back(who.clone());
    //             }
    //             Location::Between { a, b } => {
    //                 useful.insert(a.clone());
    //                 useful.insert(b.clone());
    //                 queue.push_back(a.clone());
    //                 queue.push_back(b.clone());
    //             }
    //             Location::Remove => {}
    //         }
    //     }
    // }
    //
    // println!("useful: {}", useful.len());
    // to_do.retain(|name, _| useful.contains(name));
    // done.retain(|name, _| useful.contains(name));
    //
    // println!("done length: {}", done.len());
    // println!("todo length: {}", to_do.len());

    // ------------------------------------------------------------------------
    // ------------------------------------------------------------------------
    // ------------------------------------------------------------------------

    // println!("done-> {:?}", done);
    // println!("do to-> {:?}", to_do);

    // 'blah: while !done.contains_key(TARGET) {
    let mut size_todo = to_do.len();
    let mut size_done = done.len();

    'blah: loop {
        // 'blah: loop {
        for (name, tds) in to_do.iter_mut() {
            for mut loc in tds.iter_mut() {
                match loc {
                    Location::From { who, pt } => {
                        if let Some(entry) = done.get(who) {
                            done.insert(
                                name.clone(),
                                Point {
                                    x: pt.x + entry.x,
                                    y: pt.y + entry.y,
                                },
                            );

                            *loc = Location::Remove;
                        }
                    }
                    Location::Between { a, b } => {
                        if let Some(a) = done.get(a) {
                            if let Some(b) = done.get(b) {
                                done.insert(
                                    name.clone(),
                                    Point {
                                        x: a.x + (b.x - a.x) / 2,
                                        y: a.y + (b.y - a.y) / 2,
                                    },
                                );

                                *loc = Location::Remove;
                            }
                        }
                    }
                    Location::Before { a, b } => {
                        if let Some(a) = done.get(a) {
                            if let Some(b) = done.get(b) {
                                done.insert(
                                    name.clone(),
                                    Point {
                                        x: a.x - (b.x - a.x),
                                        y: a.y - (b.y - a.y),
                                    },
                                );

                                *loc = Location::Remove;
                            }
                        }
                    }
                    Location::After { a, b } => {
                        if let Some(a) = done.get(a) {
                            if let Some(b) = done.get(b) {
                                done.insert(
                                    name.clone(),
                                    Point {
                                        x: b.x + (b.x - a.x),
                                        y: b.y + (b.y - a.y),
                                    },
                                );

                                *loc = Location::Remove;
                            }
                        }
                    }
                    Location::Remove => {}
                }
            }
        }

        to_do.retain(|_, tds| !tds.iter().all(|loc| *loc == Location::Remove));

        // ---------------------
        if size_todo == to_do.len() && size_done == done.len() {
            break;
        }
        size_todo = to_do.len();
        size_done = done.len();
    }

    // println!("done-> {:?}", done);
    // println!("do to-> {:?}", to_do);
    println!("done length: {}", done.len());
    println!("todo length: {}", to_do.len());

    let names_todo: HashSet<String> = to_do.keys().cloned().collect();
    let names_done: HashSet<String> = done.keys().cloned().collect();

    let inter = names_todo.intersection(&names_done);
    println!("intersection -> {:?}", inter);

    if let Some(shovel) = done.get(TARGET) {
        println!("Part one: {},{}", shovel.x, shovel.y);
    } else {
        println!("raaaa");
    }
}

// ------------------------------------------------------------------------
// ------------------------------------------------------------------------
// ------------------------------------------------------------------------
#[derive(Debug, PartialEq, Eq, Clone)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug, PartialEq, Eq, Clone)]
enum Location {
    From { who: String, pt: Point },
    Between { a: String, b: String },
    Before { a: String, b: String },
    After { a: String, b: String },
    Remove,
}

fn to_point(txt: &str) -> Point {
    fn to_i32(txt: &str) -> i32 {
        txt.chars()
            .filter(|c| c.is_ascii_digit() || *c == '-')
            .collect::<String>()
            .parse::<i32>()
            .unwrap()
    }

    let (left, right) = txt.split_once(',').unwrap();
    Point {
        x: to_i32(left),
        y: to_i32(right),
    }
}
