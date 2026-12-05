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

            match action.as_str() {
                "[*]" => buttons.push(Button::Mul {
                    b: u32::from(b) - 48,
                }),
                "[/]" => buttons.push(Button::Div {
                    b: u32::from(b) - 48,
                }),
                _ => buttons.push(Button::Push { b }),
            }
        }
    }
    // ------------------------------------------------------------------------
    // ------------------------------------------------------------------------

    println!("{:?}", buttons);

    let mut results: HashSet<u32> = HashSet::new();
    run(&buttons, 0, &mut results, 3);

    println!("Part one: {}", results.iter().sum::<u32>());

    // --
    let mut results: HashSet<u32> = HashSet::new();
    run_p2(&buttons, 0, &mut results);

    println!("Part two: {}", results.iter().sum::<u32>());
}

fn run(buttons: &[Button], current: u32, results: &mut HashSet<u32>, deep: u32) {
    if deep != 0 {
        for bt in buttons.iter() {
            let val = apply_button(current, bt);

            results.insert(val);
            run(buttons, val, results, deep - 1);
        }
    }
}

fn run_p2(buttons: &[Button], current: u32, results: &mut HashSet<u32>) {
    for bt in buttons.iter() {
        let val = apply_button(current, bt);

        if !results.contains(&val) && val <= 9999 {
            results.insert(val);
            run_p2(buttons, val, results);
        }
    }
}

// -------------------------------------------------------------- BUTTONS -----
// ----------------------------------------------------------------------------
#[derive(Debug, Clone, Copy)]
enum Button {
    Push { b: char },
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

fn bt_push(value: u32, b: char) -> u32 {
    let val = format!("{}{}", value, b);
    val.parse::<u32>().unwrap_or(0)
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
    let mut val = format!("{}", value);
    if !val.is_empty() {
        val.pop();
        val.parse::<u32>().unwrap_or(0)
    } else {
        0
    }
}
