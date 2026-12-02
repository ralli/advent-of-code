use anyhow::anyhow;
use std::fs;
use std::path::Path;
use std::rc::Rc;
use winnow::ascii::{digit1, multispace1};
use winnow::combinator::separated;
use winnow::{ModalResult, Parser};

fn main() -> anyhow::Result<()> {
    let input = read_file("day-08.txt")?;
    let result = part1(&input)?;
    println!("{result}");
    let result = part2(&input)?;
    println!("{result}");
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<i32> {
    let mut input = input;
    let node = parse_node
        .parse_next(&mut input)
        .map_err(|e| anyhow!("{e}"))?;
    Ok(checksum(&node))
}

fn part2(input: &str) -> anyhow::Result<i32> {
    let mut input = input;
    let node = parse_node
        .parse_next(&mut input)
        .map_err(|e| anyhow!("{e}"))?;
    Ok(checksum2(&node))
}

#[derive(Debug)]
struct Node {
    children: Vec<Rc<Node>>,
    values: Vec<i32>,
}

fn checksum(node: &Rc<Node>) -> i32 {
    node.children.iter().map(checksum).sum::<i32>() + node.values.iter().sum::<i32>()
}

fn checksum2(node: &Rc<Node>) -> i32 {
    if node.children.is_empty() {
        return node.values.iter().sum();
    }
    let size = node.children.len();
    node.values
        .iter()
        .map(|i| *i as usize)
        .filter(|i| *i > 0 && *i <= size)
        .map(|i| i - 1)
        .map(|i| checksum2(&node.children[i]))
        .sum()
}

fn parse_node(input: &mut &str) -> ModalResult<Rc<Node>> {
    let num_children = parse_usize.parse_next(input)?;
    let _ = multispace1.parse_next(input)?;
    let num_values = parse_usize.parse_next(input)?;
    let _ = multispace1.parse_next(input)?;
    let children = separated(num_children, parse_node, multispace1).parse_next(input)?;
    if num_children > 0 {
        let _ = multispace1.parse_next(input)?;
    }
    let values = separated(num_values, parse_int, multispace1).parse_next(input)?;
    Ok(Rc::new(Node { children, values }))
}

fn parse_int(input: &mut &str) -> ModalResult<i32> {
    digit1.parse_to().parse_next(input)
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

    const INPUT: &str = r#"2 3 0 3 10 11 12 1 1 0 1 99 2 1 1 2"#;

    #[test]
    fn test_parse_node() -> anyhow::Result<()> {
        let node = part1("0 1 12")?;
        dbg!(&node);
        Ok(())
    }

    #[test]
    fn test_part1() -> anyhow::Result<()> {
        let result = part1(INPUT)?;
        assert_eq!(result, 138);
        Ok(())
    }

    #[test]
    fn test_part2() -> anyhow::Result<()> {
        let result = part2(INPUT)?;
        assert_eq!(result, 66);
        Ok(())
    }
}
