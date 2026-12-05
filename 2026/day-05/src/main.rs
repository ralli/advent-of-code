use anyhow::anyhow;
use collections::BTreeSet;
//use itertools::Itertools;
use std::collections::VecDeque;
use std::fmt::Formatter;
//use std::iter::repeat_n;
use std::{collections, fmt};
use winnow::ascii::{digit1, multispace0, multispace1};
use winnow::combinator::{alt, delimited, eof, separated, separated_pair, terminated};
use winnow::{ModalResult, Parser};

fn main() -> anyhow::Result<()> {
    let input = std::fs::read_to_string("day-05.txt")?;

    let result = part1(&input)?;
    println!("{result}");

    let result = part2(&input)?;
    println!("{result}");

    Ok(())
}

// first approach: generate all possible sequences of button presses.
// filter out invalid sequences.
// sum the results
//
// fn part1(input: &str) -> anyhow::Result<i32> {
//     let mut input = input;
//     let ops =  terminated(parse_ops, (multispace0, eof))
//         .parse_next(&mut input)
//         .map_err(|e| anyhow!("{e}"))?;
//     let values: BTreeSet<i32> = BTreeSet::from_iter(
//         repeat_n(ops.as_slice().iter(), 3)
//             .multi_cartesian_product()
//             .filter_map(|c| apply_ops(&c).ok())
//             .filter_map(|s| s.parse::<i32>().ok()),
//     );
//     Ok(values.into_iter().sum())
// }

// second approach: BFS over all button presses.
// take the results if depth == 3
fn part1(input: &str) -> anyhow::Result<usize> {
    let mut input = input;
    let ops = terminated(parse_ops, (multispace0, eof))
        .parse_next(&mut input)
        .map_err(|e| anyhow!("{e}"))?;
    let mut results: BTreeSet<String> = BTreeSet::new();
    let mut q: VecDeque<(String, i32)> = VecDeque::from([("0".to_string(), 0)]);

    while let Some((current, depth)) = q.pop_front() {
        if depth == 3 {
            results.insert(current);
            continue;
        }
        for op in ops.iter() {
            if let Ok(next) = op.apply(&current) {
                q.push_back((next, depth + 1));
            }
        }
    }

    Ok(results.iter().filter_map(|s| s.parse::<usize>().ok()).sum())
}

// BFS over all button presses.
// keep all results of length <= 4
fn part2(input: &str) -> anyhow::Result<usize> {
    let mut input = input;
    let ops = terminated(parse_ops, (multispace0, eof))
        .parse_next(&mut input)
        .map_err(|e| anyhow!("{e}"))?;
    let mut results: BTreeSet<String> = BTreeSet::new();
    let mut q: VecDeque<String> = VecDeque::from(["0".to_string()]);

    while let Some(current) = q.pop_front() {
        for op in ops.iter() {
            if let Ok(next) = op.apply(&current) {
                if next.len() > 4 {
                    continue;
                }
                if results.contains(&next) {
                    continue;
                }
                results.insert(next.clone());
                q.push_back(next);
            }
        }
    }

    Ok(results.iter().filter_map(|s| s.parse::<usize>().ok()).sum())
}

// fn apply_ops(ops: &[&Op]) -> anyhow::Result<String> {
//     let mut result = "0".to_string();
//     for op in ops {
//         result = op.apply(&result)?;
//     }
//     Ok(result)
// }

#[derive(Debug, Clone, Copy)]
enum Op {
    Append(i32),
    Mul(i32),
    Div(i32),
    Replace(i32, i32),
    Oct,
    Backspace,
}

impl Op {
    fn apply(&self, input: &str) -> anyhow::Result<String> {
        match self {
            Self::Append(n) => {
                if input == "0" {
                    Ok(format!("{}", n))
                } else {
                    Ok(format!("{}{}", input, n))
                }
            }
            Self::Mul(n) => Ok(format!("{}", input.parse::<i32>().map(|value| value * n)?)),
            Self::Div(n) => {
                if *n == 0 {
                    return Err(anyhow!("Division by zero"));
                }
                Ok(format!("{}", input.parse::<i32>().map(|value| value / n)?))
            }
            Self::Replace(from, to) => {
                let from_char = char::from_digit(*from as u32, 10)
                    .ok_or_else(|| anyhow!("from: no digit {input}"))?;
                let to_char = char::from_digit(*to as u32, 10)
                    .ok_or_else(|| anyhow!("to: no digit {input}"))?;
                Ok(input
                    .chars()
                    .map(|c| if c == from_char { to_char } else { c })
                    .collect())
            }
            Self::Oct => Ok(input.parse::<i32>().map(|value| format!("{:o}", value))?),
            Self::Backspace => match input.char_indices().next_back() {
                Some((index, _)) => {
                    if index == 0 {
                        return Err(anyhow!("No characters to delete"));
                    }
                    Ok(input[..index].to_string())
                }
                None => Err(anyhow!("No characters to delete")),
            },
        }
    }
}

impl fmt::Display for Op {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Op::Append(n) => write!(f, "[{}]", n),
            Op::Mul(n) => write!(f, "[*{}]", n),
            Op::Div(n) => write!(f, "[/{}]", n),
            Op::Replace(from, to) => write!(f, "[{}->{}]", from, to),
            Op::Oct => write!(f, "[oct]"),
            Op::Backspace => write!(f, "[bksp]"),
        }
    }
}

fn parse_ops(input: &mut &str) -> ModalResult<Vec<Op>> {
    separated(1.., parse_op, multispace1).parse_next(input)
}

fn parse_op(input: &mut &str) -> ModalResult<Op> {
    alt((
        delimited("[", parse_num, "]").map(Op::Append),
        delimited("[*", parse_num, "]").map(Op::Mul),
        delimited("[/", parse_num, "]").map(Op::Div),
        delimited("[", separated_pair(parse_num, "->", parse_num), "]")
            .map(|(from, to)| Op::Replace(from, to)),
        "[oct]".value(Op::Oct),
        "[bksp]".value(Op::Backspace),
    ))
    .parse_next(input)
}

fn parse_num(input: &mut &str) -> ModalResult<i32> {
    digit1.parse_to::<i32>().parse_next(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#;

    #[test]
    fn test_op_apply() {
        assert_eq!("9", Op::Append(9).apply("0").unwrap())
    }

    #[test]
    fn test_part1() {
        let result = part1(INPUT).unwrap();
        assert_eq!(result, 4268);
    }

    #[test]
    fn test_part2() {
        let result = part2(INPUT).unwrap();
        assert_eq!(result, 35332647);
    }

    #[test]
    fn test_parse_ops() {
        let mut input = INPUT;
        let ops = parse_ops(&mut input).unwrap();
        println!("{:?}", ops);
    }
}
