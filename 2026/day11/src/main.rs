enum Cmd {
    Simple { b: i64, sub: bool },
    IfSup { b: i64, sub: bool, trigger: i64 },
    IfInf { b: i64, sub: bool, trigger: i64 },
}

fn run(acc: i64, b: i64, sub: bool) -> i64 {
    if sub { b - acc } else { acc + b }
}

fn main() {
    let input = "input.txt";
    // let input = "input_example.txt";

    let cmds = std::fs::read_to_string(input).unwrap();
    // let cmds = cmds.lines().map(|line| { })

    let commands: Vec<Cmd> = cmds
        .lines()
        .map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();

            let values: Vec<i64> = fields
                .iter()
                .filter(|v| v.chars().any(|c| c.is_ascii_digit()))
                .map(|v| v.parse::<i64>().unwrap())
                .collect();

            let sub = fields[3] == "-";

            if let Some(op) = fields.get(7) {
                match *op {
                    ">" => Cmd::IfSup {
                        b: values[0],
                        sub,
                        trigger: values[1],
                    },
                    _ => Cmd::IfInf {
                        b: values[0],
                        sub,
                        trigger: values[1],
                    },
                }
            } else {
                Cmd::Simple { b: values[0], sub }
            }
        })
        .collect();

    println!("Part one: {}", apply(&commands, 2026));

    // --
    // 2_301_837_604 -> too low
    let mut counter = 0;
    let step = 1000;
    for i in (199_801_473..).step_by(step) {
        let acc = apply(&commands, i);
        // println!("{i} -> acc -> {}", acc);

        if acc == 2026 {
            // ok.push(i);
            counter += step;
        } else {
            // println!("Move back at {i} !!!!!!!!!!!");
            for j in (0..i).rev() {
                let acc = apply(&commands, j);
                // println!("test {j} -> {acc}");

                if acc == 2026 {
                    break;
                } else {
                    counter -= 1;
                }
            }
            break;
        }
    }

    println!("Part two: {}", counter);
}

fn apply(commands: &[Cmd], mut acc: i64) -> i64 {
    for command in commands.iter() {
        match command {
            Cmd::Simple { b, sub } => acc = run(acc, *b, *sub),
            Cmd::IfSup { b, sub, trigger } => {
                if acc > *trigger {
                    acc = run(acc, *b, *sub)
                }
            }
            Cmd::IfInf { b, sub, trigger } => {
                if acc < *trigger {
                    acc = run(acc, *b, *sub)
                }
            }
        }
    }
    acc
}
