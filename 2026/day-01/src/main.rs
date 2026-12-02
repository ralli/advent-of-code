use anyhow::anyhow;
use std::collections::BTreeMap;
use winnow::{
    ascii::{digit1, multispace1},
    combinator::separated,
    prelude::*,
};

fn main() -> anyhow::Result<()> {
    let input = std::fs::read_to_string("day-01.txt")?;
    let result = part1(&input)?;
    println!("{result}");
    let result = part2(&input)?;
    println!("{result}");
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<i64> {
    let mut input = input;
    let values = parse_input
        .parse_next(&mut input)
        .map_err(|e| anyhow!("{e}"))?;
    let hist: BTreeMap<i64, i64> = values.into_iter().fold(BTreeMap::new(), |mut m, n| {
        let e = m.entry(n).or_default();
        *e += 1;
        m
    });
    let mut ranked: Vec<(i64, i64)> = hist.into_iter().map(|(a, b)| (b, a)).collect();
    ranked.sort_by(|(a, _), (b, _)| b.cmp(a));
    Ok(ranked.into_iter().take(3).map(|(a, b)| b).product())
}

fn part2(input: &str) -> anyhow::Result<i64> {
    let mut input = input;
    let values = parse_input
        .parse_next(&mut input)
        .map_err(|e| anyhow!("{e}"))?;
    let hist: BTreeMap<i64, i64> = values.into_iter().fold(BTreeMap::new(), |mut m, n| {
        let e = m.entry(n).or_default();
        *e += 1;
        m
    });
    let mut ranked: Vec<(i64, i64)> = hist.into_iter().map(|(a, b)| (b, a)).collect();
    ranked.sort_by(|(a, _), (b, _)| b.cmp(a));
    Ok(ranked.into_iter().rev().take(3).map(|(a, b)| b).product())
}

fn parse_input(input: &mut &str) -> ModalResult<Vec<i64>> {
    separated(1.., parse_num, multispace1).parse_next(input)
}

fn parse_num(input: &mut &str) -> ModalResult<i64> {
    digit1.parse_to().parse_next(input)
}
