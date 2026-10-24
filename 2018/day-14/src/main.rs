use anyhow::anyhow;
#[cfg(feature = "dbg")]
use std::fmt;
use std::fs;
use std::path::Path;
use winnow::ascii::digit1;
use winnow::prelude::*;

fn main() -> anyhow::Result<()> {
    let input = read_file("day-14.txt")?;
    let result = part1(&input)?;
    println!("{result}");
    let result = part2(&input)?;
    println!("{result}");
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<String> {
    let mut input = input;
    let num_recipes = parse_int(&mut input).map_err(|e| anyhow!("{e}"))?;
    let mut scores: Vec<u8> = vec![3, 7];
    let mut first: usize = 0;
    let mut second: usize = 1;

    // print_scores(&scores, first, second);
    while scores.len() < (num_recipes + 10) as usize {
        let sum = scores[first] + scores[second];
        if sum >= 10 {
            scores.push(sum / 10);
            scores.push(sum % 10);
        } else {
            scores.push(sum);
        }
        let size = scores.len();
        first = (first + 1 + (scores[first] as usize)) % size;
        second = (second + 1 + (scores[second] as usize)) % size;
        // print_scores(&scores, first, second);
    }

    let s: String = scores
        .iter()
        .skip(num_recipes as usize)
        .take(10)
        .map(|s| char::from_digit((*s) as u32, 10).unwrap())
        .collect();

    Ok(s)
}

fn digits_of(n: i64) -> Vec<u8> {
    let mut n = n;
    let mut arr = Vec::with_capacity(6);
    while n > 0 {
        arr.push((n % 10) as u8);
        n /= 10;
    }
    arr.into_iter().rev().collect()
}

fn ends_with(arr: &[u8], want: &[u8]) -> bool {
    if want.len() > arr.len() {
        return false;
    }
    arr[arr.len() - want.len()..]
        .iter()
        .zip(want.iter())
        .all(|(a, b)| *a == *b)
}

fn part2(input: &str) -> anyhow::Result<usize> {
    let mut input = input;
    let num_recipes = parse_int(&mut input).map_err(|e| anyhow!("{e}"))?;
    let mut scores: Vec<u8> = vec![3, 7];
    let mut first: usize = 0;
    let mut second: usize = 1;
    let want = digits_of(num_recipes);

    for _ in 0..1_000_000_000 {
        let sum = scores[first] + scores[second];
        if sum >= 10 {
            scores.push(sum / 10);
            if ends_with(&scores, &want) {
                return Ok(scores.len() - want.len());
            }
            scores.push(sum % 10);
            if ends_with(&scores, &want) {
                return Ok(scores.len() - want.len());
            }
        } else {
            scores.push(sum);
            if ends_with(&scores, &want) {
                return Ok(scores.len() - want.len());
            }
        }
        let size = scores.len();
        first = (first + 1 + (scores[first] as usize)) % size;
        second = (second + 1 + (scores[second] as usize)) % size;
        #[cfg(feature = "dbg")]
        println!("{} {}", PrintArr(&scores), PrintArr(&want));
    }

    Err(anyhow!("no solution found"))
}

#[cfg(feature = "dbg")]
struct PrintArr<'a>(&'a [u8]);

#[cfg(feature = "dbg")]
impl<'a> fmt::Display for PrintArr<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[")?;
        for (i, v) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, ",")?;
            }
            write!(f, "{v}")?;
        }
        write!(f, "]")
    }
}

#[cfg(feature = "dbg")]
fn print_scores(scores: &[u8], first: usize, second: usize) {
    for (i, score) in scores.iter().enumerate() {
        if i > 0 {
            print!(" ");
        }
        if i == first {
            print!("({score})");
        } else if i == second {
            print!("[{score}]");
        } else {
            print!(" {score} ");
        }
    }
    println!();
}

fn parse_int(input: &mut &str) -> ModalResult<i64> {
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
    fn test_ends_with() {
        let arr = [0, 0, 0, 1, 2, 3];
        let want = [3];
        assert!(ends_with(&arr, &want));
    }
}
