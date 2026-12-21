use super::{Result, number};
use remains_import::{Land, Materials};
use remains_sim::{
    Input, Point, Support, World,
    objects::{CrateBody, Objects},
};

pub fn verify(log: &str, land: &Land, materials: &Materials) -> Result<()> {
    if !log.lines().any(|l| l.starts_with("BOX ")) {
        return Ok(());
    }
    let mut placed = Vec::new();
    for (&(x, y), room) in land {
        let objects = Objects::spawn(&mut room.grid.clone());
        for (spawn, b) in room.grid.1.boxes.iter().zip(objects.bodies) {
            placed.push((format!("loc{x}_{y}"), spawn, b));
        }
    }
    let total = placed.len();
    let mut mismatches = 0;
    let mut current = None;
    let mut tick = 0;
    let mut cases = 0;
    let grid = &land.get(&(4, 1)).ok_or("missing pool room")?.grid;
    let mut pool = grid.clone();
    let mut objects = Objects::spawn(&mut pool);
    let mut rider = World::with_stats(Point { x: 640., y: 370. }, materials.player_stats);
    let mut rides = 0;
    for line in log.lines() {
        let row: Vec<_> = line.split_whitespace().collect();
        match row.as_slice() {
            ["OBJECT", room, id, x, y, values @ ..] if materials.boxes.contains_key(*id) => {
                let (x, y) = (number(x)?, number(y)?);
                if let Some(i) = placed
                    .iter()
                    .position(|(r, s, _)| r == room && s.spec.id == *id && s.x == x && s.y == y)
                {
                    let (_, _, b) = placed.swap_remove(i);
                    let actual = [
                        b.pos.x,
                        b.pos.y,
                        b.spec.width,
                        b.spec.height,
                        b.spec.mass,
                        f64::from(b.spec.shelf),
                        b.spec.buoyancy,
                    ];
                    if let Err(e) = compare(values, &actual) {
                        eprintln!("{room} {id} ({x},{y}) {e}");
                        mismatches += 1;
                    }
                } else {
                    eprintln!("Missing {room} {id} ({x},{y})");
                    mismatches += 1;
                }
            }
            ["BOX", id, x, y, dx, dy] => {
                if current.is_some() && tick != 160 {
                    return Err("incomplete box trace".into());
                }
                let mut b = CrateBody::new(
                    materials.boxes.get(*id).ok_or("unknown box")?.clone(),
                    Point {
                        x: number(x)?,
                        y: number(y)?,
                    },
                );
                b.speed = Point {
                    x: number(dx)?,
                    y: number(dy)?,
                };
                current = Some(b);
                tick = 0;
                cases += 1;
            }
            ["B", n, values @ ..] => {
                let b = current.as_mut().ok_or("missing BOX header")?;
                tick += 1;
                if n.parse::<u32>()? != tick {
                    return Err("box tick out of order".into());
                }
                b.tick(grid, &[]);
                let actual = [
                    b.pos.x,
                    b.pos.y,
                    b.speed.x,
                    b.speed.y,
                    f64::from(b.grounded),
                    f64::from(b.wet),
                    f64::from(b.submerged),
                    f64::from(b.floating),
                ];
                compare(values, &actual).map_err(|e| format!("box #{cases} tick {tick} {e}"))?;
            }
            ["R", n, values @ ..] => {
                rides += 1;
                if n.parse::<u32>()? != rides {
                    return Err("rider tick out of order".into());
                }
                rider.tick(&pool, Input::default());
                rider.step_objects(&mut pool, &mut objects);
                let b = objects
                    .bodies
                    .iter()
                    .find(|b| b.spec.id == "woodbox" && b.pos.x < 700.)
                    .ok_or("missing floating box")?;
                compare(
                    values,
                    &[
                        rider.sample(1.).y,
                        rider.velocity().y,
                        f64::from(rider.support() != Support::Air),
                        b.pos.y,
                        b.speed.y,
                        f64::from(b.floating),
                    ],
                )
                .map_err(|e| format!("rider tick {rides} {e}"))?;
            }
            _ => {}
        }
    }
    if rides != 0 || log.lines().any(|l| l.starts_with("RIDER ")) {
        if rides != 120 {
            return Err("incomplete rider trace".into());
        }
        println!("Floating box with rider OK ({rides} ticks)");
    }
    if tick != 160 || cases != 4 {
        return Err("expected four 160-tick box traces".into());
    }
    println!("{cases} box trajectories OK ({} ticks)", cases * 160);
    for (r, s, _) in &placed {
        eprintln!("Extra {r} {} ({},{})", s.spec.id, s.x, s.y)
    }
    if mismatches > 0 || !placed.is_empty() {
        return Err("object placement mismatch".into());
    }
    println!("{total} box placements OK");
    Ok(())
}

fn compare(values: &[&str], actual: &[f64]) -> Result<()> {
    if values.len() != actual.len() {
        return Err("invalid box record".into());
    }
    for (index, (expected, v)) in values.iter().zip(actual).enumerate() {
        if !v.is_finite() || (number(expected)? - v).abs() > 1e-6 {
            return Err(format!("field {index} AIR={expected} Rust={v}").into());
        }
    }
    Ok(())
}
