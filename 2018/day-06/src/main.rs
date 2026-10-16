use anyhow::anyhow;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use winnow::ModalResult;
use winnow::ascii::{digit1, line_ending, multispace0, multispace1};
use winnow::combinator::{eof, separated, seq, terminated};
use winnow::prelude::*;

fn main() -> anyhow::Result<()> {
    let input = read_file("day-06.txt")?;
    let result = part1(&input)?;
    println!("{result}");
    let result = part2(&input, 10_000)?;
    println!("{result}");
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<i32> {
    let mut input = input;
    let points = terminated(parse_points, (multispace0, eof))
        .parse_next(&mut input)
        .map_err(|e| anyhow!("{e}"))?;
    let max_x = points.iter().map(|(x, _y)| *x).max().unwrap_or_default();
    let max_y = points.iter().map(|(_x, y)| *y).max().unwrap_or_default();
    let grid = build_grid(&points, max_x, max_y);
    let edges = build_edges(&grid, max_x, max_y);
    let result = most_common(&grid, &edges).ok_or_else(|| anyhow!("no most common node found"))?;
    Ok(result)
}

fn part2(input: &str, max_distance: i32) -> anyhow::Result<i32> {
    let mut input = input;
    let points = terminated(parse_points, (multispace0, eof))
        .parse_next(&mut input)
        .map_err(|e| anyhow!("{e}"))?;
    let max_x = points.iter().map(|(x, _y)| *x).max().unwrap_or_default();
    let max_y = points.iter().map(|(_x, y)| *y).max().unwrap_or_default();
    let mut sum = 0;

    for px in 0..max_x {
        for py in 0..max_y {
            let current_sum: i32 = points
                .iter()
                .map(|&(x, y)| (px - x).abs() + (py - y).abs())
                .sum();
            if current_sum < max_distance {
                sum += 1;
            }
        }
    }
    Ok(sum)
}

fn most_common(grid: &BTreeMap<(i32, i32), i32>, edges: &BTreeSet<i32>) -> Option<i32> {
    let hist: BTreeMap<i32, i32> =
        grid.values()
            .filter(|n| !edges.contains(n))
            .fold(BTreeMap::new(), |mut m, n| {
                *(m.entry(*n).or_default()) += 1;
                m
            });
    hist.iter()
        .max_by(|(_, a), (_, b)| a.cmp(b))
        .map(|(_, b)| *b)
}

fn build_edges(grid: &BTreeMap<(i32, i32), i32>, max_x: i32, max_y: i32) -> BTreeSet<i32> {
    let mut edges = BTreeSet::new();

    for x in 0..=max_x {
        edges.insert(grid.get(&(x, 0)).copied().unwrap_or_default());
        edges.insert(grid.get(&(x, max_y)).copied().unwrap_or_default());
    }

    for y in 0..=max_y {
        edges.insert(grid.get(&(0, y)).copied().unwrap_or_default());
        edges.insert(grid.get(&(max_x, y)).copied().unwrap_or_default());
    }

    edges
}

fn build_grid(points: &[(i32, i32)], max_x: i32, max_y: i32) -> BTreeMap<(i32, i32), i32> {
    let mut grid = BTreeMap::new();

    for px in 0..=max_x {
        for py in 0..=max_y {
            let m = points
                .iter()
                .map(|(x, y)| (px - x).abs() + (py - y).abs())
                .min()
                .unwrap_or_default();
            for (n, (x, y)) in points.iter().enumerate() {
                if (px - x).abs() + (py - y).abs() == m {
                    match grid.entry((px, py)) {
                        std::collections::btree_map::Entry::Occupied(mut e) => {
                            e.insert(-1);
                            break;
                        }
                        std::collections::btree_map::Entry::Vacant(e) => {
                            e.insert(n as i32);
                        }
                    }
                }
            }
        }
    }
    grid
}

fn parse_points(input: &mut &str) -> ModalResult<Vec<(i32, i32)>> {
    separated(1.., parse_point, line_ending).parse_next(input)
}

fn parse_point(input: &mut &str) -> ModalResult<(i32, i32)> {
    seq!((parse_int, _: ',', _: multispace1, parse_int)).parse_next(input)
}

fn parse_int(input: &mut &str) -> ModalResult<i32> {
    digit1.parse_to().parse_next(input)
}

fn read_file(path: impl AsRef<Path>) -> anyhow::Result<String> {
    let s = fs::read_to_string(path)?;
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"1, 1
1, 6
8, 3
3, 4
5, 5
8, 9"#;

    #[test]
    fn test_part1() -> anyhow::Result<()> {
        let result = part1(INPUT)?;
        assert_eq!(17, result);
        Ok(())
    }

    #[test]
    fn test_part2() -> anyhow::Result<()> {
        let result = part2(INPUT, 32)?;
        assert_eq!(16, result);
        Ok(())
    }
}
