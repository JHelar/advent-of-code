use std::collections::HashMap;

use crate::vector2::Vector2;

mod vector2;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Instruction {
    At(Vector2<isize>),
    Between(String, String),
    Relative(Vector2<isize>, String),
}

#[derive(Debug, Clone)]
struct Location {
    position: Vector2<isize>,
}

fn read_instruction_line(line: String, instructions: &mut HashMap<String, Vec<Instruction>>) {
    let (location_id, position_string) = line.split_once(" is ").unwrap();
    let id = location_id.to_string();

    if position_string.starts_with("at") {
        let normalized_position = position_string.replace("at ", "");
        let (x_str, y_str) = normalized_position.split_once(",").unwrap();

        instructions.entry(id).or_default().push(Instruction::At(
            (x_str.parse().unwrap(), y_str.parse().unwrap()).into(),
        ));

        return;
    }

    if position_string.starts_with("between") {
        let normalized_position = position_string.replace("between ", "");
        let (from_id, to_id) = normalized_position.split_once(" and ").unwrap();

        instructions
            .entry(id)
            .or_default()
            .push(Instruction::Between(from_id.to_string(), to_id.to_string()));

        return;
    }

    let (x_str, y_str_and_remaining) = position_string.split_once(",").unwrap();
    let (y_str, relative_to_id) = y_str_and_remaining.split_once(" from ").unwrap();

    let x = if x_str.starts_with('+') {
        x_str[1..].parse::<isize>().unwrap()
    } else {
        x_str[1..].parse::<isize>().unwrap() * -1
    };

    let y = if y_str.starts_with('+') {
        y_str[1..].parse::<isize>().unwrap()
    } else {
        y_str[1..].parse::<isize>().unwrap() * -1
    };

    instructions
        .entry(id)
        .or_default()
        .push(Instruction::Relative(
            (x, y).into(),
            relative_to_id.to_string(),
        ));
}

/// Exact rational number used by the Gauss-Jordan solver.
#[derive(Clone, Copy, Debug)]
struct Ratio {
    n: i128,
    d: i128,
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let remainder = a % b;
        a = b;
        b = remainder;
    }
    a
}

impl Ratio {
    fn new(n: i128, d: i128) -> Self {
        let g = gcd(n, d).max(1);
        let (mut n, mut d) = (n / g, d / g);
        if d < 0 {
            n = -n;
            d = -d;
        }
        Self { n, d }
    }

    fn int(n: i128) -> Self {
        Self { n, d: 1 }
    }

    fn zero() -> Self {
        Self { n: 0, d: 1 }
    }

    fn is_zero(&self) -> bool {
        self.n == 0
    }
}

impl std::ops::Add for Ratio {
    type Output = Ratio;

    fn add(self, other: Ratio) -> Ratio {
        Ratio::new(self.n * other.d + other.n * self.d, self.d * other.d)
    }
}

impl std::ops::Sub for Ratio {
    type Output = Ratio;

    fn sub(self, other: Ratio) -> Ratio {
        Ratio::new(self.n * other.d - other.n * self.d, self.d * other.d)
    }
}

impl std::ops::Mul for Ratio {
    type Output = Ratio;

    fn mul(self, other: Ratio) -> Ratio {
        Ratio::new(self.n * other.n, self.d * other.d)
    }
}

impl std::ops::Div for Ratio {
    type Output = Ratio;

    fn div(self, other: Ratio) -> Ratio {
        Ratio::new(self.n * other.d, self.d * other.n)
    }
}

/// Solve the complete linear system for every coordinate at once and return the
/// unique position of `target_id`.
///
/// Each instruction contributes a linear equation. `x` and `y` share the same
/// coefficients, so the augmented matrix carries both right-hand sides:
/// columns are `[coefficients | x_rhs | y_rhs]`.
fn find_location(
    target_id: &str,
    instructions: &HashMap<String, Vec<Instruction>>,
) -> Option<Location> {
    // Register every id that appears (left or right) as a column.
    let mut names: Vec<String> = Vec::new();
    let mut cols: HashMap<String, usize> = HashMap::new();
    let register = |names: &mut Vec<String>,
                        cols: &mut HashMap<String, usize>,
                        id: &str|
     -> usize {
        if let Some(&column) = cols.get(id) {
            column
        } else {
            let column = names.len();
            names.push(id.to_string());
            cols.insert(id.to_string(), column);
            column
        }
    };

    for (id, proofs) in instructions {
        register(&mut names, &mut cols, id);
        for proof in proofs {
            match proof {
                Instruction::Between(a, b) => {
                    register(&mut names, &mut cols, a);
                    register(&mut names, &mut cols, b);
                }
                Instruction::Relative(_, relative_to) => {
                    register(&mut names, &mut cols, relative_to);
                }
                _ => {}
            }
        }
    }

    let variable_count = names.len();
    let width = variable_count + 2;
    let mut rows: Vec<Vec<Ratio>> = Vec::new();

    for (id, proofs) in instructions {
        let column = cols[id];
        for proof in proofs {
            let mut row = vec![Ratio::zero(); width];
            match proof {
                Instruction::At(position) => {
                    row[column] = Ratio::int(1);
                    row[variable_count] = Ratio::int(position.0 as i128);
                    row[variable_count + 1] = Ratio::int(position.1 as i128);
                }
                Instruction::Relative(delta, relative_to) => {
                    row[column] = Ratio::int(1);
                    row[cols[relative_to]] = Ratio::int(-1);
                    row[variable_count] = Ratio::int(delta.0 as i128);
                    row[variable_count + 1] = Ratio::int(delta.1 as i128);
                }
                Instruction::Between(a, b) => {
                    row[column] = Ratio::int(2);
                    row[cols[a]] = Ratio::int(-1);
                    row[cols[b]] = Ratio::int(-1);
                }
            }
            rows.push(row);
        }
    }

    // Gauss-Jordan elimination into reduced row echelon form.
    let row_count = rows.len();
    let mut pivot_row: HashMap<usize, usize> = HashMap::new();
    let mut pivot = 0;
    for column in 0..variable_count {
        let Some(candidate) = (pivot..row_count).find(|&i| !rows[i][column].is_zero()) else {
            continue;
        };

        rows.swap(pivot, candidate);

        let inverse = rows[pivot][column];
        for value in rows[pivot].iter_mut() {
            *value = *value / inverse;
        }

        for i in 0..row_count {
            if i != pivot && !rows[i][column].is_zero() {
                let factor = rows[i][column];
                for j in 0..width {
                    rows[i][j] = rows[i][j] - rows[pivot][j] * factor;
                }
            }
        }

        pivot_row.insert(column, pivot);
        pivot += 1;
    }

    // Reject inconsistent systems, i.e. a row with `0 = nonzero`.
    if (pivot..row_count).any(|i| {
        (0..variable_count).all(|c| rows[i][c].is_zero())
            && (!rows[i][variable_count].is_zero() || !rows[i][variable_count + 1].is_zero())
    }) {
        return None;
    }

    // The target must be a pivot column that does not depend on any free
    // variable; this mirrors the previous "solution must be unique" check.
    let target_column = *cols.get(target_id)?;
    let target_row = *pivot_row.get(&target_column)?;
    let depends_on_free = (0..variable_count)
        .filter(|c| !pivot_row.contains_key(c))
        .any(|free| !rows[target_row][free].is_zero());
    if depends_on_free {
        return None;
    }

    let x = rows[target_row][variable_count];
    let y = rows[target_row][variable_count + 1];

    Some(Location {
        position: ((x.n / x.d) as isize, (y.n / y.d) as isize).into(),
    })
}

fn read_input() -> HashMap<String, Vec<Instruction>> {
    let mut instructions = HashMap::default();

    for line in std::io::stdin().lines().filter_map(|line| line.ok()) {
        if line.trim().is_empty() {
            continue;
        }
        read_instruction_line(line, &mut instructions);
    }

    instructions
}

fn part1(instructions: &HashMap<String, Vec<Instruction>>) -> Option<Vector2<isize>> {
    find_location("SHOVEL", instructions).map(|location| location.position)
}

fn part2(instructions: &HashMap<String, Vec<Instruction>>) -> Option<Vector2<isize>> {
    find_location("X", instructions).map(|location| location.position)
}

fn main() {
    println!("--- Day 7: Lava Flows ---");
    let instructions = read_input();

    if let Some(part) = std::env::args().nth(1) {
        let result = match part.as_str() {
            "1" => part1(&instructions),
            "2" => part2(&instructions),
            _ => panic!("💥 Invalid part number: {part}"),
        };
        if let Some(result) = result {
            println!("🎁 Result part {part}: {result}");
        }
    } else {
        if let Some(result_1) = part1(&instructions) {
            println!("🎁 Result part 1: {result_1}");
        }
        if let Some(result_2) = part2(&instructions) {
            println!("🎁 Result part 2: {result_2}");
        }
    }
}
