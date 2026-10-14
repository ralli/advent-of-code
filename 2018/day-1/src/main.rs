use std::collections::BTreeSet;
use anyhow::Context;
use std::fs;
use std::path::Path;
use winnow::ModalResult;
use winnow::ascii::{dec_uint, line_ending};
use winnow::combinator::separated;
use winnow::prelude::*;
use winnow::token::one_of;

fn main() -> anyhow::Result<()> {
    let input = read_file("day-1.txt")?;
    let result = part1(&input)?;
    println!("{result}");
    let result = part2(&input)?;
    println!("{result}");
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<i64> {
    let mut input = input;
    let input_data = parse_input_data(&mut input).map_err(|e| anyhow::anyhow!(e))?;
    Ok(input_data.values.iter().sum())
}

fn part2(input: &str) -> anyhow::Result<i64> {
    let mut input = input;
    let input_data = parse_input_data(&mut input).map_err(|e| anyhow::anyhow!(e))?;
    let mut current = 0;
    let mut seen: BTreeSet<i64> = BTreeSet::from([current]);

    for v in input_data.values.iter().cycle() {
        current += v;
        if !seen.insert(current) {
            return Ok(current);
        }
    }

    anyhow::bail!("no duplicate found")
}

#[derive(Debug)]
struct InputData {
    values: Vec<i64>,
}

fn parse_input_data(input: &mut &str) -> ModalResult<InputData> {
    separated(0.., parse_number, line_ending)
        .map(|values| InputData { values })
        .parse_next(input)
}

fn parse_number(input: &mut &str) -> ModalResult<i64> {
    (one_of(b"+-"), dec_uint)
        .map(|(c, n): (char, u64)| match c {
            '+' => n as i64,
            '-' => -(n as i64),
            _ => unreachable!(),
        })
        .parse_next(input)
}

fn read_file(path: impl AsRef<Path>) -> anyhow::Result<String> {
    let s = fs::read_to_string(path)?;
    Ok(s)
}
