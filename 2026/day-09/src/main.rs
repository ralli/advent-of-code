use anyhow::Context;
use std::collections::BTreeMap;
use std::fmt;

fn main() -> anyhow::Result<()> {
    let filename = "day-09.txt";
    let input = std::fs::read_to_string(filename).context(filename)?;
    let result = part1(&input)?;
    println!("{result}");
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<i64> {
    let mut grid = load(input)?;

    loop {
        // println!("{grid}");
        let mut count = 0;
        for row in 0..grid.height {
            for col in 0..grid.width {
                let Some(next) = grid.get_valid_wire_at(row, col) else {
                    continue;
                };
                grid.set(row, col, next);
                count += 1;
            }
        }
        if count == 0 {
            break;
        }
    }
    println!("{grid}");
    Ok(grid.score())
}

#[derive(Debug)]
struct Grid {
    width: i32,
    height: i32,
    cells: BTreeMap<(i32, i32), char>,
}

impl Grid {
    fn get(&self, row: i32, col: i32) -> char {
        if row < 0 || row >= self.width {
            return '#';
        }
        if col < 0 || col >= self.height {
            return '#';
        }
        *self.cells.get(&(row, col)).unwrap_or(&'.')
    }

    fn set(&mut self, row: i32, col: i32, value: char) {
        self.cells.insert((row, col), value);
    }

    fn get_valid_wire_at(&self, row: i32, col: i32) -> Option<char> {
        let current = self.get(row, col);

        if current != '.' {
            return None;
        }

        // let options = Vec::new();

        let top = self.get(row - 1, col);
        let left = self.get(row, col - 1);
        let bottom = self.get(row + 1, col);
        let right = self.get(row, col + 1);

        if (top == '|' || top == '7' || top == 'F')
            && (bottom == '|' || bottom == 'L' || bottom == 'J')
        {
            return Some('|');
        }

        if (left == '-' || left == 'F' || left == 'L')
            && (right == '-' || right == '7' || right == 'J')
        {
            return Some('-');
        }

        if (right == '-' || right == '7' || right == 'J')
            && (bottom == '|' || bottom == 'L' || bottom == 'J')
        {
            return Some('F');
        }

        if (left == '-' || left == 'F' || left == 'L')
            && (bottom == '|' || bottom == 'L' || bottom == 'J')
        {
            return Some('7');
        }

        if (right == '-' || right == '7' || right == 'J')
            && (top == '|' || top == '7' || top == 'F')
        {
            return Some('L');
        }

        if (left == '-' || left == 'F' || left == 'L') && (top == '|' || top == '7' || top == 'F') {
            return Some('J');
        }

        let can_up = !(top == '#' || top == 'J' || top == 'L' || top == '-');
        let can_down = !(bottom == '#' || bottom == '7' || bottom == 'F' || bottom == '-');
        let can_left = !(left == '#' || left == 'J' || left == '7' || left == '|');
        let can_right = !(right == '#' || right == 'L' || right == 'F' || right == '|');

        let mut options = Vec::new();

        if can_up && can_down {
            options.push('|');
        }

        if can_left && can_right {
            options.push('-');
        }

        if can_right && can_down {
            options.push('F');
        }

        if can_left && can_down {
            options.push('7');
        }

        if can_right && can_up {
            options.push('L');
        }

        if can_left && can_up {
            options.push('J');
        }

        if options.len() == 1 {
            Some(options.first().copied().unwrap())
        } else {
            None
        }
    }

    // fn get_valid_wire_at(&self, row: i32, col: i32) -> Option<char> {
    //     let current = self.get(row, col);
    //
    //     if current != '.' {
    //         return None;
    //     }
    //
    //     let top = self.get(row - 1, col);
    //     let left = self.get(row, col - 1);
    //     let bottom = self.get(row + 1, col);
    //     let right = self.get(row, col + 1);
    //
    //     if top == '#' && left == '#' {
    //         return Some('F');
    //     }
    //
    //     if top == '#' && right == '#' {
    //         return Some('7');
    //     }
    //
    //     if bottom == '#' && left == '#' {
    //         return Some('L');
    //     }
    //
    //     if bottom == '#' && right == '#' {
    //         return Some('J');
    //     }
    //
    //     let must_horizontal = (left == '-' || left == 'L' || left == 'F')
    //         && (right == '-' || right == '7' || right == 'J');
    //     if must_horizontal {
    //         return Some('-');
    //     }
    //
    //     let must_vertical = (top == '|' || top == 'F' || top == '7')
    //         && (bottom == '|' || bottom == 'J' || bottom == 'L');
    //     if must_vertical {
    //         return Some('|');
    //     }
    //
    //     if (left == 'F' || left == '-') && bottom == '|' || bottom == 'L' || bottom == 'J' {
    //         return Some('7');
    //     }
    //
    //     // if (right == '7' || right == '-') && bottom == '|' || bottom == 'L' || bottom == 'J' {
    //     //     return Some('F');
    //     // }
    //
    //     let can_up = top == '|' || top == 'F' || top == '7' || top == '.';
    //     let can_left = left == '-' || left == 'L' || left == 'F' || left == '.';
    //     let can_down = bottom == '|' || bottom == 'J' || bottom == 'L' || bottom == '.';
    //     let can_right = right == '-' || right == '7' || right == 'J' || right == '.';
    //
    //     match (can_up, can_down, can_left, can_right) {
    //         (true, true, false, false) => Some('|'),
    //         (false, false, true, true) => Some('-'),
    //         (true, false, false, true) => Some('L'),
    //         (true, false, true, false) => Some('J'),
    //         (false, true, true, false) => Some('7'),
    //         (false, true, false, true) => Some('F'),
    //         _ => None,
    //     }
    // }

    fn score(&self) -> i64 {
        let mut score = 0;
        for row in 0..self.height {
            for col in 0..self.width {
                score += self.score_at(row, col);
            }
        }
        score
    }

    fn score_at(&self, row: i32, col: i32) -> i64 {
        let current = self.get(row, col);
        let base: i64 = match current {
            '|' => 2,
            '-' => 3,
            'F' => 5,
            '7' => 7,
            'L' => 11,
            'J' => 13,
            _ => 0,
        };
        base * (1 + (row as i64) + (col as i64) * 1000)
    }
}

fn load(input: &str) -> anyhow::Result<Grid> {
    let mut cells = BTreeMap::new();
    let mut height = 0;
    let mut width = 0;
    for (row, line) in input.lines().enumerate() {
        for (col, c) in line.chars().enumerate() {
            if c == '.'
                || c == 'L'
                || c == 'J'
                || c == 'F'
                || c == '7'
                || c == '|'
                || c == '-'
                || c == '#'
            {
                width = width.max(col as i32 + 1);
                height = height.max(row as i32 + 1);
            }
            if c != '.' {
                cells.insert((row as i32, col as i32), c);
            }
        }
    }
    Ok(Grid {
        width,
        height,
        cells,
    })
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in 0..self.height {
            for col in 0..self.width {
                write!(f, "{}", self.get(row, col))?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = r#"...#..
......
F...F.
L..7..
......
...#.."#;
        let score = part1(input).unwrap();
        println!("{}", score);
    }

    #[test]
    fn test_part1_2() {
        let input = r#"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."#;
        let score = part1(input).unwrap();
        println!("{}", score);
    }

    #[test]
    fn test_get_valid_wire_at() {
        let input = r#"...#..
......
F...F.
L..7..
......
...#.."#;
        let grid = load(input).unwrap();
        let wire = grid.get_valid_wire_at(0, 0);
        println!("{:?}", wire);
        let wire = grid.get_valid_wire_at(grid.height - 1, 0);
        println!("{:?}", wire);
    }

    #[test]
    fn test_score() {
        let input = r#"F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J"#;
        let grid = load(input).unwrap();
        println!("{:?}", grid);
        assert_eq!(grid.score(), 1853455);
    }
}
