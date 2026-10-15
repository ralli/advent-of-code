use anyhow::anyhow;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use winnow::ascii::{dec_int, line_ending, multispace0};
use winnow::combinator::{eof, separated, separated_pair, terminated};
use winnow::{ModalResult, Parser};

fn main() -> anyhow::Result<()> {
    let input = read_file("day-03.txt")?;
    let result = part1(&input)?;
    println!("{result}");
    let result = part2(&input)?;
    println!("{result}");
    Ok(())
}

#[derive(Debug)]
struct Claim {
    id: i64,
    x: i64,
    y: i64,
    w: i64,
    h: i64,
}

fn part1(input: &str) -> anyhow::Result<i64> {
    let mut input = input;
    let claims = terminated(parse_claims, (multispace0, eof))
        .parse_next(&mut input)
        .map_err(|e| anyhow!("{e}"))?;
    let mut area: BTreeMap<(i64, i64), i64> = BTreeMap::new();
    for c in claims.iter() {
        fill_area(&mut area, c);
    }
    Ok(area.values().filter(|v| **v > 1).count() as i64)
}

fn part2(input: &str) -> anyhow::Result<i64> {
    let mut input = input;
    let claims = terminated(parse_claims, (multispace0, eof))
        .parse_next(&mut input)
        .map_err(|e| anyhow!("{e}"))?;
    let mut area: BTreeMap<(i64, i64), i64> = BTreeMap::new();
    for c in claims.iter() {
        fill_area(&mut area, c);
    }

    for c in claims.iter() {
        if has_no_overlaps(&area, c) {
            return Ok(c.id);
        }
    }

    anyhow::bail!("no claim found")
}

fn fill_area(area: &mut BTreeMap<(i64, i64), i64>, c: &Claim) {
    for x in c.x..c.x + c.w {
        for y in c.y..c.y + c.h {
            let e = area.entry((x, y)).or_default();
            *e += 1;
        }
    }
}

fn has_no_overlaps(area: &BTreeMap<(i64, i64), i64>, c: &Claim) -> bool {
    for x in c.x..c.x + c.w {
        for y in c.y..c.y + c.h {
            if Some(&1) != area.get(&(x, y)) {
                return false;
            }
        }
    }
    true
}

fn parse_claims(input: &mut &str) -> ModalResult<Vec<Claim>> {
    separated(0.., parse_claim, line_ending).parse_next(input)
}

fn parse_claim(input: &mut &str) -> ModalResult<Claim> {
    let id: i64 = ('#', dec_int).map(|(_, x)| x).parse_next(input)?;
    (multispace0, '@', multispace0).parse_next(input)?;
    let (x, y): (i64, i64) = separated_pair(dec_int, ',', dec_int).parse_next(input)?;
    (':', multispace0).parse_next(input)?;
    let (w, h): (i64, i64) = separated_pair(dec_int, 'x', dec_int).parse_next(input)?;

    Ok(Claim { id, x, y, w, h })
}

fn read_file(path: impl AsRef<Path>) -> anyhow::Result<String> {
    let s = fs::read_to_string(path)?;
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = r#"#1 @ 1,3: 4x4
#2 @ 3,1: 4x4
#3 @ 5,5: 2x2"#;
        let result = part1(input).unwrap();
        assert_eq!(result, 4);
    }
}
