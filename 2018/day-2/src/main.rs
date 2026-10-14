use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    let input = read_file("day-2.txt")?;
    let result = part1(&input)?;
    println!("{result}");
    let result = part2(&input)?;
    println!("{result}");
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<u64> {
    let mut twos = 0u64;
    let mut threes = 0u64;

    for line in input.lines() {
        let freq: BTreeMap<char, u64> = line.chars().fold(BTreeMap::new(), |mut acc, c| {
            *acc.entry(c).or_default() += 1;
            acc
        });
        if freq.values().any(|&v| v == 2) {
            twos += 1;
        }
        if freq.values().any(|&v| v == 3) {
            threes += 1;
        }
    }

    Ok(twos * threes)
}

fn part2(input: &str) -> anyhow::Result<String> {
    let lines: Vec<&str> = input.lines().collect();

    for (i, first_line) in lines.iter().enumerate() {
        for (j, second_line) in lines.iter().enumerate().skip(i + 1) {
            let diff_count = first_line
                .chars()
                .zip(second_line.chars())
                .filter(|(a, b)| a != b)
                .count();
            if diff_count == 1 {
                let common_chars: String = first_line
                    .chars()
                    .zip(second_line.chars())
                    .filter(|(a, b)| a == b)
                    .map(|(a, _)| a)
                    .collect();
                return Ok(common_chars);
            }
        }
    }

    Ok("".into())
}

fn read_file(path: impl AsRef<Path>) -> anyhow::Result<String> {
    let s = fs::read_to_string(path)?;
    Ok(s)
}
