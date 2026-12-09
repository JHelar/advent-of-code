use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Display,
};

use crate::vector2::Vector2;

mod vector2;

#[derive(Debug, Clone, Copy)]
struct Light {
    pos: Vector2<isize>,
    grid_pos: Option<Vector2<isize>>,
    id: u32,
    up: Option<u32>,
    down: Option<u32>,
    left: Option<u32>,
    right: Option<u32>,
}

impl Light {
    fn new(id: u32) -> Self {
        Self {
            pos: Vector2::new(-1, -1),
            grid_pos: None,
            id,
            up: None,
            down: None,
            left: None,
            right: None,
        }
    }
}

struct Manual {
    size: Vector2<isize>,
    lights: HashMap<u32, Light>,
}

impl Display for Manual {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.size.1 {
            for x in 0..self.size.0 {
                let pos = Vector2::new(x, y);
                let light_id = self
                    .lights
                    .values()
                    .find(|&light| light.pos == pos)
                    .unwrap()
                    .id;
                write!(f, "{light_id}")?;
            }
            write!(f, "\n")?;
        }
        Ok(())
    }
}

impl Manual {
    fn new(lights: HashMap<u32, Light>, size: Vector2<isize>) -> Self {
        Self { size, lights }
    }

    fn get_grid_pos(
        &self,
        anchor_a: (u32, Vector2<isize>),
        anchor_b: (u32, Vector2<isize>),
        anchor_c: (u32, Vector2<isize>),
        unknown: u32,
    ) -> Vector2<isize> {
        let pa = self.lights.get(&anchor_a.0).unwrap().pos.clone();
        let pb = self.lights.get(&anchor_b.0).unwrap().pos.clone();
        let pc = self.lights.get(&anchor_c.0).unwrap().pos.clone();
        let px = self.lights.get(&unknown).unwrap().pos.clone();

        let ga = anchor_a.1;
        let gb = anchor_b.1;
        let gc = anchor_c.1;

        let u = pb - pa;
        let v = pc - pa;
        let w = px - pa;

        let denominator = u.cross(&v);

        let alpha = w.cross(&v);
        let beta = u.cross(&w);

        let grid_delta_x = alpha * (gb.0 - ga.0) + beta * (gc.0 - ga.0);
        let grid_delta_y = alpha * (gb.1 - ga.1) + beta * (gc.1 - ga.1);

        let position = (
            ga.0 + grid_delta_x / denominator,
            ga.1 + grid_delta_y / denominator,
        );

        position.into()
    }
}

fn find_top_row(
    top_left_corner: u32,
    corners: &HashMap<u32, HashSet<u32>>,
    edges: &HashMap<u32, HashSet<u32>>,
) -> Option<Vec<u32>> {
    let mut queue = VecDeque::new();
    let mut visited: HashSet<u32> = HashSet::new();
    let mut came_from: HashMap<u32, u32> = HashMap::new();

    queue.push_back(top_left_corner);
    visited.insert(top_left_corner);

    while let Some(current) = queue.pop_front() {
        // Stop at the first other corner reached.
        if current != top_left_corner && corners.contains_key(&current) {
            let mut row = vec![current];

            let mut node = current;
            while let Some(&previous) = came_from.get(&node) {
                row.push(previous);
                node = previous;
            }

            row.reverse();
            return Some(row);
        }

        let connectors = edges.get(&current).or_else(|| {
            if current == top_left_corner {
                corners.get(&current)
            } else {
                None
            }
        });

        if let Some(connectors) = connectors {
            for &next in connectors {
                if visited.insert(next) {
                    came_from.insert(next, current);
                    queue.push_back(next);
                }
            }
        }
    }

    None
}

fn read_manual() -> Vec<Manual> {
    let mut corners: HashMap<u32, HashSet<u32>> = HashMap::new();
    let mut edges: HashMap<u32, HashSet<u32>> = HashMap::new();
    let mut centers: HashMap<u32, HashSet<u32>> = HashMap::new();
    let mut all_lights: HashMap<u32, HashSet<u32>> = HashMap::new();

    for line in std::io::stdin()
        .lines()
        .filter_map(|line| line.ok())
        .map(|line| line.trim().to_string())
    {
        let (id_str, connections_str) = line.split_once("-").unwrap();
        let light_id = id_str.parse::<u32>().unwrap();
        let connections = connections_str
            .split(",")
            .map(|connection_str| connection_str.parse::<u32>().unwrap())
            .collect::<Vec<u32>>();

        all_lights
            .entry(light_id)
            .and_modify(|light_connection| {
                for connection_id in connections.iter() {
                    light_connection.insert(*connection_id);
                }
            })
            .or_insert(connections.iter().cloned().collect::<HashSet<u32>>());

        for connection_id in connections {
            all_lights
                .entry(connection_id)
                .and_modify(|light_connections| {
                    light_connections.insert(light_id);
                })
                .or_insert(vec![light_id].into_iter().collect());
        }
    }

    for (light_id, connections) in all_lights.iter() {
        if connections.len() == 4 {
            centers.insert(light_id.clone(), connections.clone());
        } else if connections.len() == 3 {
            edges.insert(light_id.clone(), connections.clone());
        } else if connections.len() == 2 {
            corners.insert(light_id.clone(), connections.clone());
        } else {
            panic!("{light_id} invalid amount of connections")
        }
    }

    // Take a corner and connect its edge along one side until we hit another corner, we will go from east to west
    let mut current_pos: Vector2<isize> = Vector2::new(0, 0);

    // Just take a fricking corner
    let mut manuals = Vec::default();
    let the_corners = corners.clone();
    for corner in the_corners.into_iter() {
        let mut lights: HashMap<u32, Light> = HashMap::new();
        for (light_id, connections) in all_lights.iter() {
            lights.insert(*light_id, Light::new(*light_id));
        }

        let Some(mut look_at_row) = find_top_row(corner.0, &corners, &edges) else {
            panic!("Could not find a path from the top-left corner to another corner.");
        };
        println!("Top row found");
        for pair in look_at_row.windows(2) {
            let left = pair[0];
            let right = pair[1];

            lights.entry(left).and_modify(|light| {
                light.pos = current_pos;
                light.right = Some(right);
            });

            current_pos = current_pos + Vector2::new(1, 0);

            lights.entry(right).and_modify(|light| {
                light.pos = current_pos;
                light.left = Some(left);
            });
        }

        let mut placed: HashSet<u32> = HashSet::new();

        for light_id in &look_at_row {
            placed.insert(*light_id);
        }

        current_pos = Vector2::new(0, 1);
        while !look_at_row.is_empty() {
            let mut next_row: Vec<u32> = Vec::new();

            for (index, look_at_light_id) in look_at_row.iter().enumerate() {
                let Some(connected_lights) = all_lights.get(look_at_light_id) else {
                    continue;
                };

                // Must be completely unplaced: not above, not current row,
                // and not already claimed by another node in this row.
                let Some(connected_light_id) = connected_lights
                    .iter()
                    .copied()
                    .find(|candidate| !placed.contains(candidate))
                else {
                    continue;
                };

                lights
                    .entry(*look_at_light_id)
                    .and_modify(|light| light.down = Some(connected_light_id));

                lights.entry(connected_light_id).and_modify(|light| {
                    light.up = Some(*look_at_light_id);
                    light.pos = current_pos;
                });

                placed.insert(connected_light_id);
                next_row.push(connected_light_id);

                if index > 0 {
                    if let Some(previous_light) = next_row.get(index - 1) {
                        lights
                            .entry(*previous_light)
                            .and_modify(|light| light.right = Some(connected_light_id));

                        lights
                            .entry(connected_light_id)
                            .and_modify(|light| light.left = Some(*previous_light));
                    }
                }

                current_pos = current_pos + Vector2::new(1, 0);
            }

            current_pos = current_pos + (0, 1).into();
            current_pos.0 = 0;
            if next_row.is_empty() {
                current_pos = Vector2::new(current_pos.1 - 1, current_pos.1 - 1);
            }
            look_at_row = next_row;
        }

        manuals.push(Manual::new(lights, current_pos));
    }
    manuals
}

fn part1() -> Option<u32> {
    let manual = read_manual();

    let middle = manual[0].size.div_scalar(2);
    let middle_light = manual[0]
        .lights
        .values()
        .find(|light| light.pos == middle)
        .expect("should have a middle light");

    Some(middle_light.id)
}

fn part2() -> Option<u32> {
    let manuals = read_manual();

    for manual in manuals {
        // let position = manual.get_grid_pos(
        //     (1, (11isize, 20isize).into()),
        //     (2, (10isize, 22isize).into()),
        //     (3, (12isize, 20isize).into()),
        //     7,
        // );
        let position = manual.get_grid_pos(
            (1, (47, 30).into()),
            (2, (29, 59).into()),
            (3, (56, 35).into()),
            2026,
        );
        println!("{position}");
    }

    None
}

fn main() {
    println!("--- Day 6: Obscured Airfield ---");
    if let Some(part) = std::env::args().skip(1).next() {
        if let Some(result) = match part.as_str() {
            "1" => part1(),
            "2" => part2(),
            _ => panic!("💥 Invalid part number: {part}"),
        } {
            println!("🎁 Result part {part}: {result}");
        }
    } else {
        if let Some(result_1) = part1() {
            println!("🎁 Result part 1: {result_1}");
        }
        if let Some(result_2) = part2() {
            println!("🎁 Result part 2: {result_2}");
        }
    }
}
