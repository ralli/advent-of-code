use anyhow::{Context, anyhow};
use winnow::ascii::multispace0;
use winnow::combinator::eof;
use winnow::{
    ascii::{digit1, line_ending, multispace1},
    combinator::{alt, opt, preceded, separated, terminated},
    prelude::*,
};

fn main() -> anyhow::Result<()> {
    let filename = "day-11.txt";
    let input = std::fs::read_to_string(filename).context(filename)?;
    let result = part1(&input)?;
    println!("{result}");
    let result = part2(&input)?;
    println!("{result}");
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<i64> {
    let mut input = input;
    let instructions = terminated(parse_instructions, (multispace0, eof))
        .parse_next(&mut input)
        .map_err(|e| anyhow!("{e}"))?;
    // println!("{inst:#?}");
    let mut acc = 2026;
    for inst in instructions.iter() {
        if let Some(cond) = inst.cond
            && !cond.matches(acc)
        {
            continue;
        }
        acc = inst.op.evaluate(acc);
    }
    Ok(acc)
}

fn part2(input: &str) -> anyhow::Result<i64> {
    let mut input = input;
    let instructions = terminated(parse_instructions, (multispace0, eof))
        .parse_next(&mut input)
        .map_err(|e| anyhow!("{e}"))?;
    let mut ranges: Vec<(i64, i64)> = vec![(2026, 2027)];

    for inst in instructions.iter().rev() {
        ranges = evaluate_ranges(&ranges, inst);
        ranges.sort_unstable();
        // start2 is the element with the higher index, which will eventually be removed
        ranges.dedup_by(|(start2, end2), (start1, end1)| {
            if start2 <= end1 {
                *end1 = *end1.max(end2);
                true
            } else {
                false
            }
        });
    }

    Ok(ranges.into_iter().map(|(start, end)| end - start).sum())
}

fn evaluate_ranges(ranges: &[(i64, i64)], inst: &Instruction) -> Vec<(i64, i64)> {
    match inst.cond {
        None => ranges.iter().map(|range| inst.op.revert(range)).collect(),
        Some(cond) => {
            let mut results = Vec::new();
            for range in ranges.iter() {
                let (rev_start, rev_end) = cond.reverse_range_from(range);
                if rev_start < rev_end {
                    results.push((rev_start, rev_end));
                }
                let reverted = inst.op.revert(&range);
                let (start, end) = cond.range_from(&reverted);
                if start < end {
                    results.push((start, end));
                }
            }
            results
        }
    }
}

#[derive(Debug, Copy, Clone)]
struct Instruction {
    op: Op,
    cond: Option<Cond>,
}

#[derive(Debug, Copy, Clone)]
enum Cond {
    Lt(i64),
    Gt(i64),
}

impl Cond {
    fn matches(&self, acc: i64) -> bool {
        match self {
            Cond::Lt(n) => acc < *n,
            Cond::Gt(n) => acc > *n,
        }
    }

    fn range_from(&self, range: &(i64, i64)) -> (i64, i64) {
        let (start, end) = *range;
        match self {
            Self::Lt(x) => (start, end.min(*x)),
            Self::Gt(x) => (start.max(x + 1), end),
        }
    }

    fn reverse_range_from(&self, range: &(i64, i64)) -> (i64, i64) {
        let (start, end) = *range;
        match self {
            Self::Lt(x) => (start.max(*x), end),
            Self::Gt(x) => (start, end.min(x + 1)),
        }
    }
}

#[derive(Debug, Copy, Clone)]
enum Op {
    AccPlus(i64),
    MinusAcc(i64),
}

impl Op {
    fn evaluate(&self, acc: i64) -> i64 {
        match self {
            Op::AccPlus(n) => acc + *n,
            Op::MinusAcc(n) => *n - acc,
        }
    }

    fn revert(&self, range: &(i64, i64)) -> (i64, i64) {
        let (start, end) = *range;
        match self {
            // acc' = acc + x => acc = acc' - x
            Self::AccPlus(x) => (start - *x, end - x),
            // acc' = x - acc => acc = x - acc'.
            // `x-end+1` and `x-start+1` are a bit tricky.
            // the interval is reversed and half open (it includes the start and excludes the end)
            // `x = 10`, `[2, 5)` contains `2, 3, 4`; reversing gives `8, 7, 6`, or `[6, 9)`.
            Self::MinusAcc(x) => (*x - end + 1, *x - start + 1),
        }
    }
}

fn parse_instructions(input: &mut &str) -> ModalResult<Vec<Instruction>> {
    separated(1.., parse_instruction, line_ending).parse_next(input)
}

fn parse_instruction(input: &mut &str) -> ModalResult<Instruction> {
    preceded("acc = ", (parse_op, opt(preceded(multispace1, parse_cond))))
        .map(|(op, cond)| Instruction { op, cond })
        .parse_next(input)
}

fn parse_cond(input: &mut &str) -> ModalResult<Cond> {
    preceded(
        ("if", multispace1, "acc", multispace1),
        (alt((parse_lt, parse_gt))),
    )
    .parse_next(input)
}

fn parse_gt(input: &mut &str) -> ModalResult<Cond> {
    preceded(('>', multispace1), parse_number)
        .map(Cond::Gt)
        .parse_next(input)
}

fn parse_lt(input: &mut &str) -> ModalResult<Cond> {
    preceded(('<', multispace1), parse_number)
        .map(Cond::Lt)
        .parse_next(input)
}

fn parse_op(input: &mut &str) -> ModalResult<Op> {
    alt((parse_acc_plus, parse_minus_acc)).parse_next(input)
}

fn parse_minus_acc(input: &mut &str) -> ModalResult<Op> {
    terminated(parse_number, (multispace1, '-', multispace1, "acc"))
        .map(|value| Op::MinusAcc(value))
        .parse_next(input)
}

fn parse_acc_plus(input: &mut &str) -> ModalResult<Op> {
    preceded(("acc", multispace1, '+', multispace1), parse_number)
        .map(|value| Op::AccPlus(value))
        .parse_next(input)
}

fn parse_number(input: &mut &str) -> ModalResult<i64> {
    (opt('-'), digit1)
        .take()
        .parse_to::<i64>()
        .parse_next(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359"#;

    #[test]
    fn test_part1() {
        let result = part1(INPUT).unwrap();
        assert_eq!(result, 3545);
    }

    #[test]
    fn test_parse_instructions() {
        let mut input = INPUT;
        let inst = parse_instructions(&mut input);
        println!("{inst:#?}");
    }
}
