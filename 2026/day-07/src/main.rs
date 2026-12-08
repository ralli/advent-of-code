use anyhow::Context;
use std::collections::BTreeMap;
use winnow::ModalResult;
use winnow::ascii::{alpha1, digit1, line_ending, multispace0, multispace1, space1};
use winnow::combinator::{
    alt, delimited, eof, opt, preceded, separated, separated_pair, terminated,
};
use winnow::prelude::*;

fn main() -> anyhow::Result<()> {
    let filename = "day-07.txt";
    let input = std::fs::read_to_string(filename).context(filename)?;
    let (x, y) = part1(&input)?;
    println!("{x},{y}");
    let (x, y) = part2(&input)?;
    println!("{x},{y}");
    Ok(())
}

type Point = (i32, i32);

#[derive(Debug, Clone)]
enum Info {
    At {
        name: String,
        pos: Point,
    },
    From {
        name: String,
        start: String,
        pos: Point,
    },
    Between {
        name: String,
        from: String,
        to: String,
    },
}

impl Info {
    fn name(&self) -> String {
        match self {
            Info::At { name, .. } => name.clone(),
            Info::From { name, .. } => name.clone(),
            Info::Between { name, .. } => name.clone(),
        }
    }
}

fn part1(input: &str) -> anyhow::Result<Point> {
    let mut input = input;
    let infos = parse_input(&mut input).map_err(|e| anyhow::anyhow!(e))?;
    let context: BTreeMap<String, Info> =
        infos.into_iter().map(|info| (info.name(), info)).collect();
    let start = context
        .get("SHOVEL")
        .ok_or_else(|| anyhow::anyhow!("start not found"))?;
    find_position(&context, start)
}

fn part2(input: &str) -> anyhow::Result<Point> {
    let mut input = input;
    let infos = parse_input(&mut input).map_err(|e| anyhow::anyhow!(e))?;
    find_value_for(&infos, "X")
}

fn find_value_for(infos: &[Info], name: &str) -> anyhow::Result<(i32, i32)> {
    let mut equations: Vec<Equation> = build_equations(infos);

    // yields the same result as without sorting. but has the effect that the
    // values already defined are back substituted first
    equations.sort_by_key(|e| e.coeffs.len());

    // just the back substitution part of the gaussian algorithm
    // this works (at least in my case), since all equations have 1,2 or three coefficients
    let mut rows: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..equations.len() {
        let Some((name_i, value_i)) = equations[i]
            .coeffs
            .iter()
            .find(|(_, v)| v.abs() > 1e-9)
            .map(|(p, c)| (p.to_string(), *c))
        else {
            continue;
        };
        rows.insert(name_i.to_string(), i);
        for v in equations[i].coeffs.values_mut() {
            *v /= value_i;
        }
        equations[i].x /= value_i;
        equations[i].y /= value_i;
        let x_i = equations[i].x;
        let y_i = equations[i].y;
        let r_i = equations[i].clone();
        for (j, r_j) in equations.iter_mut().enumerate() {
            if i == j {
                continue;
            }
            let Some(f) = r_j.coeffs.get(&name_i).copied() else {
                continue;
            };
            for (name_j, value_j) in r_i.coeffs.iter().map(|(n, v)| (n.to_string(), *v)) {
                *r_j.coeffs.entry(name_j).or_default() -= f * value_j;
            }
            r_j.x -= f * x_i;
            r_j.y -= f * y_i;
        }
    }

    let name = name.to_string();
    let Some(idx) = rows.get(&name).copied() else {
        return Err(anyhow::anyhow!("no solution for {name} found"));
    };

    Ok((equations[idx].x as i32, equations[idx].y as i32))
}

fn build_equations(infos: &[Info]) -> Vec<Equation> {
    infos
        .iter()
        .map(|info| match info {
            Info::At {
                name,
                pos: (px, py),
            } => Equation {
                x: *px as f64,
                y: *py as f64,
                coeffs: BTreeMap::from([(name.to_string(), 1.0)]),
            },
            // B is +17,-161 from A => B - A = (17, -161)
            Info::From {
                name,
                start,
                pos: (px, py),
            } => Equation {
                x: *px as f64,
                y: *py as f64,
                coeffs: BTreeMap::from([(name.to_string(), 1.0), (start.to_string(), -1.0)]),
            },
            // C is between A and B => C - A = B - C => => C = (A + B) / 2 => 2C - A - B = (0,0)
            Info::Between { name, from, to } => Equation {
                x: 0.0,
                y: 0.0,
                coeffs: BTreeMap::from([
                    (name.to_string(), 2.0),
                    (from.to_string(), -1.0),
                    (to.to_string(), -1.0),
                ]),
            },
        })
        .collect()
}

#[derive(Debug, Clone)]
struct Equation {
    x: f64,
    y: f64,
    coeffs: BTreeMap<String, f64>,
}

fn find_position(context: &BTreeMap<String, Info>, info: &Info) -> anyhow::Result<Point> {
    match info {
        Info::At { pos, .. } => Ok(*pos),
        Info::From {
            start,
            pos: (dx, dy),
            ..
        } => {
            let from = context
                .get(start)
                .ok_or_else(|| anyhow::anyhow!("{start} not found"))?;
            let Ok((px, py)) = find_position(context, from) else {
                return Err(anyhow::anyhow!("Position for {start} not found"));
            };
            Ok((px + *dx, py + *dy))
        }
        Info::Between { from, to, .. } => {
            let (from_x, from_y) = find_position(
                context,
                context
                    .get(from)
                    .ok_or_else(|| anyhow::anyhow!("{from} not found"))?,
            )?;
            let (to_x, to_y) = find_position(
                context,
                context
                    .get(to)
                    .ok_or_else(|| anyhow::anyhow!("{to} not found"))?,
            )?;
            Ok(((to_x + from_x) / 2, (to_y + from_y) / 2))
        }
    }
}

fn parse_input(input: &mut &str) -> ModalResult<Vec<Info>> {
    terminated(parse_infos, (multispace0, eof)).parse_next(input)
}

fn parse_infos(input: &mut &str) -> ModalResult<Vec<Info>> {
    separated(1.., parse_info, line_ending).parse_next(input)
}

fn parse_info(input: &mut &str) -> ModalResult<Info> {
    alt((parse_at, parse_from, parse_between)).parse_next(input)
}

fn parse_between(input: &mut &str) -> ModalResult<Info> {
    let name = parse_name.parse_next(input)?;
    let _ = preceded(space1, "is between").parse_next(input)?;
    let from = preceded(space1, parse_name).parse_next(input)?;
    let _ = preceded(space1, "and").parse_next(input)?;
    let to = preceded(space1, parse_name).parse_next(input)?;
    Ok(Info::Between { name, from, to })
}

fn parse_from(input: &mut &str) -> ModalResult<Info> {
    let name = parse_name.parse_next(input)?;
    let _ = preceded(space1, "is").parse_next(input)?;
    let pos = preceded(space1, parse_point).parse_next(input)?;
    let _ = preceded(space1, "from").parse_next(input)?;
    let start = preceded(space1, parse_name).parse_next(input)?;
    Ok(Info::From { name, start, pos })
}

fn parse_at(input: &mut &str) -> ModalResult<Info> {
    let name = parse_name.parse_next(input)?;
    let _ = delimited(space1, "is at", multispace1).parse_next(input)?;
    let pos = parse_point.parse_next(input)?;
    Ok(Info::At { name, pos })
}

fn parse_point(input: &mut &str) -> ModalResult<Point> {
    separated_pair(parse_num, ',', parse_num).parse_next(input)
}

fn parse_name(input: &mut &str) -> ModalResult<String> {
    let s = alpha1.parse_next(input)?;
    Ok(s.to_string())
}

fn parse_num(input: &mut &str) -> ModalResult<i32> {
    (opt(alt(('+', '-'))), digit1)
        .take()
        .parse_to::<i32>()
        .parse_next(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"#;

    #[test]
    fn test_part1() {
        let result = part1(INPUT).unwrap();
        assert_eq!(result, (10185, 13797));
    }

    #[test]
    fn test_part2() {
        let mut input = INPUT;
        let infos = parse_input(&mut input).unwrap();
        let result = find_value_for(&infos, "SHOVEL").unwrap();
        assert_eq!(result, (10185, 13797));
    }

    #[test]
    fn test_parse_num() {
        let mut input = "+123";
        let result = parse_num(&mut input);
        assert_eq!(result, Ok(123));
    }
}
