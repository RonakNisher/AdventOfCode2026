use std::collections::HashMap;

pub fn get_total_distance(waypoints: &Vec<char>, program: &Vec<char>) -> usize {
    let mut current_pos: usize = 0;
    let mut total_distance: usize = 0;

    for c in program {
        let char_pos = waypoints.iter().position(|&x| x == *c).unwrap();
        let dist = if char_pos > current_pos {
            char_pos - current_pos
        } else if char_pos == current_pos {
            waypoints.len()
        } else {
            waypoints.len() - current_pos + char_pos
        };
        current_pos = char_pos;
        total_distance += dist;
    }

    total_distance
}

pub fn solve(input: String) {
    let mut result = 0;
    let result_part2;

    let waypoints: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut char_map: HashMap<char, usize> = HashMap::new();

    input.lines().nth(0).map(|line| {
        let chars = line.chars().collect::<Vec<char>>();

        chars.iter().for_each(|c| {
            *char_map.entry(*c).or_insert(0) += 1;
        });

        result = get_total_distance(&waypoints, &chars);
    });

    // Part 2
    let mut rearranged_program: Vec<char> = Vec::new();
    for color in ['r', 'v', 'b', 'g', 'y', 'o'] {
        let count = char_map.get(&color).copied().unwrap_or(0);
        rearranged_program.extend(std::iter::repeat_n(color, count));
    }

    result_part2 = get_total_distance(&waypoints, &rearranged_program);

    println!("*******************");
    println!("Solved Part 1: {}", result);
    println!("Solved Part 2: {}", result_part2);
    println!("*******************");
}
