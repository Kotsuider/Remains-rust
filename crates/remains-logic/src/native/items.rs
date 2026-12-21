//! Rewritten item, loot generation, trade, interact, NPC, and script methods (migrated from `generated::block_07`).

use std::collections::BTreeMap;

use crate::native::{arg, arg_i32, arg_num, get_i32, get_num, is_nullish, set_prop, to_i32};
use crate::{Flow, Result, Runtime, V, V::*, s};

/// Outcome of classifying a lockpick difficulty difference against the `[-2, 4]` lookup range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnlockTier {
    Guaranteed,
    Impossible,
    TableIndex(usize),
}

/// Classify a lockpick difficulty delta into guaranteed, impossible, or table index `0..=6`.
#[inline]
pub(crate) fn classify_unlock_diff(diff: i32) -> UnlockTier {
    if diff < -2 {
        UnlockTier::Guaranteed
    } else if diff > 4 {
        UnlockTier::Impossible
    } else {
        UnlockTier::TableIndex((diff + 2) as usize)
    }
}

/// Pending state/timer updates produced by `Interact.moveTo`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct MoveTransition {
    pub next_t_move: Option<f64>,
    pub next_state: Option<i32>,
}

/// Compute sequential window transitions for `Interact.moveTo(target_state)`.
pub(crate) fn compute_move_transition(
    target_state: i32,
    mut t_move: f64,
    t_stay: f64,
    t_move_dur: f64,
) -> MoveTransition {
    let mut next_t_move = None;
    let mut next_state = None;

    if t_move >= 0.0 && t_move < t_stay {
        match target_state {
            1 | 3 => {
                t_move = t_stay;
                next_t_move = Some(t_stay);
            }
            2 => next_state = Some(0),
            _ => {
                return MoveTransition {
                    next_t_move,
                    next_state,
                };
            }
        }
    }

    let end_move = t_stay + t_move_dur;
    let cycle_end = end_move + t_stay;
    if t_move >= end_move && t_move < cycle_end {
        match target_state {
            1 => next_state = Some(0),
            2 | 3 => next_t_move = Some(cycle_end),
            _ => {}
        }
    }

    MoveTransition {
        next_t_move,
        next_state,
    }
}

/// Compute final item price from XML base price and condition/HP/global multipliers.
#[inline]
pub(crate) fn compute_item_price(base_price: f64, sost: f64, mult_hp: f64, pmult: f64) -> f64 {
    ((base_price * sost) * mult_hp) * pmult
}

/// Apply the fallback multiplier for variant items without a second `<com>` entry.
#[inline]
pub(crate) fn apply_variant_price_multiplier(price: f64) -> f64 {
    price * 3.0
}

/// Compute item sell-to-buy ratio, falling back to `0.1` when either value is not positive.
#[inline]
pub(crate) fn compute_sell_ratio(sell: f64, price: f64) -> f64 {
    if price > 0.0 && sell > 0.0 {
        sell / price
    } else {
        0.1
    }
}

/// Advance a cumulative loot weight table total and return the updated upper bound.
#[inline]
pub(crate) fn accumulate_weight(running: &mut f64, chance: f64) -> f64 {
    *running += chance;
    *running
}

/// Check whether a loot entry satisfies active stage, level, and worth filters.
#[inline]
pub(crate) fn loot_entry_matches(
    game_stage: i32,
    entry_stage: Option<f64>,
    max_lvl: f64,
    entry_lvl: Option<f64>,
    worth: i32,
    entry_worth: Option<f64>,
) -> bool {
    let stage_ok = game_stage <= 0 || entry_stage.is_none_or(|st| st <= f64::from(game_stage));
    let lvl_ok = max_lvl == -100.0 || entry_lvl.is_none_or(|lvl| lvl <= max_lvl);
    let worth_ok = worth == -100 || entry_worth.is_none_or(|w| f64::from(worth) == w);
    stage_ok && lvl_ok && worth_ok
}

/// Return the first index whose cumulative weight is strictly greater than `roll`.
#[inline]
pub(crate) fn select_weighted_index(cumulative: &[f64], roll: f64) -> Option<usize> {
    cumulative.iter().position(|&r| r > roll)
}

/// Evaluate a probability check (`rand01 < prob`), preserving AS3 `NaN -> false`.
#[inline]
pub(crate) fn roll_chance(rand01: f64, prob: f64) -> bool {
    rand01 < prob
}

/// Check whether a script action enables `Script.onTimer` immediately.
#[inline]
pub(crate) fn is_timed_script_action(act: &str) -> bool {
    matches!(act, "dial" | "dialog" | "inform" | "landlevel")
}

/// Convert a script delay in seconds to a rounded frame count using AS3 `Math.round`.
#[inline]
pub(crate) fn script_delay_frames(seconds: f64, fps: f64) -> i32 {
    to_i32((seconds * fps + 0.5).floor())
}

#[inline]
fn xml_has_items(c: &Runtime, list: &V) -> Result<bool> {
    Ok(c.truth(c.call(list.clone(), "length", vec![])?))
}

#[inline]
fn opt_xml_attr_str(c: &Runtime, xml: &V, attr: &str) -> Result<Option<String>> {
    let val = c.get(xml.clone(), attr)?;
    if xml_has_items(c, &val)? {
        Ok(Some(c.text(val)))
    } else {
        Ok(None)
    }
}

#[inline]
fn opt_xml_attr_i32(c: &Runtime, xml: &V, attr: &str) -> Result<i32> {
    let val = c.get(xml.clone(), attr)?;
    if xml_has_items(c, &val)? {
        Ok(to_i32(c.num(val)))
    } else {
        Ok(0)
    }
}

#[inline]
fn find_xml_by_id(c: &Runtime, data: &V, tag: &str, id: &V) -> Result<Option<V>> {
    let list = c.get(data.clone(), tag)?;
    for candidate in c.items(list, true)? {
        if c.equal(c.get(candidate.clone(), "@id")?, id.clone()) {
            return Ok(Some(candidate));
        }
    }
    Ok(None)
}

#[inline]
fn ensure_loot_bucket<'a>(
    c: &Runtime,
    arr: &V,
    buckets: &'a mut BTreeMap<String, (V, f64)>,
    key: &str,
) -> Result<&'a mut (V, f64)> {
    if !buckets.contains_key(key) {
        let bucket = if is_nullish(&c.get(arr.clone(), key)?) {
            let fresh = c.array(vec![]);
            set_prop(c, arr, key, fresh.clone())?;
            fresh
        } else {
            c.get(arr.clone(), key)?
        };
        buckets.insert(key.to_owned(), (bucket, 0.0));
    }
    Ok(buckets.get_mut(key).expect("bucket just inserted"))
}

// @as3 ported fe.serv.Interact.save | Copy interactable save state properties into an output object.
pub(crate) fn interact_save(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let out = arg(args, 0);
    for (src, dst) in [
        ("saveLock", "lock"),
        ("lockLevel", "lockLevel"),
        ("saveMine", "mine"),
        ("saveLoot", "loot"),
        ("saveOpen", "open"),
        ("saveExpl", "expl"),
        ("allDif", "dif"),
        ("sign", "sign"),
    ] {
        let val = c.get(me.clone(), src)?;
        set_prop(c, &out, dst, val)?;
    }
    Ok(U)
}

// @as3 ported fe.serv.Interact.getChance | Look up lockpick unlock chance for a difficulty delta.
pub(crate) fn interact_get_chance(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let diff = arg_i32(c, args, 0, 0);
    let idx = match classify_unlock_diff(diff) {
        UnlockTier::Guaranteed => return Ok(N(1.0)),
        UnlockTier::Impossible => return Ok(N(0.0)),
        UnlockTier::TableIndex(i) => i,
    };
    let pers = c.get(c.get(c.class("World"), "w")?, "pers")?;
    let table_name = if get_num(c, &pers, "upChance")? > 0.0 {
        "chanceUnlock2"
    } else {
        "chanceUnlock"
    };
    let table = c.get(c.class("Interact"), table_name)?;
    Ok(N(c.num(c.get(table, &idx.to_string())?)))
}

// @as3 ported fe.serv.Interact.off | Deactivate an interactable object and clear its lock state.
pub(crate) fn interact_off(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_prop(c, &me, "stateText", s(""))?;
    set_prop(c, &me, "active", B(false))?;
    set_prop(c, &me, "lock", N(0.0))?;
    Ok(U)
}

// @as3 ported fe.serv.Interact.moveTo | Transition a moving interactable toward the requested movement state.
pub(crate) fn interact_move_to(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let target_state = arg_i32(c, args, 0, 0);
    set_prop(c, &me, "moveSt", N(f64::from(target_state)))?;
    if !matches!(target_state, 1..=3) {
        return Ok(U);
    }

    let t_move = get_num(c, &me, "t_move")?;
    let t_stay = get_num(c, &me, "tStay")?;
    let t_move_dur = get_num(c, &me, "tMove")?;
    let transition = compute_move_transition(target_state, t_move, t_stay, t_move_dur);

    if let Some(next_t) = transition.next_t_move {
        set_prop(c, &me, "t_move", N(next_t))?;
    }
    if let Some(next_state) = transition.next_state {
        set_prop(c, &me, "moveSt", N(f64::from(next_state)))?;
    }
    Ok(U)
}

// @as3 ported fe.serv.Interact.receipt | Mark an interactable container as looted.
pub(crate) fn interact_receipt(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_prop(c, &me, "saveLoot", N(1.0))?;
    Ok(U)
}

// @as3 ported fe.serv.Item.itemTip | Resolve an item's XML definition and category tip from AllData.
pub(crate) fn item_item_tip(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let data = c.get(c.class("AllData"), "d")?;
    let id = c.get(me.clone(), "id")?;

    if let Some(node) = find_xml_by_id(c, &data, "item", &id)? {
        set_prop(c, &me, "xml", node.clone())?;
        let xml = c.get(me.clone(), "xml")?;
        let tip_attr = c.get(xml, "@tip")?;
        let tip = if xml_has_items(c, &tip_attr)? {
            tip_attr
        } else {
            c.get(c.class("Item"), "L_ITEM")?
        };
        set_prop(c, &me, "tip", tip)?;
    } else if let Some(node) = find_xml_by_id(c, &data, "weapon", &id)? {
        set_prop(c, &me, "xml", node)?;
        let tip = c.get(c.class("Item"), "L_WEAPON")?;
        set_prop(c, &me, "tip", tip)?;
    } else if let Some(node) = find_xml_by_id(c, &data, "armor", &id)? {
        set_prop(c, &me, "xml", node)?;
        let tip = c.get(c.class("Item"), "L_ARMOR")?;
        set_prop(c, &me, "tip", tip)?;
    }
    Ok(U)
}

// @as3 ported fe.serv.Item.getPrice | Calculate an item's price from XML base/variant price and multipliers.
pub(crate) fn item_get_price(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let xml = c.get(me.clone(), "xml")?;
    if !c.truth(xml.clone()) {
        return Ok(U);
    }

    let com = c.get(xml.clone(), "com")?;
    let use_com = xml_has_items(c, &com)? && xml_has_items(c, &c.get(com.clone(), "@price")?)?;

    if use_com {
        let base_price = get_num(c, &c.get(com.clone(), "0")?, "@price")?;
        let sost = get_num(c, &me, "sost")?;
        let mult_hp = get_num(c, &me, "multHP")?;
        let pmult = get_num(c, &me, "pmult")?;
        let base_computed = compute_item_price(base_price, sost, mult_hp, pmult);
        let stored_price = c.num(c.set(me.clone(), "price", N(base_computed))?);

        if get_num(c, &me, "variant")? > 0.0 {
            let com1 = c.get(com, "1")?;
            if c.truth(com1.clone()) {
                let var_base = get_num(c, &com1, "@price")?;
                let var_price = compute_item_price(var_base, sost, mult_hp, pmult);
                set_prop(c, &me, "price", N(var_price))?;
            } else {
                set_prop(
                    c,
                    &me,
                    "price",
                    N(apply_variant_price_multiplier(stored_price)),
                )?;
            }
        }
    } else {
        let base_price = get_num(c, &xml, "@price")?;
        let sost = get_num(c, &me, "sost")?;
        let mult_hp = get_num(c, &me, "multHP")?;
        let pmult = get_num(c, &me, "pmult")?;
        set_prop(
            c,
            &me,
            "price",
            N(compute_item_price(base_price, sost, mult_hp, pmult)),
        )?;
    }
    Ok(U)
}

// @as3 ported fe.serv.Item.getMultPrice | Compute the item's sell-to-buy price multiplier.
pub(crate) fn item_get_mult_price(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let xml = c.get(me, "xml")?;
    if !c.truth(xml.clone()) {
        return Ok(N(0.1));
    }
    let price = get_num(c, &xml, "@price")?;
    if price <= 0.0 {
        return Ok(N(0.1));
    }
    let sell = get_num(c, &xml, "@sell")?;
    Ok(N(compute_sell_ratio(sell, price)))
}

// @as3 ported fe.serv.Item.save | Serialize an item's save properties into a plain object.
pub(crate) fn item_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    Ok(c.object(&[
        ("tip", c.get(me.clone(), "tip")?),
        ("id", c.get(me.clone(), "id")?),
        ("kol", c.get(me.clone(), "kol")?),
        ("sost", c.get(me.clone(), "sost")?),
        ("barter", c.get(me.clone(), "barter")?),
        ("lvl", c.get(me.clone(), "lvl")?),
        ("trig", c.get(me.clone(), "trig")?),
        ("variant", c.get(me, "variant")?),
    ]))
}

// @as3 ported fe.serv.Item.trade | Commit a pending trade quantity by subtracting `bou` from `kol`.
pub(crate) fn item_trade(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let kol = get_num(c, &me, "kol")?;
    let bou = get_num(c, &me, "bou")?;
    set_prop(c, &me, "kol", N(kol - bou))?;
    set_prop(c, &me, "bou", N(0.0))?;
    Ok(U)
}

// @as3 ported fe.serv.LootGen.init | Build categorized cumulative loot tables from AllData XML.
pub(crate) fn loot_gen_init(c: &Runtime, _me: V, _args: &[V]) -> Result<V> {
    let loot_gen = c.class("LootGen");
    let arr = c.array(vec![]);
    set_prop(c, &loot_gen, "arr", arr.clone())?;

    let weapon_arr = c.array(vec![]);
    let magic_arr = c.array(vec![]);
    let uniq_arr = c.array(vec![]);
    let pers_arr = c.array(vec![]);
    set_prop(c, &arr, "weapon", weapon_arr.clone())?;
    set_prop(c, &arr, "magic", magic_arr.clone())?;
    set_prop(c, &arr, "uniq", uniq_arr.clone())?;
    set_prop(c, &arr, "pers", pers_arr.clone())?;

    // Preserve original AS3 quirk: only `weapon` starts its running sum at `0.0`;
    // `magic`, `uniq`, and `pers` start uninitialized (`undefined + n == NaN`).
    let mut buckets: BTreeMap<String, (V, f64)> = BTreeMap::new();
    buckets.insert("weapon".into(), (weapon_arr.clone(), 0.0));
    buckets.insert("magic".into(), (magic_arr.clone(), f64::NAN));
    buckets.insert("uniq".into(), (uniq_arr.clone(), f64::NAN));
    buckets.insert("pers".into(), (pers_arr.clone(), f64::NAN));

    let data = c.get(c.class("AllData"), "d")?;
    let weapons = c.get(data.clone(), "weapon")?;
    for weap in c.items(weapons, true)? {
        let tip = c.num(c.get(weap.clone(), "@tip")?);
        if tip > 0.0 && tip < 4.0 {
            let com = c.get(weap.clone(), "com")?;
            if xml_has_items(c, &com)? {
                let id = c.get(weap.clone(), "@id")?;
                let lvl = c.get(weap, "@lvl")?;
                let st = c.get(com.clone(), "@stage")?;
                let chance = c.get(com.clone(), "@chance")?;
                let worth = c.get(com.clone(), "@worth")?;

                let weapon_total = &mut buckets.get_mut("weapon").expect("weapon bucket").1;
                let r = accumulate_weight(weapon_total, c.num(chance.clone()));
                let entry = c.object(&[
                    ("id", id.clone()),
                    ("st", st.clone()),
                    ("chance", chance),
                    ("worth", worth.clone()),
                    ("lvl", lvl.clone()),
                    ("r", N(r)),
                ]);
                c.call(weapon_arr.clone(), "push", vec![entry])?;

                let uniq = c.get(com, "@uniq")?;
                if xml_has_items(c, &uniq)? {
                    let uniq_id = S(format!("{}^1", c.text(id)));
                    let uniq_total = &mut buckets.get_mut("uniq").expect("uniq bucket").1;
                    let r = accumulate_weight(uniq_total, c.num(uniq.clone()));
                    let entry = c.object(&[
                        ("id", uniq_id),
                        ("st", st),
                        ("chance", uniq),
                        ("worth", worth),
                        ("lvl", lvl),
                        ("r", N(r)),
                    ]);
                    c.call(uniq_arr.clone(), "push", vec![entry])?;
                }
            }
        } else if tip == 5.0 {
            let entry = c.object(&[
                ("id", c.get(weap, "@id")?),
                ("st", N(0.0)),
                ("chance", N(0.0)),
                ("worth", N(0.0)),
                ("lvl", N(0.0)),
                ("r", N(0.0)),
            ]);
            c.call(magic_arr.clone(), "push", vec![entry])?;
        }
    }

    let items = c.get(data, "item")?;
    for item in c.items(items, true)? {
        let tip_attr = c.get(item.clone(), "@tip")?;
        let mut cached_id = None;
        let mut cached_st = None;
        let mut cached_lvl = None;

        if xml_has_items(c, &tip_attr)? {
            let tip = c.text(tip_attr);
            let id = c.get(item.clone(), "@id")?;
            let st = c.get(item.clone(), "@stage")?;
            let lvl = c.get(item.clone(), "@lvl")?;
            let chance_attr = c.get(item.clone(), "@chance")?;
            let chance = if xml_has_items(c, &chance_attr)? {
                chance_attr
            } else {
                N(1.0)
            };

            let (bucket, total) = ensure_loot_bucket(c, &arr, &mut buckets, &tip)?;
            let r = accumulate_weight(total, c.num(chance.clone()));
            let entry = c.object(&[
                ("id", id.clone()),
                ("st", st.clone()),
                ("chance", chance),
                ("lvl", lvl.clone()),
                ("r", N(r)),
            ]);
            c.call(bucket.clone(), "push", vec![entry])?;

            if tip == "art" || tip == "impl" || xml_has_items(c, &c.get(item.clone(), "sk")?)? {
                c.call(pers_arr.clone(), "push", vec![id.clone()])?;
            }

            cached_id = Some(id);
            cached_st = Some(st);
            cached_lvl = Some(lvl);
        }

        let tip2_attr = c.get(item.clone(), "@tip2")?;
        if xml_has_items(c, &tip2_attr)? {
            let tip2 = c.text(tip2_attr);
            let id = match cached_id {
                Some(v) => v,
                None => c.get(item.clone(), "@id")?,
            };
            let st = match cached_st {
                Some(v) => v,
                None => c.get(item.clone(), "@stage")?,
            };
            let lvl = match cached_lvl {
                Some(v) => v,
                None => c.get(item.clone(), "@lvl")?,
            };
            let chance2_attr = c.get(item.clone(), "@chance2")?;
            let chance = if xml_has_items(c, &chance2_attr)? {
                chance2_attr
            } else {
                c.get(item, "@chance")?
            };

            let (bucket, total) = ensure_loot_bucket(c, &arr, &mut buckets, &tip2)?;
            let r = accumulate_weight(total, c.num(chance.clone()));
            let entry = c.object(&[
                ("id", id),
                ("st", st),
                ("chance", chance),
                ("lvl", lvl),
                ("r", N(r)),
            ]);
            c.call(bucket.clone(), "push", vec![entry])?;
        }
    }

    Ok(U)
}

// @as3 ported fe.serv.LootGen.getRandom | Pick a weighted random loot id matching optional filters.
pub(crate) fn loot_gen_get_random(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let category = c.coerce(arg(args, 0), "String");
    let max_lvl = arg_num(c, args, 1, -100.0);
    let worth = arg_i32(c, args, 2, -100);

    let arr = c.get(c.class("LootGen"), "arr")?;
    let source = c.get(arr, &c.text(category.clone()))?;
    if is_nullish(&source) {
        return Ok(Null);
    }

    let land = c.get(c.get(c.class("World"), "w")?, "land")?;
    let game_stage = if c.truth(land.clone()) {
        get_i32(c, &land, "gameStage")?
    } else {
        0
    };

    let l_book = c.get(c.class("Item"), "L_BOOK")?;
    let needs_filter = !c.equal(category, l_book) && (max_lvl > 0.0 || worth > 0 || game_stage > 0);

    if needs_filter {
        let mut ids = Vec::new();
        let mut cumulative = Vec::new();
        let mut total = 0.0;

        for entry in c.items(source, true)? {
            let entry_stage = {
                let v = c.get(entry.clone(), "st")?;
                (!is_nullish(&v)).then(|| c.num(v))
            };
            let entry_lvl = {
                let v = c.get(entry.clone(), "lvl")?;
                (!is_nullish(&v)).then(|| c.num(v))
            };
            let entry_worth = {
                let v = c.get(entry.clone(), "worth")?;
                (!is_nullish(&v)).then(|| c.num(v))
            };
            if loot_entry_matches(
                game_stage,
                entry_stage,
                max_lvl,
                entry_lvl,
                worth,
                entry_worth,
            ) {
                let id = c.get(entry.clone(), "id")?;
                let chance = get_num(c, &entry, "chance")?;
                let r = accumulate_weight(&mut total, chance);
                ids.push(id);
                cumulative.push(r);
            }
        }

        if ids.is_empty() {
            return Ok(Null);
        }
        if ids.len() == 1 {
            return Ok(c.coerce(ids[0].clone(), "String"));
        }
        let roll = c.random() * cumulative[cumulative.len() - 1];
        return Ok(select_weighted_index(&cumulative, roll)
            .map_or(Null, |i| c.coerce(ids[i].clone(), "String")));
    }

    let entries = c.items(source, true)?;
    if entries.is_empty() {
        return Ok(Null);
    }
    if entries.len() == 1 {
        return Ok(c.coerce(c.get(entries[0].clone(), "id")?, "String"));
    }

    let last_r = get_num(c, &entries[entries.len() - 1], "r")?;
    let roll = c.random() * last_r;
    let mut cumulative = Vec::with_capacity(entries.len());
    for entry in &entries {
        cumulative.push(get_num(c, entry, "r")?);
    }
    match select_weighted_index(&cumulative, roll) {
        Some(i) => Ok(c.coerce(c.get(entries[i].clone(), "id")?, "String")),
        None => Ok(Null),
    }
}

// @as3 ported fe.serv.LootGen.isrnd | Return true with the specified probability (default 0.5).
pub(crate) fn loot_gen_isrnd(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let prob = arg_num(c, args, 0, 0.5);
    Ok(B(roll_chance(c.random(), prob)))
}

// @as3 ported fe.serv.NPC.save | Save NPC reputation state into a plain object.
pub(crate) fn npc_save(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    let rep = c.get(me, "rep")?;
    Ok(c.object(&[("rep", rep)]))
}

// @as3 ported fe.serv.NPC.setInter | Configure interaction action timer for the `adoc` NPC.
pub(crate) fn npc_set_inter(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if c.equal(c.get(me.clone(), "id")?, s("adoc")) && get_num(c, &me, "rep")? <= 1.0 {
        let inter = c.get(me, "inter")?;
        set_prop(c, &inter, "t_action", N(45.0))?;
    }
    Ok(U)
}

// @as3 ported fe.serv.NPC.trig | Look up a named game trigger value from World.w.game.triggers.
pub(crate) fn npc_trig(c: &Runtime, _me: V, args: &[V]) -> Result<V> {
    let key = c.text(c.coerce(arg(args, 0), "String"));
    let triggers = c.get(c.get(c.get(c.class("World"), "w")?, "game")?, "triggers")?;
    c.get(triggers, &key)
}

// @as3 ported fe.serv.NPC.landing | Reset `calam` NPC reputation when landing.
pub(crate) fn npc_landing(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    if c.equal(c.get(me.clone(), "id")?, s("calam")) {
        set_prop(c, &me, "rep", N(1.0))?;
    }
    Ok(U)
}

// @as3 ported fe.serv.NPC.setIco | Switch the NPC owner's icon frame, ignoring runtime errors.
pub(crate) fn npc_set_ico(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let frame = c.coerce(arg(args, 0), "String");
    let res = (|| -> Result<()> {
        let owner = c.get(me, "owner")?;
        let ico = c.get(owner.clone(), "ico")?;
        let target = if is_nullish(&frame) {
            c.get(owner, "icoFrame")?
        } else {
            frame
        };
        c.call(ico, "gotoAndStop", vec![target])?;
        Ok(())
    })();
    match res {
        Ok(()) | Err(Flow::Error(_)) => Ok(U),
        Err(other) => Err(other),
    }
}

// @as3 ported fe.serv.Script.analiz | Parse a script XML action node and append it to `acts`.
pub(crate) fn script_analiz(c: &Runtime, me: V, args: &[V]) -> Result<V> {
    let xml = arg(args, 0);

    let act = match opt_xml_attr_str(c, &xml, "@act")? {
        Some(act_str) => {
            if is_timed_script_action(&act_str) {
                set_prop(c, &me, "onTimer", B(true))?;
            }
            S(act_str)
        }
        None => Null,
    };
    let targ = opt_xml_attr_str(c, &xml, "@targ")?.map_or(Null, S);
    let val = opt_xml_attr_str(c, &xml, "@val")?.map_or(Null, S);

    let t_attr = c.get(xml.clone(), "@t")?;
    let t = if xml_has_items(c, &t_attr)? {
        let fps = get_num(c, &c.class("World"), "fps")?;
        let frames = script_delay_frames(c.num(t_attr), fps);
        if frames > 0 {
            set_prop(c, &me, "onTimer", B(true))?;
        }
        frames
    } else {
        0
    };

    let n = opt_xml_attr_str(c, &xml, "@n")?.map_or_else(|| s("-1"), S);
    let opt1 = opt_xml_attr_i32(c, &xml, "@opt1")?;
    let opt2 = opt_xml_attr_i32(c, &xml, "@opt2")?;

    if c.truth(act.clone()) {
        let acts = c.get(me, "acts")?;
        let entry = c.object(&[
            ("act", act),
            ("targ", targ),
            ("val", val),
            ("t", N(f64::from(t))),
            ("n", n),
            ("opt1", N(f64::from(opt1))),
            ("opt2", N(f64::from(opt2))),
        ]);
        c.call(acts, "push", vec![entry])?;
    }
    Ok(U)
}

// @as3 ported fe.serv.Vendor.reset | Clear total bought amount and reset `bou` on all vendor buy entries.
pub(crate) fn vendor_reset(c: &Runtime, me: V, _args: &[V]) -> Result<V> {
    set_prop(c, &me, "kolBou", N(0.0))?;
    let buys = c.get(me, "buys")?;
    for entry in c.items(buys, true)? {
        set_prop(c, &entry, "bou", N(0.0))?;
    }
    Ok(U)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::test_util::{
        assert_same_prop, assert_same_result, call_legacy, snapshot_props,
    };

    fn test_rt(seed: u64) -> Runtime {
        Runtime::new(seed, |c, obj, name, _| {
            Err(Flow::Unbound(format!("{}.{name}", c.class_name(obj))))
        })
    }

    fn seed_interact_chances(c: &Runtime, up_chance: f64) {
        let world = c.class("World");
        let pers = c.object(&[("upChance", N(up_chance))]);
        let w = c.object(&[("pers", pers)]);
        set_prop(c, &world, "w", w).unwrap();

        let interact = c.class("Interact");
        let t1 = c.array((0..=6).map(|i| N(0.1 + i as f64 * 0.1)).collect());
        let t2 = c.array((0..=6).map(|i| N(0.2 + i as f64 * 0.1)).collect());
        set_prop(c, &interact, "chanceUnlock", t1).unwrap();
        set_prop(c, &interact, "chanceUnlock2", t2).unwrap();
    }

    fn assert_array_items_text_eq(
        cn: &Runtime,
        an: &V,
        cl: &Runtime,
        al: &V,
        fields: &[&str],
        label: &str,
    ) {
        let n_items = cn.items(an.clone(), true).unwrap();
        let l_items = cl.items(al.clone(), true).unwrap();
        assert_eq!(n_items.len(), l_items.len(), "{label}: length mismatch");
        for (idx, (nv, lv)) in n_items.iter().zip(l_items.iter()).enumerate() {
            for &field in fields {
                let a = cn.get(nv.clone(), field).unwrap();
                let b = cl.get(lv.clone(), field).unwrap();
                assert_eq!(
                    cn.text(a.clone()),
                    cl.text(b.clone()),
                    "{label}[{idx}].{field}: native={a:?}, legacy={b:?}"
                );
            }
        }
    }

    #[test]
    fn pure_helpers() {
        assert_eq!(classify_unlock_diff(-10), UnlockTier::Guaranteed);
        assert_eq!(classify_unlock_diff(-3), UnlockTier::Guaranteed);
        assert_eq!(classify_unlock_diff(-2), UnlockTier::TableIndex(0));
        assert_eq!(classify_unlock_diff(0), UnlockTier::TableIndex(2));
        assert_eq!(classify_unlock_diff(4), UnlockTier::TableIndex(6));
        assert_eq!(classify_unlock_diff(5), UnlockTier::Impossible);

        assert_eq!(
            compute_move_transition(1, 2.0, 10.0, 5.0),
            MoveTransition {
                next_t_move: Some(10.0),
                next_state: None
            }
        );
        // Zero move duration causes both windows to trigger sequentially.
        assert_eq!(
            compute_move_transition(1, 0.0, 10.0, 0.0),
            MoveTransition {
                next_t_move: Some(10.0),
                next_state: Some(0)
            }
        );
        assert_eq!(
            compute_move_transition(2, 1.0, 10.0, 5.0),
            MoveTransition {
                next_t_move: None,
                next_state: Some(0)
            }
        );
        assert_eq!(
            compute_move_transition(2, 16.0, 10.0, 5.0),
            MoveTransition {
                next_t_move: Some(25.0),
                next_state: None
            }
        );
        assert_eq!(
            compute_move_transition(3, 0.0, 10.0, 0.0),
            MoveTransition {
                next_t_move: Some(20.0),
                next_state: None
            }
        );

        assert_eq!(compute_item_price(100.0, 0.5, 2.0, 1.5), 150.0);
        assert_eq!(apply_variant_price_multiplier(40.0), 120.0);
        assert_eq!(compute_sell_ratio(25.0, 100.0), 0.25);
        assert_eq!(compute_sell_ratio(0.0, 100.0), 0.1);
        assert_eq!(compute_sell_ratio(25.0, 0.0), 0.1);
        assert_eq!(compute_sell_ratio(f64::NAN, 100.0), 0.1);

        let mut total = 0.0;
        assert_eq!(accumulate_weight(&mut total, 2.5), 2.5);
        assert_eq!(accumulate_weight(&mut total, 1.5), 4.0);
        assert!(accumulate_weight(&mut total, f64::NAN).is_nan());

        assert!(loot_entry_matches(
            0,
            Some(9.0),
            -100.0,
            Some(99.0),
            -100,
            Some(5.0)
        ));
        assert!(!loot_entry_matches(2, Some(3.0), -100.0, None, -100, None));
        assert!(loot_entry_matches(2, None, 5.0, Some(5.0), 1, Some(1.0)));
        assert!(!loot_entry_matches(
            2,
            Some(1.0),
            5.0,
            Some(6.0),
            -100,
            None
        ));
        assert!(!loot_entry_matches(
            2,
            Some(1.0),
            5.0,
            Some(4.0),
            2,
            Some(1.0)
        ));

        assert_eq!(select_weighted_index(&[1.0, 3.0, 6.0], 0.0), Some(0));
        assert_eq!(select_weighted_index(&[1.0, 3.0, 6.0], 1.0), Some(1));
        assert_eq!(select_weighted_index(&[1.0, 3.0, 6.0], 5.9), Some(2));
        assert_eq!(select_weighted_index(&[1.0, 3.0, 6.0], 6.0), None);
        assert_eq!(select_weighted_index(&[f64::NAN], 0.5), None);

        assert!(roll_chance(0.49, 0.5));
        assert!(!roll_chance(0.5, 0.5));
        assert!(!roll_chance(0.1, f64::NAN));

        assert!(is_timed_script_action("dial"));
        assert!(is_timed_script_action("dialog"));
        assert!(is_timed_script_action("inform"));
        assert!(is_timed_script_action("landlevel"));
        assert!(!is_timed_script_action("move"));

        assert_eq!(script_delay_frames(1.5, 60.0), 90);
        assert_eq!(script_delay_frames(0.5, 3.0), 2);
        assert_eq!(script_delay_frames(-0.5, 1.0), 0);
    }

    #[test]
    fn interact_methods_match_legacy() {
        // save
        let (cn, cl) = (test_rt(1), test_rt(1));
        let make_me = |c: &Runtime| {
            c.object(&[
                ("saveLock", N(1.0)),
                ("lockLevel", N(3.0)),
                ("saveMine", B(true)),
                ("saveLoot", N(2.0)),
                ("saveOpen", B(false)),
                ("saveExpl", N(0.0)),
                ("allDif", N(4.0)),
                ("sign", s("door_1")),
            ])
        };
        let (mn, ml) = (make_me(&cn), make_me(&cl));
        let (on, ol) = (cn.object(&[]), cl.object(&[]));
        assert_same_result(
            &interact_save(&cn, mn, std::slice::from_ref(&on)),
            &call_legacy(&cl, "Interact", "save", ml, std::slice::from_ref(&ol)),
            "Interact.save",
        );
        assert_eq!(snapshot_props(&cn, &on), snapshot_props(&cl, &ol));

        // getChance
        for up in [0.0, 1.0] {
            for arg_set in [
                vec![],
                vec![N(-5.0)],
                vec![N(-2.0)],
                vec![N(0.0)],
                vec![N(4.0)],
                vec![N(5.0)],
                vec![N(f64::NAN)],
            ] {
                let (cn, cl) = (test_rt(1), test_rt(1));
                seed_interact_chances(&cn, up);
                seed_interact_chances(&cl, up);
                assert_same_result(
                    &interact_get_chance(&cn, U, &arg_set),
                    &call_legacy(&cl, "Interact", "getChance", U, &arg_set),
                    &format!("Interact.getChance up={up} args={arg_set:?}"),
                );
            }
        }

        // off & receipt
        let (cn, cl) = (test_rt(1), test_rt(1));
        let (mn, ml) = (
            cn.object(&[
                ("stateText", s("open")),
                ("active", B(true)),
                ("lock", N(2.0)),
            ]),
            cl.object(&[
                ("stateText", s("open")),
                ("active", B(true)),
                ("lock", N(2.0)),
            ]),
        );
        assert_same_result(
            &interact_off(&cn, mn.clone(), &[]),
            &call_legacy(&cl, "Interact", "off", ml.clone(), &[]),
            "Interact.off",
        );
        assert_eq!(snapshot_props(&cn, &mn), snapshot_props(&cl, &ml));
        assert_same_result(
            &interact_receipt(&cn, mn.clone(), &[]),
            &call_legacy(&cl, "Interact", "receipt", ml.clone(), &[]),
            "Interact.receipt",
        );
        assert_eq!(snapshot_props(&cn, &mn), snapshot_props(&cl, &ml));

        // moveTo
        for state in [0, 1, 2, 3, 4] {
            for (t_move, t_stay, t_dur) in [
                (-1.0, 10.0, 5.0),
                (0.0, 10.0, 0.0),
                (5.0, 10.0, 5.0),
                (10.0, 10.0, 5.0),
                (15.0, 10.0, 5.0),
                (24.9, 10.0, 5.0),
                (25.0, 10.0, 5.0),
                (f64::NAN, 10.0, 5.0),
            ] {
                let (cn, cl) = (test_rt(1), test_rt(1));
                let init = |c: &Runtime| {
                    c.object(&[
                        ("moveSt", N(-1.0)),
                        ("t_move", N(t_move)),
                        ("tStay", N(t_stay)),
                        ("tMove", N(t_dur)),
                    ])
                };
                let (mn, ml) = (init(&cn), init(&cl));
                assert_same_result(
                    &interact_move_to(&cn, mn.clone(), &[N(state as f64)]),
                    &call_legacy(&cl, "Interact", "moveTo", ml.clone(), &[N(state as f64)]),
                    &format!("Interact.moveTo state={state} t={t_move} stay={t_stay} dur={t_dur}"),
                );
                assert_eq!(snapshot_props(&cn, &mn), snapshot_props(&cl, &ml));
            }
        }
    }

    #[test]
    fn item_methods_match_legacy() {
        let data_xml = r#"<all>
            <item id="med" tip="m"/>
            <item id="empty_tip" tip=""/>
            <item id="plain"/>
            <weapon id="pistol"/>
            <armor id="vest"/>
        </all>"#;
        for (id, expected_tip) in [
            ("med", "m"),
            ("empty_tip", ""),
            ("plain", "i"),
            ("pistol", "w"),
            ("vest", "ar"),
            ("missing", "prev"),
        ] {
            let (cn, cl) = (test_rt(1), test_rt(1));
            for c in [&cn, &cl] {
                let d = c.xml(data_xml).unwrap();
                set_prop(c, &c.class("AllData"), "d", d).unwrap();
                let item_cls = c.class("Item");
                set_prop(c, &item_cls, "L_ITEM", s("i")).unwrap();
                set_prop(c, &item_cls, "L_WEAPON", s("w")).unwrap();
                set_prop(c, &item_cls, "L_ARMOR", s("ar")).unwrap();
            }
            let (mn, ml) = (
                cn.object(&[("id", s(id)), ("tip", s("prev")), ("xml", Null)]),
                cl.object(&[("id", s(id)), ("tip", s("prev")), ("xml", Null)]),
            );
            assert_same_result(
                &item_item_tip(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "Item", "itemTip", ml.clone(), &[]),
                &format!("Item.itemTip {id}"),
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "tip", id);
            assert_eq!(cn.text(cn.get(mn, "tip").unwrap()), expected_tip);
        }

        // getPrice
        for (xml_str, variant) in [
            ("", 0.0),
            ("<item price='100'/>", 0.0),
            ("<item price='100'><com price='50'/></item>", 0.0),
            ("<item price='100'><com price='50'/></item>", 1.0),
            (
                "<item price='100'><com price='50'/><com price='80'/></item>",
                1.0,
            ),
            ("<item price='100'><com/></item>", 1.0),
        ] {
            let (cn, cl) = (test_rt(1), test_rt(1));
            let setup = |c: &Runtime| {
                let xml = if xml_str.is_empty() {
                    Null
                } else {
                    c.xml(xml_str).unwrap()
                };
                c.object(&[
                    ("xml", xml),
                    ("sost", N(0.5)),
                    ("multHP", N(2.0)),
                    ("pmult", N(1.5)),
                    ("variant", N(variant)),
                    ("price", N(-1.0)),
                ])
            };
            let (mn, ml) = (setup(&cn), setup(&cl));
            assert_same_result(
                &item_get_price(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "Item", "getPrice", ml.clone(), &[]),
                &format!("Item.getPrice {xml_str} v={variant}"),
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "price", "Item.getPrice");
        }

        // getMultPrice
        for xml_str in [
            "",
            "<item/>",
            "<item price='0' sell='10'/>",
            "<item price='100' sell='0'/>",
            "<item price='100' sell='35'/>",
        ] {
            let (cn, cl) = (test_rt(1), test_rt(1));
            let setup = |c: &Runtime| {
                let xml = if xml_str.is_empty() {
                    Null
                } else {
                    c.xml(xml_str).unwrap()
                };
                c.object(&[("xml", xml)])
            };
            let (mn, ml) = (setup(&cn), setup(&cl));
            assert_same_result(
                &item_get_mult_price(&cn, mn, &[]),
                &call_legacy(&cl, "Item", "getMultPrice", ml, &[]),
                &format!("Item.getMultPrice {xml_str}"),
            );
        }

        // save & trade
        let (cn, cl) = (test_rt(1), test_rt(1));
        let setup = |c: &Runtime| {
            c.object(&[
                ("tip", s("w")),
                ("id", s("gun")),
                ("kol", N(7.0)),
                ("bou", N(3.0)),
                ("sost", N(0.8)),
                ("barter", B(true)),
                ("lvl", N(5.0)),
                ("trig", s("t1")),
                ("variant", N(1.0)),
            ])
        };
        let (mn, ml) = (setup(&cn), setup(&cl));
        let rn = item_save(&cn, mn.clone(), &[]).unwrap();
        let rl = call_legacy(&cl, "Item", "save", ml.clone(), &[]).unwrap();
        assert_eq!(snapshot_props(&cn, &rn), snapshot_props(&cl, &rl));

        assert_same_result(
            &item_trade(&cn, mn.clone(), &[]),
            &call_legacy(&cl, "Item", "trade", ml.clone(), &[]),
            "Item.trade",
        );
        assert_same_prop(&cn, &mn, &cl, &ml, "kol", "Item.trade");
        assert_same_prop(&cn, &mn, &cl, &ml, "bou", "Item.trade");
    }

    #[test]
    fn loot_gen_methods_match_legacy() {
        let data_xml = r#"<all>
            <weapon id="w1" tip="1" lvl="1"><com stage="1" chance="2" worth="1" uniq="0.5"/></weapon>
            <weapon id="w2" tip="3" lvl="5"><com stage="2" chance="3" worth="2"/></weapon>
            <weapon id="w_nocom" tip="2" lvl="1"/>
            <weapon id="m1" tip="5"/>
            <item id="i1" tip="food" stage="1" lvl="1" chance="4"/>
            <item id="i2" tip="food" stage="2" lvl="3" tip2="rare" chance2="7"/>
            <item id="i3" tip="art" stage="1" lvl="2"/>
            <item id="i4" tip="impl" stage="1" lvl="1" chance="2" tip2="rare"/>
            <item id="i5" tip="misc" stage="1" lvl="1" chance="1"><sk/></item>
            <item id="i6" chance="5" tip2="only2"/>
        </all>"#;

        let (cn, cl) = (test_rt(42), test_rt(42));
        for c in [&cn, &cl] {
            let d = c.xml(data_xml).unwrap();
            set_prop(c, &c.class("AllData"), "d", d).unwrap();
            set_prop(c, &c.class("Item"), "L_BOOK", s("book")).unwrap();
            let w = c.object(&[("land", Null)]);
            set_prop(c, &c.class("World"), "w", w).unwrap();
        }
        assert_same_result(
            &loot_gen_init(&cn, cn.class("LootGen"), &[]),
            &call_legacy(&cl, "LootGen", "init", cl.class("LootGen"), &[]),
            "LootGen.init",
        );
        let arr_n = cn.get(cn.class("LootGen"), "arr").unwrap();
        let arr_l = cl.get(cl.class("LootGen"), "arr").unwrap();
        for cat in [
            "weapon", "uniq", "magic", "food", "rare", "art", "impl", "misc", "only2",
        ] {
            let bn = cn.get(arr_n.clone(), cat).unwrap();
            let bl = cl.get(arr_l.clone(), cat).unwrap();
            let fields: &[&str] = if cat == "weapon" || cat == "uniq" || cat == "magic" {
                &["id", "st", "chance", "worth", "lvl", "r"]
            } else {
                &["id", "st", "chance", "lvl", "r"]
            };
            assert_array_items_text_eq(&cn, &bn, &cl, &bl, fields, cat);
        }
        let pers_n = cn.get(arr_n.clone(), "pers").unwrap();
        let pers_l = cl.get(arr_l.clone(), "pers").unwrap();
        assert_eq!(
            cn.text(pers_n),
            cl.text(pers_l),
            "LootGen.init pers mismatch"
        );

        // getRandom across missing/single/multi/filtered/book cases
        for (stage, args) in [
            (0, vec![s("missing")]),
            (0, vec![s("magic")]),
            (0, vec![s("weapon")]),
            (1, vec![s("weapon"), N(5.0), N(1.0)]),
            (1, vec![s("weapon"), N(5.0), N(99.0)]),
            (2, vec![s("weapon"), N(10.0)]),
            (2, vec![s("food"), N(2.0)]),
            (2, vec![s("food"), N(10.0), N(99.0)]),
            (2, vec![s("book"), N(1.0)]),
        ] {
            let (cn2, cl2) = (test_rt(77), test_rt(77));
            for c in [&cn2, &cl2] {
                let d = c.xml(data_xml).unwrap();
                set_prop(c, &c.class("AllData"), "d", d).unwrap();
                set_prop(c, &c.class("Item"), "L_BOOK", s("book")).unwrap();
                let land = if stage > 0 {
                    c.object(&[("gameStage", N(stage as f64))])
                } else {
                    Null
                };
                set_prop(c, &c.class("World"), "w", c.object(&[("land", land)])).unwrap();
                call_legacy(c, "LootGen", "init", c.class("LootGen"), &[]).unwrap();
                // Add a single-entry book bucket for the L_BOOK bypass test.
                let arr = c.get(c.class("LootGen"), "arr").unwrap();
                let book_arr = c.array(vec![c.object(&[
                    ("id", s("b1")),
                    ("st", N(9.0)),
                    ("lvl", N(99.0)),
                    ("chance", N(1.0)),
                    ("r", N(1.0)),
                ])]);
                set_prop(c, &arr, "book", book_arr).unwrap();
            }
            assert_same_result(
                &loot_gen_get_random(&cn2, cn2.class("LootGen"), &args),
                &call_legacy(&cl2, "LootGen", "getRandom", cl2.class("LootGen"), &args),
                &format!("LootGen.getRandom stage={stage} args={args:?}"),
            );
        }

        // isrnd
        for args in [
            vec![],
            vec![N(0.0)],
            vec![N(0.5)],
            vec![N(1.0)],
            vec![N(f64::NAN)],
        ] {
            let (cn, cl) = (test_rt(99), test_rt(99));
            assert_same_result(
                &loot_gen_isrnd(&cn, cn.class("LootGen"), &args),
                &call_legacy(&cl, "LootGen", "isrnd", cl.class("LootGen"), &args),
                &format!("LootGen.isrnd args={args:?}"),
            );
        }
    }

    #[test]
    fn npc_script_vendor_methods_match_legacy() {
        // NPC.save
        let (cn, cl) = (test_rt(1), test_rt(1));
        let (mn, ml) = (cn.object(&[("rep", N(3.0))]), cl.object(&[("rep", N(3.0))]));
        let rn = npc_save(&cn, mn, &[]).unwrap();
        let rl = call_legacy(&cl, "NPC", "save", ml, &[]).unwrap();
        assert_eq!(snapshot_props(&cn, &rn), snapshot_props(&cl, &rl));

        // NPC.setInter
        for (id, rep) in [("adoc", 0.0), ("adoc", 1.0), ("adoc", 2.0), ("other", 0.0)] {
            let (cn, cl) = (test_rt(1), test_rt(1));
            let setup = |c: &Runtime| {
                let inter = c.object(&[("t_action", N(5.0))]);
                let npc = c.object(&[("id", s(id)), ("rep", N(rep)), ("inter", inter.clone())]);
                (npc, inter)
            };
            let ((mn, in_), (ml, il)) = (setup(&cn), setup(&cl));
            assert_same_result(
                &npc_set_inter(&cn, mn, &[]),
                &call_legacy(&cl, "NPC", "setInter", ml, &[]),
                &format!("NPC.setInter {id} rep={rep}"),
            );
            assert_eq!(snapshot_props(&cn, &in_), snapshot_props(&cl, &il));
        }

        // NPC.trig
        let (cn, cl) = (test_rt(1), test_rt(1));
        for c in [&cn, &cl] {
            let tr = c.object(&[("door_opened", B(true))]);
            let game = c.object(&[("triggers", tr)]);
            set_prop(c, &c.class("World"), "w", c.object(&[("game", game)])).unwrap();
        }
        assert_same_result(
            &npc_trig(&cn, U, &[s("door_opened")]),
            &call_legacy(&cl, "NPC", "trig", U, &[s("door_opened")]),
            "NPC.trig",
        );

        // NPC.landing
        for id in ["calam", "other"] {
            let (cn, cl) = (test_rt(1), test_rt(1));
            let (mn, ml) = (
                cn.object(&[("id", s(id)), ("rep", N(5.0))]),
                cl.object(&[("id", s(id)), ("rep", N(5.0))]),
            );
            assert_same_result(
                &npc_landing(&cn, mn.clone(), &[]),
                &call_legacy(&cl, "NPC", "landing", ml.clone(), &[]),
                &format!("NPC.landing {id}"),
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "rep", id);
        }

        // NPC.setIco (normal + null frame + missing owner error swallowed)
        for (has_owner, args) in [
            (true, vec![]),
            (true, vec![Null]),
            (true, vec![s("quest")]),
            (false, vec![s("quest")]),
        ] {
            let (cn, cl) = (test_rt(1), test_rt(1));
            let setup = |c: &Runtime| {
                let owner = if has_owner {
                    let ico = c.object(&[("currentFrame", s("none")), ("playing", B(true))]);
                    c.object(&[("ico", ico), ("icoFrame", s("def"))])
                } else {
                    Null
                };
                c.object(&[("owner", owner)])
            };
            let (mn, ml) = (setup(&cn), setup(&cl));
            assert_same_result(
                &npc_set_ico(&cn, mn.clone(), &args),
                &call_legacy(&cl, "NPC", "setIco", ml.clone(), &args),
                &format!("NPC.setIco owner={has_owner} args={args:?}"),
            );
            if has_owner {
                let ico_n = cn.get(cn.get(mn, "owner").unwrap(), "ico").unwrap();
                let ico_l = cl.get(cl.get(ml, "owner").unwrap(), "ico").unwrap();
                assert_same_prop(&cn, &ico_n, &cl, &ico_l, "currentFrame", "NPC.setIco");
                assert_same_prop(&cn, &ico_n, &cl, &ico_l, "playing", "NPC.setIco");
            }
        }

        // Script.analiz
        for xml_str in [
            "<a act='dial' targ='npc1' val='hi' t='1.5' n='3' opt1='4.9' opt2='-2.1'/>",
            "<a act='move' t='0'/>",
            "<a act='' t='0.5'/>",
            "<a targ='x'/>",
            "<a act='landlevel' val='lvl2'/>",
        ] {
            let (cn, cl) = (test_rt(1), test_rt(1));
            for c in [&cn, &cl] {
                set_prop(c, &c.class("World"), "fps", N(60.0)).unwrap();
            }
            let setup = |c: &Runtime| {
                let acts = c.array(vec![]);
                let me = c.object(&[("acts", acts.clone()), ("onTimer", B(false))]);
                let xml = c.xml(xml_str).unwrap();
                (me, acts, xml)
            };
            let ((mn, an, xn), (ml, al, xl)) = (setup(&cn), setup(&cl));
            assert_same_result(
                &script_analiz(&cn, mn.clone(), &[xn]),
                &call_legacy(&cl, "Script", "analiz", ml.clone(), &[xl]),
                &format!("Script.analiz {xml_str}"),
            );
            assert_same_prop(&cn, &mn, &cl, &ml, "onTimer", xml_str);
            assert_array_items_text_eq(
                &cn,
                &an,
                &cl,
                &al,
                &["act", "targ", "val", "t", "n", "opt1", "opt2"],
                xml_str,
            );
        }

        // Vendor.reset
        let (cn, cl) = (test_rt(1), test_rt(1));
        let setup = |c: &Runtime| {
            let b1 = c.object(&[("bou", N(4.0)), ("id", s("a"))]);
            let b2 = c.object(&[("bou", N(2.0)), ("id", s("b"))]);
            let buys = c.object(&[("a", b1), ("b", b2)]);
            (
                c.object(&[("kolBou", N(99.0)), ("buys", buys.clone())]),
                buys,
            )
        };
        let ((mn, bn), (ml, bl)) = (setup(&cn), setup(&cl));
        assert_same_result(
            &vendor_reset(&cn, mn.clone(), &[]),
            &call_legacy(&cl, "Vendor", "reset", ml.clone(), &[]),
            "Vendor.reset",
        );
        assert_same_prop(&cn, &mn, &cl, &ml, "kolBou", "Vendor.reset");
        for k in ["a", "b"] {
            let en = cn.get(bn.clone(), k).unwrap();
            let el = cl.get(bl.clone(), k).unwrap();
            assert_same_prop(&cn, &en, &cl, &el, "bou", "Vendor.reset");
        }
    }
}
