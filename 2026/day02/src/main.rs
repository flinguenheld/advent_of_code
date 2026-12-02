use std::collections::HashMap;

// Get all combinations with their cost
fn get_costs() -> HashMap<[u8; 2], u32> {
    let waypoints = b"roygbvroygbv";
    let mut costs: HashMap<[u8; 2], u32> = HashMap::new();

    for (i, c) in b"roygbv".iter().enumerate() {
        for (j, n) in waypoints.iter().skip(i + 1).enumerate() {
            costs.insert([*c, *n], j as u32 + 1);

            if n == c {
                break;
            }
        }
    }
    costs
}

fn main() {
    let input = "input.txt";
    // let input = "input_example.txt";

    let file: String = std::fs::read_to_string(input).unwrap();

    let mut instructions: Vec<u8> = vec![b'r'];
    for c in file.trim().chars() {
        instructions.push(c as u8);
    }

    let costs = get_costs();

    println!(
        "Part one: {}",
        instructions.windows(2).fold(0, |acc, w| acc + costs[w])
    );

    // Part 2 --
    let mut instructions_p2: Vec<u8> = vec![b'r'];

    let mut pool: HashMap<u8, u32> = b"roygbv"
        .iter()
        .map(|c| (*c, instructions.iter().filter(|v| *v == c).count() as u32))
        .collect();

    while !pool.is_empty() {
        if let Some(last) = instructions_p2.last() {
            let costs_since_last: Vec<(u8, u32)> = costs
                .iter()
                .filter(|([a, b], _)| a == last && pool.contains_key(b))
                .map(|([_, b], c)| (*b, *c))
                .collect();

            let (maxi, _) = costs_since_last.iter().max_by_key(|(_, v)| *v).unwrap();

            instructions_p2.push(*maxi);
            pool.entry(*maxi).and_modify(|e| *e -= 1);
        }

        pool.retain(|_, nb| *nb > 0);
    }

    println!(
        "Part two: {}",
        instructions_p2
            .windows(2)
            .skip(1)
            .fold(0, |acc, w| acc + costs[w])
    );
}
