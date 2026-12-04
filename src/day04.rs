fn get_min_instruction_len(line: &str) -> i64 {
    // Special case: All ? should return 1
    if line.chars().all(|c| c == '?') {
        return 1;
    }

    // Special case: ALl ? and just 1 other character
    if line.chars().filter(|&c| c != '?').count() == 1 {
        return 1;
    }

    for i in 0..line.len() {
        let mut pos = i + 1;
        let mut repeated_instruction = line[0..pos].chars().collect::<Vec<_>>();

        let mut found = true;
        loop {
            if pos > line.len() {
                break;
            }

            if pos + repeated_instruction.len() > line.len() {
                // shorten the repeated instruction to fit the remaining characters
                let mut shortened = repeated_instruction.iter().copied().take(line.len() - pos).collect::<Vec<_>>();
                let short_strip = &line[pos..pos + shortened.len()].chars().collect::<Vec<_>>();

                if !check_match(&mut shortened, &short_strip) {
                    found = false;
                    break;
                }
                else {
                    return repeated_instruction.len() as i64;
                }
            }

            let current_strip = &line[pos..pos + repeated_instruction.len()].chars().collect::<Vec<_>>();

            if !check_match(&mut repeated_instruction, current_strip) {
                found = false;
                break;
            }

            pos += repeated_instruction.len();
        }

        if found {
            println!("Found repeated instruction: {:?}, Len {}", repeated_instruction, repeated_instruction.len());
            return repeated_instruction.len() as i64;
        }
    }

    line.len() as i64
}

fn check_match(repeated_instruction: &mut Vec<char>, current_strip: &Vec<char>) -> bool{
    for c in 0..repeated_instruction.len() {
        if repeated_instruction[c] == '?' && current_strip[c] != '?' {
            repeated_instruction[c] = current_strip[c];
        }
        else if repeated_instruction[c] == '?' || current_strip[c] == '?' {
            // do nothing, one is '?'
        }
        else if repeated_instruction[c] != current_strip[c] {
            return false;
        }
        }
        
    true
}

pub fn solve(input: String) {
    let mut result = 0;
    let result_part2;

    input.lines().for_each(|line| {
        
        let min_instruction_len = get_min_instruction_len(line);
        result += min_instruction_len;

    });

    // part 2
    let all_lines = input.lines().collect::<Vec<_>>().join("");
    result_part2 = get_min_instruction_len(&all_lines);


    println!("*******************");
    println!("Solved Part 1: {}", result);
    println!("Solved Part 2: {}", result_part2);
    println!("*******************");
}
