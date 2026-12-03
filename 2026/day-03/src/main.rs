fn main() -> anyhow::Result<()> {
    let input = std::fs::read_to_string("day-03.txt")?;
    let result = part1(&input)?;
    println!("{result}");
    let result = part2(&input)?;
    println!("{result}");
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<usize> {
    let mut result = 0;
    let grid = parse_grid(input)?;
    let width = grid.first().map(|row| row.len()).unwrap_or_default();
    let height = grid.len();

    for row in 0..height {
        for col in 0..width {
            if grid[row][col] == '#' {
                let mut distance = 1;
                while row + distance < height && col + distance < width {
                    if grid[row][col + distance] == '#'
                        && grid[row + distance][col + distance] == '#'
                        && grid[row + distance][col] == '#'
                    {
                        result += 1;
                    }
                    distance += 1;
                }
            }
        }
    }
    Ok(result)
}

fn part2(input: &str) -> anyhow::Result<usize> {
    let mut result = 0;
    let grid = parse_grid(input)?;
    let width = grid.first().map(|row| row.len()).unwrap_or_default();
    let height = grid.len();
    let grid_size = width;
    assert_eq!(width, height);
    for square_size in 1..=grid_size {
        for row in 0..grid_size - square_size {
            for col in 0..grid_size - square_size {
                for offset in 0..square_size {
                    if grid[row][col + offset] == '#'
                        && grid[row + square_size - offset][col] == '#'
                        && grid[row + offset][col + square_size] == '#'
                        && grid[row + square_size][col + square_size - offset] == '#'
                    {
                        result += 1;
                    }
                }
            }
        }
    }

    Ok(result)
}

fn parse_grid(input: &str) -> anyhow::Result<Vec<Vec<char>>> {
    let mut res = Vec::new();
    for line in input.lines() {
        let l: Vec<char> = line.chars().filter(|&c| c == '.' || c == '#').collect();
        if !l.is_empty() {
            res.push(l);
        }
    }
    Ok(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = r#"#..#
.##.
.##.
#..#"#;
        let result = part1(input).unwrap();
        assert_eq!(result, 2);
    }

    #[test]
    fn test_part2() {
        let input = r#"#.###
.##.#
##.##
.#.#.
.##.#"#;
        let result = part2(input).unwrap();
        assert_eq!(result, 5);
    }

    #[test]
    fn test_parse_grid() {
        let input = "...\n###\n...";
        let expected = vec![
            vec!['.', '.', '.'],
            vec!['#', '#', '#'],
            vec!['.', '.', '.'],
        ];
        let result = parse_grid(input).unwrap();
        assert_eq!(result, expected);
    }
}
