use anyhow::{anyhow, bail};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use winnow::ascii::{digit1, line_ending, multispace0, multispace1};
use winnow::combinator::{alt, delimited, eof, terminated};
use winnow::combinator::{separated, seq};
use winnow::{ModalResult, Parser};

fn main() -> anyhow::Result<()> {
    let input = read_file("day-04.txt")?;
    let result = part1(&input)?;
    println!("{result}");
    let result = part2(&input)?;
    println!("{result}");
    Ok(())
}

fn part1(input: &str) -> anyhow::Result<i32> {
    let mut input = input;
    let mut events = terminated(parse_events, (multispace0, eof))
        .parse_next(&mut input)
        .map_err(|e| anyhow!("{e}"))?;
    events.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
    let mut state = State::Init;

    let mut asleep_time: BTreeMap<i32, i32> = BTreeMap::new();
    for event in events.iter() {
        state = match (state, event.event_type) {
            (_, EventType::StartsShift(guard_id)) => State::Awake(guard_id),
            (State::Asleep(guard_id, timestamp), EventType::WakesUp) => {
                *(asleep_time.entry(guard_id).or_default()) +=
                    event.timestamp.minute - timestamp.minute;
                State::Awake(guard_id)
            }
            (State::Asleep(guard_id, timestamp), EventType::FallsAsleep) => state,
            (State::Awake(guard_id), EventType::FallsAsleep) => {
                State::Asleep(guard_id, event.timestamp)
            }
            (State::Awake(guard_id), EventType::WakesUp) => state,
            _ => unreachable!("invalid transition {state:?} {event:?}"),
        };
    }

    let max_guard_id = asleep_time
        .iter()
        .max_by(|(_, a), (_, b)| a.cmp(b))
        .map(|(a, _)| *a)
        .ok_or_else(|| anyhow!("no guard found"))?;

    let mut minutes = vec![0; 60];
    let mut state = State::Init;
    for event in events.iter() {
        state = match (state, event.event_type) {
            (_, EventType::StartsShift(guard_id)) => State::Awake(guard_id),
            (State::Asleep(guard_id, timestamp), EventType::WakesUp) => {
                if guard_id == max_guard_id {
                    for minute in timestamp.minute..event.timestamp.minute {
                        minutes[minute as usize] += 1;
                    }
                }
                State::Awake(guard_id)
            }
            (State::Asleep(guard_id, timestamp), EventType::FallsAsleep) => state,
            (State::Awake(guard_id), EventType::FallsAsleep) => {
                State::Asleep(guard_id, event.timestamp)
            }
            (State::Awake(guard_id), EventType::WakesUp) => state,
            _ => unreachable!("invalid transition {state:?} {event:?}"),
        };
    }

    let max_minute = minutes
        .into_iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.cmp(b))
        .map(|(m, _)| m)
        .ok_or_else(|| anyhow!("bla"))?;

    Ok(max_guard_id * max_minute as i32)
}

fn part2(input: &str) -> anyhow::Result<i32> {
    let mut input = input;
    let mut events = terminated(parse_events, (multispace0, eof))
        .parse_next(&mut input)
        .map_err(|e| anyhow!("{e}"))?;
    events.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
    let mut state = State::Init;

    let mut asleep_time: BTreeMap<(i32, i32), i32> = BTreeMap::new();
    for event in events.iter() {
        state = match (state, event.event_type) {
            (_, EventType::StartsShift(guard_id)) => State::Awake(guard_id),
            (State::Asleep(guard_id, timestamp), EventType::WakesUp) => {
                for minute in timestamp.minute..event.timestamp.minute {
                    *(asleep_time.entry((guard_id, minute)).or_default()) += 1;
                }
                State::Awake(guard_id)
            }
            (State::Asleep(guard_id, timestamp), EventType::FallsAsleep) => state,
            (State::Awake(guard_id), EventType::FallsAsleep) => {
                State::Asleep(guard_id, event.timestamp)
            }
            (State::Awake(guard_id), EventType::WakesUp) => state,
            _ => unreachable!("invalid transition {state:?} {event:?}"),
        };
    }

    let (max_guard_id, max_minute) = asleep_time
        .iter()
        .max_by(|(_, a), (_, b)| a.cmp(b))
        .map(|(a, _)| *a)
        .ok_or_else(|| anyhow!("no result found"))?;

    Ok(max_guard_id * max_minute)
}

#[derive(Debug, Copy, Clone)]
enum State {
    Init,
    Awake(i32),
    Asleep(i32, Timestamp),
}

#[derive(Debug, PartialOrd, Ord, PartialEq, Eq, Clone, Copy)]
struct Timestamp {
    year: i32,
    month: i32,
    day: i32,
    hour: i32,
    minute: i32,
}

#[derive(Debug, Clone, Copy)]
enum EventType {
    StartsShift(i32),
    FallsAsleep,
    WakesUp,
}

#[derive(Debug, Clone, Copy)]
struct Event {
    timestamp: Timestamp,
    event_type: EventType,
}

fn parse_events(input: &mut &str) -> ModalResult<Vec<Event>> {
    separated(0.., parse_event, line_ending).parse_next(input)
}

fn parse_event(input: &mut &str) -> ModalResult<Event> {
    seq!(Event {
        timestamp: parse_timestamp,
        _: multispace1,
        event_type: parse_event_type
    })
    .parse_next(input)
}

fn parse_timestamp(input: &mut &str) -> ModalResult<Timestamp> {
    seq!(
        Timestamp {
            _: '[',
            year: parse_int,
            _: '-',
            month: parse_int,
            _: '-',
            day: parse_int,
            _: multispace1,
            hour: parse_int,
            _: ':',
            minute: parse_int,
            _: ']',
        }
    )
    .parse_next(input)
}

fn parse_event_type(input: &mut &str) -> ModalResult<EventType> {
    alt((parse_starts_shift, parse_falls_asleep, parse_wakes_up)).parse_next(input)
}

fn parse_starts_shift(input: &mut &str) -> ModalResult<EventType> {
    delimited("Guard #", parse_int, " begins shift")
        .map(EventType::StartsShift)
        .parse_next(input)
}

fn parse_wakes_up(input: &mut &str) -> ModalResult<EventType> {
    "wakes up".value(EventType::WakesUp).parse_next(input)
}

fn parse_falls_asleep(input: &mut &str) -> ModalResult<EventType> {
    "falls asleep"
        .value(EventType::FallsAsleep)
        .parse_next(input)
}

fn parse_int(input: &mut &str) -> ModalResult<i32> {
    digit1.parse_to().parse_next(input)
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
        let input = r#"[1518-11-01 00:00] Guard #10 begins shift
[1518-11-01 00:05] falls asleep
[1518-11-01 00:25] wakes up
[1518-11-01 00:30] falls asleep
[1518-11-01 00:55] wakes up
[1518-11-01 23:58] Guard #99 begins shift
[1518-11-02 00:40] falls asleep
[1518-11-02 00:50] wakes up
[1518-11-03 00:05] Guard #10 begins shift
[1518-11-03 00:24] falls asleep
[1518-11-03 00:29] wakes up
[1518-11-04 00:02] Guard #99 begins shift
[1518-11-04 00:36] falls asleep
[1518-11-04 00:46] wakes up
[1518-11-05 00:03] Guard #99 begins shift
[1518-11-05 00:45] falls asleep
[1518-11-05 00:55] wakes up"#;
        let result = part1(input).unwrap();
        println!("{result}");
    }

    #[test]
    fn test_part2() {
        let input = r#"[1518-11-01 00:00] Guard #10 begins shift
[1518-11-01 00:05] falls asleep
[1518-11-01 00:25] wakes up
[1518-11-01 00:30] falls asleep
[1518-11-01 00:55] wakes up
[1518-11-01 23:58] Guard #99 begins shift
[1518-11-02 00:40] falls asleep
[1518-11-02 00:50] wakes up
[1518-11-03 00:05] Guard #10 begins shift
[1518-11-03 00:24] falls asleep
[1518-11-03 00:29] wakes up
[1518-11-04 00:02] Guard #99 begins shift
[1518-11-04 00:36] falls asleep
[1518-11-04 00:46] wakes up
[1518-11-05 00:03] Guard #99 begins shift
[1518-11-05 00:45] falls asleep
[1518-11-05 00:55] wakes up"#;
        let result = part2(input).unwrap();
        println!("{result}");
    }

    #[test]
    fn test_parse_starts_shift() {
        let mut input = "Guard #3167 begins shift";
        let event_type = parse_event_type.parse_next(&mut input).unwrap();
        println!("{event_type:?}");
        let mut input = "falls asleep";
        let event_type = parse_event_type.parse_next(&mut input).unwrap();
        println!("{event_type:?}");
        let mut input = "wakes up";
        let event_type = parse_event_type.parse_next(&mut input).unwrap();
        println!("{event_type:?}");
    }

    #[test]
    fn test_parse_timestamp() {
        let mut input = "[1518-07-10 23:54]";
        let event_type = parse_timestamp.parse_next(&mut input);
        dbg!(input, &event_type);
    }

    #[test]
    fn test_parse_event() {
        let mut input = "[1518-07-10 23:54] Guard #3167 begins shift";
        let event_type = parse_event.parse_next(&mut input);
        dbg!(input, &event_type);
    }
}
