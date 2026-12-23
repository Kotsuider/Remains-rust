use super::{Materials, Result};
use quick_xml::events::BytesStart;
use remains_data::{BoxSpawn, BoxSpec, CELL, WIDTH};
use std::collections::HashMap;

// AIR vis.width / vis.height at construction, measured for the tutorial bank.
// XML scx/scy take precedence. Ignore unmeasured kinds rather than guessing.
fn dimensions(id: &str) -> Option<(f64, f64)> {
    Some(match id {
        "woodbox" | "box" | "mcrate1" | "safe" => (60., 60.),
        "bigbox" => (100., 80.),
        "chest" => (60., 40.),
        "case" | "detonator" => (36., 30.),
        "ammobox" => (36., 27.),
        "explbox" => (38., 30.),
        "instr1" => (75., 51.),
        "instr2" => (73., 49.),
        "radbarrel" => (40., 57.),
        "weapbox" => (48., 78.),
        "weapcase" => (98., 34.),
        "work" => (80., 37.),
        "couch" => (80., 20.),
        "table" => (62., 40.),
        "wallcab" => (32., 40.),
        "medbox" => (38., 38.),
        "knop1" => (24., 40.),
        "term" | "term1" | "term2" | "term3" | "knop2" | "wallsafe" => (40., 40.),
        _ => return None,
    })
}

// @as3 partial fe.loc.Box.Box | Physical definitions. Random contents and scripts pending.
pub fn definition(id: &str, a: &HashMap<String, String>) -> Result<Option<BoxSpec>> {
    if a.get("tip").map(String::as_str) != Some("box") {
        return Ok(None);
    }
    let Some((w, h)) = dimensions(id) else {
        return Ok(None);
    };
    let val = |name: &str, default: f64| -> Result<f64> {
        let v = a
            .get(name)
            .map(|s| s.parse::<f64>())
            .transpose()?
            .unwrap_or(default);
        if !v.is_finite() {
            return Err(format!("invalid {id}.{name}").into());
        }
        Ok(v)
    };
    let width = val("scx", w)?;
    let height = val("scy", h)?;
    let fixed = val("wall", 0.)? > 0.;
    let mass = if a.contains_key("massa") {
        val("massa", 0.)? / 50.
    } else {
        width * height * height / 250000. * val("massaMult", 1.)?
    };
    if width <= 0. || height <= 0. || mass <= 0. {
        return Err(format!("invalid box {id}").into());
    }
    Ok(Some(BoxSpec {
        id: id.into(),
        width,
        height,
        mass,
        fixed,
        cells: val("size", 1.)?.max(1.),
        buoyancy: val("plav", 1.)?,
        shelf: (!fixed && width >= 40.) || a.contains_key("shelf"),
    }))
}

// @as3 partial fe.loc.Location.createObj | Fixed XML placements of Box objects.
pub fn placement(
    node: &BytesStart<'_>,
    materials: &Materials,
    mirror: bool,
) -> Result<Option<BoxSpawn>> {
    let Some(id) = node.try_get_attribute("id")? else {
        return Ok(None);
    };
    let Some(spec) = materials.boxes.get(id.unescape_value()?.as_ref()) else {
        return Ok(None);
    };
    let coord = |key: &str| -> Result<f64> {
        Ok(node
            .try_get_attribute(key)?
            .ok_or("missing object position")?
            .unescape_value()?
            .parse::<i32>()? as f64)
    };
    let x = coord("x")? + spec.cells / 2.;
    Ok(Some(BoxSpawn {
        spec: spec.clone(),
        contents: Vec::new(),
        x: if mirror { WIDTH as f64 - x } else { x } * CELL,
        y: (coord("y")? + 1.) * CELL - 1.,
    }))
}
