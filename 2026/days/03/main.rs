use std::{collections::HashSet, fmt::Display, hash::Hash};

use crate::vector2::Vector2;

mod vector2;

#[derive(Clone)]
enum Tile {
    Tree(bool),
    Ground,
}

impl TryFrom<char> for Tile {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Tree(false)),
            '.' => Ok(Self::Ground),
            _ => Err(format!("'{}' is not a valid tile", value)),
        }
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ground => write!(f, "."),
            Self::Tree(false) => write!(f, "#"),
            Self::Tree(true) => write!(f, "%"),
        }
    }
}

#[derive(Hash, PartialEq, Eq, Debug)]
struct Square(usize, usize, usize, usize);

impl Square {
    fn new(top_left: usize, top_right: usize, bottom_left: usize, bottom_right: usize) -> Self {
        let mut indices = vec![top_left, top_right, bottom_left, bottom_right];
        indices.sort();

        Self(indices[0], indices[1], indices[2], indices[3])
    }
    #[allow(dead_code)]
    fn print(&self, board: &Board) {
        for (index, tile) in board.tiles.iter().enumerate() {
            if index > 0 && index % board.board_width == 0 {
                print!("\n");
            }
            if self.0 == index || self.1 == index || self.2 == index || self.3 == index {
                print!("{}", Tile::Tree(true));
            } else {
                print!("{}", tile);
            }
        }

        println!("\n");
    }
}

struct Board {
    tiles: Vec<Tile>,
    trees: Vec<usize>,
    board_width: usize,
    board_height: usize,
    squares: HashSet<Square>,
}

impl Display for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (index, tile) in self.tiles.iter().enumerate() {
            if index > 0 && index % self.board_width == 0 {
                write!(f, "\n")?;
            }
            write!(f, "{}", tile)?;
        }

        writeln!(f, "\nSquares: {}", self.squares.len())
    }
}

impl Board {
    fn new(tiles: Vec<Tile>, board_width: usize) -> Self {
        let board_height = tiles.len() / board_width;
        let trees = tiles
            .iter()
            .enumerate()
            .filter_map(|(index, tile)| {
                if matches!(tile, Tile::Tree(_)) {
                    Some(index)
                } else {
                    None
                }
            })
            .collect::<Vec<usize>>();
        Board {
            tiles,
            trees,
            board_width,
            board_height,
            squares: HashSet::default(),
        }
    }
    fn get_tile_index(&self, vector: &Vector2) -> Option<usize> {
        if vector.0 >= self.board_width as isize {
            return None;
        }
        if vector.0 < 0 as isize {
            return None;
        }
        if vector.1 >= self.board_height as isize {
            return None;
        }
        if vector.1 < 0 as isize {
            return None;
        }

        let index = vector.0 + vector.1 * self.board_width as isize;
        if index < 0 {
            None
        } else if index > self.tiles.len() as isize {
            None
        } else {
            Some(index as usize)
        }
    }
    fn is_tree_tile(&self, point: usize) -> bool {
        self.tiles
            .get(point)
            .is_some_and(|tile| matches!(tile, Tile::Tree(_)))
    }

    fn mark_squares_at(&mut self, point: usize, allow_rotation: bool) -> Result<Option<()>, ()> {
        match self.tiles.get(point) {
            Some(Tile::Ground) => return Ok(None),
            None => return Err(()),
            _ => {}
        };

        let top_left = Vector2::new(point % self.board_width, point / self.board_width);
        for tree_index in 0..self.trees.len() {
            let tile_index = self.trees[tree_index];
            if tile_index == point {
                continue;
            }

            let top_right =
                Vector2::new(tile_index % self.board_width, tile_index / self.board_width);

            let bottom_left = top_left.add(&top_right.direction(&top_left).rot_right_90());
            if !self
                .get_tile_index(&bottom_left)
                .is_some_and(|point| self.is_tree_tile(point))
            {
                continue;
            }

            let bottom_right =
                bottom_left.add(&top_left.direction(&bottom_left).rot_right_90());
            if !self
                .get_tile_index(&bottom_right)
                .is_some_and(|point| self.is_tree_tile(point))
            {
                continue;
            }
            
            if !allow_rotation {
                if top_left.1 != top_right.1 {
                    continue;
                }
                if bottom_left.1 != bottom_right.1 {
                    continue;
                }
                if top_left.0 != bottom_left.0 {
                    continue;
                }
                if top_right.0 != bottom_right.0 {
                    continue;
                }
            }

            let top_left_index = self.get_tile_index(&top_left).unwrap();
            let top_right_index = self.get_tile_index(&top_right).unwrap();
            let bottom_left_index = self.get_tile_index(&bottom_left).unwrap();
            let bottom_right_index = self.get_tile_index(&bottom_right).unwrap();


            self.squares.insert(Square::new(
                top_left_index,
                top_right_index,
                bottom_left_index,
                bottom_right_index,
            ));
        }

        Ok(Some(()))
    }
}

fn read_board() -> Board {
    let mut board_width = 0usize;
    let tiles = std::io::stdin()
        .lines()
        .filter_map(|line| line.ok())
        .flat_map(|line| {
            board_width = line.len();

            line.trim()
                .to_string()
                .chars()
                .filter_map(|value| Tile::try_from(value).ok())
                .collect::<Vec<Tile>>()
        })
        .collect::<Vec<Tile>>();

    Board::new(tiles, board_width)
}

fn part1() -> Option<usize> {
    let mut board = read_board();

    for point in 0usize.. {
        match board.mark_squares_at(point, false) {
            Ok(_) => {}
            Err(_) => break,
        }
    }

    Some(board.squares.len())
}

fn part2() -> Option<usize> {
    let mut board = read_board();

    for point in 0usize.. {
        match board.mark_squares_at(point, true) {
            Ok(_) => {}
            Err(_) => break,
        }
    }

    Some(board.squares.len())
}

fn main() {
    println!("--- Day 3: Foggy Forest ---");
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
