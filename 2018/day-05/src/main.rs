use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    let input = read_file("day-05.txt")?;
    let input = input.trim();
    let result = part1(input)?;
    println!("{result}");
    let result = part2(input)?;
    println!("{result}");
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<usize> {
    Ok(size_after_reaction(input))
}

fn part2(input: &str) -> anyhow::Result<usize> {
    let chars: BTreeSet<char> = BTreeSet::from_iter(input.chars().map(|c| c.to_ascii_lowercase()));
    let n = chars
        .into_iter()
        .map(|c| {
            input
                .chars()
                .filter(|a| !c.eq_ignore_ascii_case(a))
                .collect::<String>()
        })
        .map(|s| size_after_reaction(&s))
        .min()
        .unwrap_or_default();
    Ok(n)
}

fn size_after_reaction(input: &str) -> usize {
    let mut stack = Vec::with_capacity(input.len());
    for c in input.chars() {
        if let Some(next) = stack.last()
            && c != *next
            && c.eq_ignore_ascii_case(next)
        {
            stack.pop();
        } else {
            stack.push(c);
        }
    }
    stack.len()
}

fn read_file(path: impl AsRef<Path>) -> anyhow::Result<String> {
    let s = fs::read_to_string(path)?;
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() -> anyhow::Result<()> {
        let input = "dabAcCaCBAcCcaDA";
        let result = part1(input)?;
        assert_eq!(result, 10);
        Ok(())
    }


    #[test]
    fn test_part2() -> anyhow::Result<()> {
        let input = "dabAcCaCBAcCcaDA";
        let result = part2(input)?;
        assert_eq!(result, 4);
        Ok(())
    }
}
