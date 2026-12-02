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
    events.sort_by_key(|a| a.timestamp);

    let mut asleep_time: BTreeMap<i32, i32> = BTreeMap::new();
    process_events(&events, &mut |guard_id, start_t, end_t| {
        *(asleep_time.entry(guard_id).or_default()) += end_t.minute - start_t.minute;
    })?;

    let max_guard_id = asleep_time
        .iter()
        .max_by(|(_, a), (_, b)| a.cmp(b))
        .map(|(a, _)| *a)
        .ok_or_else(|| anyhow!("no guard found"))?;

    let mut minutes = vec![0; 60];
    process_events(&events, &mut |guard_id, start_ts, end_ts| {
        if guard_id == max_guard_id {
            for minute in start_ts.minute..end_ts.minute {
                minutes[minute as usize] += 1;
            }
        }
    })?;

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
    events.sort_by_key(|a| a.timestamp);

    let mut asleep_time: BTreeMap<(i32, i32), i32> = BTreeMap::new();

    process_events(&events, &mut |guard_id, start_ts, end_ts| {
        for minute in start_ts.minute..end_ts.minute {
            *(asleep_time.entry((guard_id, minute)).or_default()) += 1;
        }
    })?;

    let (max_guard_id, max_minute) = asleep_time
        .iter()
        .max_by(|(_, a), (_, b)| a.cmp(b))
        .map(|(a, _)| *a)
        .ok_or_else(|| anyhow!("no result found"))?;

    Ok(max_guard_id * max_minute)
}

fn process_events<F>(events: &[Event], on_awake: &mut F) -> anyhow::Result<()>
where
    F: FnMut(i32, &Timestamp, &Timestamp),
{
    let mut state = State::Init;
    for event in events.iter() {
        state = match (state, event.event_type) {
            (_, EventType::StartsShift(guard_id)) => {
                Ok::<State, anyhow::Error>(State::Awake(guard_id))
            }
            (State::Asleep(guard_id, timestamp), EventType::WakesUp) => {
                on_awake(guard_id, &timestamp, &event.timestamp);
                Ok(State::Awake(guard_id))
            }
            (State::Asleep(_guard_id, _timestamp), EventType::FallsAsleep) => Ok(state),
            (State::Awake(guard_id), EventType::FallsAsleep) => {
                Ok(State::Asleep(guard_id, event.timestamp))
            }
            (State::Awake(_guard_id), EventType::WakesUp) => Ok(state),
            _ => bail!("invalid transition {state:?} {event:?}"),
        }?;
    }
    Ok(())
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

    const INPUT: &str = r#"[1518-11-01 00:00] Guard #10 begins shift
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

    #[test]
    fn test_part1() -> anyhow::Result<()> {
        let result = part1(INPUT)?;
        assert_eq!(result, 240);
        Ok(())
    }

    #[test]
    fn test_part2() -> anyhow::Result<()> {
        let result = part2(INPUT)?;
        assert_eq!(result, 4455);
        Ok(())
    }
}
