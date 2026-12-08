fn main() {
    // let (seed, start, length) = ("abcde", 60, 8);
    // let (seed, start, length) = ("abcde", 34, 5);
    let (seed, start, length) = ("gwqjhscr", 1591, 16);

    println!("Part one: {}", get_password(seed, start, length));

    let start = 100000000000000 + start;
    println!("Part two: {}", get_password(seed, start, length));
}

fn get_password(seed: &str, start: usize, length: usize) -> String {
    // --
    // Elfs are so vicious that the password is mixed in steps --
    // So create a vec with all real indexes
    let indexes_source: Vec<usize> = (0..length)
        .map(|i| find_index_source(seed.len(), start + i))
        .collect();
    let index_source_maxi = *indexes_source.iter().max().unwrap();

    // --
    let mut password: Vec<u8> = Vec::with_capacity(index_source_maxi * 2);
    for c in seed.chars() {
        password.push(c as u8);
    }

    // display(&password);

    // Get chars until the real index & do not add those after --
    for i in 0..=index_source_maxi {
        if password.len() < index_source_maxi {
            for aaaaa in (0..=i).rev() {
                password.push(password[i + aaaaa]);
            }
            // display(&password);
        }
    }

    // Build the password with the real indexes --
    let mut pass = String::new();
    for i in indexes_source.iter() {
        pass.push(password[*i - 1] as char);
    }
    pass
}

fn find_index_source(seed_len: usize, index_to_find: usize) -> usize {
    let mut total_length = seed_len;

    // Loop until the step
    // Step is the index and the length of the chunk
    for step in 1.. {
        total_length += step;

        if index_to_find <= total_length {
            let mut left_index = step;
            let mut right_index = total_length;
            loop {
                if right_index == index_to_find {
                    return left_index;
                }
                right_index -= 1;
                left_index += 1;
            }
        }
    }
    0
}

#[allow(dead_code)]
fn display(password: &[u8]) {
    for v in password.iter() {
        print!("{}", *v as char);
    }
    println!();
}
