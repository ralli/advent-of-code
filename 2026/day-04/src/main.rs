use winnow::ascii::multispace1;
use winnow::combinator::{repeat, separated};
use winnow::prelude::*;
use winnow::token::one_of;

fn main() -> anyhow::Result<()> {
    let input = std::fs::read_to_string("day-04.txt")?;
    let result = part1(&input)?;
    println!("{result}");
    let result = part2(&input)?;
    println!("{result}");
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<usize> {
    let mut input = input;
    let barcodes = parse_input
        .parse_next(&mut input)
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(barcodes
        .iter()
        .map(|barcode| min_price(barcode.as_str()))
        .sum())
}

fn part2(input: &str) -> anyhow::Result<usize> {
    let input: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    let mut input = input.as_str();
    let barcodes = parse_input
        .parse_next(&mut input)
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    let barcode: String = barcodes.concat();
    Ok(min_price(&barcode))
}

// generate a list of subgroups of increasing step size
// find the shortest step size i such that all subgroups are considered equal
// edge case: the last subgroup may be shorter than the others. `zip` handles this case.
fn min_price(label: &str) -> usize {
    for group_len in 1..=label.len() {
        let subgroups: Vec<&str> = (0..label.len())
            .step_by(group_len)
            .map(|v| &label[v..(v + group_len).min(label.len())])
            .collect();
        let found = subgroups
            .iter()
            .enumerate()
            .all(|(i, &left_group)| subgroups.iter().skip(i + 1).all(|&right_group|
                left_group.chars().zip(right_group.chars()).all(|(c1, c2)| c1 == c2 || c1 == '?' || c2 == '?')
            ));
        if found {
            return group_len;
        }
    }
    label.len()
}

fn parse_input(input: &mut &str) -> ModalResult<Vec<String>> {
    separated(1.., parse_barcode, multispace1).parse_next(input)
}

fn parse_barcode(input: &mut &str) -> ModalResult<String> {
    repeat(1.., parse_color).parse_next(input)
}
fn parse_color(input: &mut &str) -> ModalResult<char> {
    one_of(['?', 'r', 'o', 'y', 'g', 'b', 'v']).parse_next(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"#;

    const INPUT2: &str = r#"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"#;

    #[test]
    fn test_price() {
        let result = min_price("rgbrgbrgbr");
        assert_eq!(result, 3);
    }

    #[test]
    fn test_part1() {
        let result = part1(INPUT).unwrap();
        assert_eq!(result, 16);
    }

    #[test]
    fn test_part2() {
        let result = part2(INPUT2).unwrap();
        assert_eq!(result, 16);
    }
}
