use std::collections::BTreeMap;

fn main() -> anyhow::Result<()> {
    let input = std::fs::read_to_string("day02.txt")?;
    let result = part1(&input)?;
    println!("{result}");
    let result = part2(&input)?;
    println!("{result}");
    Ok(())
}
//
// fn part1(input: &str) -> anyhow::Result<usize> {
//     let colors = "roygbv".as_bytes();
//     let mut waypoints = colors.iter().cycle().enumerate().peekable();
//     let mut program = input.as_bytes().iter().filter(|c| colors.contains(c));
//
//     while let Some(current) = program.next() {
//         let (_, c) = waypoints.peek().unwrap();
//         if current == *c {
//             waypoints.next();
//         }
//         while let Some(true) = waypoints.peek().map(|(_, c)| current != *c) {
//             waypoints.next();
//         }
//     }
//     let (idx, _) = waypoints.peek().unwrap();
//     Ok(*idx)
// }

fn part1(input: &str) -> anyhow::Result<usize> {
    let colors = "roygbv";
    let mut program = input.chars().filter(|c| colors.contains(*c));
    let mut idx = 0;
    let distances = build_distances(colors);
    let mut waypoints = colors.chars().cycle().enumerate().peekable();

    while let Some(current) = program.next() {
        let (_, from) = waypoints.peek().copied().unwrap();
        let to = current;
        let distance = *distances.get(&(from, to)).unwrap();
        for _ in 0..distance {
            waypoints.next();
        }
        idx += distance;
    }

    Ok(idx)
}

fn part2(input: &str) -> anyhow::Result<usize> {
    let colors = "roygbv";
    let mut idx = 0;
    let distances = build_distances(colors);
    let mut waypoints = colors.chars().cycle().peekable();
    let mut hist: BTreeMap<char, usize> =
        input
            .chars()
            .filter(|c| colors.contains(*c))
            .fold(BTreeMap::new(), |mut acc, c| {
                *acc.entry(c).or_insert(0) += 1;
                acc
            });

    while hist.values().any(|v| v > &0) {
        let &from = waypoints.peek().unwrap();
        let (to, distance) = find_max_distance(from, &hist, &distances);
        hist.entry(to).and_modify(|n| *n -= 1);
        for _ in 0..distance {
            waypoints.next();
        }
        idx += distance;
    }

    Ok(idx)
}

fn find_max_distance(
    from: char,
    hist: &BTreeMap<char, usize>,
    distances: &BTreeMap<(char, char), usize>,
) -> (char, usize) {
    let mut max_dist = 0;
    let mut max_to = 'x';
    for (&to, _n) in hist.iter().filter(|(_c, n)| **n > 0) {
        let dist = *distances.get(&(from, to)).unwrap();
        if dist > max_dist {
            max_dist = dist;
            max_to = to;
        }
    }
    (max_to, max_dist)
}

fn build_distances(colors: &str) -> BTreeMap<(char, char), usize> {
    let mut distances = BTreeMap::new();
    for from_idx in 0..colors.len() {
        for to in colors.chars() {
            let mut waypoints = colors.chars().cycle().skip(from_idx).enumerate().peekable();
            let (_, from) = waypoints.peek().copied().unwrap();
            if from == to {
                waypoints.next();
            }
            while let Some(true) = waypoints.peek().map(|(_, c)| to != *c) {
                waypoints.next();
            }
            let (distance, _) = waypoints.peek().copied().unwrap();
            distances.insert((from, to), distance);
        }
    }

    distances
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("roygbv").unwrap(), 11);
        assert_eq!(part1("vbgyor").unwrap(), 30);
        assert_eq!(part1("vvvvvv").unwrap(), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("rybryb").unwrap(), 32);
    }

    #[test]
    fn test_build_distances() {
        let colors = "roygbv";
        let distances = build_distances(colors);
        for from in colors.chars() {
            for to in colors.chars() {
                let distance = distances.get(&(from, to)).unwrap();
                println!("{from} {to} {distance}");
            }
        }
    }
}
