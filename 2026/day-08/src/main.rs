use winnow::ascii::{alpha1, digit1, line_ending, multispace0};
use winnow::binary::be_u32;
use winnow::combinator::seq;
use winnow::prelude::*;

fn main() -> anyhow::Result<()> {
    let filename = "day-08.txt";
    let input = std::fs::read_to_string(filename)?;
    let result = part1(&input)?;
    println!("{result}");
    let result = part2(&input)?;
    println!("{result}");
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<String> {
    let mut input = input;
    let input_data = parse_input_data(&mut input)
        .map_err(|e| anyhow::anyhow!("Failed to parse input data: {e}"))?;
    let seed = input_data.seed.as_bytes();
    Ok(decode_password(
        seed,
        input_data.password_start,
        input_data.password_length,
    ))
}

fn part2(input: &str) -> anyhow::Result<String> {
    let mut input = input;
    let input_data = parse_input_data(&mut input)
        .map_err(|e| anyhow::anyhow!("Failed to parse input data: {e}"))?;
    let seed = input_data.seed.as_bytes();
    Ok(decode_password(
        seed,
        input_data.password_start + 100000000000000,
        input_data.password_length,
    ))
}

/// Find the substring between start and start+len in the password
/// from the example on https://adventofcode.com/2026/day/8
/// segment 1: "a"
/// sement 2: "cb"
/// the length of all segments s sum_i=0,n(i) = n(n+1)/2
///

fn decode_password(seed: &[u8], start: usize, len: usize) -> String {
    let mut result = String::new();
    for i in start..start + len {
        result.push(find_letter_at(seed, i - 1) as char);
    }
    result
}

fn find_letter_at(seed: &[u8], i: usize) -> u8 {
    if i < seed.len() {
        return seed[i];
    }

    let mut i = i;

    i -= seed.len(); // i == 7 - 5 = 2

    // triangular root (largest i such that i(i+1)/2 <= i)
    // start of current segment
    let root = ((8 * i + 1).isqrt() - 1) / 2;

    // triangular number (i*(i+1)/2) = 1+2+...+i
    // end of current segment
    let start = root * (root + 1) / 2;

    // the letter at position `i` is the same letter as the letter
    // at position `2 * root - (i - start)`
    // (determined by experiment :-))
    find_letter_at(seed, 2 * root - (i - start))
}

#[derive(Debug, Clone)]
struct InputData {
    seed: String,
    password_start: usize,
    password_length: usize,
}

fn parse_input_data(input: &mut &str) -> ModalResult<InputData> {
    let result = seq!(InputData {
        _: "Seed: ",
        seed: parse_string,
        _:  (line_ending, "Password start: "),
        password_start: parse_usize,
        _: (line_ending, "Password length: "),
        password_length: parse_usize
    })
    .parse_next(input)?;

    Ok(result)
}

fn parse_string(input: &mut &str) -> ModalResult<String> {
    alpha1.map(|s: &str| s.to_string()).parse_next(input)
}

fn parse_usize(input: &mut &str) -> ModalResult<usize> {
    digit1.parse_to::<usize>().parse_next(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_parse_input_data() {
        let mut input = INPUT;
        let result = parse_input_data(&mut input);
        assert!(result.is_ok());
        let input_data = result.unwrap();
        assert_eq!(input_data.seed, "abcde");
        assert_eq!(input_data.password_start, 60);
        assert_eq!(input_data.password_length, 8);
    }

    #[test]
    fn test_part1() {
        let res = part1(INPUT).unwrap();
        assert_eq!(res, "dceacbed");
    }

    #[test]
    fn test_part2() {
        let res = part2(INPUT).unwrap();
        assert_eq!(res, "edebcaac");
    }

    #[test]
    fn test_bla() {
        let mut s = "abcde";

        for i in 0..=8 {
            let n = i * (i + 1) / 2;
            let mut res = s.to_string();
            for j in 5..n {
                res.push(find_letter_at(s.as_bytes(), j) as char);
            }
            println!("{:2}: {}", i, res);
        }
    }
}
