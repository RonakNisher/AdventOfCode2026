use std::collections::HashSet;
use itertools::Itertools;

fn count_squares(points: &[(usize, usize)]) -> usize {
    let points: Vec<_> = points.iter().map(|&(r, c)| (r as i128, c as i128)).collect();
    let point_set: HashSet<_> = points.iter().copied().collect();
    let mut diagonal_count = 0;

    for [&(r1, c1), &(r2, c2)] in points.iter().array_combinations() {
        let dr = r2 - r1;
        let dc = c2 - c1;
        let corner_c = (r1 + r2 - dc, c1 + c2 + dr);
        let corner_d = (r1 + r2 + dc, c1 + c2 - dr);

        // Check parity before dividing so fractional corners are not rounded onto the grid.
        if corner_c.0 % 2 != 0 || corner_c.1 % 2 != 0
            || corner_d.0 % 2 != 0 || corner_d.1 % 2 != 0
        {
            continue;
        }

        if point_set.contains(&(corner_c.0 / 2, corner_c.1 / 2))
            && point_set.contains(&(corner_d.0 / 2, corner_d.1 / 2))
        {
            diagonal_count += 1;
        }
    }

    // Each square is found once for each of its two diagonals.
    diagonal_count / 2
}

pub fn solve(input: String) {
    let mut result = 0;

    let grid: Vec<Vec<char>> = input
    .lines()
    .map(|line| line.chars().collect())
    .collect();

    let len = grid.len();

    for i in 0..len {
        for j in 0..grid[i].len() {
            if grid[i][j] == '.' {
                continue;
            }

            // Part 1
            for length in 1..=len {
                let other_points =[ (i + length, j), (i, j + length), (i + length, j + length) ];
                let valid = other_points.iter().all(|&(row, col)| {
                    grid.get(row)
                        .and_then(|cells| cells.get(col))
                        == Some(&'#')
                });

                if valid {
                    result += 1;
                }
            }
        }
    }

    // part 2
    let mut hash_points = Vec::new();
    for i in 0..len {
        for j in 0..grid[i].len() {
            if grid[i][j] == '#' {
                hash_points.push((i, j));
            }
        }
    }

    let result_part2 = count_squares(&hash_points);

    println!("*******************");
    println!("Solved Part 1: {}", result);
    println!("Solved Part 2: {}", result_part2);
    println!("*******************");
}

