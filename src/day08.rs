use std::collections::HashMap;

fn get_seed_char(step_range_map: &HashMap<i128, (i128, i128)>, pos: i128, seed: &str) -> char {

    let mut seed_pos = pos;

    loop {
        let step_entry = step_range_map.iter().filter(|(_key, value)| {
            value.0 <= seed_pos && value.1 >= seed_pos
        }).next().unwrap();

        let index = seed_pos - step_entry.1.0 + 1;
    
        if *step_entry.0 == 0 as i128 {
            return seed.chars().nth(index as usize - 1).unwrap();
        }

        seed_pos = step_entry.0 + step_entry.0 - index;
    }
}

pub fn solve(input: String) {
    let seed = input.lines().nth(0).unwrap().split(": ").nth(1).unwrap();
    let password_start = input.lines().nth(1).unwrap().split(": ").nth(1).unwrap().parse::<i64>().unwrap();
    let password_length = input.lines().nth(2).unwrap().split(": ").nth(1).unwrap().parse::<i64>().unwrap();

    let mut len: usize = seed.len() as usize;
    let mut step_range_map: HashMap<i128, (i128, i128)> = HashMap::new();
    step_range_map.insert(0, (1, seed.len() as i128));

    let mut step_count = 1;
    while len < 100000000000000 as usize {
        step_range_map.insert(step_count as i128, (len as i128 + 1 as i128, (len + step_count) as i128));
        len += step_count;
        step_count += 1;
    }

    let result_part1 = (password_start..password_start+password_length).into_iter().map(|i| get_seed_char(&step_range_map, i as i128, seed)).collect::<String>();

    let password_start_part2 = password_start + 100000000000000;
    let result_part2 = (password_start_part2..password_start_part2 + password_length).into_iter().map(|i| get_seed_char(&step_range_map, i as i128, seed)).collect::<String>();

    println!("*******************");
    println!("Solved Part 1: {}", result_part1);
    println!("Solved Part 2: {}", result_part2);
    println!("*******************");
}
