use anyhow::anyhow;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use winnow::ascii::{digit1, line_ending, multispace0};
use winnow::combinator::{eof, seq, terminated};
use winnow::combinator::{opt, separated};
use winnow::{ModalResult, Parser};

fn main() -> anyhow::Result<()> {
    let input = read_file("day-10.txt")?;
    part1(&input)?;
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<()> {
    let mut input = input;
    let mut points = terminated(parse_params, (multispace0, eof))
        .parse_next(&mut input)
        .map_err(|e| anyhow!("{e}"))?;
    for second in 1..100_000 {
        for p in points.iter_mut() {
            p.x += p.vx;
            p.y += p.vy;
        }
        let min_x = points.iter().map(|p| p.x).min().unwrap_or_default();
        let max_x = points.iter().map(|p| p.x).max().unwrap_or_default();
        let min_y = points.iter().map(|p| p.y).min().unwrap_or_default();
        let max_y = points.iter().map(|p| p.y).max().unwrap_or_default();
        if (max_x - min_x).abs() > 65 {
            continue;
        }
        if (max_y - min_y).abs() > 65 {
            continue;
        }
        println!("\nSecond {second}\n");
        let grid: BTreeSet<(i32, i32)> = points.iter().map(|p| (p.x, p.y)).collect();
        for y in min_y - 1..=max_y + 1 {
            for x in min_x - 1..=max_x + 1 {
                let c = if grid.contains(&(x, y)) { '#' } else { '.' };
                print!("{c}");
            }
            println!();
        }
    }
    Ok(())
}

#[derive(Debug)]
struct PositionAndVelocity {
    x: i32,
    y: i32,
    vx: i32,
    vy: i32,
}

fn parse_params(input: &mut &str) -> ModalResult<Vec<PositionAndVelocity>> {
    separated(1.., parse_position_and_velocity, line_ending).parse_next(input)
}

fn parse_position_and_velocity(input: &mut &str) -> ModalResult<PositionAndVelocity> {
    // position=<-41150,  41504> velocity=< 4, -4>
    seq!(PositionAndVelocity {
        _: "position=<",
        _: multispace0,
        x: parse_int,
        _: ',',
        _: multispace0,
        y: parse_int,
        _: "> velocity=<",
        _: multispace0,
        vx: parse_int,
        _: ',',
        _: multispace0,
        vy: parse_int,
        _: '>'
    })
    .parse_next(input)
}

fn parse_int(input: &mut &str) -> ModalResult<i32> {
    (opt('-'), digit1).take().parse_to().parse_next(input)
}

fn read_file(path: impl AsRef<Path>) -> anyhow::Result<String> {
    let s = fs::read_to_string(path)?;
    Ok(s)
}
