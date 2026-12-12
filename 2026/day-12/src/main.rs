use anyhow::{Context, anyhow};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque};
use winnow::ascii::{alphanumeric1, line_ending, multispace0};
use winnow::combinator::{delimited, eof, repeat, separated, seq, terminated};
use winnow::token::one_of;
use winnow::{ModalResult, Parser};

fn main() -> anyhow::Result<()> {
    let filename = "day-12.txt";
    let input = std::fs::read_to_string(filename).context(filename)?;
    let result = part1(&input)?;
    println!("{result}");
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<i64> {
    let mut input = input;

    let room_list = terminated(parse_room_list, (multispace0, eof))
        .parse_next(&mut input)
        .map_err(|e| anyhow::anyhow!("{e}"))?;

    let mut room_distances: BTreeMap<char, BTreeMap<(Direction, Direction), i64>> = room_list
        .rooms
        .values()
        .map(|room| (room.id, mundane_distances(room, &room_list)))
        .collect();

    for _ in 0..8 {
        room_distances = room_list
            .rooms
            .values()
            .map(|room| {
                (
                    room.id,
                    recursive_distances(room, &room_list, &room_distances),
                )
            })
            .collect();
    }

    let final_results = recursive_distances(
        room_list.rooms.get(&'T').unwrap(),
        &room_list,
        &room_distances,
    );

    final_results
        .get(&(Direction::West, Direction::East))
        .copied()
        .ok_or_else(|| anyhow!("No answer found"))
}

fn mundane_distances(room: &Room, room_list: &RoomList) -> BTreeMap<(Direction, Direction), i64> {
    let endpoints = room_list.endpoints();
    let mut results: BTreeMap<(Direction, Direction), i64> = BTreeMap::new();

    for starting_point in endpoints.keys().copied() {
        let mut visited: BTreeSet<(i64, i64)> = BTreeSet::new();
        let mut q = VecDeque::new();
        q.push_back((starting_point, 0));
        while let Some((loc, distance)) = q.pop_front() {
            if !visited.insert(loc) {
                continue;
            }
            if endpoints.contains_key(&loc) && distance > 0 {
                let result = (
                    *endpoints.get(&loc).unwrap(),
                    *endpoints.get(&starting_point).unwrap(),
                );
                results.insert(result, distance);
            }
            let (x, y) = loc;
            for dir in DIRECTIONS {
                let (dx, dy) = dir.delta();
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || nx >= room_list.width || ny < 0 || ny >= room_list.height {
                    continue;
                }
                let new_loc = (nx, ny);
                if room.mundane[y as usize][x as usize] == '#' {
                    continue;
                }
                q.push_back((new_loc, distance + 1));
            }
        }
    }
    results
}

fn recursive_distances(
    room: &Room,
    room_list: &RoomList,
    room_distances: &BTreeMap<char, BTreeMap<(Direction, Direction), i64>>,
) -> BTreeMap<(Direction, Direction), i64> {
    let endpoints: Vec<(i64, i64, Direction)> = room_list
        .endpoints()
        .into_iter()
        .map(|((x, y), d)| (x, y, d))
        .collect();
    let mut results: BTreeMap<(Direction, Direction), i64> = BTreeMap::new();

    for sp in endpoints.iter().copied() {
        let mut visited: BTreeSet<(i64, i64, Direction)> = BTreeSet::new();
        let mut q = BinaryHeap::from([(Reverse(0), sp)]);
        let start_direction = sp.2;
        while let Some((Reverse(distance), current)) = q.pop() {
            if !visited.insert(current) {
                continue;
            }
            let (x, y, direction) = current;
            let subroom_id = room.recursive[y as usize][x as usize];
            let Some(subroom_results) = room_distances.get(&subroom_id) else {
                continue;
            };
            for next_direction in DIRECTIONS.iter().copied() {
                if next_direction == direction {
                    continue;
                }
                let Some(new_distance) = subroom_results.get(&(direction, next_direction)).copied()
                else {
                    continue;
                };
                if endpoints.contains(&(x, y, next_direction)) && distance > 0 {
                    if start_direction == next_direction {
                        continue;
                    }
                    let new_value = distance + new_distance;
                    let e = results
                        .entry((start_direction, next_direction))
                        .or_insert(new_value);
                    if new_value < *e {
                        *e = new_value;
                    }
                }
                let opposite_dir = next_direction.opposite();
                let (dx, dy) = next_direction.delta();
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || nx >= room_list.width || ny < 0 || ny >= room_list.height {
                    continue;
                }
                let new_node = (Reverse(distance + new_distance + 1), (nx, ny, opposite_dir));
                q.push(new_node);
            }
        }
    }

    results
}

#[derive(Debug, Clone, Copy, PartialOrd, PartialEq, Eq, Ord)]
enum Direction {
    North,
    West,
    South,
    East,
}

const DIRECTIONS: [Direction; 4] = [
    Direction::North,
    Direction::South,
    Direction::West,
    Direction::East,
];

impl Direction {
    fn delta(&self) -> (i64, i64) {
        match self {
            Direction::North => (0, -1),
            Direction::West => (-1, 0),
            Direction::South => (0, 1),
            Direction::East => (1, 0),
        }
    }

    fn opposite(&self) -> Direction {
        match self {
            Direction::North => Direction::South,
            Direction::West => Direction::East,
            Direction::South => Direction::North,
            Direction::East => Direction::West,
        }
    }
}

#[derive(Debug)]
struct RoomList {
    width: i64,
    height: i64,

    rooms: BTreeMap<char, Room>,
}

impl RoomList {
    fn endpoints(&self) -> BTreeMap<(i64, i64), Direction> {
        BTreeMap::from([
            ((self.width / 2, 0), Direction::North),
            ((self.width / 2, self.height - 1), Direction::South),
            ((0, self.height / 2), Direction::West),
            ((self.width - 1, self.height / 2), Direction::East),
        ])
    }
}

#[derive(Debug)]
struct Room {
    id: char,
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<char>>,
}

impl Room {
    fn width(&self) -> usize {
        self.recursive.first().map(|r| r.len()).unwrap_or_default()
    }

    fn height(&self) -> usize {
        self.recursive.len()
    }
}

fn parse_room_list(input: &mut &str) -> ModalResult<RoomList> {
    parse_rooms
        .map(|rooms| RoomList {
            width: rooms.first().map(|r| r.width() as i64).unwrap_or_default(),
            height: rooms.first().map(|r| r.height() as i64).unwrap_or_default(),
            rooms: rooms.into_iter().fold(BTreeMap::new(), |mut m, r| {
                m.insert(r.id, r);
                m
            }),
        })
        .parse_next(input)
}

fn parse_rooms(input: &mut &str) -> ModalResult<Vec<Room>> {
    separated(1.., parse_room, (line_ending, line_ending, line_ending)).parse_next(input)
}

fn parse_room(input: &mut &str) -> ModalResult<Room> {
    seq!(Room {
        id: parse_room_id,
        _: (line_ending, line_ending),
        recursive: parse_recursive_rows,
        _: (line_ending, line_ending),
        mundane: parse_mundane_rows,
    })
    .parse_next(input)
}

fn parse_room_id(input: &mut &str) -> ModalResult<char> {
    delimited("Room \"", single_alnum, "\":").parse_next(input)
}

fn single_alnum(input: &mut &str) -> ModalResult<char> {
    one_of(('a'..='z', 'A'..='Z', '0'..='9')).parse_next(input)
}

fn parse_recursive_rows(input: &mut &str) -> ModalResult<Vec<Vec<char>>> {
    separated(1.., parse_recursive_row, line_ending).parse_next(input)
}

fn parse_recursive_row(input: &mut &str) -> ModalResult<Vec<char>> {
    alphanumeric1
        .map(|s: &str| s.chars().collect())
        .parse_next(input)
}

fn parse_mundane_rows(input: &mut &str) -> ModalResult<Vec<Vec<char>>> {
    separated(1.., parse_mundane_row, line_ending).parse_next(input)
}

fn parse_mundane_row(input: &mut &str) -> ModalResult<Vec<char>> {
    repeat(1.., one_of(['#', '.'])).parse_next(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = include_str!("../../day-12.txt");

    #[test]
    fn test_parse_rooms() {
        let mut input = INPUT;
        let rooms = parse_room_list(&mut input);
        println!("{input}");
        println!("{:?}", rooms);
        println!("{:?}", rooms.unwrap().endpoints());
    }
}
