use regex::Regex;
use std::sync::LazyLock;

static ACC_ADD_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"acc = acc \+ ([-+]?\d+)( if acc ([<>]=?) ([-+]?\d+))?").unwrap());

static ACC_SUB_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"acc = ([-+]?\d+) - acc( if acc ([<>]=?) ([-+]?\d+))?").unwrap());

fn merge_ranges(possible_numbers: &Vec<(i128, i128)>) -> Vec<(i128, i128)> {
    let merged_possible_numbers: Vec<(i128, i128)> = possible_numbers.iter().cloned().fold(Vec::new(), |mut acc, range| {
        if let Some(&last) = acc.last() {
            if last.1 + 1 >= range.0 {
                acc.pop();
                acc.push((last.0, last.1.max(range.1)));
            } else {
                acc.push(range);
            }
        } else {
            acc.push(range);
        }
        acc
    });
    merged_possible_numbers
}

fn match_if_condition(new_acc: i128, caps: &regex::Captures<'_>) -> bool {
    let op = &caps[3];
    let cond_value: i128 = caps[4].parse().unwrap();
    match op {
        "<" => if new_acc >= cond_value as i128 { return false; },
        ">" => if new_acc <= cond_value as i128 { return false; },
        _ => panic!("Unexpected operator: {}", op),
    }
    true
}

pub fn solve(input: String) {
    let result;
    let result_part2;
    let target = 2026;

    let mut acc: i128 = target;
    input.lines().for_each(|line| {
        if let Some(caps) = ACC_ADD_REGEX.captures(line) { 
            let add_value: i128 = caps[1].parse().unwrap();
            let has_if_condition = caps.get(2).is_some();

            if !has_if_condition || match_if_condition(acc, &caps) {
                acc += add_value as i128;
            }
        }
        else if let Some(caps) = ACC_SUB_REGEX.captures(line) {
            let sub_value: i128 = caps[1].parse().unwrap();
            let has_if_condition = caps.get(2).is_some();
            if !has_if_condition || match_if_condition(acc, &caps) {
                acc = sub_value as i128 - acc;
            }
         }

    });

    // part 1 result
    result = acc;

    // Part 2

    // Go in reverse and start from 2026 to see which number ranges we get
    let mut possible_numbers: Vec<(i128, i128)> = Vec::new();
    possible_numbers.push((target, target));


    input.lines().rev().for_each(|line| {
        // Merge contiguous ranges, if possible, to reduce the number of ranges to consider
        possible_numbers.sort_by(|a, b| a.0.cmp(&b.0));
        possible_numbers = merge_ranges(&possible_numbers);                

        if let Some(caps) = ACC_ADD_REGEX.captures(line) { 
            let add_value: i128 = caps[1].parse().unwrap();
            let has_if_condition = caps.get(2).is_some();
            let operand = if has_if_condition { &caps[3] } else { "INVALID" };
            let condition_value = if has_if_condition { caps[4].parse::<i128>().unwrap() } else { -1 };

            let mut new_possible_numbers: Vec<(i128, i128)> = Vec::new();

            for &(num_start, num_end) in &possible_numbers {

                if has_if_condition {
                    let new_start = num_start - add_value;
                    let new_end = num_end - add_value;
                    let num_start_valid = match_if_condition(new_start, &caps);
                    let num_end_valid = match_if_condition(new_end, &caps);
                    
                    // check if both start and end numbers satisfy the condition
                    if num_start_valid && num_end_valid { // Both valid, add to the new possible numbers
                        new_possible_numbers.push((new_start, new_end));
                    }
                    else if num_start_valid || num_end_valid {
                        // Only add the range that satisfies the condition
                        match operand {
                            "<" => {
                                new_possible_numbers.push((new_start, condition_value - 1));
                            },
                            ">" => {
                                new_possible_numbers.push((condition_value + 1, new_end));
                            },
                            _ => panic!("Unexpected operator: {}", operand),
                        }
                    }

                    // Original number - Case when the branch is skipped (if condition false)
                    let condition_original_result_num_start = match_if_condition(num_start, &caps);
                    let condition_original_result_num_end = match_if_condition(num_end, &caps);

                    if !condition_original_result_num_start && !condition_original_result_num_end { // Both valid, add original range
                        new_possible_numbers.push((num_start, num_end));
                    }
                    else if !condition_original_result_num_start || !condition_original_result_num_end {
                        // Only add the range that does not satisfy the condition
                        match operand {
                            "<" => {
                                new_possible_numbers.push((condition_value, num_end));
                            },
                            ">" => {
                                new_possible_numbers.push((num_start, condition_value));
                            },
                            _ => panic!("Unexpected operator: {}", operand),
                        }
                    }

                }
                else {
                    // no if condition, just update the range based on the instruction
                    new_possible_numbers.push((num_start - add_value, num_end - add_value));
                }

            }

            possible_numbers = new_possible_numbers;

        }
        else if let Some(caps) = ACC_SUB_REGEX.captures(line) {
            let sub_value: i128 = caps[1].parse().unwrap();
            let has_if_condition = caps.get(2).is_some();
            let operand = if has_if_condition { &caps[3] } else { "INVALID" };
            let condition_value = if has_if_condition { caps[4].parse::<i128>().unwrap() } else { -1 };

            let mut new_possible_numbers: Vec<(i128, i128)> = Vec::new();

            for &(num_start, num_end) in &possible_numbers {
                if has_if_condition {
                    // check if both start and end numbers satisfy the condition
                    let new_start = sub_value - num_start;
                    let new_end = sub_value - num_end;
                    let new_start_valid = match_if_condition(new_start, &caps);
                    let new_end_valid = match_if_condition(new_end, &caps);

                    // (new_start, new_end) is swapped because we do (sub_value - num) which reverses the order of the range
                    if new_start_valid && new_end_valid {
                        new_possible_numbers.push((new_end, new_start)); // Both valid, add new range
                    }
                    else if new_start_valid || new_end_valid {
                        // Only add the range that satisfies the condition
                        match operand {
                            "<" => {
                                new_possible_numbers.push((new_end, condition_value - 1));
                            },
                            ">" => {
                                new_possible_numbers.push((condition_value + 1, new_start));
                            },
                            _ => panic!("Unexpected operator: {}", operand),
                        }
                    }

                    // Original number - Case when the branch is skipped (if condition false)
                    let condition_original_result_num_start = match_if_condition(num_start, &caps);
                    let condition_original_result_num_end = match_if_condition(num_end, &caps);
                    if !condition_original_result_num_start && !condition_original_result_num_end { // Both valid, add original range
                        new_possible_numbers.push((num_start, num_end));
                    }
                    else if !condition_original_result_num_start || !condition_original_result_num_end {
                        // Only add the range that does not satisfy the condition
                        match operand {
                            "<" => {
                                new_possible_numbers.push((condition_value, num_end));
                            },
                            ">" => {
                                new_possible_numbers.push((num_start, condition_value));
                            },
                            _ => panic!("Unexpected operator: {}", operand),
                        }
                    }


                }
                else {
                    // no if condition, just update the range based on the instruction
                    // (new_start, new_end) is swapped because we do (sub_value - num) which reverses the order of the range
                    new_possible_numbers.push((sub_value - num_end, sub_value - num_start));
                }

            }
            possible_numbers = new_possible_numbers;
        }
    });

    
    // Sort the ranges one last time
    possible_numbers.sort_by(|a, b| a.0.cmp(&b.0));
    
    // Count total elements in all ranges
    let mut total_elements = 0;
    for (start, end) in &possible_numbers {
        total_elements += end - start + 1;
    }

    result_part2 = total_elements;

    println!("*******************");
    println!("Solved Part 1: {}", result);
    println!("Solved Part 2: {}", result_part2);
    println!("*******************");
}
