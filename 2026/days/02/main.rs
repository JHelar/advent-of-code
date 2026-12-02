use std::cmp::Ordering;

fn read_program() -> Program {
    let mut program_line = String::new();
    std::io::stdin()
        .read_line(&mut program_line)
        .expect("should have a robot program");

    Program::new(program_line)
}

#[derive(Debug, PartialEq, Eq, Clone)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    const ALL: [Self; 6] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Violet,
    ];

    fn from_char(c: char) -> Option<Self> {
        match c {
            'r' => Some(Self::Red),
            'o' => Some(Self::Orange),
            'y' => Some(Self::Yellow),
            'g' => Some(Self::Green),
            'b' => Some(Self::Blue),
            'v' => Some(Self::Violet),
            _ => None,
        }
    }

    fn to_path(path_str: &str) -> Vec<Self> {
        path_str.chars().filter_map(Self::from_char).collect()
    }

    fn distance(&self, another: &Self) -> usize {
        if self == another {
            return Self::ALL.len();
        }

        let point_a = Self::ALL
            .iter()
            .enumerate()
            .find(|&(_, point)| point == self)
            .unwrap()
            .0;
        let point_b = Self::ALL
            .iter()
            .enumerate()
            .find(|&(_, point)| point == another)
            .unwrap()
            .0;

        if point_a > point_b {
            point_b + (Self::ALL.len() - point_a)
        } else {
            point_b - point_a
        }
    }
}

struct Program {
    path: Vec<Waypoint>,
}

impl Program {
    fn new(program_line: String) -> Self {
        Program {
            path: Waypoint::to_path(&program_line),
        }
    }

    fn optimize(&mut self) {
        let mut new_path = Vec::default();
        // Start from red
        let mut previous_waypoint = Waypoint::Red;
        loop {
            // Find waypoint with the longest path from previous point, remove from path
            let current_waypoint = self
                .path
                .iter()
                .enumerate()
                .reduce(|previous, current| {
                    match &previous_waypoint
                        .distance(previous.1)
                        .cmp(&previous_waypoint.distance(current.1))
                    {
                        Ordering::Greater => previous,
                        _ => current,
                    }
                })
                .unwrap();

            new_path.push(current_waypoint.1.clone());
            previous_waypoint = current_waypoint.1.clone();

            self.path.remove(current_waypoint.0);
            if self.path.len() == 0 {
                break;
            }
        }

        self.path = new_path
    }

    fn get_distance(&self) -> usize {
        let mut total_distance = 0;
        let mut current_waypoint = Waypoint::Red;
        for waypoint in self.path.iter() {
            total_distance += Waypoint::distance(&current_waypoint, waypoint);
            current_waypoint = waypoint.clone();
        }

        total_distance
    }
}

fn part1() -> Option<usize> {
    let program = read_program();

    Some(program.get_distance())
}

fn part2() -> Option<usize> {
    let mut program = read_program();
    program.optimize();

    Some(program.get_distance())
}

fn main() {
    println!("--- Day 2: Fulminating Farmland ---");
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
