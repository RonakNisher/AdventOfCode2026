use std::{collections::{HashMap, HashSet}};
use regex::Regex;

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
enum EquationType {
    At,
    From,
    Between,
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct Location {
    id: String,
    needs: Vec<String>,
    equation_type: EquationType,
    coordinates: (i32, i32)
}

fn solve_equations(equations_map: &mut HashMap<(String, EquationType), Location>, mut unknown_locations: Vec<String>) {
    let mut known_locations: HashSet<String> = HashSet::new();

    while unknown_locations.len() > 0 {
        for i in 0..unknown_locations.len() {
            let unknown_location = unknown_locations[i].clone();
            
            if let Some(_location) = equations_map.get(&(unknown_location.clone(), EquationType::At)) {
                unknown_locations.remove(i);
                known_locations.insert(unknown_location);
                break;
            }
            else if let Some(location) = equations_map.get(&(unknown_location.clone(), EquationType::From)) {
                if location.needs.iter().all(|s| {
                    known_locations.contains(s)
                }) {
                    unknown_locations.remove(i);

                    // calculate location from the from coords
                    let needs_coordinates = equations_map.get(&(location.needs[0].clone(), EquationType::At)).unwrap().coordinates;
                    let coordinates = (needs_coordinates.0 + location.coordinates.0, needs_coordinates.1 + location.coordinates.1);
                    equations_map.insert((unknown_location.clone(), EquationType::At), Location { id: location.id.clone(), equation_type: EquationType::At, coordinates, needs: vec![] });

                    known_locations.insert(unknown_location);
                    break;
                }
            }
            else if let Some(location) = equations_map.get(&(unknown_location.clone(), EquationType::Between)) {
                if location.needs.iter().all(|s| {
                    known_locations.contains(s)
                }) {
                    // unknown_locations.remove(&unknown_location);
                    unknown_locations.remove(i);

                    // calculate location from the between coords
                    let needs_coordinates1 = equations_map.get(&(location.needs[0].clone(), EquationType::At)).unwrap().coordinates;
                    let needs_coordinates2 = equations_map.get(&(location.needs[1].clone(), EquationType::At)).unwrap().coordinates;
                    let coordinates = ((needs_coordinates1.0 + needs_coordinates2.0) / 2, (needs_coordinates1.1 + needs_coordinates2.1) / 2);
                    equations_map.insert((unknown_location.clone(), EquationType::At), Location { id: location.id.clone(), equation_type: EquationType::At, coordinates, needs: vec![] });

                    known_locations.insert(unknown_location);
                    break;
                }
            }
        }
    }
}

fn parse_line(line: &str) -> Location {
    let at_regex = Regex::new(r"(\w+) is at (([-+]?)(\d+)),(([-+]?)(\d+))").unwrap();
    let from_regex = Regex::new(r"(\w+) is (([-+]?)(\d+)),(([-+]?)(\d+)) from (\w+)").unwrap();
    let between_regex = Regex::new(r"(\w+) is between (\w+) and (\w+)").unwrap();

    if at_regex.is_match(line) {
        let caps = at_regex.captures(line).unwrap();
        let id = caps.get(1).unwrap().as_str().to_string();
        let needs = Vec::new();
        return Location { id, needs, equation_type: EquationType::At, coordinates: (caps.get(4).unwrap().as_str().parse().unwrap(), caps.get(5).unwrap().as_str().parse().unwrap()) };
    }
    else if from_regex.is_match(line) {
        let caps = from_regex.captures(line).unwrap();
        let id: String = caps.get(1).unwrap().as_str().to_string();
        let needs = vec![caps.get(8).unwrap().as_str().to_string()];
        return Location { id, needs, equation_type: EquationType::From, coordinates: (caps.get(2).unwrap().as_str().parse().unwrap(), caps.get(5).unwrap().as_str().parse().unwrap()) };
    }
    else if between_regex.is_match(line) {
        let caps = between_regex.captures(line).unwrap();
        let id = caps.get(1).unwrap().as_str().to_string();
        let needs = vec![caps.get(2).unwrap().as_str().to_string(), caps.get(3).unwrap().as_str().to_string()];
        return Location { id, needs, equation_type: EquationType::Between, coordinates: (0, 0) };
    }
    else {
        panic!("Unrecognized line format: {}", line);
    }
}

pub fn solve(input: String) {
    let result: (i32, i32);
    let mut equations_map: HashMap<(String, EquationType), Location> = HashMap::new();

    input.lines().for_each(|line| {
        let location = parse_line(line);
        equations_map.entry((location.id.clone(), location.equation_type)).or_insert(location); // we don't care about duplicates for part 1

    });

    let part_1_node = "SHOVEL";
    let mut unknown_locations: Vec<String> = Vec::new();
    unknown_locations.push(part_1_node.to_owned());
    let mut unprocessed = vec![part_1_node.to_owned()];

    while unprocessed.len() > 0 {
        let node = unprocessed.pop().unwrap();

        equations_map.iter().filter(|((id, _), _)| id == &node).for_each(|((_id, _eq_type), loc)| {
                loc.needs.iter().for_each(|need| {
                    if !unprocessed.contains(need) {
                        unprocessed.push(need.clone());
                        unknown_locations.push(need.clone());
                    }
                });
        });
    }

    solve_equations(&mut equations_map, unknown_locations);

    result = equations_map.get(&("SHOVEL".to_owned(), EquationType::At)).unwrap().coordinates;
    
    println!("*******************");
    println!("Solved Part 1: {},{}", result.0, result.1);
    println!("*******************");
}
