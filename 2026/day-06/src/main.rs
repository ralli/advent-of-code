use anyhow::{Context, anyhow};
use std::collections::{BTreeMap, BTreeSet};
use winnow::ascii::{digit1, line_ending};
use winnow::combinator::{separated, separated_pair};
use winnow::{ModalResult, Parser};

fn main() -> anyhow::Result<()> {
    let filename = "day-06.txt";
    let input = std::fs::read_to_string(filename).context(filename)?;
    let result = part1(&input)?;
    println!("{}", result);
    let (x, y) = part2(&input)?;
    println!("{x},{y}");
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<i32> {
    let mut input = input;
    let rows = parse_rows(&mut input).unwrap();
    let adj = build_adj(&rows);
    let corners = find_corners(&adj);
    let first_corner = corners
        .first()
        .copied()
        .ok_or_else(|| anyhow!("No corner found"))?;
    let grid = build_grid(&adj, first_corner, &corners)?;
    let width = grid.width();
    let height = grid.height();
    Ok(grid.get(height / 2, width / 2))
}

fn find_corners(adj: &BTreeMap<i32, BTreeSet<i32>>) -> BTreeSet<i32> {
    adj.iter()
        .filter(|(_n, neighbours)| neighbours.len() == 2)
        .map(|(n, _)| *n)
        .collect()
}

fn part2(input: &str) -> anyhow::Result<(usize, usize)> {
    let mut input = input;
    let rows = parse_rows(&mut input).unwrap();
    let adj = build_adj(&rows);
    let corners = find_corners(&adj);
    let first_corner = corners
        .first()
        .copied()
        .ok_or_else(|| anyhow!("No corner found"))?;
    let grid = build_grid(&adj, first_corner, &corners)?;
    let [(x1, y1), (x2, y2), (x3, y3), (x2026, y2026)] = [1, 2, 3, 2026]
        .map(|v| grid.find_coords(v).unwrap_or_default())
        .map(|(x, y)| (x as isize, y as isize));
    let swap = !(x2 < x1 && x1 < x3 || x3 < x1 && x1 < x2);
    let [(x1, y1), (x2, _y2), (_x3, y3), (x2026, y2026)] =
        [(x1, y1), (x2, y2), (x3, y3), (x2026, y2026)]
            .map(|(x, y)| if swap { (y, x) } else { (x, y) });
    let sign_x = if x2 < x1 { 1 } else { -1 };
    let sign_y = if y1 < y3 { 1 } else { -1 };
    let x = sign_x * (x2026 - x1) + 47;
    let y = sign_y * (y2026 - y1) + 30;
    Ok((x as usize, y as usize))
}

fn build_grid(
    adj: &BTreeMap<i32, BTreeSet<i32>>,
    first_corner: i32,
    corners: &BTreeSet<i32>,
) -> anyhow::Result<Grid> {
    let mut grid = Grid::new();
    let num_nodes = adj.len();
    let mut visited = BTreeSet::new();
    visited.insert(first_corner);

    grid.set(0, 0, first_corner);

    for col in 1.. {
        let previous = grid.get(0, col - 1);
        let next_nodes = adj.get(&previous).ok_or_else(|| anyhow!("invalid previous node {previous} at 0,{col}"))?;
        let next = next_nodes
            .iter()
            .find(|node| {
                if visited.contains(node) {
                    return false;
                }
                adj.get(node)
                    .map(|adj_nodes| adj_nodes.len() < 4)
                    .unwrap_or(false)
            })
            .copied()
            .ok_or_else(|| anyhow!("no next node at 0,{col}"))?;
        grid.set(0, col, next);
        visited.insert(next);
        if corners.contains(&next) {
            break;
        }
    }

    let width = grid.width();
    for row in 1.. {
        for col in 0..width {
            let above = grid.get(row - 1, col);
            let next_nodes = adj.get(&above).ok_or_else(|| anyhow!("invalid node{above} at {row},{col}"))?;
            let next = next_nodes
                .iter()
                .find(|node| !visited.contains(node))
                .copied()
                .ok_or_else(|| anyhow!("no next node found at {row},{col}"))?;
            grid.set(row, col, next);
            visited.insert(next);
        }
        if visited.len() == num_nodes {
            break;
        }
    }

    Ok(grid)
}

#[derive(Debug)]
struct Grid {
    cells: BTreeMap<(usize, usize), i32>,
}

impl Grid {
    fn new() -> Self {
        Self {
            cells: BTreeMap::new(),
        }
    }

    fn set(&mut self, x: usize, y: usize, value: i32) {
        self.cells.insert((x, y), value);
    }

    fn get(&self, x: usize, y: usize) -> i32 {
        self.cells.get(&(x, y)).copied().unwrap_or_default()
    }

    fn width(&self) -> usize {
        self.cells
            .keys()
            .map(|(_, c)| c)
            .max()
            .copied()
            .unwrap_or_default()
            + 1
    }

    fn height(&self) -> usize {
        self.cells
            .keys()
            .map(|(_, c)| c)
            .max()
            .copied()
            .unwrap_or_default()
            + 1
    }

    fn find_coords(&self, value: i32) -> Option<(usize, usize)> {
        self.cells
            .iter()
            .find(|(_, v)| **v == value)
            .map(|(&(x, y), _)| (x, y))
    }
}

fn build_adj(rows: &[(i32, Vec<i32>)]) -> BTreeMap<i32, BTreeSet<i32>> {
    let mut adj = BTreeMap::new();
    for (node, neighbors) in rows {
        adj.entry(*node)
            .or_insert_with(BTreeSet::new)
            .extend(neighbors.iter().copied());
        for neighbor in neighbors {
            adj.entry(*neighbor)
                .or_insert_with(BTreeSet::new)
                .insert(*node);
        }
    }
    adj
}

fn parse_rows(input: &mut &str) -> ModalResult<Vec<(i32, Vec<i32>)>> {
    separated(1.., parse_row, line_ending).parse_next(input)
}

fn parse_row(input: &mut &str) -> ModalResult<(i32, Vec<i32>)> {
    separated_pair(parse_node, '-', parse_nodes).parse_next(input)
}

fn parse_nodes(input: &mut &str) -> ModalResult<Vec<i32>> {
    separated(1.., parse_node, ',').parse_next(input)
}

fn parse_node(input: &mut &str) -> ModalResult<i32> {
    digit1.parse_to().parse_next(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#;

    #[test]
    fn test_part1() {
        let mut input = INPUT;
        let result = part1(&mut input).unwrap();
        assert_eq!(result, 6);
    }

    #[test]
    fn test_parse_rows() {
        let mut input = INPUT;
        let rows = parse_rows(&mut input).unwrap();
        println!("{:?}", rows);
        let adj = build_adj(&rows);
        println!("{:?}", adj);
    }
}
