use std::collections::HashSet;

fn press_button(button: &str, display: &mut i32) {
    if let Some(value) = button.strip_prefix('*') {
        let res = *display * value.parse::<i32>().unwrap();
        if res.to_string().len() <= 4 {
            *display = res;
        }
    }
    else if let Some(value) = button.strip_prefix('/') {
        *display /= value.parse::<i32>().unwrap();
    }
    else if button == "oct" {
        let res = format!("{:o}", *display).parse::<i32>().unwrap();
        if res <= 9999 {
            *display = res
        }
    }
    else if button == "bksp" {
        *display /= 10;
    }
    else if let Some((from, to)) = button.split_once("->") {
        *display = format!("{}", *display).replace(from, to).parse::<i32>().unwrap();
    }
    else {
        if *display != 0 {
            let res = format!("{}{}", *display, button).parse::<i32>().unwrap();
            if res <= 9999 {
                *display = res;
            }
        }
        else {
            let res: i32 = button.parse::<i32>().unwrap();
            if res <= 9999 {
                *display = res;
            }
        }
    }
}

fn get_output(buttons: &[&str], output_set: &mut HashSet<i32>, display: i32, button_presses: i32, output_set_memoization: &mut HashSet<(i32, i32)>, max_button_presses: i32) {
    if !output_set_memoization.insert((button_presses, display)) {
        return;
    }

    output_set.insert(display);

    if button_presses >= max_button_presses {
        return;
    }

    for button in buttons {
        let mut next_display = display;
        press_button(&button, &mut next_display);
        get_output(buttons, output_set, next_display, button_presses + 1, output_set_memoization, max_button_presses);
    }
}

pub fn solve(input: String) {
    let result: i32;
    let result_part2: i32;

    let buttons: Vec<&str> = input
        .lines()
        .next()
        .unwrap()
        .split_whitespace()
        .map(|button| &button[1..button.len() - 1])
        .collect();

    let mut output_set: HashSet<i32> = HashSet::new();
    get_output(&buttons, &mut output_set, 0, 0, &mut HashSet::new(), 3);
    result = output_set.iter().sum();

    // part 2
    let mut output_set_part2: HashSet<i32> = HashSet::new();
    let mut output_set_memoization: HashSet<(i32, i32)> = HashSet::new();
    get_output(&buttons, &mut output_set_part2, 0, 0, &mut output_set_memoization, 20 /*max_button_presses*/);

    result_part2 = output_set_part2.iter().sum();

    println!("*******************");
    println!("Solved Part 1: {}", result);
    println!("Solved Part 2: {}", result_part2);
    println!("*******************");
}
