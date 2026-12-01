use std::collections::HashMap;

struct Container {
    id: i64,
    count: i64
}

pub fn solve(input: String) {
    let result;
    let result_part2;

    let mut containers_map: HashMap<i64, i64> = HashMap::new();

    input.lines().for_each(|line| {
        let id: i64 = line.parse().unwrap();

        *containers_map.entry(id).or_insert(0) += 1;
    });

    let mut ordered_containers: Vec<Container> = containers_map.iter().map(|(&id, &count)| Container { id, count }).collect();
    ordered_containers.sort_by_key(|c| c.count);

    let last_three: i64 = ordered_containers.iter().rev().take(3).map(|x| x.id).fold(1, |acc, id| acc * id);
    result = last_three;

    let first_three: i64 = ordered_containers.iter().take(3).map(|x| x.id).fold(1, |acc, id| acc * id);
    result_part2 = first_three;

    println!("*******************");
    println!("Solved Part 1: {}", result);
    println!("Solved Part 2: {}", result_part2);
    println!("*******************");
}
