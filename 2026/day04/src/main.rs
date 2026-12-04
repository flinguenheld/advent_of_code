fn main() {
    let input = "input.txt";
    // let input = "input_example.txt";

    let barecodes: Vec<Vec<u8>> = std::fs::read(input)
        .unwrap()
        .split(|c| *c == 10)
        .filter(|line| !line.is_empty())
        .map(|line| line.to_vec())
        .collect();

    println!("Part one: {}", solve(&barecodes));

    // --
    let unique_barecode: Vec<u8> = barecodes.iter().flatten().cloned().collect();
    println!("Part two: {}", solve(&[unique_barecode]));
}

fn solve(barecodes: &[Vec<u8>]) -> usize {
    let mut total: usize = 0;

    'main: for barecode in barecodes.iter() {
        // println!("let's go with {}", to_str(barecode));

        for i in 1..=barecode.len() {
            let current = &barecode[..i];

            if is_valid(current, barecode) {
                // println!("Found {}", to_str(current));
                total += current.len();
                continue 'main;
            }
        }
    }
    total
}

fn is_valid(current: &[u8], barecode: &[u8]) -> bool {
    let mut current: Vec<u8> = current.to_vec();

    for chunk in barecode.chunks(current.len()) {
        for (a, b) in current.iter_mut().zip(chunk) {
            if *a == b'?' && *b != b'?' {
                *a = *b;
            }

            if a != b && *b != b'?' {
                return false;
            }
        }
    }

    true
}

#[allow(dead_code)]
fn to_str(chunk: &[u8]) -> String {
    chunk.iter().map(|c| *c as char).collect()
}
