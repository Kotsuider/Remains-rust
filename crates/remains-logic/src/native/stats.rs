//! Rewritten armor, coordinate, inventory, and `Pers` stat/XP methods (migrated from `generated::block_08`).

use crate::native::{
    arg, arg_i32, arg_opt_str, get_i32, get_num, is_instance, is_nullish, set_prop, to_i32,
};
use crate::{Result, Runtime, V, V::*, s};

const DEBUG_AMMO_COUNT: f64 = 10_000.0;

const GG_JUMP_DEFAULTS: &[(&str, f64)] = &[("jumpdy", 12.0), ("djumpdy", 6.0), ("maxdjumpp", 10.0)];

const PERS_CORE_DEFAULTS: &[(&str, f64)] = &[
    ("maxOd", 75.0),
    ("kickDestroy", 30.0),
    ("stamRes", 2.0),
    ("recMana", 0.025),
    ("levitDMana", 5.0),
    ("levitDManaUp", 20.0),
    ("runSpeedMult", 2.0),
    ("petHP", 50.0),
    ("petDam", 2.0),
    ("petRes", 30.0),
    ("petSkin", 0.0),
    ("petVulner", 1.0),
    ("owlHP", 200.0),
    ("owlDam", 3.0),
    ("owlSkin", 5.0),
    ("owlVulner", 1.0),
    ("maxmW", 7.0),
    ("maxmM", 3.0),
    ("maxm1", 40.0),
    ("maxm2", 1000.0),
    ("maxm3", 500.0),
];

const GG_COMBAT_DEFAULTS: &[(&str, f64)] = &[
    ("radX", 1.0),
    ("dexter", 1.0),
    ("dodgePlus", 0.0),
    ("armor", 0.0),
    ("marmor", 0.0),
    ("skin", 0.0),
    ("critCh", 0.0),
    ("critDamMult", 2.0),
    ("knocked", 1.0),
    ("shitArmor", 20.0),
    ("tormoz", 1.0),
    ("stealthMult", 1.0),
    ("allVulnerMult", 1.0),
    ("precMultCont", 1.0),
    ("rapidMultCont", 1.0),
    ("levitOn", 0.0),
    ("atkPoss", 1.0),
    ("runForever", 0.0),
    ("attackForever", 0.0),
    ("zaput", 0.0),
    ("activateTrap", 2.0),
    ("mordaN", 1.0),
    ("ddyPlav", 1.0),
    ("relat", 0.0),
    ("eyeMind", 0.0),
    ("isFetter", 0.0),
];

const PERS_MULT_DEFAULTS: &[(&str, f64)] = &[
    ("allSpeedMult", 1.0),
    ("allPrecMult", 1.0),
    ("allDamMult", 1.0),
    ("allDManaMult", 1.0),
    ("warlockDManaMult", 1.0),
    ("meleeSpdMult", 1.0),
    ("meleeDamMult", 1.0),
    ("gunsDamMult", 1.0),
    ("spellsDamMult", 1.0),
    ("visiMult", 1.0),
    ("h2oPlav", 1.0),
    ("speedPlavMult", 1.0),
    ("punchDamMult", 1.0),
    ("metaMult", 1.0),
    ("reloadMult", 1.0),
    ("recoilMult", 1.0),
    ("healMult", 0.4),
    ("stamRun", 1.0),
    ("pipEmpVulner", 3.0),
    ("damPony", 1.0),
    ("damZombie", 1.0),
    ("damRobot", 1.0),
    ("damInsect", 1.0),
    ("damMonster", 1.0),
    ("damAlicorn", 1.0),
    ("manaMin", 0.0),
    ("recManaMin", 0.0),
    ("reanimHp", 0.0),
    ("mazilAdd", 0.0),
];

const PERS_EXTRA_DEFAULTS: &[(&str, f64)] = &[
    ("possLockPick", 0.0),
    ("spellsPoss", 1.0),
    ("infravis", 0.0),
    ("lastCh", 0.0),
    ("freel", 0.0),
    ("telemaster", 0.0),
    ("dropTre", 0.0),
    ("modAnalis", 0.0),
    ("modTarget", 0.0),
    ("modMetal", 0.0),
    ("upChance", 0.0),
    ("ableFly", 0.0),
];

/// Global difficulty tuning parameters applied by `Pers.setGlobalDif`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DifficultyPreset {
    pub beg_hp: f64,
    pub lvl_hp: f64,
    pub organ_mult: f64,
    pub die_damage: f64,
    pub crit_heal: f64,
    pub tele_mana: f64,
    pub price_organ_blood: f64,
    pub price_rad: f64,
    pub price_cut_poison: f64,
    pub dif_caps_mult: f64,
    pub him_bad_dif: f64,
    pub pet_res: f64,
    pub hardcore_caps: Option<(f64, f64)>,
}

/// Return the difficulty preset for difficulty index `0..=4`.
#[inline]
pub(crate) fn difficulty_preset(dif: i32) -> Option<DifficultyPreset> {
    Some(match dif {
        0 => DifficultyPreset {
            beg_hp: 200.0,
            lvl_hp: 25.0,
            organ_mult: 0.2,
            die_damage: 0.0,
            crit_heal: 0.2,
            tele_mana: 0.0,
            price_organ_blood: 0.5,
            price_rad: 1.0,
            price_cut_poison: 4.0,
            dif_caps_mult: 1.0,
            him_bad_dif: 1.0,
            pet_res: 20.0,
            hardcore_caps: None,
        },
        1 => DifficultyPreset {
            beg_hp: 150.0,
            lvl_hp: 25.0,
            organ_mult: 0.5,
            die_damage: 0.0,
            crit_heal: 0.2,
            tele_mana: 0.0,
            price_organ_blood: 0.5,
            price_rad: 1.0,
            price_cut_poison: 4.0,
            dif_caps_mult: 1.0,
            him_bad_dif: 1.0,
            pet_res: 20.0,
            hardcore_caps: None,
        },
        2 => DifficultyPreset {
            beg_hp: 100.0,
            lvl_hp: 20.0,
            organ_mult: 1.0,
            die_damage: 0.15,
            crit_heal: 0.2,
            tele_mana: 0.5,
            price_organ_blood: 0.5,
            price_rad: 1.0,
            price_cut_poison: 4.0,
            dif_caps_mult: 1.0,
            him_bad_dif: 1.3,
            pet_res: 30.0,
            hardcore_caps: None,
        },
        3 => DifficultyPreset {
            beg_hp: 70.0,
            lvl_hp: 15.0,
            organ_mult: 1.0,
            die_damage: 0.25,
            crit_heal: 0.1,
            tele_mana: 1.0,
            price_organ_blood: 1.0,
            price_rad: 1.5,
            price_cut_poison: 6.0,
            dif_caps_mult: 1.0,
            him_bad_dif: 2.0,
            pet_res: 60.0,
            hardcore_caps: Some((20.0, 0.75)),
        },
        4 => DifficultyPreset {
            beg_hp: 40.0,
            lvl_hp: 10.0,
            organ_mult: 1.0,
            die_damage: 0.35,
            crit_heal: 0.1,
            tele_mana: 1.0,
            price_organ_blood: 1.0,
            price_rad: 1.5,
            price_cut_poison: 6.0,
            dif_caps_mult: 0.5,
            him_bad_dif: 2.5,
            pet_res: 90.0,
            hardcore_caps: Some((15.0, 0.5)),
        },
        _ => return None,
    })
}

/// Compute effective armor multiplier; armor degrades linearly below 50% HP.
#[inline]
pub(crate) fn armor_wear_factor(hp: f64, maxhp: f64) -> f64 {
    if hp < maxhp / 2.0 {
        0.5 + hp / maxhp
    } else {
        1.0
    }
}

/// Map a `[0, 1)` RNG sample into a 1-based slot index in `1..=count`.
#[inline]
pub(crate) fn random_slot_index(rand01: f64, count: f64) -> f64 {
    (rand01 * count + 1.0).floor()
}

/// Distance score used by `Invent.getMed` to pick the closest organ-healing item.
#[inline]
pub(crate) fn med_heal_score(heal_amount: f64, deficit: f64) -> f64 {
    (heal_amount - deficit + 25.0).abs()
}

/// Check whether inventory stock (plus vault stock when at base) satisfies `need`.
#[inline]
pub(crate) fn has_enough_stock(kol: f64, vault: f64, at_base: bool, need: f64) -> bool {
    let available = if at_base { kol + vault } else { kol };
    available >= need
}

/// Map raw skill points to discrete skill tier `0..=5`.
#[inline]
pub(crate) fn skill_level(points: i32) -> i32 {
    match points {
        20.. => 5,
        14..=19 => 4,
        9..=13 => 3,
        5..=8 => 2,
        2..=4 => 1,
        _ => 0,
    }
}

/// Return the bonus tier awarded strictly on exact skill milestone thresholds.
#[inline]
pub(crate) fn skill_bonus_at(points: i32) -> i32 {
    match points {
        20 => 5,
        14 => 4,
        9 => 3,
        5 => 2,
        2 => 1,
        _ => 0,
    }
}

/// Return whether a skill id belongs to the post-specialization trio.
#[inline]
pub(crate) fn is_post_skill(name: &str) -> bool {
    matches!(name, "attack" | "defense" | "knowl")
}

/// Determine post-specialization skill tier from a threshold table.
#[inline]
pub(crate) fn post_skill_level(points: i32, thresholds: &[f64]) -> i32 {
    let p = f64::from(points);
    let Some(&first) = thresholds.first() else {
        return 0;
    };
    if p < first {
        return 0;
    }
    let mut level = 0i32;
    for (idx, &threshold) in thresholds.iter().enumerate() {
        if p >= threshold {
            level = (idx + 1) as i32;
        }
    }
    level
}

/// Compute cumulative XP required for `level` using the rounded scaling curve.
#[inline]
pub(crate) fn xp_for_level(level: i32, xp_delta: f64) -> i32 {
    let lvl = f64::from(level);
    let mult = if level > 10 {
        (lvl - 10.0) / 30.0 + 1.0
    } else {
        1.0
    };
    let raw = xp_delta * lvl * (lvl + 1.0) / 2.0 * mult * mult / 1000.0;
    to_i32((raw + 0.5).floor() * 1000.0)
}

/// Compute legacy v0.6 cumulative XP required for `level`.
#[inline]
pub(crate) fn xp_for_level_v06(level: i32, xp_delta: f64) -> i32 {
    let lvl = f64::from(level);
    to_i32(xp_delta * lvl * (lvl + 1.0) / 2.0)
}

/// Return true when a stat modifier is an identity no-op (`add 0` or `mult 1`).
#[inline]
pub(crate) fn is_noop_factor(op: Option<&str>, val: f64) -> bool {
    matches!((op, val), (Some("add"), v) if v == 0.0)
        || matches!((op, val), (Some("mult"), v) if v == 1.0)
}

/// Map current/max HP into injury stage `0..=4` (higher means more damaged).
#[inline]
pub(crate) fn injury_stage(hp: f64, max_hp: f64) -> f64 {
    4.0 - (hp / max_hp * 4.0).ceil()
}

/// Return true unless the organ HP is critically low (`<= 1.0`), preserving `NaN` behavior.
#[inline]
pub(crate) fn is_organ_healthy(hp: f64) -> bool {
    hp.is_nan() || hp > 1.0
}

fn set_nums(c: &Runtime, obj: &V, pairs: &[(&str, f64)]) -> Result<()> {
    for &(key, value) in pairs {
        set_prop(c, obj, key, N(value))?;
    }
    Ok(())
}

fn equipped_id(c: &Runtime, gg: &V, field: &str) -> Result<V> {
    let equipped = c.get(gg.clone(), field)?;
    if c.truth(equipped.clone()) {
        c.get(equipped, "id")
    } else {
        Ok(s(""))
    }
}

fn clamp_hp_field(c: &Runtime, me: &V, field: &str, max_val: &V) -> Result<()> {
    let cur = c.get(me.clone(), field)?;
    if c.truth(c.bin(">", cur, max_val.clone())) {
        set_prop(c, me, field, max_val.clone())?;
    }
    Ok(())
}

fn fill_ammo_bucket(
    c: &Runtime,
    arr: &V,
    me: &V,
    items: &mut Option<V>,
    bucket: &str,
) -> Result<()> {
    let list = c.get(arr.clone(), bucket)?;
    for entry in c.items(list, true)? {
        let map = match items {
            Some(v) => v.clone(),
            None => {
                let v = c.get(me.clone(), "items")?;
                *items = Some(v.clone());
                v
            }
        };
        let id = c.text(c.get(entry, "id")?);
        let slot = c.get(map, &id)?;
        set_prop(c, &slot, "kol", N(DEBUG_AMMO_COUNT))?;
    }
    Ok(())
}

// @as3 ported fe.unit.Armor.setArmor | Apply active armor stats scaled by durability to owner.
pub(crate) fn armor_set_armor(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let owner = c.get(me.clone(), "owner")?;
    if c.truth(owner.clone()) && c.truth(c.get(me.clone(), "active")?) {
        let hp = get_num(c, &me, "hp")?;
        let maxhp = get_num(c, &me, "maxhp")?;
        let factor = armor_wear_factor(hp, maxhp);
        let armor = get_num(c, &me, "armor")? * factor;
        set_prop(c, &owner, "armor", N(armor))?;
        let marmor = get_num(c, &me, "marmor")? * factor;
        set_prop(c, &owner, "marmor", N(marmor))?;
        let qual = get_num(c, &me, "armor_qual")? * factor;
        set_prop(c, &owner, "armor_qual", N(qual))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Armor.needComp | Return components needed for the next armor upgrade level.
pub(crate) fn armor_need_comp(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let upd = c.get(c.get(me.clone(), "xml")?, "upd")?;
    let lvl = c.get(me, "lvl")?;
    let next_key = c.text(c.bin("+", lvl, N(1.0)));
    let node = c.get(upd, &next_key)?;
    if c.truth(node.clone()) {
        Ok(N(f64::from(get_i32(c, &node, "@kol")?)))
    } else {
        Ok(N(0.0))
    }
}

// @as3 ported fe.unit.Coord.rndOpened | Mark all slots opened then randomly close `kolClosed` slots.
pub(crate) fn coord_rnd_opened(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let kol_all = get_num(c, &me, "kolAll")?;
    let mut opened: Option<V> = None;
    let mut i = 1.0;
    while i <= kol_all {
        c.tick()?;
        let map = match &opened {
            Some(v) => v.clone(),
            None => {
                let v = c.get(me.clone(), "opened")?;
                opened = Some(v.clone());
                v
            }
        };
        set_prop(c, &map, &c.text(N(i)), B(true))?;
        i += 1.0;
    }
    let kol_closed = get_num(c, &me, "kolClosed")?;
    let mut j = 1.0;
    while j <= kol_closed {
        c.tick()?;
        let slot = random_slot_index(c.random(), kol_all);
        let map = match &opened {
            Some(v) => v.clone(),
            None => {
                let v = c.get(me.clone(), "opened")?;
                opened = Some(v.clone());
                v
            }
        };
        set_prop(c, &map, &c.text(N(slot)), B(false))?;
        j += 1.0;
    }
    Ok(U)
}

// @as3 ported fe.unit.Invent.getMed | Find owned organ-healing item whose heal matches organ deficit.
pub(crate) fn invent_get_med(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let organ = arg_i32(c, args, 0, 0);
    let hp_field = match organ {
        1 => "headHP",
        2 => "torsHP",
        3 => "legsHP",
        _ => return Ok(s("")),
    };
    let pers = c.get(c.get(me.clone(), "gg")?, "pers")?;
    let deficit = get_num(c, &pers, "inMaxHP")? - get_num(c, &pers, hp_field)?;
    let list = c.get(c.get(c.class("AllData"), "d")?, "item")?;
    let mut items_map: Option<V> = None;
    let mut best_diff = 10_000.0;
    let mut best_id = String::new();

    for item in c.items(list, true)? {
        if !c.equal(c.get(item.clone(), "@heal")?, s("organ")) {
            continue;
        }
        let id = c.get(item.clone(), "@id")?;
        let id_text = c.text(id);
        let map = match &items_map {
            Some(v) => v.clone(),
            None => {
                let v = c.get(me.clone(), "items")?;
                items_map = Some(v.clone());
                v
            }
        };
        let entry = c.get(map, &id_text)?;
        if get_num(c, &entry, "kol")? <= 0.0 {
            continue;
        }
        let minmed = c.get(item.clone(), "@minmed")?;
        let minmed_len = c.call(minmed.clone(), "length", vec![])?;
        if !c.equal(minmed_len, N(0.0)) {
            let medic = c.get(pers.clone(), "medic")?;
            if !c.truth(c.bin("<=", minmed, medic)) {
                continue;
            }
        }
        let horgan = c.get(item, "@horgan")?;
        let horgan_len = c.call(horgan.clone(), "length", vec![])?;
        let heal_amount = if c.truth(horgan_len) {
            c.num(horgan)
        } else {
            0.0
        };
        let score = med_heal_score(heal_amount, deficit);
        if score < best_diff {
            best_diff = score;
            best_id = id_text;
        }
    }
    Ok(S(best_id))
}

// @as3 ported fe.unit.Invent.plusItem | Increment item count and update new-item badge and timestamp.
pub(crate) fn invent_plus_item(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let item_id = c.coerce(arg(args, 0), "String");
    let amount = arg_i32(c, args, 1, 1);
    let key = c.text(item_id.clone());
    let entry = c.get(c.get(me, "items")?, &key)?;
    if is_nullish(&entry) {
        let _ = c.global("trace", vec![s("Ошибка увеличения количества"), item_id])?;
        return Ok(U);
    }
    let old_kol = c.get(entry.clone(), "kol")?;
    if !c.equal(item_id, s("money")) {
        if c.equal(old_kol.clone(), N(0.0)) {
            set_prop(c, &entry, "nov", N(1.0))?;
        } else if c.equal(c.get(entry.clone(), "nov")?, N(0.0)) {
            set_prop(c, &entry, "nov", N(2.0))?;
        }
        let now = c.call(c.create("Date", vec![])?, "getTime", vec![])?;
        set_prop(c, &entry, "dat", now)?;
    }
    set_prop(c, &entry, "kol", c.bin("+", old_kol, N(f64::from(amount))))?;
    Ok(U)
}

// @as3 ported fe.unit.Invent.checkKol | Check whether inventory (plus vault at base) has enough stock.
pub(crate) fn invent_check_kol(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let item_id = c.text(c.coerce(arg(args, 0), "String"));
    let need = f64::from(arg_i32(c, args, 1, 1));
    let world = c.get(c.class("World"), "w")?;
    let loc = c.get(world, "loc")?;
    let at_base = c.truth(loc.clone()) && c.truth(c.get(loc, "base")?);
    let entry = c.get(c.get(me, "items")?, &item_id)?;
    let kol = get_num(c, &entry, "kol")?;
    let vault = if at_base {
        get_num(c, &entry, "vault")?
    } else {
        0.0
    };
    Ok(B(has_enough_stock(kol, vault, at_base, need)))
}

// @as3 ported fe.unit.Invent.takeScript | Start the current land's item script for `id` if present.
pub(crate) fn invent_take_script(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let key = c.text(c.coerce(arg(args, 0), "String"));
    let scripts = c.get(c.get(c.get(c.class("World"), "w")?, "land")?, "itemScripts")?;
    let script = c.get(scripts, &key)?;
    if c.truth(script.clone()) {
        c.call(script, "start", vec![])?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Invent.getKolAmmos | Reset and recount total ammo counts grouped by base type.
pub(crate) fn invent_get_kol_ammos(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let ammos = c.get(me.clone(), "ammos")?;
    for key in c.items(ammos.clone(), false)? {
        set_prop(c, &ammos, &c.text(key), N(0.0))?;
    }
    let items = c.get(me, "items")?;
    for item in c.items(items, true)? {
        let base = c.get(item.clone(), "base")?;
        if !c.equal(base.clone(), s("")) {
            let key = c.text(base);
            let old = c.get(ammos.clone(), &key)?;
            let kol = c.get(item, "kol")?;
            set_prop(c, &ammos, &key, c.bin("+", old, kol))?;
        }
    }
    Ok(U)
}

// @as3 ported fe.unit.Invent.addAllAmmo | Grant 10000 of every ammo and explosive item from `LootGen`.
pub(crate) fn invent_add_all_ammo(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let arr = c.get(c.class("LootGen"), "arr")?;
    let mut items: Option<V> = None;
    fill_ammo_bucket(c, &arr, &me, &mut items, "a")?;
    fill_ammo_bucket(c, &arr, &me, &mut items, "e")?;
    Ok(U)
}

// @as3 ported fe.unit.Invent.save | Serialize weapons, armors, favorites, items, vault, and equipment.
pub(crate) fn invent_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let data = c.create("Object", vec![])?;
    let weapons_out = c.create("Array", vec![])?;
    let armors_out = c.create("Array", vec![])?;
    let fav_out = c.create("Array", vec![])?;
    let items_out = c.create("Array", vec![])?;
    let vault_out = c.create("Array", vec![])?;
    set_prop(c, &data, "weapons", weapons_out.clone())?;
    set_prop(c, &data, "armors", armors_out.clone())?;
    set_prop(c, &data, "fav", fav_out.clone())?;
    set_prop(c, &data, "items", items_out.clone())?;
    set_prop(c, &data, "vault", vault_out.clone())?;

    let weapons = c.get(me.clone(), "weapons")?;
    for key_v in c.items(weapons.clone(), false)? {
        let key = c.text(key_v);
        let w = c.get(weapons.clone(), &key)?;
        if is_instance(c, &w, "Weapon") {
            let entry = c.object(&[
                ("id", c.get(w.clone(), "id")?),
                ("hp", c.get(w.clone(), "hp")?),
                ("hold", c.get(w.clone(), "hold")?),
                ("ammo", c.get(w.clone(), "ammo")?),
                ("respect", c.get(w.clone(), "respect")?),
                ("variant", c.get(w, "variant")?),
            ]);
            set_prop(c, &weapons_out, &key, entry)?;
        }
    }

    let armors = c.get(me.clone(), "armors")?;
    for key_v in c.items(armors.clone(), false)? {
        let key = c.text(key_v);
        let a = c.get(armors.clone(), &key)?;
        if is_instance(c, &a, "Armor") {
            let entry = c.object(&[
                ("id", c.get(a.clone(), "id")?),
                ("hp", c.get(a.clone(), "hp")?),
                ("lvl", c.get(a, "lvl")?),
            ]);
            set_prop(c, &armors_out, &key, entry)?;
        }
    }

    let fav = c.get(me.clone(), "fav")?;
    for key_v in c.items(fav.clone(), false)? {
        let key = c.text(key_v);
        let val = c.get(fav.clone(), &key)?;
        set_prop(c, &fav_out, &key, val)?;
    }

    let items = c.get(me.clone(), "items")?;
    for key_v in c.items(items.clone(), false)? {
        let key = c.text(key_v);
        if key.is_empty() {
            continue;
        }
        let item = c.get(items.clone(), &key)?;
        let kol = c.get(item.clone(), "kol")?;
        set_prop(c, &items_out, &key, kol)?;
        let vault = c.get(item, "vault")?;
        if c.truth(c.bin(">", vault.clone(), N(0.0))) {
            set_prop(c, &vault_out, &key, vault)?;
        }
    }

    let gg = c.get(me, "gg")?;
    for (out_key, src_key) in [
        ("cWeaponId", "currentWeapon"),
        ("cArmorId", "currentArmor"),
        ("cAmulId", "currentAmul"),
        ("cSpellId", "currentSpell"),
    ] {
        let id = equipped_id(c, &gg, src_key)?;
        set_prop(c, &data, out_key, id)?;
    }
    let prev_armor = c.get(gg, "prevArmor")?;
    set_prop(c, &data, "prevArmor", prev_armor)?;
    Ok(data)
}

// @as3 ported fe.unit.Pers.setGlobalDif | Apply global difficulty balance preset `0..=4`.
pub(crate) fn pers_set_global_dif(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let dif = arg_i32(c, args, 0, 2);
    let Some(preset) = difficulty_preset(dif) else {
        return Ok(U);
    };
    set_prop(c, &me, "begHP", N(preset.beg_hp))?;
    set_prop(c, &me, "lvlHP", N(preset.lvl_hp))?;
    set_prop(c, &me, "organMult", N(preset.organ_mult))?;
    set_prop(c, &me, "dieDamage", N(preset.die_damage))?;
    set_prop(c, &me, "critHeal", N(preset.crit_heal))?;
    set_prop(c, &me, "teleMana", N(preset.tele_mana))?;
    let price_organ = c.set(me.clone(), "priceOrgan", N(preset.price_organ_blood))?;
    set_prop(c, &me, "priceBlood", price_organ)?;
    set_prop(c, &me, "priceRad", N(preset.price_rad))?;
    let price_cut = c.set(me.clone(), "priceCut", N(preset.price_cut_poison))?;
    set_prop(c, &me, "pricePoison", price_cut)?;
    set_prop(c, &me, "difCapsMult", N(preset.dif_caps_mult))?;
    set_prop(c, &me, "himBadDif", N(preset.him_bad_dif))?;
    set_prop(c, &me, "petRes", N(preset.pet_res))?;
    if let Some((neujaz_max, bonus_heal_mult)) = preset.hardcore_caps {
        set_prop(c, &me, "neujazMax", N(neujaz_max))?;
        set_prop(c, &me, "bonusHealMult", N(bonus_heal_mult))?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Pers.defaultParams | Reset baseline character stats, multipliers, and tables.
pub(crate) fn pers_default_params(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let gg = c.get(me.clone(), "gg")?;
    let beg_hp = c.get(me.clone(), "begHP")?;
    set_prop(c, &gg, "maxhp", beg_hp)?;
    let crit_heal = c.get(me.clone(), "critHeal")?;
    set_prop(c, &gg, "critHeal", crit_heal)?;
    set_prop(c, &me, "inMaxHP", N(200.0))?;
    set_prop(c, &me, "inMaxMana", N(400.0))?;
    set_nums(c, &gg, GG_JUMP_DEFAULTS)?;
    set_nums(c, &me, PERS_CORE_DEFAULTS)?;
    set_nums(c, &gg, GG_COMBAT_DEFAULTS)?;
    set_nums(c, &me, PERS_MULT_DEFAULTS)?;
    let regen = c.set(me.clone(), "regenMax", N(0.0))?;
    set_prop(c, &me, "regenFew", regen)?;
    set_prop(c, &me, "bonusHeal", N(0.0))?;
    let hacker = c.set(me.clone(), "hacker", N(0.0))?;
    set_prop(c, &me, "lockPick", hacker)?;
    set_nums(c, &me, PERS_EXTRA_DEFAULTS)?;
    set_prop(c, &me, "socks", B(false))?;
    set_prop(c, &me, "potShad", N(0.0))?;
    set_prop(c, &me, "alicornRunMana", N(5.0))?;

    let vulner = c.get(gg, "vulner")?;
    for key in c.items(vulner.clone(), false)? {
        set_prop(c, &vulner, &c.text(key), N(1.0))?;
    }
    let d_emp = c.text(c.get(c.class("Unit"), "D_EMP")?);
    set_prop(c, &vulner, &d_emp, N(0.0))?;

    let weapon_skills = c.get(me.clone(), "weaponSkills")?;
    for key in c.items(weapon_skills.clone(), false)? {
        set_prop(c, &weapon_skills, &c.text(key), N(1.0))?;
    }

    let factor = c.get(me, "factor")?;
    for key in c.items(factor.clone(), false)? {
        let arr = c.create("Array", vec![])?;
        set_prop(c, &factor, &c.text(key), arr)?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Pers.getSkLevel | Map skill points to tier `0..=5`.
pub(crate) fn pers_get_sk_level(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let points = arg_i32(c, args, 0, 0);
    Ok(N(f64::from(skill_level(points))))
}

// @as3 ported fe.unit.Pers.getSkBonus | Return bonus tier only on exact skill threshold values.
pub(crate) fn pers_get_sk_bonus(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let points = arg_i32(c, args, 0, 0);
    Ok(N(f64::from(skill_bonus_at(points))))
}

// @as3 ported fe.unit.Pers.skillIsPost | Return whether the skill id is attack, defense, or knowl.
pub(crate) fn pers_skill_is_post(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let name = arg_opt_str(c, args, 0);
    Ok(B(name.as_deref().is_some_and(is_post_skill)))
}

// @as3 ported fe.unit.Pers.getPostSkLevel | Compute post-skill level from `postSkTab` thresholds.
pub(crate) fn pers_get_post_sk_level(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let points = arg_i32(c, args, 0, 0);
    let tab = c.get(me, "postSkTab")?;
    let first = c.get(tab.clone(), "0")?;
    if c.truth(c.bin("<", N(f64::from(points)), first)) {
        return Ok(N(0.0));
    }
    let len = get_num(c, &tab, "length")?;
    let mut thresholds = Vec::new();
    let mut i = 0.0;
    while i < len {
        c.tick()?;
        thresholds.push(get_num(c, &tab, &c.text(N(i)))?);
        i += 1.0;
    }
    Ok(N(f64::from(post_skill_level(points, &thresholds))))
}

// @as3 ported fe.unit.Pers.xpProgress | Compute cumulative XP required for `level`.
pub(crate) fn pers_xp_progress(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let level = arg_i32(c, args, 0, 0);
    let xp_delta = get_num(c, &me, "xpDelta")?;
    Ok(N(f64::from(xp_for_level(level, xp_delta))))
}

// @as3 ported fe.unit.Pers.xpProgress06 | Compute legacy v0.6 cumulative XP required for `level`.
pub(crate) fn pers_xp_progress06(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let level = arg_i32(c, args, 0, 0);
    let xp_delta = get_num(c, &me, "xpDelta")?;
    Ok(N(f64::from(xp_for_level_v06(level, xp_delta))))
}

// @as3 ported fe.unit.Pers.setBegFactor | Record initial factor entry when its array is empty.
pub(crate) fn pers_set_beg_factor(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let key = c.text(c.coerce(arg(args, 0), "String"));
    let res = arg(args, 1);
    let arr = c.get(c.get(me, "factor")?, &key)?;
    if is_instance(c, &arr, "Array") && get_num(c, &arr, "length")? == 0.0 {
        let entry = c.object(&[("id", s("beg")), ("res", res)]);
        c.call(arr, "push", vec![entry])?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Pers.setFactor | Append a non-identity stat modifier entry to `factor[name]`.
pub(crate) fn pers_set_factor(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let name = c.coerce(arg(args, 0), "String");
    let id = c.coerce(arg(args, 1), "String");
    let op = c.coerce(arg(args, 2), "String");
    let val = arg(args, 3);
    let res = arg(args, 4);
    let tip = args.get(5).cloned().unwrap_or(Null);
    let op_str = match &op {
        S(text) => Some(text.as_str()),
        _ => None,
    };
    if !is_nullish(&val) && is_noop_factor(op_str, c.num(val.clone())) {
        return Ok(U);
    }
    let arr = c.get(c.get(me, "factor")?, &c.text(name))?;
    if is_instance(c, &arr, "Array") {
        let entry = c.object(&[
            ("id", id),
            ("ref", op),
            ("val", val),
            ("res", res),
            ("tip", tip),
        ]);
        c.call(arr, "push", vec![entry])?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Pers.setAllSt | Recompute limb, blood, and mana injury stages `0..=4`.
pub(crate) fn pers_set_all_st(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let max_hp = get_num(c, &me, "inMaxHP")?;
    for (hp_key, st_key) in [
        ("headHP", "headSt"),
        ("torsHP", "torsSt"),
        ("legsHP", "legsSt"),
        ("bloodHP", "bloodSt"),
    ] {
        let stage = injury_stage(get_num(c, &me, hp_key)?, max_hp);
        set_prop(c, &me, st_key, N(stage))?;
    }
    let max_mana = get_num(c, &me, "inMaxMana")?;
    let mana_stage = injury_stage(get_num(c, &me, "manaHP")?, max_mana);
    set_prop(c, &me, "manaSt", N(mana_stage))?;
    Ok(U)
}

// @as3 ported fe.unit.Pers.setPonpon | Update paper-doll movie clip frames from injury stages.
pub(crate) fn pers_set_ponpon(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let clip = arg(args, 0);
    for (part, state_key) in [
        ("tors", "torsSt"),
        ("head", "headSt"),
        ("legs", "legsSt"),
        ("magic", "manaSt"),
        ("blood", "bloodSt"),
    ] {
        let mc = c.get(clip.clone(), part)?;
        let frame = get_num(c, &me, state_key)? + 1.0;
        c.call(mc, "gotoAndStop", vec![N(frame)])?;
    }
    let armor_mc = c.get(clip, "armor")?;
    c.call(armor_mc.clone(), "gotoAndStop", vec![N(1.0)])?;
    let armor = c.get(c.get(me, "gg")?, "currentArmor")?;
    if c.truth(armor.clone()) {
        let stage = injury_stage(get_num(c, &armor, "hp")?, get_num(c, &armor, "maxhp")?);
        c.call(armor_mc, "gotoAndStop", vec![N(stage + 1.0)])?;
    }
    Ok(U)
}

// @as3 ported fe.unit.Pers.healAll | Restore all organ HP pools and mana to their maximums.
pub(crate) fn pers_heal_all(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let max_hp = c.get(me.clone(), "inMaxHP")?;
    for field in ["headHP", "torsHP", "legsHP", "bloodHP"] {
        set_prop(c, &me, field, max_hp.clone())?;
    }
    let max_mana = c.get(me.clone(), "inMaxMana")?;
    set_prop(c, &me, "manaHP", max_mana)?;
    Ok(U)
}

// @as3 ported fe.unit.Pers.checkHP | Clamp organ HP pools and mana down to their maximums.
pub(crate) fn pers_check_hp(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let max_hp = c.get(me.clone(), "inMaxHP")?;
    for field in ["headHP", "torsHP", "legsHP", "bloodHP"] {
        clamp_hp_field(c, &me, field, &max_hp)?;
    }
    let max_mana = c.get(me.clone(), "inMaxMana")?;
    clamp_hp_field(c, &me, "manaHP", &max_mana)?;
    Ok(U)
}

// @as3 ported fe.unit.Pers.getLockTip | Return effective skill rating for lock/interact type `1..=6`.
pub(crate) fn pers_get_lock_tip(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let tip = arg_i32(c, args, 0, 0);
    let rating = match tip {
        1 => {
            if get_num(c, &me, "possLockPick")? > 0.0 {
                get_i32(c, &me, "lockPick")?
            } else {
                -100
            }
        }
        2 => get_i32(c, &me, "hacker")?,
        3 => get_i32(c, &me, "remine")?,
        4 | 5 => get_i32(c, &me, "repair")?,
        6 => get_i32(c, &me, "signal")?,
        _ => 0,
    };
    Ok(N(f64::from(rating)))
}

// @as3 ported fe.unit.Pers.dopusk | Return false if any vital organ HP is at or below `1.0`.
pub(crate) fn pers_dopusk(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    for field in ["headHP", "torsHP", "legsHP", "bloodHP"] {
        if !is_organ_healthy(get_num(c, &me, field)?) {
            return Ok(B(false));
        }
    }
    Ok(B(true))
}

// @as3 ported fe.unit.Pers.getLockMaster | Return master threshold for lockpick (`1`) or hack (`2`).
pub(crate) fn pers_get_lock_master(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let tip = arg_i32(c, args, 0, 0);
    let level = match tip {
        1 => get_i32(c, &me, "unlockMaster")?,
        2 => get_i32(c, &me, "hackerMaster")?,
        _ => 100,
    };
    Ok(N(f64::from(level)))
}

// @as3 ported fe.unit.Pers.setRoboowl | Sync owl pet level, max HP, and HP ratio onto `Pers`.
pub(crate) fn pers_set_roboowl(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_prop(c, &me, "owlhp", N(0.0))?;
    set_prop(c, &me, "owlhpProc", N(1.0))?;
    let owl = c.get(c.get(c.get(me.clone(), "gg")?, "pets")?, "owl")?;
    if c.truth(owl.clone()) {
        let level = c.get(me.clone(), "level")?;
        c.call(owl.clone(), "setLevel", vec![level])?;
        let maxhp = c.get(owl.clone(), "maxhp")?;
        set_prop(c, &me, "owlhp", maxhp.clone())?;
        let hp = get_num(c, &owl, "hp")?;
        set_prop(c, &me, "owlhpProc", N(hp / c.num(maxhp)))?;
    }
    Ok(U)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Flow;
    use crate::native::test_util::{
        assert_same_prop, assert_same_result, call_legacy, snapshot_props,
    };
    use std::cell::RefCell;

    thread_local! {
        static CALL_LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    fn clear_log() {
        CALL_LOG.with(|log| log.borrow_mut().clear());
    }

    fn take_log() -> Vec<String> {
        CALL_LOG.with(|log| std::mem::take(&mut *log.borrow_mut()))
    }

    fn test_rt(seed: u64) -> Runtime {
        Runtime::new(seed, |c, obj, name, args| {
            let entry = format!(
                "{}.{name}({})",
                c.class_name(obj),
                args.iter()
                    .map(|v| c.text(v.clone()))
                    .collect::<Vec<_>>()
                    .join(",")
            );
            CALL_LOG.with(|log| log.borrow_mut().push(entry));
            Ok(U)
        })
    }

    fn make_logging_rt(seed: u64) -> Runtime {
        Runtime::new(seed, |c, obj, name, args| {
            let label = c
                .get(obj.clone(), "$tag")
                .ok()
                .and_then(|v| match v {
                    S(s) => Some(s),
                    _ => None,
                })
                .unwrap_or_else(|| c.class_name(obj));
            let arg_text = args
                .iter()
                .map(|v| c.text(v.clone()))
                .collect::<Vec<_>>()
                .join(",");
            CALL_LOG.with(|log| log.borrow_mut().push(format!("{label}.{name}({arg_text})")));
            Ok(U)
        })
    }

    fn fail_rt(seed: u64) -> Runtime {
        Runtime::new(seed, |c, obj, name, _| {
            Err(Flow::Unbound(format!("{}.{name}", c.class_name(obj))))
        })
    }

    #[test]
    fn pure_helpers_unit() {
        assert_eq!(armor_wear_factor(100.0, 100.0), 1.0);
        assert_eq!(armor_wear_factor(50.0, 100.0), 1.0);
        assert_eq!(armor_wear_factor(25.0, 100.0), 0.75);
        assert_eq!(armor_wear_factor(0.0, 100.0), 0.5);

        assert_eq!(random_slot_index(0.0, 6.0), 1.0);
        assert_eq!(random_slot_index(0.999, 6.0), 6.0);

        assert_eq!(med_heal_score(50.0, 75.0), 0.0);
        assert_eq!(med_heal_score(40.0, 75.0), 10.0);

        assert!(has_enough_stock(3.0, 0.0, false, 3.0));
        assert!(!has_enough_stock(2.0, 5.0, false, 3.0));
        assert!(has_enough_stock(2.0, 5.0, true, 7.0));
        assert!(!has_enough_stock(2.0, 4.0, true, 7.0));

        assert_eq!(skill_level(-1), 0);
        assert_eq!(skill_level(1), 0);
        assert_eq!(skill_level(2), 1);
        assert_eq!(skill_level(5), 2);
        assert_eq!(skill_level(9), 3);
        assert_eq!(skill_level(14), 4);
        assert_eq!(skill_level(20), 5);
        assert_eq!(skill_level(99), 5);

        assert_eq!(skill_bonus_at(2), 1);
        assert_eq!(skill_bonus_at(3), 0);
        assert_eq!(skill_bonus_at(5), 2);
        assert_eq!(skill_bonus_at(9), 3);
        assert_eq!(skill_bonus_at(14), 4);
        assert_eq!(skill_bonus_at(20), 5);
        assert_eq!(skill_bonus_at(21), 0);

        assert!(is_post_skill("attack"));
        assert!(is_post_skill("defense"));
        assert!(is_post_skill("knowl"));
        assert!(!is_post_skill("repair"));

        assert_eq!(post_skill_level(5, &[]), 0);
        assert_eq!(post_skill_level(4, &[10.0, 25.0, 50.0]), 0);
        assert_eq!(post_skill_level(10, &[10.0, 25.0, 50.0]), 1);
        assert_eq!(post_skill_level(30, &[10.0, 25.0, 50.0]), 2);
        assert_eq!(post_skill_level(99, &[10.0, 25.0, 50.0]), 3);

        assert_eq!(xp_for_level(0, 500.0), 0);
        assert_eq!(xp_for_level(10, 500.0), 28_000);
        assert_eq!(xp_for_level(40, 500.0), 1_640_000);
        assert_eq!(xp_for_level_v06(10, 500.0), 27_500);

        assert!(is_noop_factor(Some("add"), 0.0));
        assert!(!is_noop_factor(Some("add"), 1.0));
        assert!(is_noop_factor(Some("mult"), 1.0));
        assert!(!is_noop_factor(Some("mult"), 1.5));
        assert!(!is_noop_factor(None, 0.0));

        assert_eq!(injury_stage(200.0, 200.0), 0.0);
        assert_eq!(injury_stage(150.0, 200.0), 1.0);
        assert_eq!(injury_stage(100.0, 200.0), 2.0);
        assert_eq!(injury_stage(50.0, 200.0), 3.0);
        assert_eq!(injury_stage(0.0, 200.0), 4.0);

        assert!(is_organ_healthy(2.0));
        assert!(!is_organ_healthy(1.0));
        assert!(!is_organ_healthy(0.0));
        assert!(is_organ_healthy(f64::NAN));

        assert!(difficulty_preset(0).is_some());
        assert!(difficulty_preset(3).unwrap().hardcore_caps == Some((20.0, 0.75)));
        assert!(difficulty_preset(4).unwrap().hardcore_caps == Some((15.0, 0.5)));
        assert!(difficulty_preset(5).is_none());
    }

    #[test]
    fn armor_set_armor_matches_legacy() {
        for (has_owner, active, hp, maxhp) in [
            (false, true, 100.0, 100.0),
            (true, false, 20.0, 100.0),
            (true, true, 80.0, 100.0),
            (true, true, 50.0, 100.0),
            (true, true, 25.0, 100.0),
            (true, true, 0.0, 100.0),
            (true, true, 0.0, 0.0),
        ] {
            let cn = fail_rt(1);
            let cl = fail_rt(1);
            let setup = |c: &Runtime| {
                let owner = c.object(&[
                    ("armor", N(-1.0)),
                    ("marmor", N(-1.0)),
                    ("armor_qual", N(-1.0)),
                ]);
                let armor = c.object(&[
                    ("owner", if has_owner { owner.clone() } else { Null }),
                    ("active", B(active)),
                    ("hp", N(hp)),
                    ("maxhp", N(maxhp)),
                    ("armor", N(20.0)),
                    ("marmor", N(12.0)),
                    ("armor_qual", N(0.8)),
                ]);
                (armor, owner)
            };
            let (an, on) = setup(&cn);
            let (al, ol) = setup(&cl);
            let rn = armor_set_armor(&cn, an, &[]);
            let rl = call_legacy(&cl, "Armor", "setArmor", al, &[]);
            assert_same_result(&rn, &rl, "Armor.setArmor");
            assert_eq!(snapshot_props(&cn, &on), snapshot_props(&cl, &ol));
        }
    }

    #[test]
    fn armor_need_comp_matches_legacy() {
        for lvl in [0.0, 1.0, 2.0] {
            let cn = fail_rt(1);
            let cl = fail_rt(1);
            let setup = |c: &Runtime| {
                let upd = c.object(&[("1", c.xml("<u kol='4'/>").unwrap())]);
                let xml = c.object(&[("upd", upd)]);
                c.object(&[("xml", xml), ("lvl", N(lvl))])
            };
            let rn = armor_need_comp(&cn, setup(&cn), &[]);
            let rl = call_legacy(&cl, "Armor", "needComp", setup(&cl), &[]);
            assert_same_result(&rn, &rl, &format!("Armor.needComp({lvl})"));
        }
        // XML node variant
        let cn = fail_rt(1);
        let cl = fail_rt(1);
        let setup_xml = |c: &Runtime| {
            let xml = c.xml("<armor><upd><n2 kol='5'/></upd></armor>").unwrap();
            let upd = c.object(&[
                (
                    "2",
                    c.get(c.get(xml.clone(), "upd").unwrap(), "n2").unwrap(),
                ),
                ("3", U),
            ]);
            let wrap = c.object(&[("upd", upd)]);
            c.object(&[("xml", wrap), ("lvl", N(1.0))])
        };
        let rn = armor_need_comp(&cn, setup_xml(&cn), &[]);
        let rl = call_legacy(&cl, "Armor", "needComp", setup_xml(&cl), &[]);
        assert_same_result(&rn, &rl, "Armor.needComp(xml)");
    }

    #[test]
    fn coord_rnd_opened_matches_legacy() {
        for (all, closed) in [(0.0, 0.0), (5.0, 2.0), (10.0, 4.0)] {
            let cn = fail_rt(42);
            let cl = fail_rt(42);
            let setup = |c: &Runtime| {
                let opened = c.object(&[]);
                let coord = c.object(&[
                    ("kolAll", N(all)),
                    ("kolClosed", N(closed)),
                    ("opened", opened.clone()),
                ]);
                (coord, opened)
            };
            let (coord_n, open_n) = setup(&cn);
            let (coord_l, open_l) = setup(&cl);
            let rn = coord_rnd_opened(&cn, coord_n, &[]);
            let rl = call_legacy(&cl, "Coord", "rndOpened", coord_l, &[]);
            assert_same_result(&rn, &rl, "Coord.rndOpened");
            assert_eq!(snapshot_props(&cn, &open_n), snapshot_props(&cl, &open_l));
        }
    }

    #[test]
    fn invent_get_med_matches_legacy() {
        let data_xml = r#"<d>
            <item id="med1" heal="organ" horgan="40" minmed="10"/>
            <item id="med2" heal="organ" horgan="80" minmed="50"/>
            <item id="med3" heal="organ" horgan="120"/>
            <item id="med4" heal="organ"/>
            <item id="food" heal="hp" horgan="50"/>
        </d>"#;
        for (organ, medic) in [
            (0, 100.0),
            (1, 10.0),
            (1, 60.0),
            (2, 0.0),
            (3, 50.0),
            (4, 50.0),
        ] {
            let cn = fail_rt(1);
            let cl = fail_rt(1);
            let setup = |c: &Runtime| {
                let d = c.xml(data_xml).unwrap();
                set_prop(c, &c.class("AllData"), "d", d).unwrap();
                let pers = c.object(&[
                    ("inMaxHP", N(200.0)),
                    ("headHP", N(100.0)),
                    ("torsHP", N(150.0)),
                    ("legsHP", N(60.0)),
                    ("medic", N(medic)),
                ]);
                let gg = c.object(&[("pers", pers)]);
                let items = c.object(&[
                    ("med1", c.object(&[("kol", N(2.0))])),
                    ("med2", c.object(&[("kol", N(1.0))])),
                    ("med3", c.object(&[("kol", N(0.0))])),
                    ("med4", c.object(&[("kol", N(1.0))])),
                    ("food", c.object(&[("kol", N(5.0))])),
                ]);
                c.object(&[("gg", gg), ("items", items)])
            };
            let rn = invent_get_med(&cn, setup(&cn), &[N(f64::from(organ))]);
            let rl = call_legacy(&cl, "Invent", "getMed", setup(&cl), &[N(f64::from(organ))]);
            assert_same_result(&rn, &rl, &format!("Invent.getMed({organ}, {medic})"));
        }
    }

    #[test]
    fn invent_plus_item_matches_legacy() {
        for (id, kol, nov, args) in [
            ("missing", 0.0, 0.0, vec![s("missing"), N(2.0)]),
            ("money", 5.0, 0.0, vec![s("money"), N(10.0)]),
            ("stim", 0.0, 0.0, vec![s("stim")]),
            ("stim", 3.0, 0.0, vec![s("stim"), N(2.0)]),
            ("stim", 3.0, 1.0, vec![s("stim"), N(-1.0)]),
        ] {
            let cn = test_rt(1);
            let cl = test_rt(1);
            cn.unix_ms.set(123_456.0);
            cl.unix_ms.set(123_456.0);
            let setup = |c: &Runtime| {
                let items = c.object(&[]);
                if id != "missing" {
                    let entry = c.object(&[("kol", N(kol)), ("nov", N(nov)), ("dat", N(0.0))]);
                    set_prop(c, &items, id, entry).unwrap();
                }
                (c.object(&[("items", items.clone())]), items)
            };
            let (in_n, map_n) = setup(&cn);
            let (in_l, map_l) = setup(&cl);
            let rn = invent_plus_item(&cn, in_n, &args);
            let rl = call_legacy(&cl, "Invent", "plusItem", in_l, &args);
            assert_same_result(&rn, &rl, &format!("Invent.plusItem({id})"));
            if id != "missing" {
                let en = cn.get(map_n, id).unwrap();
                let el = cl.get(map_l, id).unwrap();
                assert_eq!(snapshot_props(&cn, &en), snapshot_props(&cl, &el));
            }
        }
    }

    #[test]
    fn invent_check_kol_matches_legacy() {
        for (has_loc, is_base, kol, vault, need) in [
            (false, false, 3.0, 5.0, 3.0),
            (false, false, 2.0, 5.0, 3.0),
            (true, false, 2.0, 5.0, 3.0),
            (true, true, 2.0, 5.0, 7.0),
            (true, true, 2.0, 4.0, 7.0),
        ] {
            let cn = fail_rt(1);
            let cl = fail_rt(1);
            let setup = |c: &Runtime| {
                let loc = if has_loc {
                    c.object(&[("base", B(is_base))])
                } else {
                    Null
                };
                let w = c.object(&[("loc", loc)]);
                set_prop(c, &c.class("World"), "w", w).unwrap();
                let entry = c.object(&[("kol", N(kol)), ("vault", N(vault))]);
                let items = c.object(&[("ammo", entry)]);
                c.object(&[("items", items)])
            };
            let rn = invent_check_kol(&cn, setup(&cn), &[s("ammo"), N(need)]);
            let rl = call_legacy(&cl, "Invent", "checkKol", setup(&cl), &[s("ammo"), N(need)]);
            assert_same_result(&rn, &rl, "Invent.checkKol");
        }
    }

    #[test]
    fn invent_take_script_matches_legacy() {
        for key in ["present", "absent"] {
            let cn = make_logging_rt(1);
            let cl = make_logging_rt(1);
            let setup = |c: &Runtime| {
                let script = c.object(&[("$tag", s("scr"))]);
                let scripts = c.object(&[("present", script)]);
                let land = c.object(&[("itemScripts", scripts)]);
                let w = c.object(&[("land", land)]);
                set_prop(c, &c.class("World"), "w", w).unwrap();
                c.object(&[])
            };
            clear_log();
            let rn = invent_take_script(&cn, setup(&cn), &[s(key)]);
            let log_n = take_log();
            let rl = call_legacy(&cl, "Invent", "takeScript", setup(&cl), &[s(key)]);
            let log_l = take_log();
            assert_same_result(&rn, &rl, "Invent.takeScript");
            assert_eq!(log_n, log_l);
        }
    }

    #[test]
    fn invent_get_kol_ammos_matches_legacy() {
        let cn = fail_rt(1);
        let cl = fail_rt(1);
        let setup = |c: &Runtime| {
            let ammos = c.object(&[("9mm", N(99.0)), ("5mm", N(50.0))]);
            let items = c.object(&[
                ("a1", c.object(&[("base", s("9mm")), ("kol", N(12.0))])),
                ("a2", c.object(&[("base", s("9mm")), ("kol", N(8.0))])),
                ("a3", c.object(&[("base", s("")), ("kol", N(100.0))])),
                ("a4", c.object(&[("base", s("5mm")), ("kol", N(5.0))])),
            ]);
            (
                c.object(&[("ammos", ammos.clone()), ("items", items)]),
                ammos,
            )
        };
        let (inv_n, ammos_n) = setup(&cn);
        let (inv_l, ammos_l) = setup(&cl);
        let rn = invent_get_kol_ammos(&cn, inv_n, &[]);
        let rl = call_legacy(&cl, "Invent", "getKolAmmos", inv_l, &[]);
        assert_same_result(&rn, &rl, "Invent.getKolAmmos");
        assert_eq!(snapshot_props(&cn, &ammos_n), snapshot_props(&cl, &ammos_l));
    }

    #[test]
    fn invent_add_all_ammo_matches_legacy() {
        let cn = fail_rt(1);
        let cl = fail_rt(1);
        let setup = |c: &Runtime| {
            let a = c.array(vec![
                c.object(&[("id", s("b9"))]),
                c.object(&[("id", s("b5"))]),
            ]);
            let e = c.array(vec![c.object(&[("id", s("ec"))])]);
            let arr = c.object(&[("a", a), ("e", e)]);
            set_prop(c, &c.class("LootGen"), "arr", arr).unwrap();
            let b9 = c.object(&[("kol", N(1.0))]);
            let b5 = c.object(&[("kol", N(2.0))]);
            let ec = c.object(&[("kol", N(3.0))]);
            let items = c.object(&[("b9", b9.clone()), ("b5", b5.clone()), ("ec", ec.clone())]);
            (c.object(&[("items", items)]), vec![b9, b5, ec])
        };
        let (inv_n, list_n) = setup(&cn);
        let (inv_l, list_l) = setup(&cl);
        let rn = invent_add_all_ammo(&cn, inv_n, &[]);
        let rl = call_legacy(&cl, "Invent", "addAllAmmo", inv_l, &[]);
        assert_same_result(&rn, &rl, "Invent.addAllAmmo");
        for (en, el) in list_n.iter().zip(&list_l) {
            assert_same_prop(&cn, en, &cl, el, "kol", "Invent.addAllAmmo");
        }
    }

    #[test]
    fn invent_save_matches_legacy() {
        for equipped in [true, false] {
            let cn = fail_rt(1);
            let cl = fail_rt(1);
            let setup = |c: &Runtime| {
                let w = c.instance("Weapon");
                set_prop(c, &w, "id", s("pistol")).unwrap();
                set_prop(c, &w, "hp", N(85.0)).unwrap();
                set_prop(c, &w, "hold", N(10.0)).unwrap();
                set_prop(c, &w, "ammo", s("9mm")).unwrap();
                set_prop(c, &w, "respect", N(3.0)).unwrap();
                set_prop(c, &w, "variant", N(1.0)).unwrap();
                let weapons = c.object(&[("0", w.clone()), ("1", c.object(&[]))]);

                let a = c.instance("Armor");
                set_prop(c, &a, "id", s("vest")).unwrap();
                set_prop(c, &a, "hp", N(40.0)).unwrap();
                set_prop(c, &a, "lvl", N(2.0)).unwrap();
                let armors = c.object(&[("0", a.clone()), ("1", Null)]);

                let fav = c.object(&[("0", s("stim")), ("1", s("pistol"))]);
                let items = c.object(&[
                    ("", c.object(&[("kol", N(99.0)), ("vault", N(99.0))])),
                    ("stim", c.object(&[("kol", N(4.0)), ("vault", N(0.0))])),
                    ("ammo", c.object(&[("kol", N(20.0)), ("vault", N(50.0))])),
                ]);
                let amul = c.object(&[("id", s("lucky"))]);
                let spell = c.object(&[("id", s("bolt"))]);
                let gg = c.object(&[
                    ("currentWeapon", if equipped { w } else { Null }),
                    ("currentArmor", if equipped { a } else { Null }),
                    ("currentAmul", if equipped { amul } else { Null }),
                    ("currentSpell", if equipped { spell } else { Null }),
                    ("prevArmor", s("rags")),
                ]);
                c.object(&[
                    ("weapons", weapons),
                    ("armors", armors),
                    ("fav", fav),
                    ("items", items),
                    ("gg", gg),
                ])
            };
            let rn = invent_save(&cn, setup(&cn), &[]).unwrap();
            let rl = call_legacy(&cl, "Invent", "save", setup(&cl), &[]).unwrap();
            for key in ["cWeaponId", "cArmorId", "cAmulId", "cSpellId", "prevArmor"] {
                assert_same_prop(&cn, &rn, &cl, &rl, key, "Invent.save");
            }
            for arr_key in ["fav", "items", "vault"] {
                let an = cn.get(rn.clone(), arr_key).unwrap();
                let al = cl.get(rl.clone(), arr_key).unwrap();
                assert_eq!(
                    snapshot_props(&cn, &an),
                    snapshot_props(&cl, &al),
                    "save.{arr_key}"
                );
            }
            let wn = cn.get(cn.get(rn.clone(), "weapons").unwrap(), "0").unwrap();
            let wl = cl.get(cl.get(rl.clone(), "weapons").unwrap(), "0").unwrap();
            assert_eq!(
                snapshot_props(&cn, &wn),
                snapshot_props(&cl, &wl),
                "save.weapons[0]"
            );
            let an = cn.get(cn.get(rn, "armors").unwrap(), "0").unwrap();
            let al = cl.get(cl.get(rl, "armors").unwrap(), "0").unwrap();
            assert_eq!(
                snapshot_props(&cn, &an),
                snapshot_props(&cl, &al),
                "save.armors[0]"
            );
        }
    }

    #[test]
    fn pers_set_global_dif_matches_legacy() {
        for args in [
            vec![],
            vec![N(0.0)],
            vec![N(1.0)],
            vec![N(2.0)],
            vec![N(3.0)],
            vec![N(4.0)],
            vec![N(9.0)],
        ] {
            let cn = fail_rt(1);
            let cl = fail_rt(1);
            let pn = cn.object(&[]);
            let pl = cl.object(&[]);
            let rn = pers_set_global_dif(&cn, pn.clone(), &args);
            let rl = call_legacy(&cl, "Pers", "setGlobalDif", pl.clone(), &args);
            assert_same_result(&rn, &rl, "Pers.setGlobalDif");
            assert_eq!(snapshot_props(&cn, &pn), snapshot_props(&cl, &pl));
        }
    }

    #[test]
    fn pers_default_params_matches_legacy() {
        let cn = fail_rt(1);
        let cl = fail_rt(1);
        let setup = |c: &Runtime| {
            set_prop(c, &c.class("Unit"), "D_EMP", s("emp")).unwrap();
            let vulner = c.object(&[("phys", N(2.0)), ("emp", N(9.0)), ("fire", N(0.5))]);
            let gg = c.object(&[("vulner", vulner.clone())]);
            let weapon_skills = c.object(&[("pistol", N(3.0)), ("melee", N(2.0))]);
            let factor = c.object(&[
                ("hp", c.array(vec![N(1.0)])),
                ("spd", c.array(vec![N(2.0)])),
            ]);
            let pers = c.object(&[
                ("gg", gg.clone()),
                ("begHP", N(120.0)),
                ("critHeal", N(0.15)),
                ("weaponSkills", weapon_skills.clone()),
                ("factor", factor.clone()),
            ]);
            (pers, gg, vulner, weapon_skills, factor)
        };
        let (pn, gn, vn, wn, fn_) = setup(&cn);
        let (pl, gl, vl, wl, fl) = setup(&cl);
        let rn = pers_default_params(&cn, pn.clone(), &[]);
        let rl = call_legacy(&cl, "Pers", "defaultParams", pl.clone(), &[]);
        assert_same_result(&rn, &rl, "Pers.defaultParams");
        assert_eq!(snapshot_props(&cn, &pn), snapshot_props(&cl, &pl));
        assert_eq!(snapshot_props(&cn, &gn), snapshot_props(&cl, &gl));
        assert_eq!(snapshot_props(&cn, &vn), snapshot_props(&cl, &vl));
        assert_eq!(snapshot_props(&cn, &wn), snapshot_props(&cl, &wl));
        for key in ["hp", "spd"] {
            let an = cn.get(fn_.clone(), key).unwrap();
            let al = cl.get(fl.clone(), key).unwrap();
            assert_eq!(snapshot_props(&cn, &an), snapshot_props(&cl, &al));
        }
    }

    #[test]
    fn pers_skill_and_xp_helpers_match_legacy() {
        let cn = fail_rt(1);
        let cl = fail_rt(1);
        for pts in [-5, 0, 1, 2, 4, 5, 8, 9, 13, 14, 19, 20, 25] {
            let a = [N(f64::from(pts))];
            assert_same_result(
                &pers_get_sk_level(&cn, cn.object(&[]), &a),
                &call_legacy(&cl, "Pers", "getSkLevel", cl.object(&[]), &a),
                "Pers.getSkLevel",
            );
            assert_same_result(
                &pers_get_sk_bonus(&cn, cn.object(&[]), &a),
                &call_legacy(&cl, "Pers", "getSkBonus", cl.object(&[]), &a),
                "Pers.getSkBonus",
            );
        }
        for name in [
            s("attack"),
            s("defense"),
            s("knowl"),
            s("repair"),
            s(""),
            Null,
            U,
        ] {
            let a = [name];
            assert_same_result(
                &pers_skill_is_post(&cn, cn.object(&[]), &a),
                &call_legacy(&cl, "Pers", "skillIsPost", cl.object(&[]), &a),
                "Pers.skillIsPost",
            );
        }
        let setup_post = |c: &Runtime| {
            let tab = c.array(vec![N(10.0), N(25.0), N(50.0), N(100.0)]);
            c.object(&[("postSkTab", tab)])
        };
        for pts in [-1, 0, 9, 10, 24, 25, 49, 50, 100, 150] {
            let a = [N(f64::from(pts))];
            assert_same_result(
                &pers_get_post_sk_level(&cn, setup_post(&cn), &a),
                &call_legacy(&cl, "Pers", "getPostSkLevel", setup_post(&cl), &a),
                "Pers.getPostSkLevel",
            );
        }
        let empty_tab_n = cn.object(&[("postSkTab", cn.array(vec![]))]);
        let empty_tab_l = cl.object(&[("postSkTab", cl.array(vec![]))]);
        assert_same_result(
            &pers_get_post_sk_level(&cn, empty_tab_n, &[N(10.0)]),
            &call_legacy(&cl, "Pers", "getPostSkLevel", empty_tab_l, &[N(10.0)]),
            "Pers.getPostSkLevel(empty)",
        );

        let setup_xp = |c: &Runtime| c.object(&[("xpDelta", N(500.0))]);
        for lvl in [-3, 0, 1, 10, 11, 25, 40] {
            let a = [N(f64::from(lvl))];
            assert_same_result(
                &pers_xp_progress(&cn, setup_xp(&cn), &a),
                &call_legacy(&cl, "Pers", "xpProgress", setup_xp(&cl), &a),
                "Pers.xpProgress",
            );
            assert_same_result(
                &pers_xp_progress06(&cn, setup_xp(&cn), &a),
                &call_legacy(&cl, "Pers", "xpProgress06", setup_xp(&cl), &a),
                "Pers.xpProgress06",
            );
        }
    }

    #[test]
    fn pers_factors_match_legacy() {
        // setBegFactor
        for initial in [vec![], vec![N(1.0)]] {
            let cn = fail_rt(1);
            let cl = fail_rt(1);
            let setup = |c: &Runtime| {
                let arr = c.array(initial.clone());
                let factor = c.object(&[("hp", arr.clone())]);
                (c.object(&[("factor", factor)]), arr)
            };
            let (pn, an) = setup(&cn);
            let (pl, al) = setup(&cl);
            let rn = pers_set_beg_factor(&cn, pn, &[s("hp"), N(100.0)]);
            let rl = call_legacy(&cl, "Pers", "setBegFactor", pl, &[s("hp"), N(100.0)]);
            assert_same_result(&rn, &rl, "Pers.setBegFactor");
            assert_same_prop(&cn, &an, &cl, &al, "length", "Pers.setBegFactor");
        }
        // setFactor including noop and nullish edge cases
        for args in [
            vec![s("hp"), s("a"), s("add"), N(0.0), N(10.0)],
            vec![s("hp"), s("a"), s("add"), Null, N(10.0)],
            vec![s("hp"), s("a"), s("add"), s(""), N(10.0)],
            vec![s("hp"), s("a"), s("mult"), N(1.0), N(10.0)],
            vec![s("hp"), s("a"), s("mult"), N(1.5), N(15.0), s("tip")],
            vec![s("missing"), s("a"), s("add"), N(5.0), N(15.0)],
        ] {
            let cn = fail_rt(1);
            let cl = fail_rt(1);
            let setup = |c: &Runtime| {
                let arr = c.array(vec![]);
                let factor = c.object(&[("hp", arr.clone())]);
                (c.object(&[("factor", factor)]), arr)
            };
            let (pn, an) = setup(&cn);
            let (pl, al) = setup(&cl);
            let rn = pers_set_factor(&cn, pn, &args);
            let rl = call_legacy(&cl, "Pers", "setFactor", pl, &args);
            assert_same_result(&rn, &rl, "Pers.setFactor");
            let len_n = cn.get(an.clone(), "length").unwrap();
            let len_l = cl.get(al.clone(), "length").unwrap();
            assert_eq!(len_n, len_l);
            if len_n == N(1.0) {
                let en = cn.get(an, "0").unwrap();
                let el = cl.get(al, "0").unwrap();
                assert_eq!(snapshot_props(&cn, &en), snapshot_props(&cl, &el));
            }
        }
    }

    #[test]
    fn pers_hp_stages_and_ponpon_match_legacy() {
        let cn = make_logging_rt(1);
        let cl = make_logging_rt(1);
        let setup = |c: &Runtime| {
            let armor = c.object(&[("hp", N(40.0)), ("maxhp", N(100.0))]);
            let gg = c.object(&[("currentArmor", armor)]);
            c.object(&[
                ("inMaxHP", N(200.0)),
                ("inMaxMana", N(400.0)),
                ("headHP", N(200.0)),
                ("torsHP", N(150.0)),
                ("legsHP", N(80.0)),
                ("bloodHP", N(0.0)),
                ("manaHP", N(250.0)),
                ("gg", gg),
            ])
        };
        let pn = setup(&cn);
        let pl = setup(&cl);
        assert_same_result(
            &pers_set_all_st(&cn, pn.clone(), &[]),
            &call_legacy(&cl, "Pers", "setAllSt", pl.clone(), &[]),
            "Pers.setAllSt",
        );
        for st in ["headSt", "torsSt", "legsSt", "bloodSt", "manaSt"] {
            assert_same_prop(&cn, &pn, &cl, &pl, st, "Pers.setAllSt");
        }

        let make_clip = |c: &Runtime| {
            let part = |tag: &str| c.object(&[("$tag", s(tag))]);
            c.object(&[
                ("tors", part("tors")),
                ("head", part("head")),
                ("legs", part("legs")),
                ("magic", part("magic")),
                ("blood", part("blood")),
                ("armor", part("armor")),
            ])
        };
        clear_log();
        let rn = pers_set_ponpon(&cn, pn.clone(), &[make_clip(&cn)]);
        let log_n = take_log();
        let rl = call_legacy(&cl, "Pers", "setPonpon", pl.clone(), &[make_clip(&cl)]);
        let log_l = take_log();
        assert_same_result(&rn, &rl, "Pers.setPonpon");
        assert_eq!(log_n, log_l);

        // checkHP with values above and below caps
        let over = |c: &Runtime| {
            c.object(&[
                ("inMaxHP", N(200.0)),
                ("inMaxMana", N(400.0)),
                ("headHP", N(250.0)),
                ("torsHP", N(150.0)),
                ("legsHP", N(201.0)),
                ("bloodHP", N(200.0)),
                ("manaHP", N(500.0)),
            ])
        };
        let on = over(&cn);
        let ol = over(&cl);
        assert_same_result(
            &pers_check_hp(&cn, on.clone(), &[]),
            &call_legacy(&cl, "Pers", "checkHP", ol.clone(), &[]),
            "Pers.checkHP",
        );
        assert_eq!(snapshot_props(&cn, &on), snapshot_props(&cl, &ol));

        // healAll
        assert_same_result(
            &pers_heal_all(&cn, pn.clone(), &[]),
            &call_legacy(&cl, "Pers", "healAll", pl.clone(), &[]),
            "Pers.healAll",
        );
        for f in ["headHP", "torsHP", "legsHP", "bloodHP", "manaHP"] {
            assert_same_prop(&cn, &pn, &cl, &pl, f, "Pers.healAll");
        }
    }

    #[test]
    fn pers_locks_dopusk_and_roboowl_match_legacy() {
        let cn = make_logging_rt(1);
        let cl = make_logging_rt(1);
        let setup_lock = |c: &Runtime, poss: f64| {
            c.object(&[
                ("possLockPick", N(poss)),
                ("lockPick", N(45.0)),
                ("hacker", N(60.0)),
                ("remine", N(35.0)),
                ("repair", N(70.0)),
                ("signal", N(20.0)),
                ("unlockMaster", N(2.0)),
                ("hackerMaster", N(3.0)),
            ])
        };
        for poss in [0.0, 1.0] {
            for tip in 0..=7 {
                let a = [N(f64::from(tip))];
                assert_same_result(
                    &pers_get_lock_tip(&cn, setup_lock(&cn, poss), &a),
                    &call_legacy(&cl, "Pers", "getLockTip", setup_lock(&cl, poss), &a),
                    "Pers.getLockTip",
                );
            }
        }
        for tip in 0..=3 {
            let a = [N(f64::from(tip))];
            assert_same_result(
                &pers_get_lock_master(&cn, setup_lock(&cn, 1.0), &a),
                &call_legacy(&cl, "Pers", "getLockMaster", setup_lock(&cl, 1.0), &a),
                "Pers.getLockMaster",
            );
        }

        for (h, t, l, b) in [
            (10.0, 10.0, 10.0, 10.0),
            (1.0, 10.0, 10.0, 10.0),
            (10.0, 0.5, 10.0, 10.0),
            (10.0, 10.0, 1.0, 10.0),
            (10.0, 10.0, 10.0, 0.0),
            (f64::NAN, 10.0, 10.0, 10.0),
        ] {
            let setup_d = |c: &Runtime| {
                c.object(&[
                    ("headHP", N(h)),
                    ("torsHP", N(t)),
                    ("legsHP", N(l)),
                    ("bloodHP", N(b)),
                ])
            };
            assert_same_result(
                &pers_dopusk(&cn, setup_d(&cn), &[]),
                &call_legacy(&cl, "Pers", "dopusk", setup_d(&cl), &[]),
                "Pers.dopusk",
            );
        }

        for has_owl in [false, true] {
            let setup_owl = |c: &Runtime| {
                let owl = if has_owl {
                    c.object(&[("$tag", s("owl")), ("hp", N(75.0)), ("maxhp", N(200.0))])
                } else {
                    Null
                };
                let pets = c.object(&[("owl", owl)]);
                let gg = c.object(&[("pets", pets)]);
                c.object(&[("gg", gg), ("level", N(7.0))])
            };
            let pn = setup_owl(&cn);
            let pl = setup_owl(&cl);
            clear_log();
            let rn = pers_set_roboowl(&cn, pn.clone(), &[]);
            let log_n = take_log();
            let rl = call_legacy(&cl, "Pers", "setRoboowl", pl.clone(), &[]);
            let log_l = take_log();
            assert_same_result(&rn, &rl, "Pers.setRoboowl");
            assert_same_prop(&cn, &pn, &cl, &pl, "owlhp", "Pers.setRoboowl");
            assert_same_prop(&cn, &pn, &cl, &pl, "owlhpProc", "Pers.setRoboowl");
            assert_eq!(log_n, log_l);
        }
    }
}
