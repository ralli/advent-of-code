use anyhow::anyhow;
use std::fs;
use std::path::Path;
use std::string::ParseError;
use winnow::ModalResult;
use winnow::Parser;
use winnow::ascii::line_ending;
use winnow::combinator::{separated, seq};
use winnow::error::ParserError;
use winnow::prelude::*;
use winnow::token::any;

fn main() -> anyhow::Result<()> {
    let input = read_file("day-07.txt")?;
    let result = part1(&input)?;
    println!("{result}");
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<String> {
    let nodes: Vec<char> = Vec::new();
    let mut input = input;
    let edges = parse_edges(&mut input).map_err(|e| anyhow!("{e}"))?;
    dbg!(&edges);
    Ok("".into())
}
fn parse_edges(input: &mut &str) -> ModalResult<Vec<(char, char)>> {
    separated(1.., parse_edge, line_ending).parse_next(input)
}

fn parse_edge(input: &mut &str) -> ModalResult<(char, char)> {
    // Step T must be finished before step R can begin.
    let edge: (char, char) = seq!((_: "Step ", parse_upper_alpha,  _: " must be finished before step ", parse_upper_alpha, _: " can begin.")).parse_next(input)?;
    Ok(edge)
}

fn parse_upper_alpha(input: &mut &str) -> ModalResult<char> {
    let c = any.parse_next(input)?;
    if !c.is_ascii_alphabetic() && c.is_uppercase() {
        return Err(ParserError::from_input(input));
    }
    Ok(c)
}
fn read_file(path: impl AsRef<Path>) -> anyhow::Result<String> {
    let s = fs::read_to_string(path)?;
    Ok(s)
}
