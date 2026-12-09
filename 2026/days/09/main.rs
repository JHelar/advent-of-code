use std::{
    collections::{HashSet, VecDeque},
    fmt::Display,
    ops::Add,
};

use crate::vector2::Vector2;

mod vector2;

#[derive(PartialEq, Eq, Clone)]
enum Tile {
    Obstruction,
    DamagedTrace,
    Pipe {
        sign: char,
        connection: [u8; 4],
        print_time: u8,
    },
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DamagedTrace => write!(f, "."),
            Self::Obstruction => write!(f, "#"),
            Self::Pipe {
                sign,
                connection: _,
                print_time: _,
            } => write!(f, "{sign}"),
        }
    }
}

impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '.' => Self::DamagedTrace,
            '#' => Self::Obstruction,
            '|' => Self::VERTICAL_LINE,
            '-' => Self::HORIZONTAL_LINE,
            'F' => Self::BOTTOM_RIGHT_LINE,
            '7' => Self::BOTTOM_LEFT_LINE,
            'L' => Self::TOP_RIGHT_LINE,
            'J' => Self::TOP_LEFT_LINE,
            _ => panic!("Invalid tile value: {value}"),
        }
    }
}

impl Tile {
    const VERTICAL_LINE: Self = Self::Pipe {
        sign: '│',
        connection: [1, 0, 1, 0],
        print_time: 2,
    };

    const HORIZONTAL_LINE: Self = Self::Pipe {
        sign: '─',
        connection: [0, 1, 0, 1],
        print_time: 3,
    };

    const BOTTOM_RIGHT_LINE: Self = Self::Pipe {
        sign: '┌',
        connection: [0, 1, 1, 0],
        print_time: 5,
    };
    const BOTTOM_LEFT_LINE: Self = Self::Pipe {
        sign: '┐',
        connection: [0, 0, 1, 1],
        print_time: 7,
    };
    const TOP_RIGHT_LINE: Self = Self::Pipe {
        sign: '└',
        connection: [1, 1, 0, 0],
        print_time: 11,
    };
    const TOP_LEFT_LINE: Self = Self::Pipe {
        sign: '┘',
        connection: [1, 0, 0, 1],
        print_time: 13,
    };
    const ALL_LINES: [Self; 6] = [
        Self::BOTTOM_RIGHT_LINE,
        Self::VERTICAL_LINE,
        Self::HORIZONTAL_LINE,
        Self::BOTTOM_LEFT_LINE,
        Self::TOP_RIGHT_LINE,
        Self::TOP_LEFT_LINE,
    ];
}

struct TileMap(Vec<Vec<Tile>>, HashSet<Vector2<isize>>);

impl Display for TileMap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in self.0.iter() {
            for tile in row.iter() {
                write!(f, "{tile}")?;
            }
            write!(f, "\n")?;
        }
        Ok(())
    }
}

impl TileMap {
    fn new(tiles: Vec<Vec<Tile>>) -> Self {
        let mut pipable_tiles = HashSet::new();
        for (y, row) in tiles.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                match tile {
                    Tile::Obstruction => {}
                    _ => {
                        pipable_tiles.insert((x as isize, y as isize).into());
                    }
                }
            }
        }
        Self(tiles, pipable_tiles)
    }
    fn get_tile(&self, position: Vector2<isize>) -> Option<&Tile> {
        let Ok(indices): Result<Vector2<usize>, _> = position.try_into() else {
            return None;
        };

        self.0.get(indices.1).and_then(|row| row.get(indices.0))
    }

    fn get_best_tiles(&self, position: Vector2<isize>) -> (Option<Tile>, Vec<Tile>) {
        let mut potential_best_tiles = Vec::default();
        let mut best_tile = None;

        for potential_tile in Tile::ALL_LINES.iter() {
            let mut can_connect = true;
            let mut is_weak = false;

            match potential_tile {
                &Tile::Pipe {
                    sign: _,
                    connection,
                    print_time: _,
                } => {
                    for (i, c) in connection.iter().enumerate() {
                        let connection_position = if i == 0 {
                            position.add((0, -1).into())
                        } else if i == 1 {
                            position.add((1, 0).into())
                        } else if i == 2 {
                            position.add((0, 1).into())
                        } else if i == 3 {
                            position.add((-1, 0).into())
                        } else {
                            break;
                        };

                        match self.get_tile(connection_position) {
                            Some(connected_tile) => match connected_tile {
                                Tile::Pipe {
                                    sign: _,
                                    connection: connected_connections,
                                    print_time: _,
                                } => {
                                    let opposite_connection = (i + 2) % 4;
                                    if *c != connected_connections[opposite_connection] {
                                        can_connect = false;
                                        break;
                                    }
                                }
                                Tile::DamagedTrace => {
                                    is_weak = true;
                                }
                                Tile::Obstruction => {
                                    if *c == 1 {
                                        can_connect = false;
                                        break;
                                    }
                                }
                            },
                            None => {
                                if *c == 1 {
                                    can_connect = false;
                                    break;
                                }
                            }
                        }
                    }

                    if can_connect {
                        if is_weak {
                            potential_best_tiles.push(potential_tile.clone());
                        } else if best_tile.is_none() {
                            best_tile = Some(potential_tile.clone())
                        } else {
                            potential_best_tiles.insert(0, potential_tile.clone());
                        }
                    }
                }
                _ => {}
            }
        }
        if best_tile.is_none() && potential_best_tiles.len() == 1 {
            best_tile = potential_best_tiles.get(0).cloned();
            potential_best_tiles.clear();
        }
        (best_tile, potential_best_tiles)
    }

    fn candidates(&self, position: Vector2<isize>) -> Vec<Tile> {
        let (best_tile, mut potential_tiles) = self.get_best_tiles(position);
        if let Some(best_tile) = best_tile {
            potential_tiles.push(best_tile);
        }
        potential_tiles
    }

    fn validate_connections(&self) -> Result<(), ()> {
        let mut tile_position: Vector2<isize> = (0isize, 0isize).into();
        let mut coming_from = 5;
        let mut walked_pipes = HashSet::new();

        loop {
            if !walked_pipes.insert(tile_position.clone()) {
                break;
            }

            let look_at_tile = self.get_tile(tile_position).expect("should have a tile");
            match look_at_tile {
                Tile::Pipe {
                    sign: _,
                    connection,
                    print_time: _,
                } => {
                    if coming_from == 5 {
                        coming_from = connection
                            .iter()
                            .enumerate()
                            .find(|(_, connected)| **connected == 1)
                            .unwrap()
                            .0;
                    } else {
                        let entering_from = (coming_from + 2) % 4;
                        if connection[entering_from] != 1 {
                            return Err(());
                        }
                        coming_from = connection
                            .iter()
                            .enumerate()
                            .find(|(connection_index, connected)| {
                                *connection_index != entering_from && **connected == 1
                            })
                            .unwrap()
                            .0;
                    }
                    tile_position = tile_position
                        + match coming_from {
                            0 => (0, -1).into(),
                            1 => (1, 0).into(),
                            2 => (0, 1).into(),
                            3 => (-1, 0).into(),
                            _ => panic!("Should not be here"),
                        };
                }
                _ => return Err(()),
            }
        }

        if walked_pipes.len() != self.1.len() {
            return Err(());
        }
        for expected in self.1.iter() {
            if !walked_pipes.contains(expected) {
                return Err(());
            }
        }

        Ok(())
    }

    fn neighbours(position: Vector2<isize>) -> [Vector2<isize>; 4] {
        [
            position + (0, -1).into(),
            position + (1, 0).into(),
            position + (0, 1).into(),
            position + (-1, 0).into(),
        ]
    }

    fn propagate(
        &mut self,
        pending: &mut VecDeque<Vector2<isize>>,
        placed_positions: &mut Vec<Vector2<isize>>,
    ) -> Result<(), ()> {
        while let Some(position) = pending.pop_front() {
            if !matches!(self.get_tile(position), Some(Tile::DamagedTrace)) {
                continue;
            }

            let candidates = self.candidates(position);
            match candidates.len() {
                0 => return Err(()),
                1 => {
                    self.0[position.1 as usize][position.0 as usize] =
                        candidates.into_iter().next().unwrap();
                    placed_positions.push(position);
                    for neighbour in Self::neighbours(position) {
                        pending.push_back(neighbour);
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn most_constrained(&self) -> Option<(Vector2<isize>, Vec<Tile>)> {
        let mut best_cell: Option<(Vector2<isize>, Vec<Tile>)> = None;
        for y in 0..self.0.len() {
            for x in 0..self.0[0].len() {
                let position: Vector2<isize> = (x as isize, y as isize).into();
                if !matches!(self.get_tile(position), Some(Tile::DamagedTrace)) {
                    continue;
                }

                let candidates = self.candidates(position);
                if candidates.len() >= 2
                    && best_cell.as_ref().map_or(true, |(_, best_candidates)| {
                        candidates.len() < best_candidates.len()
                    })
                {
                    best_cell = Some((position, candidates));
                }
            }
        }
        best_cell
    }

    fn has_premature_cycle(&self) -> bool {
        let height = self.0.len();
        let width = self.0[0].len();
        let walkable_count = self.1.len();
        let mut parent: Vec<usize> = (0..width * height).collect();
        let mut component_size: Vec<usize> = (0..width * height)
            .map(|index| {
                if matches!(self.0[index / width][index % width], Tile::Obstruction) {
                    0
                } else {
                    1
                }
            })
            .collect();

        fn find_root(parent: &mut Vec<usize>, mut index: usize) -> usize {
            while parent[index] != index {
                parent[index] = parent[parent[index]];
                index = parent[index];
            }
            index
        }

        for y in 0..height {
            for x in 0..width {
                if let Tile::Pipe { connection, .. } = &self.0[y][x] {
                    for direction in [1usize, 2] {
                        if connection[direction] != 1 {
                            continue;
                        }

                        let (neighbour_x, neighbour_y) = if direction == 1 {
                            (x as isize + 1, y as isize)
                        } else {
                            (x as isize, y as isize + 1)
                        };
                        if neighbour_x < 0
                            || neighbour_y < 0
                            || neighbour_x as usize >= width
                            || neighbour_y as usize >= height
                        {
                            continue;
                        }
                        if !matches!(
                            self.0[neighbour_y as usize][neighbour_x as usize],
                            Tile::Pipe { .. }
                        ) {
                            continue;
                        }

                        let cell = y * width + x;
                        let neighbour = neighbour_y as usize * width + neighbour_x as usize;
                        let root = find_root(&mut parent, cell);
                        let neighbour_root = find_root(&mut parent, neighbour);
                        if root == neighbour_root {
                            if component_size[root] < walkable_count {
                                return true;
                            }
                        } else {
                            parent[root] = neighbour_root;
                            component_size[neighbour_root] += component_size[root];
                        }
                    }
                }
            }
        }
        false
    }

    fn place_tiles(&mut self, consider_potentials: bool) -> Result<(), ()> {
        let mut pending: VecDeque<Vector2<isize>> = self.1.iter().cloned().collect();

        if !consider_potentials {
            let mut placed_positions = Vec::new();
            self.propagate(&mut pending, &mut placed_positions)?;
            return self.validate_connections();
        }

        self.search(&mut pending)
    }

    fn search(&mut self, pending: &mut VecDeque<Vector2<isize>>) -> Result<(), ()> {
        let mut placed_positions = Vec::new();
        let result = self.search_inner(pending, &mut placed_positions);
        if result.is_err() {
            for position in placed_positions {
                self.0[position.1 as usize][position.0 as usize] = Tile::DamagedTrace;
            }
        }
        result
    }

    fn search_inner(
        &mut self,
        pending: &mut VecDeque<Vector2<isize>>,
        placed_positions: &mut Vec<Vector2<isize>>,
    ) -> Result<(), ()> {
        self.propagate(pending, placed_positions)?;

        if self.has_premature_cycle() {
            return Err(());
        }

        let Some((position, candidates)) = self.most_constrained() else {
            return self.validate_connections();
        };

        for candidate in candidates {
            self.0[position.1 as usize][position.0 as usize] = candidate;
            placed_positions.push(position);

            let mut child_pending: VecDeque<Vector2<isize>> =
                Self::neighbours(position).into_iter().collect();
            if self.search(&mut child_pending).is_ok() {
                return Ok(());
            }

            self.0[position.1 as usize][position.0 as usize] = Tile::DamagedTrace;
            placed_positions.pop();
        }

        Err(())
    }

    fn print_time(&self) -> u64 {
        let print_delta: Vector2<isize> = (1000, 1).into();
        let mut total = 0;
        for y in 0..self.0.len() {
            for x in 0..self.0[0].len() {
                let look_at_tile = &self.0[y][x];
                let position_factor_vec = print_delta * Vector2::new(x as isize, y as isize);
                let position_factor = (1 + position_factor_vec.1 + position_factor_vec.0) as u64;
                total += match look_at_tile {
                    Tile::Obstruction | Tile::DamagedTrace => 0,
                    Tile::Pipe {
                        sign: _,
                        connection: _,
                        print_time,
                    } => (*print_time as u64) * position_factor,
                };
            }
        }

        total
    }
}

fn read_map() -> TileMap {
    let mut tile_map = Vec::new();
    for row in std::io::stdin()
        .lines()
        .filter_map(|line| line.ok())
        .map(|line| line.trim().to_string())
    {
        tile_map.push(row.chars().map(Tile::from).collect());
    }

    TileMap::new(tile_map)
}

fn part1() -> Option<u64> {
    let mut tile_map = read_map();

    let _ = tile_map.place_tiles(false);

    println!("{tile_map}");
    Some(tile_map.print_time())
}

fn part2() -> Option<u64> {
    let mut tile_map = read_map();

    let _ = tile_map.place_tiles(false);
    let _ = tile_map.place_tiles(true);

    println!("{tile_map}");
    Some(tile_map.print_time())
}

fn main() {
    println!("--- Day 9: Peaceful Parlor ---");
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
