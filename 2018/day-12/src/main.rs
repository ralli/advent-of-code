use anyhow::anyhow;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use winnow::ascii::{line_ending, multispace0};
use winnow::combinator::{alt, eof, repeat, separated, seq, terminated};
use winnow::{ModalResult, Parser};

// adapted from a solution I found here:
// https://www.reddit.com/r/adventofcode/comments/a5eztl/2018_day_12_solutions/

fn main() -> anyhow::Result<()> {
    let input = read_file("day-12.txt")?;
    let result = part1(&input)?;
    println!("{result}");
    let result = part2(&input)?;
    println!("{result}");
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<i64> {
    let mut input = input;
    let data = terminated(parse_data, (multispace0, eof))
        .parse_next(&mut input)
        .map_err(|e| anyhow!("{e}"))?;
    let mut cur: BTreeSet<i64> = create_cur(&data);
    let recipe: BTreeSet<String> = create_recipe(data);
    viz(&cur);
    for _ in 0..20 {
        cur = nextg(&cur, &recipe);
        viz(&cur);
    }
    let result = cur.into_iter().sum();
    // dbg!(&input, &data);
    Ok(result)
}

fn part2(input: &str) -> anyhow::Result<i64> {
    let mut input = input;
    let data = terminated(parse_data, (multispace0, eof))
        .parse_next(&mut input)
        .map_err(|e| anyhow!("{e}"))?;
    let mut cur: BTreeSet<i64> = create_cur(&data);
    let recipe: BTreeSet<String> = create_recipe(data);
    let mut ls = 0;
    let mut delta = 0;
    let n = 2000;
    // the number of plants grows by a
    // constant in each round after a number of rounds
    //
    for _ in 0..n {
        cur = nextg(&cur, &recipe);
        let s: i64 = cur.iter().sum();
        delta = s - ls;
        // println!("{} {} {}", i, s, delta);
        ls = s;
    }
    let mut result = cur.into_iter().sum();
    result += (50_000_000_000 - 2000) * delta;
    // dbg!(&input, &data);
    Ok(result)
}

fn viz(cur: &BTreeSet<i64>) {
    for i in -5..120 {
        let c = if cur.contains(&i) { '#' } else { '.' };
        print!("{c}");
    }
    println!();
}

fn nextg(cur: &BTreeSet<i64>, recipe: &BTreeSet<String>) -> BTreeSet<i64> {
    let start = cur.iter().min().copied().unwrap_or_default();
    let end = cur.iter().max().copied().unwrap_or_default();
    let mut x: BTreeSet<i64> = BTreeSet::new();
    for i in start - 3..end + 4 {
        let pat: String = (-2..=2)
            .map(|k| i + k)
            .map(|k| if cur.contains(&k) { '#' } else { '.' })
            .collect();
        if recipe.contains(&pat) {
            x.insert(i);
        }
    }
    x
}

fn create_recipe(data: Data) -> BTreeSet<String> {
    BTreeSet::from_iter(
        data.rules
            .iter()
            .filter(|rule| rule.result == '#')
            .map(|rule| rule.state.to_string()),
    )
}

fn create_cur(data: &Data) -> BTreeSet<i64> {
    data.initial_state
        .chars()
        .enumerate()
        .filter(|(_, c)| *c == '#')
        .map(|(i, _)| i as i64)
        .collect()
}

#[derive(Debug)]
struct Data {
    initial_state: String,
    rules: Vec<Rule>,
}

#[derive(Debug, PartialOrd, Ord, PartialEq, Eq)]
struct Rule {
    state: String,
    result: char,
}

fn parse_data(input: &mut &str) -> ModalResult<Data> {
    seq!(Data {
        _: "initial state: ",
        initial_state: repeat(1.., alt(('.', '#'))),
        _: (line_ending, line_ending),
        rules: parse_rules,
    })
    .parse_next(input)
}

fn parse_rules(input: &mut &str) -> ModalResult<Vec<Rule>> {
    separated(1.., parse_rule, line_ending).parse_next(input)
}

fn parse_rule(input: &mut &str) -> ModalResult<Rule> {
    seq!(Rule {
        state: repeat(5, alt(('#', '.'))),
        _: " => ",
        result: alt(('#', '.'))
    })
    .parse_next(input)
}

fn read_file(path: impl AsRef<Path>) -> anyhow::Result<String> {
    let s = fs::read_to_string(path)?;
    Ok(s)
}

#[cfg(test)]
mod test {
    use super::*;
    use std::ops::Bound::Included;

    const INPUT: &str = r#"initial state: #..#.#..##......###...###

...## => #
..#.. => #
.#... => #
.#.#. => #
.#.## => #
.##.. => #
.#### => #
#.#.# => #
#.### => #
##.#. => #
##.## => #
###.. => #
###.# => #
####. => #"#;

    #[test]
    fn test_part1() -> anyhow::Result<()> {
        let result = part1(&INPUT)?;
        println!("{result}");
        Ok(())
    }
}
