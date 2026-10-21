use anyhow::anyhow;
use std::fs;
use std::path::Path;
use winnow::ascii::{digit1, multispace0};
use winnow::combinator::{eof, opt, terminated};
use winnow::{ModalResult, Parser};

fn main() -> anyhow::Result<()> {
    let input = read_file("day-11.txt")?;
    let mut is = input.as_str();
    let grid_serial = terminated(parse_int, (multispace0, eof))
        .parse_next(&mut is)
        .map_err(|e| anyhow!("{e}"))?;
    let (x, y) = part1(grid_serial)?;
    println!("{x},{y}");
    let (x, y, size) = part2(grid_serial)?;
    println!("{x},{y},{size}");
    Ok(())
}

fn power_level(x: i32, y: i32, grid_serial_number: i32) -> i32 {
    let rack_id = x + 10;
    let mut power_level = rack_id * y;
    power_level += grid_serial_number;
    power_level *= rack_id;
    let digit = power_level / 100 % 10;
    digit - 5
}

fn part1(grid_serial: i32) -> anyhow::Result<(usize, usize)> {
    let mut sum = [[0; 301]; 301];

    // see: https://en.wikipedia.org/wiki/Summed-area_table
    for y in 1..=300usize {
        for x in 1..=300usize {
            let p = power_level(x as i32, y as i32, grid_serial);
            sum[y][x] = p + sum[y - 1][x] + sum[y][x - 1] - sum[y - 1][x - 1];
        }
    }

    let mut mx = 0;
    let mut my = 0;
    let mut max_power = i32::MIN;
    let size = 3;
    
    for y in size..300usize {
        for x in size..300usize {
            let power = sum[y][x] - sum[y - size][x] - sum[y][x - size] + sum[y - size][x - size];
            if power > max_power {
                max_power = power;
                mx = x;
                my = y;
            }
        }
    }

    Ok((mx - size + 1, my - size + 1))
}

fn part2(grid_serial: i32) -> anyhow::Result<(usize, usize, usize)> {
    let mut sum = [[0; 301]; 301];

    // see: https://en.wikipedia.org/wiki/Summed-area_table
    for y in 1..=300usize {
        for x in 1..=300usize {
            let p = power_level(x as i32, y as i32, grid_serial);
            sum[y][x] = p + sum[y - 1][x] + sum[y][x - 1] - sum[y - 1][x - 1];
        }
    }

    let mut mx = 0;
    let mut my = 0;
    let mut msize = 0;
    let mut max_power = i32::MIN;
    for size in 1..=300usize {
        for y in size..300usize {
            for x in size..300usize {
                let power =
                    sum[y][x] - sum[y - size][x] - sum[y][x - size] + sum[y - size][x - size];
                if power > max_power {
                    max_power = power;
                    mx = x;
                    my = y;
                    msize = size;
                }
            }
        }
    }

    Ok((mx - msize + 1, my - msize + 1, msize))
}

fn parse_int(input: &mut &str) -> ModalResult<i32> {
    (opt('-'), digit1).take().parse_to().parse_next(input)
}

fn read_file(path: impl AsRef<Path>) -> anyhow::Result<String> {
    let s = fs::read_to_string(path)?;
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_power_level() {
        assert_eq!(power_level(3, 5, 8), 4);
        assert_eq!(power_level(122, 79, 57), -5);
        assert_eq!(power_level(217, 196, 39), 0);
        assert_eq!(power_level(101, 153, 71), 4);
    }

    #[test]
    fn test_part1() -> anyhow::Result<()> {
        assert_eq!((33, 45), part1(18)?);
        Ok(())
    }
}
