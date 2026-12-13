use std::collections::{HashMap, VecDeque, BinaryHeap};
use std::cmp::Reverse;

fn distances_to_shelters(grid: &[Vec<char>]) -> HashMap<(usize, usize), i64> {
    let mut distances = HashMap::new();
    let mut queue = VecDeque::new();

    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell == 'S' {
                distances.insert((r, c), 0);
                queue.push_back((r, c));
            }
        }
    }

    while let Some((r, c)) = queue.pop_front() {
        let next_distance = distances[&(r, c)] + 1;

        for (dr, dc) in [(0isize, -1isize), (0, 1), (-1, 0), (1, 0)] {
            let Some(nr) = r.checked_add_signed(dr) else {
                continue;
            };
            let Some(nc) = c.checked_add_signed(dc) else {
                continue;
            };
            let Some(&cell) = grid.get(nr).and_then(|row| row.get(nc)) else {
                continue;
            };

            if cell == '#' || distances.contains_key(&(nr, nc)) {
                continue;
            }

            distances.insert((nr, nc), next_distance);
            queue.push_back((nr, nc));
        }
    }

    distances
}

fn get_min_dist_to_shelter(grid: &Vec<Vec<char>>, robots: &Vec<(usize, usize)>) -> (i64, i64) {
    let shelter_distances = distances_to_shelters(grid);

    let result_part_1 = robots
            .iter()
            .map(|pos| shelter_distances.get(pos))
            .map(|opt| *opt.unwrap_or(&0))
            .sum::<i64>();

    let heuristic = |positions: &[(usize, usize)]| -> i64 {
    positions
        .iter()
        .map(|pos| {
            *shelter_distances
                .get(pos)
                .expect("Robot cannot reach any shelter")
        })
        .max()
        .unwrap()
    };
    
    let mut best: HashMap<Vec<(usize, usize)>, i64> = HashMap::new();
    let mut unprocessed = BinaryHeap::new();

    best.insert(robots.clone(), 0);
    unprocessed.push(Reverse((
        heuristic(robots),
        0i64,
        robots.clone(),
    )));

    let directions: [(isize, isize); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

    loop {
        if let Some(Reverse((_priority, dist, current_robots))) = unprocessed.pop() {
            if dist > best[&current_robots] {
                continue;
            }

            // Check if all robots are in a shelter
            if current_robots.iter().all(|&(r, c)| grid[r][c] == 'S') {
                return (result_part_1,dist);
            }

            let next_dist = dist + 1;

            for &(dr, dc) in &directions {
                let mut new_robots = current_robots.clone();
                for robot in &mut new_robots {
                    let Some(nr) = robot.0.checked_add_signed(dr) else {
                        continue;
                    };
                    let Some(nc) = robot.1.checked_add_signed(dc) else {
                        continue;
                    };
                    if grid.get(nr).and_then(|row| row.get(nc)).is_some_and(|&cell| cell != '#') {
                        *robot = (nr, nc);
                    }
                }

                // check if we have ever seen this configuration of robots
                if best
                    .get(&new_robots)
                    .is_none_or(|&known_dist| next_dist < known_dist)
                {
                    let priority = next_dist + heuristic(&new_robots);

                    best.insert(new_robots.clone(), next_dist);
                    unprocessed.push(Reverse((priority, next_dist, new_robots)));
                }
            }
        } else {
            break;
        }
    }
    
    panic!("No broadcast sequence can shelter all robots");
}

pub fn solve(input: String) {
    let mut result = 1;
    let mut result_part2 = 1;

    // split lines into groups; groups are separated by an empty line
    let lines = input.lines().collect::<Vec<_>>();
    let input_groups: Vec<&[&str]> = lines.split(|line| line.is_empty()).collect::<Vec<_>>();

    for input_group in input_groups {
        let grid: Vec<Vec<char>> = input_group.iter().map(|line| line.chars().collect()).collect();
        let mut robots: Vec<(usize, usize)> = Vec::new();
        for (row_idx, row) in grid.iter().enumerate() {
            for (col_idx, cell) in row.iter().enumerate() {
                if *cell == '@' {
                    robots.push((row_idx, col_idx));
                }
            }
        }

        let (min_dist_to_shelter, min_dist_to_shelter_part2) = get_min_dist_to_shelter(&grid, &robots);

        result *= min_dist_to_shelter;
        result_part2 *= min_dist_to_shelter_part2;
    }

    println!("*******************");
    println!("Solved Part 1: {}", result);
    println!("Solved Part 2: {}", result_part2);
    println!("*******************");
}
