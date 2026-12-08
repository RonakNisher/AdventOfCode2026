fn get_seed_char(step_ends: &[i128], pos: i128, seed: &str) -> char {
    let mut seed_pos = pos;

    loop {
        let step = step_ends.partition_point(|&end| end < seed_pos);

        if step == 0 {
            return seed.chars().nth(seed_pos as usize - 1).unwrap();
        }

        let index = seed_pos - step_ends[step - 1];
        seed_pos = 2 * step as i128 - index;
    }
}

pub fn solve(input: String) {
    let seed = input.lines().nth(0).unwrap().split_once(": ").unwrap().1;
    let password_start = input.lines().nth(1).unwrap().split_once(": ").unwrap().1.parse::<i64>().unwrap();
    let password_length = input.lines().nth(2).unwrap().split_once(": ").unwrap().1.parse::<i64>().unwrap();

    let password_start_part2 = password_start + 100000000000000;
    let last_position = password_start_part2 as i128 + password_length as i128 - 1;
    let mut len = seed.len() as i128;
    let mut step_ends = vec![len];

    let mut step_count = 1;
    while len < last_position {
        len += step_count;
        step_ends.push(len);
        step_count += 1;
    }

    let result_part1 = (password_start..password_start + password_length)
        .map(|i| get_seed_char(&step_ends, i as i128, seed))
        .collect::<String>();

    let result_part2 = (password_start_part2..password_start_part2 + password_length)
        .map(|i| get_seed_char(&step_ends, i as i128, seed))
        .collect::<String>();

    println!("*******************");
    println!("Solved Part 1: {}", result_part1);
    println!("Solved Part 2: {}", result_part2);
    println!("*******************");
}
