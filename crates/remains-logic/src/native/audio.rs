//! Level 2.01. Channel playback and stop requests are delegated to the host.
use super::{arg, arg_i32, as_instance, get_bool, get_num, is_nullish, set_prop, to_i32};
use crate::{Result, Runtime, V, V::*, s};

// @as3 ported fe.Snd.combatMusic | Refresh the combat timer even when the current track wins priority.
pub(crate) fn combat_music(c: &Runtime, snd: V, args: &[V]) -> Result<V> {
    let priority = arg_i32(c, args, 1, 0);
    let duration = arg_i32(c, args, 2, 150);
    set_prop(c, &snd, "t_combat", N(duration.into()))?;
    if f64::from(priority) > get_num(c, &snd, "currentMusicPrior")? {
        set_prop(c, &snd, "currentMusicPrior", N(priority.into()))?;
        c.call(snd, "playMusic", vec![arg(args, 0)])?;
    }
    Ok(U)
}

// @as3 ported fe.Snd.mmLoaded | Start the menu track when loading finishes with positive volume.
pub(crate) fn menu_loaded(c: &Runtime, snd: V, _: &[V]) -> Result<V> {
    if get_num(c, &snd, "musicVol")? > 0.0 {
        c.call(snd, "playMusic", vec![s("mainmenu")])?;
    }
    Ok(U)
}

fn transform(c: &Runtime, volume: f64) -> Result<V> {
    c.create("SoundTransform", vec![N(volume), N(0.0)])
}

// @as3 ported fe.Snd.updateMusicVol | Update the active channel or resume the selected track.
pub(crate) fn update_volume(c: &Runtime, snd: V, _: &[V]) -> Result<V> {
    let channel = c.get(snd.clone(), "musicCh")?;
    if c.truth(channel.clone()) {
        c.set(
            channel,
            "soundTransform",
            transform(c, get_num(c, &snd, "musicVol")?)?,
        )?;
    } else {
        c.call(snd, "playMusic", vec![])?;
    }
    Ok(U)
}

fn fade_previous(c: &Runtime, snd: &V, combat: bool) -> Result<()> {
    let mut time = to_i32(get_num(c, snd, "t_music")?);
    let previous = c.get(snd.clone(), "musicPrevCh")?;
    if time <= 0 || !c.truth(previous.clone()) {
        return Ok(());
    }
    if time % 10 == 1 {
        let volume = get_num(c, snd, "musicVol")? * f64::from(time) / 100.0;
        set_prop(c, &previous, "soundTransform", transform(c, volume)?)?;
    }
    if time <= 5 {
        c.call(previous, "stop", vec![])?;
        set_prop(c, snd, "musicPrevCh", Null)?;
        time = 0;
    }
    // AS3 decrements even after stopping, leaving -1 or -5.
    time -= if combat { 5 } else { 1 };
    set_prop(c, snd, "t_music", N(time.into()))
}

fn ambient(c: &Runtime, snd: &V, entry: V) -> Result<()> {
    let target = c.get(entry.clone(), "maxVol")?;
    let volume = c.num(target.clone());
    if !c.equal(c.get(entry.clone(), "curVol")?, target) {
        let playing = get_bool(c, &entry, "pl")?;
        let channel = c.get(entry.clone(), "ch")?;
        if !playing && volume > 0.0 {
            let name = c.text(c.get(entry.clone(), "txt")?);
            let sound = c.get(c.get(snd.clone(), "snd")?, &name)?;
            let sound = as_instance(c, &sound, "Sound");
            let mix = transform(c, volume * get_num(c, snd, "globalVol")?)?;
            let ch = c.call(sound, "play", vec![N(0.0), N(10000.0), mix])?;
            set_prop(c, &entry, "ch", ch)?;
            set_prop(c, &entry, "pl", B(true))?;
        } else if playing && c.truth(channel.clone()) {
            if volume <= 0.0 {
                c.call(channel, "stop", vec![])?;
                set_prop(c, &entry, "pl", B(false))?;
            } else if volume > 0.0 {
                let mix = transform(c, volume * get_num(c, snd, "globalVol")?)?;
                c.set(channel, "soundTransform", mix)?;
                set_prop(c, &entry, "curVol", N(volume))?;
            }
        }
    }
    let next = volume - 0.2;
    set_prop(c, &entry, "maxVol", N(if next < 0.0 { 0.0 } else { next }))
}

// @as3 ported fe.Snd.step | Tick music, combat and hit timers and mix ambient channels every five ticks.
pub(crate) fn step(c: &Runtime, snd: V, _: &[V]) -> Result<V> {
    let hit = to_i32(get_num(c, &snd, "t_hit")?);
    if hit > 0 {
        set_prop(c, &snd, "t_hit", N((hit - 1).into()))?;
    }
    let combat = to_i32(get_num(c, &snd, "t_combat")?);
    fade_previous(c, &snd, combat > 0)?;
    if combat > 0 {
        let world = c.get(c.class("World"), "w")?;
        if combat == 1 {
            set_prop(c, &snd, "currentMusicPrior", N(0.0))?;
            c.call(
                snd.clone(),
                "playMusic",
                vec![c.get(world.clone(), "currentMusic")?],
            )?;
        }
        let pip = c.get(world.clone(), "pip")?;
        if is_nullish(&pip)
            || (!get_bool(c, &pip, "active")? && !get_bool(c, &c.get(world, "sats")?, "active")?)
        {
            set_prop(c, &snd, "t_combat", N((combat - 1).into()))?;
        }
    }
    let timer = to_i32(get_num(c, &snd, "t_shum")?).wrapping_sub(1);
    set_prop(
        c,
        &snd,
        "t_shum",
        N(if timer <= 0 { 5.0 } else { timer.into() }),
    )?;
    if timer <= 0 {
        for entry in c.items(c.get(snd.clone(), "shumArr")?, true)? {
            ambient(c, &snd, entry)?;
        }
    }
    Ok(U)
}
