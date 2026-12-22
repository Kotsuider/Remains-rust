use super::*;

// @as3 ported fe.unit.UnitDron.save | Rust implementation with shared game objects.
pub(super) fn unit_dron_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    saves::extend_save(c, me, "UnitDron", &["tr", "weap"])
}

// @as3 ported fe.unit.UnitDron.forces | Rust implementation with shared game objects.
pub(super) fn unit_dron_forces(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if get_bool(c, &me, "isFly")? {
        if ((get_num(c, &me, "t_throw")? <= 0.0)
            && c.truth(c.bin(
                ">",
                c.bin(
                    "+",
                    N(get_num(c, &me, "dx")? * get_num(c, &me, "dx")?),
                    N(get_num(c, &me, "dy")? * get_num(c, &me, "dy")?),
                ),
                N(get_num(c, &me, "maxSpeed")? * get_num(c, &me, "maxSpeed")?),
            )))
        {
            c.set(c.get(me.clone(), "spd")?, "x", c.get(me.clone(), "dx")?)?;
            c.set(c.get(me.clone(), "spd")?, "y", c.get(me.clone(), "dy")?)?;
            c.call(
                me.clone(),
                "norma",
                vec![c.get(me.clone(), "spd")?, c.get(me.clone(), "maxSpeed")?],
            )?;
            c.set(me.clone(), "dx", c.get(c.get(me.clone(), "spd")?, "x")?)?;
            c.set(me.clone(), "dy", c.get(c.get(me.clone(), "spd")?, "y")?)?;
        }
        if get_bool(c, &me, "isPlav")? {
            {
                let receiver = me.clone();
                let field = "dy";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("*", old, N(0.9)))?;
            }
            {
                let receiver = me.clone();
                let field = "dx";
                let old = c.get(receiver.clone(), field)?;
                c.set(receiver, field, c.bin("*", old, N(0.9)))?;
            }
        }
    } else {
        c.call_super(me.clone(), "UnitDron", "forces", vec![])?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitGutsy.forces | Rust implementation with shared game objects.
pub(super) fn unit_gutsy_forces(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call_super(me.clone(), "UnitGutsy", "forces", vec![])?;
    if ((get_num(c, &me, "sost")? < 3.0) && (get_num(c, &me, "dy")? > 0.0)) {
        {
            let receiver = me.clone();
            let field = "dy";
            let old = c.get(receiver.clone(), field)?;
            c.set(receiver, field, c.bin("*", old, N(0.9)))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitNecros.forces | Rust implementation with shared game objects.
pub(super) fn unit_necros_forces(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    flight(c, me, Flyer::Necros)
}

// @as3 ported fe.unit.UnitPet.forces | Rust implementation with shared game objects.
pub(super) fn unit_pet_forces(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    flight(c, me, Flyer::Pet)
}

// @as3 ported fe.unit.UnitPet.visDetails | Rust implementation with shared game objects.
pub(super) fn unit_pet_vis_details(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    c.call_super(me.clone(), "UnitPet", "visDetails", vec![])?;
    c.call(
        c.get(c.get(c.class("World"), "w")?, "gui")?,
        "setPet",
        vec![],
    )?;
    Ok(U)
}

// @as3 ported fe.unit.UnitPet.visCelUnit | Rust implementation with shared game objects.
pub(super) fn unit_pet_vis_cel_unit(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = arg(args, 0);
    Ok(B(c.truth(c.call(
        c.get(me.clone(), "loc")?,
        "isLine",
        vec![
            c.get(me.clone(), "X")?,
            N(get_num(c, &me, "Y")? - 30.0),
            c.get(arg_1.clone(), "X")?,
            N(get_num(c, &arg_1, "Y")? - (get_num(c, &arg_1, "scY")? / 2.0)),
        ],
    )?)))
}

// @as3 ported fe.unit.UnitSpectre.forces | Rust implementation with shared game objects.
pub(super) fn unit_spectre_forces(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    flight(c, me, Flyer::Spectre)
}

// @as3 ported fe.unit.UnitSpectre.command | Rust implementation with shared game objects.
pub(super) fn unit_spectre_command(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let arg_1 = c.coerce(arg(args, 0), "String");
    if c.equal(arg_1.clone(), s("show")) {
        c.set(c.get(me.clone(), "vis")?, "visible", B(true))?;
        c.call(
            c.get(me.clone(), "loc")?,
            "lighting",
            vec![c.get(me.clone(), "X")?, c.get(me.clone(), "Y")?],
        )?;
    }
    Ok(U)
}

// @as3 ported fe.unit.UnitSpriteBot.forces | Rust implementation with shared game objects.
pub(super) fn unit_sprite_bot_forces(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    flight(c, me, Flyer::SpriteBot)
}

// @as3 ported fe.unit.UnitVortex.forces | Rust implementation with shared game objects.
pub(super) fn unit_vortex_forces(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    flight(c, me, Flyer::Vortex)
}

#[derive(Clone, Copy, PartialEq)]
enum Flyer {
    Pet,
    Spectre,
    Vortex,
    Necros,
    SpriteBot,
}
fn flight(c: &Runtime, me: V, kind: Flyer) -> Result<V> {
    use Flyer::*;
    if !get_bool(c, &me, "isFly")? {
        let owner = match kind {
            Pet => "UnitPet",
            Spectre => "UnitSpectre",
            Vortex => "UnitVortex",
            Necros => "UnitNecros",
            SpriteBot => "UnitSpriteBot",
        };
        c.call_super(me, owner, "forces", vec![])?;
        return Ok(U);
    }
    let num = |key| get_num(c, &me, key);
    let (mut dx, mut dy) = (num("dx")?, num("dy")?);
    let limit = num("maxSpeed")?;
    if kind == SpriteBot
        || dx * dx + dy * dy > limit * limit
        || (kind == Necros && num("rasst2")? < 10000.)
    {
        let drag = if matches!(kind, SpriteBot | Vortex) {
            0.95
        } else {
            0.8
        };
        dx *= drag;
        dy *= drag;
    }
    if kind == Necros {
        if num("aiState")? != 1. {
            dx *= 0.8;
            dy *= 0.8;
        }
    } else if kind != SpriteBot && get_bool(c, &me, "isPlav")? {
        dx *= 0.9;
        dy *= 0.9;
        if kind == Pet && get_bool(c, &me, "mater")? {
            dy += get_num(c, &c.class("World"), "ddy")? * num("ddyPlav")?;
        }
    }
    c.set(me.clone(), "dx", N(dx))?;
    c.set(me, "dy", N(dy))?;
    Ok(U)
}
