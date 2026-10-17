use anyhow::anyhow;
use std::cmp::min;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use winnow::ModalResult;
use winnow::Parser;
use winnow::ascii::{line_ending, multispace0};
use winnow::combinator::{eof, separated, seq, terminated};
use winnow::error::ParserError;
use winnow::token::any;

fn main() -> anyhow::Result<()> {
    let input = read_file("day-07.txt")?;
    let result = part1(&input)?;
    println!("{result}");
    let result = part2(&input)?;
    println!("{result}");
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<String> {
    let mut nodes: Vec<char> = Vec::new();
    let mut input = input;
    let edges = terminated(parse_edges, (multispace0, eof))
        .parse_next(&mut input)
        .map_err(|e| anyhow!("{e}"))?;
    let mut adj: BTreeMap<char, Vec<char>> =
        edges.iter().fold(BTreeMap::new(), |mut m, &(a, b)| {
            let e = m.entry(a).or_default();
            e.push(b);
            m
        });
    let mut pred: BTreeMap<char, usize> = edges.iter().fold(BTreeMap::new(), |mut m, &(a, b)| {
        m.entry(a).or_default();
        *(m.entry(b).or_default()) += 1;
        m
    });
    let mut q: BTreeSet<char> = BTreeSet::new();
    let next: Vec<char> = pred
        .iter()
        .filter(|&(e, n)| *n == 0)
        .map(|(e, _)| *e)
        .collect();
    for e in next.iter() {
        q.insert(*e);
    }
    while !q.is_empty() {
        let current = q.first().copied().unwrap();
        q.remove(&current);
        nodes.push(current);
        let adj_nodes = adj.entry(current).or_default();
        for node in adj_nodes.iter().copied() {
            let e = pred.entry(node).or_default();
            *e -= 1;
            if *e == 0 {
                q.insert(node);
                pred.remove(&node);
            }
        }
    }
    let result: String = nodes.into_iter().collect();
    Ok(result)
}

fn part2(input: &str) -> anyhow::Result<i32> {
    let mut input = input;
    let edges = terminated(parse_edges, (multispace0, eof))
        .parse_next(&mut input)
        .map_err(|e| anyhow!("{e}"))?;
    let mut adj: BTreeMap<char, Vec<char>> =
        edges.iter().fold(BTreeMap::new(), |mut m, &(a, b)| {
            let e = m.entry(a).or_default();
            e.push(b);
            m
        });
    let mut pred: BTreeMap<char, usize> = edges.iter().fold(BTreeMap::new(), |mut m, &(a, b)| {
        m.entry(a).or_default();
        *(m.entry(b).or_default()) += 1;
        m
    });
    let mut q: BTreeMap<char, i32> = BTreeMap::new();
    let next: Vec<char> = pred
        .iter()
        .filter(|&(e, n)| *n == 0)
        .map(|(e, _)| *e)
        .collect();
    for e in next.iter() {
        q.insert(*e, minutes_from_char(*e));
    }
    let mut minute = 0;
    while !q.is_empty() {
        let min_minutes = q.values().min().copied().unwrap_or_default();
        for n in q.values_mut() {
            *n -= min_minutes;
        }
        let finished: Vec<char> = q
            .iter()
            .filter(|&(c, n)| *n == 0)
            .map(|(c, _)| *c)
            .collect();
        minute += min_minutes;

        for &current in finished.iter() {
            q.remove(&current);

            let adj_nodes = adj.entry(current).or_default();
            for node in adj_nodes.iter().copied() {
                let e = pred.entry(node).or_default();
                *e -= 1;
                if *e == 0 {
                    q.insert(node, minutes_from_char(node));
                    pred.remove(&node);
                }
            }
        }
    }
    Ok(minute)
}

fn minutes_from_char(c: char) -> i32 {
    (c as u8 - b'A' + 60 + 1) as i32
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

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"Step C must be finished before step A can begin.
Step C must be finished before step F can begin.
Step A must be finished before step B can begin.
Step A must be finished before step D can begin.
Step B must be finished before step E can begin.
Step D must be finished before step E can begin.
Step F must be finished before step E can begin."#;

    #[test]
    fn test_part1() -> anyhow::Result<()> {
        let result = part1(INPUT)?;
        assert_eq!(result, "CABDFE");
        Ok(())
    }
}
