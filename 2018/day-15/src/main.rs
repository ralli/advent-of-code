use anyhow::anyhow;
use std::fmt::Formatter;
use std::path::Path;
use std::{fmt, fs};
use winnow::ascii::{line_ending, multispace0};
use winnow::combinator::{alt, eof, repeat, separated, seq, terminated};
use winnow::prelude::*;

fn main() -> anyhow::Result<()> {
    let input = read_file("day-15.txt")?;
    let result = part1(&input)?;
    println!("{result}");
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<i32> {
    let mut input = input;
    let grid = terminated(parse_grid, (multispace0, eof))
        .parse_next(&mut input)
        .map_err(|e| anyhow!("{e}"))?;
    println!("{grid}");
    Ok(0)
}

#[derive(Debug, Clone, PartialOrd, PartialEq, Eq, Ord, Hash)]
struct Grid {
    width: usize,
    height: usize,
    cells: Vec<Vec<Cell>>,
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for row in self.cells.iter() {
            for cell in row.iter() {
                write!(f, "{cell}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[derive(Debug, Copy, Clone, PartialOrd, PartialEq, Eq, Ord, Hash)]
enum Cell {
    Wall,
    Goblin,
    Elf,
    Empty,
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let c = match self {
            Self::Wall => '#',
            Self::Goblin => 'G',
            Self::Elf => 'E',
            Self::Empty => '.',
        };
        write!(f, "{c}")
    }
}

fn parse_grid(input: &mut &str) -> ModalResult<Grid> {
    let cells: Vec<Vec<Cell>> = separated(0.., parse_row, line_ending).parse_next(input)?;
    Ok(Grid {
        width: cells.first().map(|r| r.len()).unwrap_or_default(),
        height: cells.len(),
        cells,
    })
}

fn parse_row(input: &mut &str) -> ModalResult<Vec<Cell>> {
    repeat(1.., parse_cell).parse_next(input)
}

fn parse_cell(input: &mut &str) -> ModalResult<Cell> {
    alt((
        '#'.value(Cell::Wall),
        '.'.value(Cell::Empty),
        'E'.value(Cell::Elf),
        'G'.value(Cell::Goblin),
    ))
    .parse_next(input)
}

fn read_file(path: impl AsRef<Path>) -> anyhow::Result<String> {
    let s = fs::read_to_string(path)?;
    Ok(s)
}
