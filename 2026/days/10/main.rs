use std::{
    collections::{HashMap, VecDeque},
    fmt::Display,
};

use crate::{
    graph::{astar, ClosureSearch, Graph, NodeRef, NodeValue},
    vector2::Vector2,
};

mod graph;
mod vector2;

enum Tile {
    Crystal,
    Path,
    Robot,
    Shelter,
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str = match self {
            Tile::Crystal => "#",
            Tile::Path => ".",
            Tile::Robot => "@",
            Tile::Shelter => "S",
        };

        write!(f, "{str}")
    }
}

impl TryFrom<char> for Tile {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Crystal),
            '.' => Ok(Self::Path),
            '@' => Ok(Self::Robot),
            'S' => Ok(Self::Shelter),
            _ => Err(()),
        }
    }
}

impl NodeValue for Vector2<isize> {
    fn node_key(&self) -> String {
        self.to_string()
    }
}

/// The joint state of every robot on a single map: one walkable-cell index per
/// robot, in the same order as `Map::robot_tiles` (and therefore paired with
/// the matching entry in `Map::shelter_tiles`).
#[derive(Clone)]
struct RobotsState(Vec<usize>);

impl Display for RobotsState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let positions = self
            .0
            .iter()
            .map(|position| position.to_string())
            .collect::<Vec<String>>()
            .join(",");

        write!(f, "{positions}")
    }
}

impl NodeValue for RobotsState {
    fn node_key(&self) -> String {
        self.to_string()
    }
}

struct Map {
    path_graph: Graph<Vector2<isize>>,
    tiles: Vec<Tile>,
    width: usize,
    robot_tiles: Vec<Vector2<isize>>,
    shelter_tiles: Vec<Vector2<isize>>,
}

impl Map {
    fn new() -> Self {
        Self {
            path_graph: Graph::new(),
            tiles: Vec::new(),
            width: 0,
            robot_tiles: Vec::new(),
            shelter_tiles: Vec::new(),
        }
    }

    fn set_width(&mut self, width: usize) {
        self.width = width;
    }

    fn add_tile(&mut self, position: Vector2<isize>, tile: Tile) {
        if matches!(tile, Tile::Robot) {
            self.robot_tiles.push(position.clone());
        }
        if matches!(tile, Tile::Shelter) {
            self.shelter_tiles.push(position.clone());
        }
        self.path_graph.add_node(position);
        self.tiles.push(tile);
    }

    fn connect_path(&mut self) {
        let height = (self.tiles.len() / self.width) as isize;
        let width = self.width as isize;
        let directions: [Vector2<isize>; 4] =
            [(0, -1).into(), (0, 1).into(), (-1, 0).into(), (1, 0).into()];
        for x in 0..width {
            for y in 0..height {
                let tile_position: Vector2<isize> = (x, y).into();
                let tile_index = y * width + x;
                match self.tiles.get(tile_index as usize) {
                    Some(Tile::Crystal) => {}
                    Some(_) => {
                        for direction in directions.iter() {
                            let neighbour_position = tile_position + *direction;
                            let neighbour_index =
                                neighbour_position.1 * width + neighbour_position.0;
                            if self
                                .tiles
                                .get(neighbour_index as usize)
                                .is_some_and(|tile| !matches!(tile, Tile::Crystal))
                            {
                                self.path_graph
                                    .add_edge(&tile_position, &neighbour_position)
                                    .expect("should be able to connect tiles");
                            }
                        }
                    }
                    None => {}
                }
            }
        }
    }

    /// Finds the minimum number of simultaneous commands (applied to every
    /// robot on the map at once) that moves every robot onto its own shelter.
    ///
    /// Robots share the same movement graph but each lives in its own connected
    /// component, so their only coupling is the shared command. The search is
    /// an A* over the product of their positions with the admissible and
    /// consistent heuristic "largest individual distance still to travel".
    fn simultaneous_min_steps(&self) -> Option<usize> {
        let directions: [Vector2<isize>; 4] =
            [(0, -1).into(), (0, 1).into(), (-1, 0).into(), (1, 0).into()];

        let width = self.width as isize;
        let height = (self.tiles.len() / self.width) as isize;

        let mut cells: Vec<Vector2<isize>> = Vec::new();
        let mut index: HashMap<Vector2<isize>, usize> = HashMap::new();
        for y in 0..height {
            for x in 0..width {
                let position: Vector2<isize> = (x, y).into();
                let tile_index = (y * width + x) as usize;
                if !matches!(self.tiles[tile_index], Tile::Crystal) {
                    index.insert(position, cells.len());
                    cells.push(position);
                }
            }
        }

        // transition[cell][direction] = the cell reached by commanding that
        // direction; commands into a wall leave the robot where it is.
        let mut transition: Vec<[usize; 4]> = vec![[0; 4]; cells.len()];
        for (cell_index, cell) in cells.iter().enumerate() {
            for (direction_index, direction) in directions.iter().enumerate() {
                let target = *cell + *direction;
                transition[cell_index][direction_index] =
                    index.get(&target).copied().unwrap_or(cell_index);
            }
        }

        // Distance from every cell to each robot's own shelter, used for the
        // heuristic.
        let mut dist_to_shelter: Vec<Vec<usize>> = Vec::with_capacity(self.shelter_tiles.len());
        for shelter in self.shelter_tiles.iter() {
            let shelter_index = index[shelter];
            let mut distances = vec![usize::MAX; cells.len()];
            distances[shelter_index] = 0;
            let mut queue = VecDeque::from([shelter_index]);
            while let Some(current) = queue.pop_front() {
                for direction in directions.iter() {
                    let target = cells[current] + *direction;
                    if let Some(&neighbor) = index.get(&target) {
                        if distances[neighbor] == usize::MAX {
                            distances[neighbor] = distances[current] + 1;
                            queue.push_back(neighbor);
                        }
                    }
                }
            }
            dist_to_shelter.push(distances);
        }

        let start = RobotsState(
            self.robot_tiles
                .iter()
                .map(|position| index[position])
                .collect(),
        );
        let goal = RobotsState(
            self.shelter_tiles
                .iter()
                .map(|position| index[position])
                .collect(),
        );

        let mut search = ClosureSearch::new(
            |state: &RobotsState| {
                (0..directions.len())
                    .map(|direction_index| {
                        RobotsState(
                            state
                                .0
                                .iter()
                                .map(|&cell| transition[cell][direction_index])
                                .collect(),
                        )
                    })
                    .collect()
            },
            |_: &NodeRef<RobotsState>, _: &NodeRef<RobotsState>| 1,
        );

        astar::get_path(&start, &goal, &mut search, |state: &RobotsState| {
            state
                .0
                .iter()
                .enumerate()
                .map(|(robot, &cell)| dist_to_shelter[robot][cell])
                .max()
                .unwrap_or(0)
        })
        .map(|path| path.len())
    }
}

impl Display for Map {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let height = (self.tiles.len() / self.width) as isize;
        let width = self.width as isize;

        for y in 0..height {
            for x in 0..width {
                let tile_index = y * width + x;
                write!(f, "{}", self.tiles[tile_index as usize])?
            }
            write!(f, "\n")?
        }

        Ok(())
    }
}

fn read_input() -> Vec<Map> {
    let mut maps = Vec::new();

    let mut map = Map::new();
    let mut y = 0isize;
    for row in std::io::stdin()
        .lines()
        .filter_map(|line| line.ok())
        .map(|line| line.trim().to_string())
    {
        if row == "" {
            y = 0;
            map.connect_path();
            maps.push(map);
            map = Map::new();
            continue;
        }
        map.set_width(row.len());
        for (x, tile_char) in row.chars().enumerate() {
            let Ok(tile_type) = tile_char.try_into() else {
                break;
            };

            let tile_position = (x as isize, y).into();

            map.add_tile(tile_position, tile_type);
        }
        y += 1;
    }

    if map.tiles.len() > 0 {
        map.connect_path();
        maps.push(map);
    }
    maps
}

fn part1() -> Option<usize> {
    let mut maps = read_input();

    let mut total_steps = 1;
    for map in maps.iter_mut() {
        let mut steps = 0;
        for (shelter_index, robot) in map.robot_tiles.iter().enumerate() {
            if let Some(path) = graph::dijkstra::get_path(
                robot,
                &map.shelter_tiles[shelter_index],
                &mut map.path_graph,
            ) {
                steps += path.len();
            } else {
                panic!("No solution found")
            }
        }
        println!("{steps}");
        total_steps *= steps;
    }
    Some(total_steps)
}

fn part2() -> Option<usize> {
    let maps = read_input();

    let mut total_steps = 1;
    for map in maps.iter() {
        let steps = map
            .simultaneous_min_steps()
            .expect("No solution found");
        println!("{steps}");
        total_steps *= steps;
    }
    Some(total_steps)
}

fn main() {
    println!("--- Day 10: Icy Expanse ---");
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
