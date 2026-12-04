fn get_min_instruction_len(line: &str) -> usize {
    
    // Special case: All ? should return 1
    if line.chars().all(|c| c == '?') {
        return 1;
    }
    
    // Special case: ALl ? and just 1 other character
    if line.chars().filter(|&c| c != '?').count() == 1 {
        return 1;
    }
    
    let instructions: Vec<char> = line.chars().collect();
    for min_len in 1..=instructions.len() {
        let mut repeated_instruction = instructions[..min_len].to_vec();

        let matches = instructions.chunks(min_len).all(|chunk| {
            // let chunk_chars = chunk.to_vec();
            check_match(&mut repeated_instruction[..chunk.len()], chunk)
        });

        if matches {
            // println!("Found repeated instruction: {:?}, Len {}", repeated_instruction, repeated_instruction.len());
            return repeated_instruction.len();
        }
    }

    line.len()
}

fn check_match(repeated_instruction: &mut [char], current_strip: &[char]) -> bool {
    for (expected, &actual) in repeated_instruction.iter_mut().zip(current_strip) {
        match (*expected, actual) {
            ('?', value) => *expected = value,
            (_, '?') => {}
            (left, right) if left == right => {}
            _ => return false,
        }
    }

    true
}

pub fn solve(input: String) {
    let result: usize = input
        .lines()
        .map(get_min_instruction_len)
        .sum();

    // part 2
    let all_lines: String = input.lines().collect();
    let result_part2 = get_min_instruction_len(&all_lines);


    println!("*******************");
    println!("Solved Part 1: {}", result);
    println!("Solved Part 2: {}", result_part2);
    println!("*******************");
}
