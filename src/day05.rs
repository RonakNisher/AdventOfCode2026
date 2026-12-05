use std::collections::HashSet;

fn press_button(button: &str, display: &mut i32) {
    if button.starts_with('*') {
        let res = *display * button[1..].parse::<i32>().unwrap();
        if res.to_string().len() <= 4 {
            *display = res;
        }
    }
    else if button.starts_with('/') {
        *display /= button[1..].parse::<i32>().unwrap();
    }
    else if button == "oct" {
        let res = format!("{:o}", *display).parse::<i32>().unwrap();
        if res.to_string().len() <= 4 {
            *display = res
        }
    }
    else if button == "bksp" {
        *display /= 10;
    }
    else if button.contains("->") {
        let parts: Vec<&str> = button.split("->").collect();
        *display = format!("{}", *display).replace(parts[0], parts[1]).parse::<i32>().unwrap();
    }
    else {
        if *display != 0 {
            let res = format!("{}{}", *display, button).parse::<i32>().unwrap();
            if res.to_string().len() <= 4 {
                *display = res;
            }
        }
        else {
            let res = button.parse::<i32>().unwrap();
            if res.to_string().len() <= 4 {
                *display = res;
            }
        }
    }
}

fn get_output(combo: Vec<&&str>) -> i32 {
    let mut display = 0;
    
    combo.iter().for_each(|&&button| {
        press_button(&button[1..button.len()-1], &mut display);
    });

    display
}

fn get_output_part2(buttons: Vec<&str>, output_set: &mut HashSet<i32>, combo: Vec<&&str>, button_presses: i32, output_set_memoization: &mut HashSet<(i32, i32)>, max_button_presses: i32) {
    let result = get_output(combo.clone());
    output_set.insert(result);

    output_set_memoization.insert((button_presses, result));

    if button_presses >= max_button_presses {
        return;
    }

    for button in &buttons {
        let mut new_combo = combo.clone();
        new_combo.push(button);

        if output_set_memoization.contains(&(button_presses + 1, get_output(new_combo.clone()))) {
            continue;
        }

        get_output_part2(buttons.clone(), output_set, new_combo, button_presses + 1, output_set_memoization, max_button_presses);
    }
}

pub fn solve(input: String) {
    let result: i32;
    let result_part2: i32;

    let buttons = input.lines().nth(0).unwrap().split_whitespace().collect::<Vec<&str>>();

    let mut output_set: HashSet<i32> = HashSet::new();
    get_output_part2(buttons.clone(), &mut output_set, vec![], 0, &mut HashSet::new(), 3);
    result = output_set.iter().sum();

    // part 2
    let mut output_set_part2: HashSet<i32> = HashSet::new();
    let mut output_set_memoization: HashSet<(i32, i32)> = HashSet::new();
    get_output_part2(buttons, &mut output_set_part2, vec![], 0, &mut output_set_memoization, 20 /*max_button_presses*/);

    result_part2 = output_set_part2.iter().sum();

    println!("*******************");
    println!("Solved Part 1: {}", result);
    println!("Solved Part 2: {}", result_part2);
    println!("*******************");
}
