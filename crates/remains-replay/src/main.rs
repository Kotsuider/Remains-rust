use remains_data::{CELL, Grid};
use remains_sim::{Input, Point, Support, Water, World};
use std::{env, fs, path::PathBuf};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn bit(s: &str) -> Result<bool> {
    match s {
        "0" => Ok(false),
        "1" => Ok(true),
        _ => Err(format!("invalid bit {s}").into()),
    }
}
fn number(s: &str) -> Result<f64> {
    let x: f64 = s.parse()?;
    if !x.is_finite() {
        return Err("non-finite sample".into());
    }
    Ok(x)
}

fn compare(w: &mut World, grid: &Grid, row: &[&str]) -> Result<Option<String>> {
    if !matches!(row.len(), 17 | 21) || row[1].parse::<u64>()? != w.ticks + 1 {
        return Err(format!("invalid or missing tick at {}", w.ticks + 1).into());
    }
    let horizontal = row[2].parse::<i8>()?;
    if !(-1..=1).contains(&horizontal) {
        return Err("invalid direction".into());
    }
    let input = Input {
        horizontal,
        run: bit(row[3])?,
        dash: row.len() == 21 && bit(row[17])?,
        up: bit(row[4])?,
        jump: bit(row[5])?,
        down: bit(row[6])?,
        double_down: false,
        reset: false,
    };
    w.tick(grid, input);
    let p = w.sample(1.);
    let v = w.velocity();
    let mut diff = Vec::new();
    for (i, (field, actual)) in [
        ("X", p.x),
        ("Y", p.y),
        ("dx", v.x),
        ("dy", v.y),
        ("height", w.height()),
    ]
    .into_iter()
    .enumerate()
    {
        let expected = number(row[i + 7])?;
        if !actual.is_finite() || (expected - actual).abs() > 1e-6 {
            diff.push(format!("{field} AIR={expected} Rust={actual}"))
        }
    }
    let grounded = bit(row[12])?;
    let support = match w.support() {
        Support::Solid => 1,
        Support::Slope | Support::Shelf => 2,
        _ => 0,
    };
    // AIR retains the last material in the air. Only compare it on contact.
    let material = row[13].parse::<i32>()?;
    let ladder = row[14].parse::<i32>()?;
    for (field, expected, actual) in [
        ("stay", grounded, support != 0),
        ("isLaz", ladder != 0, w.support() == Support::Ladder),
        ("inWater", bit(row[15])?, w.water() != Water::Dry),
        ("isPlav", bit(row[16])?, w.water() == Water::Swimming),
    ] {
        if expected != actual {
            diff.push(format!("{field} AIR={expected} Rust={actual}"))
        }
    }
    if grounded && material != support {
        diff.push(format!("stayPhis AIR={material} Rust={support}"))
    }
    if row.len() == 21 {
        if bit(row[18])? != w.flying() {
            diff.push(format!("flying AIR={} Rust={}", row[18], w.flying()));
        }
        for (field, expected, actual) in [
            ("osndx", number(row[19])?, w.carry().x),
            ("osndy", number(row[20])?, w.carry().y),
        ] {
            if (actual - expected).abs() > 1e-6 {
                diff.push(format!("{field} AIR={expected} Rust={actual}"))
            }
        }
    }
    if diff.is_empty() {
        return Ok(None);
    }
    let mut nearby = Vec::new();
    for dy in -2..=1 {
        for dx in -1..=1 {
            let x = p.x + f64::from(dx) * CELL;
            let y = p.y + f64::from(dy) * CELL;
            if let Some(t) = grid.sample(x, y)
                && (t.phis != 0 || t.shelf || t.slope != 0 || t.stair != 0 || t.water)
            {
                nearby.push(format!(
                    "({},{}) phis={} shelf={} slope={} stair={} water={}",
                    (x / CELL) as usize,
                    (y / CELL) as usize,
                    t.phis,
                    t.shelf,
                    t.slope,
                    t.stair,
                    t.water
                ));
            }
        }
    }
    Ok(Some(format!(
        "tick {} {} at ({}, {})\n{}",
        w.ticks,
        diff.join(", "),
        p.x,
        p.y,
        nearby.join("\n")
    )))
}

mod objects;
fn main() -> Result<()> {
    let mut args = env::args_os().skip(1);
    let root = PathBuf::from(args.next().ok_or("usage: remains-replay GAME AIR_LOG")?);
    let log = fs::read_to_string(args.next().ok_or("expected AIR log")?)?;
    let (land, materials) = remains_import::load_land(&root)?;
    objects::verify(&log, &land, &materials)?;
    let mut cases = 0;
    let mut failures = 0;
    let mut done = false;
    let mut current: Option<(&str, Grid, World)> = None;
    let mut first = None;
    for line in log.lines() {
        let row: Vec<_> = line.split_whitespace().collect();
        if matches!(row.first(), Some(&"ROOM" | &"DONE"))
            && let Some((name, _, w)) = current.take()
        {
            if w.ticks == 0 {
                return Err("empty recording".into());
            }
            cases += 1;
            if let Some(msg) = first.take() {
                eprintln!("#{cases} {name} {msg}");
                failures += 1
            } else {
                println!("#{cases} {name} OK ({} ticks)", w.ticks)
            }
        }
        match row.as_slice() {
            ["ROOM", name, x, y] if !done => {
                let room = land
                    .values()
                    .find(|r| r.name == *name)
                    .ok_or("unknown room")?;
                current = Some((
                    room.name.as_str(),
                    room.grid.clone(),
                    World::with_stats(
                        Point {
                            x: number(x)?,
                            y: number(y)?,
                        },
                        materials.player_stats,
                    ),
                ));
            }
            ["SHELF", left, right, top] => {
                let (_, grid, w) = current.as_mut().ok_or("shelf outside room")?;
                let shelf = remains_data::Shelf {
                    left: number(left)?,
                    right: number(right)?,
                    top: number(top)?,
                };
                if shelf.left > shelf.right || w.ticks != 0 {
                    return Err("invalid shelf snapshot".into());
                }
                grid.2.push(shelf);
            }
            ["MOVE", slot, dx, dy] => {
                let (_, grid, _) = current.as_mut().ok_or("move outside room")?;
                let s = grid
                    .2
                    .get_mut(slot.parse::<usize>()?)
                    .ok_or("unknown shelf")?;
                let dx = number(dx)?;
                s.left += dx;
                s.right += dx;
                s.top += number(dy)?;
            }
            ["FLIGHT"] => {
                current
                    .as_mut()
                    .ok_or("flight outside room")?
                    .2
                    .pers_mut()
                    .able_fly = true
            }
            ["LOAD", level] => {
                current
                    .as_mut()
                    .ok_or("load outside room")?
                    .2
                    .pers_mut()
                    .load = level.parse()?
            }
            ["T", ..] => {
                let (_, grid, w) = current.as_mut().ok_or("tick outside room")?;
                let difference = compare(w, grid, &row)?;
                if first.is_none() {
                    first = difference
                }
            }
            ["DONE"] if !done => done = true,
            [
                "ROOM" | "ERROR" | "DONE" | "SHELF" | "MOVE" | "FLIGHT" | "LOAD",
                ..,
            ] => return Err(line.to_owned().into()),
            _ => {}
        }
    }
    if !done || cases == 0 {
        return Err("incomplete AIR log".into());
    }
    if failures != 0 {
        return Err(format!("{failures}/{cases} scenarios differ").into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detect_drift_and_missing_ticks() {
        let mut w = World::default();
        let grid = remains_data::Grid::default();
        let mut row = [
            "T", "1", "0", "0", "0", "0", "0", "220", "301", "0", "1", "70", "0", "0", "0", "0",
            "0",
        ];
        assert!(compare(&mut w, &grid, &row).unwrap().is_none());
        assert!(compare(&mut w, &grid, &row).is_err());
        row[1] = "2";
        assert!(
            compare(&mut w, &grid, &row)
                .unwrap()
                .unwrap()
                .contains("tick 2")
        );
        assert!(number("NaN").is_err());
    }
}
