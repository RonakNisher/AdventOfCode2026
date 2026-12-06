use std::collections::{HashMap, HashSet, VecDeque};

fn get_shortest_path(lights_map: &HashMap<&str, Vec<&str>>, start: &str, end: &str) -> Vec<String> {
    let mut visited = HashSet::from([start]);
    let mut queue = VecDeque::from([(start, vec![start.to_string()])]);

    while let Some((current, path)) = queue.pop_front() {
        if current == end {
            return path;
        }
        if let Some(neighbors) = lights_map.get(current) {
            for &neighbor in neighbors {
                if !visited.insert(neighbor) {
                    continue;
                }
                let mut new_path = path.clone();
                new_path.push(neighbor.to_string());
                queue.push_back((neighbor, new_path));
            }
        }
    }
    vec![]
}

fn get_possible_triangulated_coordinates(
    target: &str,
    lights_map: &HashMap<&str, Vec<&str>>,
    known_coordinates: &Vec<(String, (i32, i32))>,
) -> HashSet<(i32, i32)> {
    let mut possible_coordinates: Vec<HashSet<(i32, i32)>> = Vec::new();

    for (id, (x, y)) in known_coordinates {
        let path = get_shortest_path(lights_map, id, target);
        let distance = path.len() - 1;

        let r = distance as i32;
        let coordinates = (0..=r)
            .flat_map(|dx| {
                let dy = r - dx;
                [
                    (x + dx, y + dy),
                    (x + dx, y - dy),
                    (x - dx, y + dy),
                    (x - dx, y - dy),
                ]
            })
            .collect::<HashSet<(i32, i32)>>();
        possible_coordinates.push(coordinates);
    }

    let mut candidates = possible_coordinates.into_iter();
    let mut intersection = candidates.next().unwrap_or_default();
    for coordinates in candidates {
        intersection.retain(|coord| coordinates.contains(coord));
    }

    intersection
}

pub fn solve(input: String) {
    let result: i32;
    let result_part2:(i32, i32);

    let mut lights_map: HashMap<&str, Vec<&str>> = HashMap::new();

    input.lines().for_each(|line| {
        let (source, destinations) = line.trim().split_once('-').unwrap();

        for destination in destinations.split(',') {
            lights_map.entry(source).or_default().push(destination);
            lights_map.entry(destination).or_default().push(source);
        }

    });

    // Find all corners (nodes with exactly 2 connections) and then find 2 edges that connect those corners (one edge for each distinct pair)
    let corners: Vec<_> = lights_map
        .iter()
        .filter(|(_, destinations)| destinations.len() == 2)
        .map(|(&source, _)| source)
        .collect();

    let corner_1_index = 0 ;
    let mut corner_2_index = 0;
    let corner_1 = corners[0];
    let mut shortest_path_len = usize::MAX;
    let mut shortest_path_edge1 = Vec::new();

    // find corner 2 (shortest path among the other 3 corners)
    for (i, &corner) in corners.iter().enumerate() {
        if corner == corner_1 {
            continue;
        }

        let path = get_shortest_path(&lights_map, corner_1, corner);
        if path.len() < shortest_path_len {
            shortest_path_len = path.len();
            corner_2_index = i;
            shortest_path_edge1 = path;
        }
    }

    // Other 2 corners (the remaining coordinates after selecting corner 1 and corner 2)
    let other_corners: Vec<_> = corners
        .iter()
        .copied()
        .enumerate()
        .filter(|(i, _)| *i != corner_1_index && *i != corner_2_index)
        .map(|(_, corner)| corner)
        .collect();

    let shortest_path_edge2 = get_shortest_path(&lights_map, other_corners[0], other_corners[1]);

    // Get the mid points of the 2 edges
    let mid_point_1 = &shortest_path_edge1[shortest_path_edge1.len() / 2];
    let mid_point_2 = &shortest_path_edge2[shortest_path_edge2.len() / 2];

    // Result will be the midpoint of the shortest path between the midpoints of the two edges
    let mid_point_path = get_shortest_path(&lights_map, mid_point_1, mid_point_2);

    result = mid_point_path[mid_point_path.len() / 2].parse().unwrap();

    // Part 2
    let mut original_coords = vec![
        ("1".to_string(), (47, 30)),
        ("2".to_string(), (29, 59)),
        ("3".to_string(), (56, 35)),
    ];

    // Find 3 more targets that have unique triangulated coordinates based on the given ids
    // This is needed because just the initial set is not enough to narrow down to just 1 set of coordinates
    for i in 4..100 {
        let id = i.to_string();
        let triangulated_coords = get_possible_triangulated_coordinates(&id, &lights_map, &original_coords);
        if triangulated_coords.len() == 1 {
            // println!("Unique triangulated coordinates for target {}: {:?}", i, triangulated_coords.iter().next().unwrap());
            original_coords.push((id, *triangulated_coords.iter().next().unwrap()));

            if original_coords.len() >= 6 {
                break;
            }
        }
    }

    if original_coords.len() < 6 {
        panic!("Could not find 3 additional unique coordinates");
    }

    let possible_coords = get_possible_triangulated_coordinates("2026", &lights_map, &original_coords);
    if possible_coords.len() == 1 {
        result_part2 = *possible_coords.iter().next().unwrap();
    } else {
        panic!("Could not uniquely determine coordinates for target 2026");
    }

    println!("*******************");
    println!("Solved Part 1: {}", result);
    println!("Solved Part 2: ({},{})", result_part2.0, result_part2.1);
println!("*******************");
}
