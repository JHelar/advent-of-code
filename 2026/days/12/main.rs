use std::{collections::HashMap, fmt::Display, ops::Add};

use crate::{
    graph::{dijkstra, ClosureSearch, NodeRef, NodeValue},
    vector2::Vector2,
};

mod graph;
mod vector2;

const UP: Vector2<isize> = Vector2::new(0, -1);
const DOWN: Vector2<isize> = Vector2::new(0, 1);
const LEFT: Vector2<isize> = Vector2::new(-1, 0);
const RIGHT: Vector2<isize> = Vector2::new(1, 0);

const DIRECTIONS: [Vector2<isize>; 4] = [UP, DOWN, LEFT, RIGHT];

const SIDE_UP: usize = 0;
const SIDE_RIGHT: usize = 1;
const SIDE_DOWN: usize = 2;
const SIDE_LEFT: usize = 3;

type DistanceMatrix = [[usize; 4]; 4];

#[derive(Debug, Clone)]
enum Tile {
    Room(char),
    Wall,
    Path,
}

impl TryFrom<char> for Tile {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Wall),
            '.' => Ok(Self::Path),
            _ => Ok(Self::Room(value)),
        }
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Path => write!(f, "."),
            Self::Wall => write!(f, "#"),
            Self::Room(room_name) => write!(f, "{room_name}")
        }
    }
}

#[derive(Debug, Clone)]
struct Map {
    tiles: Vec<Tile>,
    width: usize,
}

impl Map {
    fn new() -> Self {
        Self {
            tiles: Vec::new(),
            width: 0,
        }
    }

    fn parse_tiles(&mut self, line: String) {
        self.width = line.len();
        for c in line.chars() {
            self.tiles
                .push(c.try_into().expect("all chars can be tiles"));
        }
    }

    fn get_tile(&self, position: &Vector2<isize>) -> Option<&Tile> {
        if self.width == 0 || position.0 < 0 || position.1 < 0 {
            return None;
        }
        let width = self.width as isize;
        let height = (self.tiles.len() / self.width) as isize;
        if position.0 >= width || position.1 >= height {
            return None;
        }
        let index = (position.0 + position.1 * width) as usize;
        self.tiles.get(index)
    }

    fn port_positions(&self) -> [Vector2<isize>; 4] {
        let width = self.width as isize;
        let height = (self.tiles.len() / self.width) as isize;

        [
            Vector2::new(width / 2, 0),
            Vector2::new(width - 1, height / 2),
            Vector2::new(width / 2, height - 1),
            Vector2::new(0, height / 2),
        ]
    }

    fn port_distances(&self) -> DistanceMatrix {
        let positions = self.port_positions();

        let mut graph = ClosureSearch::new(
            |node: &Vector2<isize>| {
                DIRECTIONS
                    .iter()
                    .filter_map(|direction| match self.get_tile(&node.add(*direction)) {
                        Some(Tile::Path) => Some(node.add(*direction)),
                        _ => None,
                    })
                    .collect::<Vec<Vector2<isize>>>()
            },
            |_: &NodeRef<Vector2<isize>>, _: &NodeRef<Vector2<isize>>| 1,
        );

        let mut distances = [[usize::MAX; 4]; 4];
        for from in 0..4 {
            distances[from][from] = 0;
            if !matches!(self.get_tile(&positions[from]), Some(Tile::Path)) {
                continue;
            }

            for to in 0..4 {
                if from == to {
                    continue;
                }
                if let Some(path) =
                    dijkstra::get_path(&positions[from], &positions[to], &mut graph)
                {
                    distances[from][to] = path.last().unwrap().1;
                }
            }
        }

        distances
    }

    fn compose_distances(&self, room_distances: &HashMap<char, DistanceMatrix>) -> DistanceMatrix {
        let layout_width = self.width;
        let layout_height = self.tiles.len() / self.width;

        let get_neighbors = |node: &Port| -> Vec<Port> {
            let matrix = room_matrix_at(self, room_distances, node.row, node.col);
            let mut neighbors = Vec::new();

            for side in 0..4 {
                if side != node.side && matrix[node.side][side] != usize::MAX {
                    neighbors.push(Port {
                        row: node.row,
                        col: node.col,
                        side,
                    });
                }
            }

            match node.side {
                SIDE_UP if node.row > 0 => neighbors.push(Port {
                    row: node.row - 1,
                    col: node.col,
                    side: SIDE_DOWN,
                }),
                SIDE_DOWN if node.row + 1 < layout_height => neighbors.push(Port {
                    row: node.row + 1,
                    col: node.col,
                    side: SIDE_UP,
                }),
                SIDE_LEFT if node.col > 0 => neighbors.push(Port {
                    row: node.row,
                    col: node.col - 1,
                    side: SIDE_RIGHT,
                }),
                SIDE_RIGHT if node.col + 1 < layout_width => neighbors.push(Port {
                    row: node.row,
                    col: node.col + 1,
                    side: SIDE_LEFT,
                }),
                _ => {}
            }

            neighbors
        };

        let get_cost = |from: &NodeRef<Port>, to: &NodeRef<Port>| -> usize {
            let from = from.lock().unwrap().value.clone();
            let to = to.lock().unwrap().value.clone();

            if from.row == to.row && from.col == to.col {
                room_matrix_at(self, room_distances, from.row, from.col)[from.side][to.side]
            } else {
                1
            }
        };

        let mut graph = ClosureSearch::new(get_neighbors, get_cost);

        let center_col = layout_width / 2;
        let center_row = layout_height / 2;
        let terminals = [
            Port {
                row: 0,
                col: center_col,
                side: SIDE_UP,
            },
            Port {
                row: center_row,
                col: layout_width - 1,
                side: SIDE_RIGHT,
            },
            Port {
                row: layout_height - 1,
                col: center_col,
                side: SIDE_DOWN,
            },
            Port {
                row: center_row,
                col: 0,
                side: SIDE_LEFT,
            },
        ];

        let mut distances = [[usize::MAX; 4]; 4];
        for from in 0..4 {
            distances[from][from] = 0;
            for to in (from + 1)..4 {
                if let Some(path) =
                    dijkstra::get_path(&terminals[from], &terminals[to], &mut graph)
                {
                    let distance = path.last().unwrap().1;
                    distances[from][to] = distance;
                    distances[to][from] = distance;
                }
            }
        }

        distances
    }
}

impl Display for Map {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let height = self.tiles.len() / self.width;
        let width = self.width;
        for y in 0..height {
            for x in 0..width {
                write!(f, "{}", self.tiles[y * width + x])?;
            }
            write!(f, "\n")?;
        }

        Ok(())
    }
}

#[derive(Debug, Clone)]
struct Room {
    name: char,
    recursive: Map,
    mundane: Map,
}

impl Room {
    fn new() -> Self {
        Self {
            mundane: Map::new(),
            recursive: Map::new(),
            name: '?',
        }
    }

    fn parse_room_name(&mut self, line: String) {
        let room_name_str = line.replace("Room \"", "");
        let normalized = room_name_str.replace("\":", "");

        self.name = normalized.chars().next().expect("should have a room name");
    }
}

impl Display for Room {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Room \"{}\"", self.name)?;
        writeln!(f, "\nRecursive:")?;
        writeln!(f, "{}", self.recursive)?;
        writeln!(f, "\nMundane:")?;
        writeln!(f, "{}", self.mundane)
    }
}

#[derive(Debug, Clone)]
struct Port {
    row: usize,
    col: usize,
    side: usize,
}

impl NodeValue for Port {
    fn node_key(&self) -> String {
        format!("{},{},{}", self.row, self.col, self.side)
    }
}

impl Display for Port {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{},{}", self.row, self.col, self.side)
    }
}

fn room_matrix_at(
    layout: &Map,
    room_distances: &HashMap<char, DistanceMatrix>,
    row: usize,
    col: usize,
) -> DistanceMatrix {
    match &layout.tiles[row * layout.width + col] {
        Tile::Room(name) => room_distances
            .get(name)
            .copied()
            .unwrap_or([[usize::MAX; 4]; 4]),
        _ => [[usize::MAX; 4]; 4],
    }
}

fn read_rooms() -> HashMap<char, Room> {
    let mut read_stage = 0;

    let mut rooms = HashMap::new();
    let mut room = Room::new();

    for line in std::io::stdin()
        .lines()
        .filter_map(|line| line.ok())
        .map(|line| line.trim().to_string())
    {
        match read_stage {
            0 => {
                if line.is_empty() {
                    read_stage += 1;
                } else {
                    room.parse_room_name(line);
                }
            }
            1 => {
                if line.is_empty() {
                    read_stage += 1;
                } else {
                    room.recursive.parse_tiles(line);
                }
            }
            2 => {
                if line.is_empty() {
                    read_stage += 1;
                } else {
                    room.mundane.parse_tiles(line);
                }
            }
            3 => {
                read_stage = 0;
                rooms.insert(room.name.clone(), room);
                room = Room::new();
            }
            _ => panic!("Unreachable state"),
        }
    }
    rooms.insert(room.name.clone(), room);

    rooms
}

fn part1() -> Option<isize> {
    let rooms = read_rooms();

    let mut room_distances = rooms
        .iter()
        .map(|(name, room)| (*name, room.mundane.port_distances()))
        .collect::<HashMap<char, DistanceMatrix>>();

    for _ in 0..8 {
        room_distances = rooms
            .iter()
            .map(|(name, room)| (*name, room.recursive.compose_distances(&room_distances)))
            .collect::<HashMap<char, DistanceMatrix>>();
    }

    let start_map = &rooms.get(&'T').unwrap().recursive;
    let whole = start_map.compose_distances(&room_distances);

    Some(whole[SIDE_LEFT][SIDE_RIGHT] as isize)
}

fn part2() -> Option<isize> {
    None
}

fn main() {
    println!("--- Day 12: Unfathomable Workshop ---");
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
