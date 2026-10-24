use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Formatter;
use std::path::Path;
use std::{fmt, fs};

fn main() -> anyhow::Result<()> {
    let input = read_file("day-13.txt")?;
    let (row, col) = part1(&input)?;
    println!("{},{}", col, row); //115,138
    let (row, col) = part2(&input)?;
    println!("{},{}", col, row); //0,98
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<Pos> {
    let mut grid = parse_input(input)?;
  //  println!("{grid}");

    for _ in 0..1_000_000 {
        let cars = grid.cars.clone();
        for car in cars.values() {
            let next_pos = car.direction.next_pos_from(&car.pos);
            if grid.cars.contains_key(&next_pos) {
                return Ok(next_pos);
            }
            grid.cars.remove(&car.pos);
            grid.cars.insert(
                next_pos,
                Car {
                    pos: next_pos,
                    direction: car.direction,
                    num_turns: car.num_turns,
                },
            );
        }
        turn_cars(&mut grid);
       // println!("{}", &grid);
    }
    anyhow::bail!("No solution found")
}

fn part2(input: &str) -> anyhow::Result<Pos> {
    let mut grid = parse_input(input)?;

    for _ in 0..1_000_000 {
        let cars = grid.cars.clone();
        let mut deleted: BTreeSet<Pos> = BTreeSet::new();
        for car in cars.values() {
            if deleted.contains(&car.pos) {
                continue;
            }
            let next_pos = car.direction.next_pos_from(&car.pos);
            if grid.cars.contains_key(&next_pos) {
                grid.cars.remove(&next_pos);
                grid.cars.remove(&car.pos);
                deleted.insert(next_pos);
                continue;
            }
            grid.cars.remove(&car.pos);
            grid.cars.insert(
                next_pos,
                Car {
                    pos: next_pos,
                    direction: car.direction,
                    num_turns: car.num_turns,
                },
            );
        }
        if grid.cars.len() == 1 {
            return Ok(grid.cars.keys().next().copied().unwrap());
        }
        turn_cars(&mut grid);
    }
    anyhow::bail!("No solution found")
}

fn turn_cars(grid: &mut Grid) {
    for car in grid.cars.values_mut() {
        match grid.paths.get(&car.pos) {
            Some(Cell {
                path_type: PathType::Intersection,
                ..
            }) => turn_on_intersection(car),
            Some(Cell {
                path_type: PathType::Slash,
                ..
            }) => turn_on_slash(car),
            Some(Cell {
                path_type: PathType::Backslash,
                ..
            }) => turn_on_backslash(car),
            _ => (),
        }
    }
}

fn turn_on_intersection(car: &mut Car) {
    car.direction = match car.num_turns % 3 {
        0 => car.direction.to_left(),
        1 => car.direction,
        2 => car.direction.to_right(),
        _ => unreachable!(),
    };
    car.num_turns += 1;
}

fn turn_on_slash(car: &mut Car) {
    car.direction = match car.direction {
        Direction::North | Direction::South => car.direction.to_right(),
        Direction::East | Direction::West => car.direction.to_left(),
    };
}

fn turn_on_backslash(car: &mut Car) {
    car.direction = match car.direction {
        Direction::North | Direction::South => car.direction.to_left(),
        Direction::East | Direction::West => car.direction.to_right(),
    };
}

fn parse_input(input: &str) -> anyhow::Result<Grid> {
    let mut paths = BTreeMap::new();
    let mut cars = BTreeMap::new();

    for (row, line) in input.lines().enumerate() {
        for (col, c) in line.chars().enumerate() {
            let pos = (row as i32, col as i32);
            match c {
                '-' => {
                    paths.insert(
                        pos,
                        Cell {
                            pos,
                            path_type: PathType::Horizontal,
                        },
                    );
                }
                '|' => {
                    paths.insert(
                        pos,
                        Cell {
                            pos,
                            path_type: PathType::Vertical,
                        },
                    );
                }
                '/' => {
                    paths.insert(
                        pos,
                        Cell {
                            pos,
                            path_type: PathType::Slash,
                        },
                    );
                }
                '\\' => {
                    paths.insert(
                        pos,
                        Cell {
                            pos,
                            path_type: PathType::Backslash,
                        },
                    );
                }
                '+' => {
                    paths.insert(
                        pos,
                        Cell {
                            pos,
                            path_type: PathType::Intersection,
                        },
                    );
                }
                '>' => {
                    paths.insert(
                        pos,
                        Cell {
                            pos,
                            path_type: PathType::Horizontal,
                        },
                    );
                    cars.insert(
                        pos,
                        Car {
                            pos,
                            direction: Direction::East,
                            num_turns: 0,
                        },
                    );
                }
                '^' => {
                    paths.insert(
                        pos,
                        Cell {
                            pos,
                            path_type: PathType::Vertical,
                        },
                    );
                    cars.insert(
                        pos,
                        Car {
                            pos,
                            direction: Direction::North,
                            num_turns: 0,
                        },
                    );
                }
                'v' => {
                    paths.insert(
                        pos,
                        Cell {
                            pos,
                            path_type: PathType::Vertical,
                        },
                    );
                    cars.insert(
                        pos,
                        Car {
                            pos,
                            direction: Direction::South,
                            num_turns: 0,
                        },
                    );
                }
                '<' => {
                    paths.insert(
                        pos,
                        Cell {
                            pos,
                            path_type: PathType::Horizontal,
                        },
                    );
                    cars.insert(
                        pos,
                        Car {
                            pos,
                            direction: Direction::West,
                            num_turns: 0,
                        },
                    );
                }
                _ => (),
            }
        }
    }

    let width = paths.keys().map(|(_, col)| *col).max().unwrap_or_default();
    let height = paths.keys().map(|(row, _)| *row).max().unwrap_or_default();
    Ok(Grid {
        width,
        height,
        paths,
        cars,
    })
}

#[derive(Debug, Clone, PartialOrd, PartialEq, Eq, Ord, Hash)]
struct Grid {
    width: i32,
    height: i32,
    paths: BTreeMap<Pos, Cell>,
    cars: BTreeMap<Pos, Car>,
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for row in 0..=self.height {
            for col in 0..=self.width {
                if let Some(car) = self.cars.get(&(row, col)) {
                    write!(f, "{car}")?;
                    continue;
                }
                if let Some(path) = self.paths.get(&(row, col)) {
                    write!(f, "{path}")?;
                    continue;
                }
                write!(f, " ")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialOrd, PartialEq, Eq, Ord, Hash)]
enum PathType {
    Horizontal,
    Vertical,
    Slash,
    Backslash,
    Intersection,
}

impl fmt::Display for PathType {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let c = match self {
            Self::Horizontal => '-',
            Self::Vertical => '|',
            Self::Intersection => '+',
            Self::Slash => '/',
            Self::Backslash => '\\',
        };
        write!(f, "{c}")
    }
}

#[derive(Debug, Clone, Copy, PartialOrd, PartialEq, Eq, Ord, Hash)]
enum Direction {
    North,
    East,
    South,
    West,
}

impl fmt::Display for Direction {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let c = match self {
            Self::North => '^',
            Self::East => '>',
            Self::South => 'v',
            Self::West => '<',
        };
        write!(f, "{c}")
    }
}

impl Direction {
    pub fn to_left(&self) -> Self {
        match self {
            Self::North => Self::West,
            Self::West => Self::South,
            Self::South => Self::East,
            Self::East => Self::North,
        }
    }

    pub fn to_right(&self) -> Self {
        match self {
            Self::North => Self::East,
            Self::East => Self::South,
            Self::South => Self::West,
            Self::West => Self::North,
        }
    }

    pub fn delta(&self) -> (i32, i32) {
        match self {
            Self::North => (-1, 0),
            Self::East => (0, 1),
            Self::South => (1, 0),
            Self::West => (0, -1),
        }
    }

    pub fn next_pos_from(&self, pos: &Pos) -> Pos {
        let (dr, dc) = self.delta();
        let &(r, c) = pos;
        (r + dr, c + dc)
    }
}

type Pos = (i32, i32);

#[derive(Debug, Clone, Copy, PartialOrd, PartialEq, Eq, Ord, Hash)]
struct Cell {
    pos: Pos,
    path_type: PathType,
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.path_type)
    }
}

#[derive(Debug, Clone, Copy, PartialOrd, PartialEq, Eq, Ord, Hash)]
struct Car {
    pos: Pos,
    direction: Direction,
    num_turns: i32,
}

impl fmt::Display for Car {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.direction)
    }
}

fn read_file(path: impl AsRef<Path>) -> anyhow::Result<String> {
    let s = fs::read_to_string(path)?;
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"/->-\
|   |  /----\
| /-+--+-\  |
| | |  | v  |
\-+-/  \-+--/
  \------/ "#;

    #[test]
    fn test_part1() -> anyhow::Result<()> {
        let (row, col) = part1(INPUT)?;
        println!("{},{}", col + 1, row + 1);
        Ok(())
    }
}
