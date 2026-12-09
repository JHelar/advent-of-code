use std::{char::ToLowercase, f32::consts::E, fmt::Display, ops::Add};

use crate::vector2::Vector2;

mod vector2;

#[derive(PartialEq, Eq, Clone)]
enum Tile {
    Obstruction,
    DamgedTrace,
    PipeTrace {
        sign: char,
        connection: [u8; 4],
        print_time: u8,
    },
    CornerTrace {
        sign: char,
        connection: [u8; 4],
        print_time: u8,
    },
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DamgedTrace => write!(f, "."),
            Self::Obstruction => write!(f, "#"),
            Self::PipeTrace {
                sign,
                connection: _,
                print_time: _,
            } => write!(f, "{sign}"),
            Self::CornerTrace {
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
            '.' => Self::DamgedTrace,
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
    const VERTICAL_LINE: Self = Self::PipeTrace {
        sign: '│',
        connection: [1, 0, 1, 0],
        print_time: 2,
    };

    const HORIZONTAL_LINE: Self = Self::PipeTrace {
        sign: '─',
        connection: [0, 1, 0, 1],
        print_time: 3,
    };

    const BOTTOM_RIGHT_LINE: Self = Self::CornerTrace {
        sign: '┌',
        connection: [0, 1, 1, 0],
        print_time: 5,
    };
    const BOTTOM_LEFT_LINE: Self = Self::CornerTrace {
        sign: '┐',
        connection: [0, 0, 1, 1],
        print_time: 7,
    };
    const TOP_RIGHT_LINE: Self = Self::CornerTrace {
        sign: '└',
        connection: [1, 1, 0, 0],
        print_time: 11,
    };
    const TOP_LEFT_LINE: Self = Self::CornerTrace {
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

struct TileMap(Vec<Vec<Tile>>);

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
                &Tile::CornerTrace {
                    sign: _,
                    connection,
                    print_time: _,
                }
                | &Tile::PipeTrace {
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
                                Tile::CornerTrace {
                                    sign: _,
                                    connection: connected_connections,
                                    print_time: _,
                                }
                                | Tile::PipeTrace {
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
                                Tile::DamgedTrace => {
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

    fn placement_step(&mut self) -> Result<(), ()> {
        // Iterate damaged traces
        let mut did_place = false;
        for y in 0..self.0.len() {
            for x in 0..self.0[0].len() {
                let look_at_tile = &self.0[y][x];
                let tile_position = (x as isize, y as isize).into();
                match look_at_tile {
                    Tile::DamgedTrace => {
                        if let (Some(best_tile), _) = self.get_best_tiles(tile_position) {
                            self.0[y][x] = best_tile;
                            did_place = true;
                        }
                    }
                    _ => {}
                }
            }
        }
        if did_place {
            Ok(())
        } else {
            Err(())
        }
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
                    Tile::Obstruction | Tile::DamgedTrace => 0,
                    Tile::CornerTrace {
                        sign: _,
                        connection: _,
                        print_time,
                    } => (*print_time as u64) * position_factor,
                    Tile::PipeTrace {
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

    TileMap(tile_map)
}

fn part1() -> Option<u64> {
    let mut tile_map = read_map();

    while let Ok(()) = tile_map.placement_step() {}
    println!("{tile_map}");
    Some(tile_map.print_time())
}

fn part2() -> Option<u64> {
    None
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
