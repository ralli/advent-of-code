use anyhow::Context;
use std::collections::BTreeMap;
use std::fmt;

fn main() -> anyhow::Result<()> {
    let filename = "day-09.txt";
    let input = std::fs::read_to_string(filename).context(filename)?;
    let result = part1(&input)?;
    println!("{result}");
    let result = part2(&input)?;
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
    Ok(grid.score())
}

fn part2(input: &str) -> anyhow::Result<i64> {
    let grid = load(input)?;
    let solver = Solver::new(&grid)?;
    let edges = solver
        .solve()
        .context("could not find a single closed loop for the board")?;
    let mut cells = BTreeMap::new();

    for (vertex, &(row, col)) in solver.positions.iter().enumerate() {
        let mut connections = [false; 4];
        for &(edge, direction) in &solver.incident[vertex] {
            connections[direction] = edges[edge] == 1;
        }
        let tile = match connections {
            [true, false, true, false] => '|',
            [false, true, false, true] => '-',
            [false, true, true, false] => 'F',
            [false, false, true, true] => '7',
            [true, true, false, false] => 'L',
            [true, false, false, true] => 'J',
            _ => anyhow::bail!("invalid connections at ({row}, {col})"),
        };
        cells.insert((row as i32, col as i32), tile);
    }
    for (&position, &tile) in &grid.cells {
        if tile == '#' {
            cells.insert(position, tile);
        }
    }

    Ok(cells
        .iter()
        .map(|(&(row, col), &tile)| {
            let base = match tile {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };
            base * (1 + row as i64 + col as i64 * 1000)
        })
        .sum())
}

struct Solver {
    positions: Vec<(usize, usize)>,
    incident: Vec<Vec<(usize, usize)>>,
    edges: Vec<(usize, usize)>,
    vertex_count: usize,
    initial: Vec<i8>,
}

impl Solver {
    fn new(grid: &Grid) -> anyhow::Result<Self> {
        let width = grid.width as usize;
        let height = grid.height as usize;
        let mut positions = Vec::new();
        let mut vertex_at = vec![None; width * height];

        for row in 0..height {
            for col in 0..width {
                if *grid.cells.get(&(row as i32, col as i32)).unwrap_or(&'.') != '#' {
                    vertex_at[row * width + col] = Some(positions.len());
                    positions.push((row, col));
                }
            }
        }

        let mut edges = Vec::new();
        let mut incident = vec![Vec::new(); positions.len()];
        for row in 0..height {
            for col in 0..width {
                let Some(vertex) = vertex_at[row * width + col] else {
                    continue;
                };
                if col + 1 < width {
                    if let Some(neighbor) = vertex_at[row * width + col + 1] {
                        let edge = edges.len();
                        edges.push((vertex, neighbor));
                        incident[vertex].push((edge, 1));
                        incident[neighbor].push((edge, 3));
                    }
                }
                if row + 1 < height {
                    if let Some(neighbor) = vertex_at[(row + 1) * width + col] {
                        let edge = edges.len();
                        edges.push((vertex, neighbor));
                        incident[vertex].push((edge, 2));
                        incident[neighbor].push((edge, 0));
                    }
                }
            }
        }

        let mut solver = Self {
            vertex_count: positions.len(),
            positions,
            incident,
            edges,
            initial: Vec::new(),
        };
        let mut initial = vec![0; solver.edges.len()];

        for (vertex, &(row, col)) in solver.positions.iter().enumerate() {
            let tile = *grid.cells.get(&(row as i32, col as i32)).unwrap_or(&'.');
            if tile == '.' {
                continue;
            }
            let required = match tile {
                '|' => [true, false, true, false],
                '-' => [false, true, false, true],
                'F' => [false, true, true, false],
                '7' => [false, false, true, true],
                'L' => [true, true, false, false],
                'J' => [true, false, false, true],
                _ => anyhow::bail!("unexpected tile '{tile}' at ({row}, {col})"),
            };
            let mut found = [false; 4];
            for &(edge, direction) in &solver.incident[vertex] {
                found[direction] = true;
                let value = if required[direction] { 1 } else { -1 };
                if initial[edge] != 0 && initial[edge] != value {
                    anyhow::bail!("incompatible fixed traces at ({row}, {col})");
                }
                initial[edge] = value;
            }
            if (0..4).any(|direction| required[direction] && !found[direction]) {
                anyhow::bail!("fixed trace at ({row}, {col}) points off the board");
            }
        }

        solver.initial = initial;
        Ok(solver)
    }

    fn solve(&self) -> Option<Vec<i8>> {
        self.search(self.initial.clone())
    }

    fn search(&self, mut states: Vec<i8>) -> Option<Vec<i8>> {
        if !self.propagate(&mut states)
            || !self.has_only_final_cycles(&states)
            || !self.possible_graph_is_connected(&states)
        {
            return None;
        }

        let Some(edge) = self.choose_branch(&states) else {
            return Some(states);
        };
        for value in [1, -1] {
            let mut next = states.clone();
            next[edge] = value;
            if let Some(solution) = self.search(next) {
                return Some(solution);
            }
        }
        None
    }

    fn propagate(&self, states: &mut [i8]) -> bool {
        loop {
            let mut changed = false;
            for incident in &self.incident {
                let mut on = 0;
                let mut unknown = 0;
                for &(edge, _) in incident {
                    match states[edge] {
                        1 => on += 1,
                        0 => unknown += 1,
                        _ => {}
                    }
                }
                if on > 2 || on + unknown < 2 {
                    return false;
                }
                let forced = if on == 2 {
                    Some(-1)
                } else if on + unknown == 2 {
                    Some(1)
                } else {
                    None
                };
                if let Some(value) = forced {
                    for &(edge, _) in incident {
                        if states[edge] == 0 {
                            states[edge] = value;
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                return true;
            }
        }
    }

    fn has_only_final_cycles(&self, states: &[i8]) -> bool {
        let on_count = states.iter().filter(|&&state| state == 1).count();
        let mut parent: Vec<usize> = (0..self.vertex_count).collect();
        let mut size = vec![1; self.vertex_count];

        for (edge, &(a, b)) in self.edges.iter().enumerate() {
            if states[edge] != 1 {
                continue;
            }
            let root_a = Self::find(&mut parent, a);
            let root_b = Self::find(&mut parent, b);
            if root_a == root_b {
                if on_count != self.vertex_count || size[root_a] != self.vertex_count {
                    return false;
                }
            } else {
                parent[root_a] = root_b;
                size[root_b] += size[root_a];
            }
        }
        true
    }

    fn find(parent: &mut [usize], mut vertex: usize) -> usize {
        while parent[vertex] != vertex {
            parent[vertex] = parent[parent[vertex]];
            vertex = parent[vertex];
        }
        vertex
    }

    fn possible_graph_is_connected(&self, states: &[i8]) -> bool {
        if self.vertex_count == 0 {
            return false;
        }
        let mut visited = vec![false; self.vertex_count];
        let mut queue = vec![0];
        visited[0] = true;
        let mut cursor = 0;
        while cursor < queue.len() {
            let vertex = queue[cursor];
            cursor += 1;
            for &(edge, _) in &self.incident[vertex] {
                if states[edge] != -1 {
                    let (a, b) = self.edges[edge];
                    let neighbor = if a == vertex { b } else { a };
                    if !visited[neighbor] {
                        visited[neighbor] = true;
                        queue.push(neighbor);
                    }
                }
            }
        }
        visited.into_iter().all(|seen| seen)
    }

    fn choose_branch(&self, states: &[i8]) -> Option<usize> {
        let mut best: Option<(usize, usize, usize)> = None;
        for (vertex, incident) in self.incident.iter().enumerate() {
            let on = incident
                .iter()
                .filter(|&&(edge, _)| states[edge] == 1)
                .count();
            let unknown: Vec<usize> = incident
                .iter()
                .filter_map(|&(edge, _)| (states[edge] == 0).then_some(edge))
                .collect();
            if unknown.is_empty() {
                continue;
            }
            let priority = if on == 1 { 0 } else { 1 };
            let candidate = (priority, unknown.len(), vertex);
            if best.map_or(true, |current| candidate < current) {
                best = Some(candidate);
            }
        }
        let (_, _, vertex) = best?;
        self.incident[vertex]
            .iter()
            .find_map(|&(edge, _)| (states[edge] == 0).then_some(edge))
    }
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
    fn test_part2() {
        let input = r#"...#..
......
F...F.
L..7..
......
...#.."#;
        assert_eq!(part2(input).unwrap(), 662985);
    }

    #[test]
    fn test_part2_2() {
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
        assert_eq!(part2(input).unwrap(), 2663193);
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
