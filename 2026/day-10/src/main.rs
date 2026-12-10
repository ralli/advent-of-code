use anyhow::{Context, anyhow};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque};
use winnow::ascii::{line_ending, multispace0};
use winnow::combinator::{eof, repeat, separated, terminated};
use winnow::token::one_of;
use winnow::{ModalResult, Parser};

fn main() -> anyhow::Result<()> {
    let filename = "day-10.txt";
    let input = std::fs::read_to_string(filename).context(filename)?;
    let result = part1(&input)?;
    println!("{}", result);
    let result = part2(&input)?;
    println!("{}", result);
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<usize> {
    let mut input = input;
    let grids = terminated(parse_grids, (multispace0, eof))
        .parse_next(&mut input)
        .map_err(|e| anyhow!(e))?;
    let mut result = 1;
    for grid in grids.iter() {
        let mut sum = 0;
        for pos in grid.robots.iter() {
            let moves = count_moves(grid, &pos).ok_or_else(|| anyhow!("No moves found"))?;
            sum += moves;
        }
        result *= sum;
    }
    Ok(result)
}

fn part2(input: &str) -> anyhow::Result<usize> {
    let mut input = input;
    let grids = terminated(parse_grids, (multispace0, eof))
        .parse_next(&mut input)
        .map_err(|e| anyhow!(e))?;
    let mut result = 1;
    for grid in grids.iter() {
        let sum = count_moves2(grid).ok_or_else(|| anyhow!("No moves found"))?;
        result *= sum;
    }
    Ok(result)
}

fn count_moves(grid: &Grid, pos: &Position) -> Option<usize> {
    let mut q = VecDeque::from([(*pos, 0)]);
    let mut visited = BTreeSet::from([*pos]);

    while let Some((pos, steps)) = q.pop_front() {
        let (row, col) = pos;
        if grid.cells[row][col] == 'S' {
            return Some(steps);
        }
        for instruction in [
            Instruction::Up,
            Instruction::Down,
            Instruction::Left,
            Instruction::Right,
        ] {
            let (next_row, next_col) = instruction.execute(&pos);
            if !visited.insert((next_row, next_col)) {
                continue;
            }
            if grid.cells[next_row][next_col] == '#' {
                continue;
            }
            q.push_back(((next_row, next_col), steps + 1));
        }
    }

    None
}

fn compute_distances(grid: &Grid) -> Vec<Vec<usize>> {
    let mut distances = Vec::from_fn(grid.height, |_| vec![usize::MAX; grid.width]);
    let mut q = VecDeque::from_iter(grid.shelters.iter().copied().map(|pos| (pos, 0)));
    while let Some(((row, col), steps)) = q.pop_front() {
        if distances[row][col] != usize::MAX {
            continue;
        }
        distances[row][col] = steps;
        for instruction in [
            Instruction::Up,
            Instruction::Down,
            Instruction::Left,
            Instruction::Right,
        ] {
            let (next_row, next_col) = instruction.execute(&(row, col));
            if grid.cells[next_row][next_col] == '#' {
                continue;
            }
            q.push_back(((next_row, next_col), steps + 1));
        }
    }

    distances
}

fn count_moves2(grid: &Grid) -> Option<usize> {
    let mut visited = BTreeMap::from([(grid.robots.clone(), 0)]);
    let distances = compute_distances(grid);
    let dist = grid
        .robots
        .iter()
        .map(|(row, col)| distances[*row][*col])
        .max()
        .unwrap_or_default();
    let mut q = BinaryHeap::from([(Reverse(dist), grid.robots.clone())]);

    while let Some((_, robots)) = q.pop() {
        let distance = visited.get(&robots).copied().unwrap();
        if robots
            .iter()
            .all(|(row, col)| grid.cells[*row][*col] == 'S')
        {
            return Some(distance);
        }

        for instruction in [
            Instruction::Up,
            Instruction::Down,
            Instruction::Left,
            Instruction::Right,
        ] {
            let next: Vec<Position> = robots
                .iter()
                .map(|pos| {
                    let (next_row, next_col) = instruction.execute(pos);
                    if grid.cells[next_row][next_col] == '#' {
                        return *pos;
                    }
                    (next_row, next_col)
                })
                .collect();
            if distance + 1 < visited.get(&next).copied().unwrap_or(usize::MAX) {
                visited.insert(next.clone(), distance + 1);
                let max_dist = next
                    .iter()
                    .map(|(row, col)| distances[*row][*col])
                    .max()
                    .unwrap_or_default();
                q.push((Reverse(distance + max_dist + 1), next));
            }
        }
    }

    None
}

type Position = (usize, usize);

#[derive(Debug, Clone)]
struct Grid {
    width: usize,
    height: usize,
    robots: Vec<Position>,
    shelters: Vec<Position>,
    cells: Vec<Vec<char>>,
}

enum Instruction {
    Up,
    Down,
    Left,
    Right,
}

impl Instruction {
    fn execute(&self, (row, col): &Position) -> Position {
        match self {
            Instruction::Up => (row - 1, *col),
            Instruction::Down => (row + 1, *col),
            Instruction::Left => (*row, col - 1),
            Instruction::Right => (*row, col + 1),
        }
    }
}

fn parse_grids(input: &mut &str) -> ModalResult<Vec<Grid>> {
    separated(1.., parse_grid, (line_ending, line_ending)).parse_next(input)
}

fn parse_grid(input: &mut &str) -> ModalResult<Grid> {
    let cells = parse_lines(input)?;
    let width = cells.first().map(|r| r.len()).unwrap_or_default();
    let height = cells.len();
    let mut robots = Vec::new();
    let mut shelters = Vec::new();
    for (row, line) in cells.iter().enumerate() {
        for (col, cell) in line.iter().enumerate() {
            if *cell == '@' {
                robots.push((row, col));
            }
            if *cell == 'S' {
                shelters.push((row, col));
            }
        }
    }
    Ok(Grid {
        width,
        height,
        robots,
        shelters,
        cells,
    })
}

fn parse_lines(input: &mut &str) -> ModalResult<Vec<Vec<char>>> {
    separated(1.., parse_line, line_ending).parse_next(input)
}

fn parse_line(input: &mut &str) -> ModalResult<Vec<char>> {
    repeat(1.., one_of(['#', '.', '@', 'S'])).parse_next(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
"#;

    #[test]
    fn test_part1() {
        let result = part1(INPUT).unwrap();
        assert_eq!(result, 48384);
    }

    #[test]
    fn test_count_moves2() {
        let mut input = INPUT;
        let grids = terminated(parse_grids, (multispace0, eof))
            .parse_next(&mut input)
            .unwrap();
        let first = count_moves2(&grids[0]);
        assert_eq!(first, Some(21));
        let second = count_moves2(&grids[1]);
        assert_eq!(second, Some(16));
        let third = count_moves2(&grids[2]);
        assert_eq!(third, Some(34));
    }

    #[test]
    fn test_load() {
        let mut input = INPUT;
        let grids = terminated(parse_grids, (multispace0, eof)).parse_next(&mut input);
        println!("input: {input:?}");
        println!("{grids:?}");
        // assert_eq!(grids.len(), 3);
    }
}
