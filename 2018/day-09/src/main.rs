use anyhow::anyhow;
use std::collections::{BTreeMap, VecDeque};
use std::fs;
use std::path::Path;
use winnow::ascii::digit1;
use winnow::combinator::seq;
use winnow::{ModalResult, Parser};

fn main() -> anyhow::Result<()> {
    let input = read_file("day-09.txt")?;
    let result = part1(&input)?;
    println!("{result}");
    let result = part2(&input)?;
    println!("{result}");
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<usize> {
    let mut input = input;
    let params = parse_params(&mut input).map_err(|e| anyhow!("{e}"))?;
    let result = calculate_score(params.num_players, params.last_marble);
    Ok(result)
}

fn part2(input: &str) -> anyhow::Result<usize> {
    let mut input = input;
    let params = parse_params(&mut input).map_err(|e| anyhow!("{e}"))?;
    let result = calculate_score(params.num_players, params.last_marble * 100);
    Ok(result)
}

fn calculate_score(num_players: usize, last_marble: usize) -> usize {
    let mut q: VecDeque<usize> = VecDeque::from([0]);
    let mut scores: BTreeMap<usize, usize> = BTreeMap::new();
    for i in 1..=last_marble {
        if i % 23 == 0 {
            q.rotate_right(7);
            *(scores.entry(i % num_players).or_default()) += i + q.pop_back().unwrap_or_default();
            q.rotate_left(1);
        } else {
            q.rotate_left(1);
            q.push_back(i);
        }
    }
    scores.values().max().copied().unwrap_or_default()
}

#[derive(Debug)]
struct Params {
    num_players: usize,
    last_marble: usize,
}

fn parse_params(input: &mut &str) -> ModalResult<Params> {
    seq!(Params {
        num_players: parse_usize,
        _: " players; last marble is worth ",
        last_marble: parse_usize,
        _: " points"
    })
    .parse_next(input)
}

fn parse_usize(input: &mut &str) -> ModalResult<usize> {
    digit1.parse_to().parse_next(input)
}

fn read_file(path: impl AsRef<Path>) -> anyhow::Result<String> {
    let s = fs::read_to_string(path)?;
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deque() {
        let mut q = VecDeque::from_iter(0..10);
        println!("{q:?}");
        q.rotate_right(7);
        println!("{q:?}");
    }
    #[test]
    fn test_part1() -> anyhow::Result<()> {
        let input = "9 players; last marble is worth 25 points";
        let result = part1(input)?;
        assert_eq!(result, 32);
        Ok(())
    }

    #[test]
    fn test_part1_2() -> anyhow::Result<()> {
        let input = "13 players; last marble is worth 7999 points";
        let result = part1(input)?;
        assert_eq!(result, 146373);
        Ok(())
    }
}
