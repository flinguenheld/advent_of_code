use std::collections::HashSet;

fn main() {
    let input = "input.txt";
    // let input = "input_example.txt";

    let microwave = std::fs::read_to_string(input).unwrap();

    // ------------------------------------------------------------------------
    // ------------------------------------------------------------------------
    let mut buttons = Vec::new();
    for button in microwave.split(" ") {
        let action: String = button
            .trim()
            .chars()
            .filter(|c| !c.is_ascii_digit())
            .collect();

        let numbers: String = button.chars().filter(|c| c.is_ascii_digit()).collect();

        if action == "[oct]" {
            buttons.push(Button::Octal);
        } else if action == "[bksp]" {
            buttons.push(Button::Backspace);
        } else if action == "[->]" {
            let a = numbers.chars().next().unwrap();
            let b = numbers.chars().last().unwrap();
            buttons.push(Button::Replace { a, b });
        } else {
            let b = numbers.chars().next().unwrap();
            let b = u32::from(b) - 48;

            match action.as_str() {
                "[*]" => buttons.push(Button::Mul { b }),
                "[/]" => buttons.push(Button::Div { b }),
                _ => buttons.push(Button::Push { b }),
            }
        }
    }
    // ------------------------------------------------------------------------
    // ------------------------------------------------------------------------

    println!("Part one: {}", p1(&buttons).iter().sum::<u32>());
    println!("Part two: {}", p2(&buttons).iter().sum::<u32>());
}

fn p1(buttons: &[Button]) -> HashSet<u32> {
    fn run(buttons: &[Button], results: &mut HashSet<u32>, current: u32, deep: u32) {
        if deep != 0 {
            for bt in buttons.iter() {
                let val = apply_button(current, bt);

                results.insert(val);
                run(buttons, results, val, deep - 1);
            }
        }
    }

    let mut results: HashSet<u32> = HashSet::new();
    run(buttons, &mut results, 0, 3);
    results
}

fn p2(buttons: &[Button]) -> HashSet<u32> {
    fn run(buttons: &[Button], current: u32, results: &mut HashSet<u32>) {
        for bt in buttons.iter() {
            let val = apply_button(current, bt);

            if val <= 9999 && !results.contains(&val) {
                results.insert(val);
                run(buttons, val, results);
            }
        }
    }

    let mut results: HashSet<u32> = HashSet::new();
    run(buttons, 0, &mut results);
    results
}

// ----------------------------------------------------------------------------
// -------------------------------------------------------------- BUTTONS -----
#[derive(Debug, Clone, Copy)]
enum Button {
    Push { b: u32 },
    Mul { b: u32 },
    Div { b: u32 },
    Replace { a: char, b: char },
    Octal,
    Backspace,
}

fn apply_button(value: u32, operation: &Button) -> u32 {
    match operation {
        Button::Push { b } => bt_push(value, *b),
        Button::Mul { b } => value * b,
        Button::Div { b } => {
            if *b == 0 {
                0
            } else {
                value.div_euclid(*b)
            }
        }
        Button::Replace { a, b } => bt_replace(value, *a, *b),
        Button::Octal => bt_octal(value),
        Button::Backspace => bt_backspace(value),
    }
}

fn bt_push(value: u32, b: u32) -> u32 {
    value * 10 + b
}

fn bt_replace(value: u32, a: char, b: char) -> u32 {
    let val = format!("{}", value);
    let val = val.replace(a, &b.to_string());
    val.parse::<u32>().unwrap_or(0)
}

fn bt_octal(value: u32) -> u32 {
    let val = format!("{:o}", value);
    val.parse::<u32>().unwrap_or(0)
}
fn bt_backspace(value: u32) -> u32 {
    value / 10
}
