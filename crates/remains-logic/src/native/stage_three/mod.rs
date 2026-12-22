//! Level 3 methods.
#![allow(
    unused_assignments,
    unused_parens,
    clippy::collapsible_if,
    clippy::redundant_closure_call
)]
use super::{arg, get_bool, get_num, is_nullish, to_i32};
use crate::{Flow, Method, Result, Runtime, V, V::*, s};
mod alicorn;
mod animation;
mod graphics;
mod hud;
mod interactions;
mod movement;
mod player;
mod resources;
mod saves;
mod stats;
mod units;
mod weapons;
mod world;
pub(super) fn lookup(name: &str, method: &str) -> Option<(Method, bool)> {
    match (name, method) {
        ("MainMenu", "funNewGame") => Some((resources::main_menu_fun_new_game, false)),
        ("Obj", "err") => Some((resources::obj_err, false)),
        ("Pt", "err") => Some((resources::pt_err, false)),
        ("Res", "txt") => Some((resources::res_txt, true)),
        ("Snd", "load") => Some((resources::snd_load, true)),
        ("Emitter", "init") => Some((graphics::emitter_init, true)),
        ("Grafon", "Grafon") => Some((graphics::grafon_grafon, false)),
        ("Grafon", "checkLoaded") => Some((graphics::grafon_check_loaded, false)),
        ("Part", "setNull") => Some((graphics::part_set_null, false)),
        ("Part", "initBlit") => Some((graphics::part_init_blit, false)),
        ("Appear", "setTransforms") => Some((graphics::appear_set_transforms, false)),
        ("Appear", "setColor") => Some((graphics::appear_set_color, false)),
        ("GUI", "showPortCel") => Some((hud::gui_show_port_cel, false)),
        ("GUI", "messText") => Some((hud::gui_mess_text, false)),
        ("PipBuck", "setRPanel") => Some((hud::pip_buck_set_r_panel, false)),
        ("PipPage", "setStatus") => Some((hud::pip_page_set_status, false)),
        ("PipPage", "statScroll") => Some((hud::pip_page_stat_scroll, false)),
        ("PipPageOpt", "unshowSetKey") => Some((hud::pip_page_opt_unshow_set_key, false)),
        ("PipPageOpt", "optScroll") => Some((hud::pip_page_opt_opt_scroll, false)),
        ("SatsCel", "remove") => Some((hud::sats_cel_remove, false)),
        ("Box", "setDoor") => Some((world::box_set_door, false)),
        ("CheckPoint", "remVisual") => Some((world::check_point_rem_visual, false)),
        ("Game", "getScript") => Some((world::game_get_script, false)),
        ("Land", "artStep") => Some((world::land_art_step, false)),
        ("Location", "buildLoc") => Some((world::location_build_loc, false)),
        ("Location", "recalcWater") => Some((world::location_recalc_water, false)),
        ("Location", "createHealBonus") => Some((world::location_create_heal_bonus, false)),
        ("Location", "lightAll") => Some((world::location_light_all, false)),
        ("Trap", "remVisual") => Some((world::trap_rem_visual, false)),
        ("Trap", "die") => Some((world::trap_die, false)),
        ("Interact", "move") => Some((interactions::interact_move, false)),
        ("NPC", "init") => Some((interactions::npc_init, false)),
        ("Coord", "step") => Some((interactions::coord_step, false)),
        ("Effect", "checkT") => Some((interactions::effect_check_t, false)),
        ("Mine", "save") => Some((interactions::mine_save, false)),
        ("Pers", "Pers") => Some((stats::pers_pers, false)),
        ("Pers", "traumaParameters") => Some((stats::pers_trauma_parameters, false)),
        ("Pers", "setInvParameters") => Some((stats::pers_set_inv_parameters, false)),
        ("Unit", "initIco") => Some((units::unit_init_ico, true)),
        ("Unit", "setHero") => Some((units::unit_set_hero, false)),
        ("Unit", "unsit") => Some((units::unit_unsit, false)),
        ("Unit", "initBlit") => Some((units::unit_init_blit, false)),
        ("Unit", "addVisual") => Some((units::unit_add_visual, false)),
        ("Unit", "remVisual") => Some((units::unit_rem_visual, false)),
        ("Unit", "exterminate") => Some((units::unit_exterminate, false)),
        ("Unit", "setCel") => Some((units::unit_set_cel, false)),
        ("Unit", "findGrenades") => Some((units::unit_find_grenades, false)),
        ("Unit", "findLevit") => Some((units::unit_find_levit, false)),
        ("UnitAIRobot", "save") => Some((saves::unit_ai_robot_save, false)),
        ("UnitAlicorn", "save") => Some((alicorn::unit_alicorn_save, false)),
        ("UnitAlicorn", "findBox") => Some((alicorn::unit_alicorn_find_box, false)),
        ("UnitAlicorn", "visDetails") => Some((alicorn::unit_alicorn_vis_details, false)),
        ("UnitBloat", "save") => Some((saves::unit_bloat_save, false)),
        ("UnitBossAlicorn", "setWeaponPos") => {
            Some((alicorn::unit_boss_alicorn_set_weapon_pos, false))
        }
        ("UnitBossAlicorn", "findBox") => Some((alicorn::unit_boss_alicorn_find_box, false)),
        ("UnitBossRaider", "save") => Some((saves::unit_boss_raider_save, false)),
        ("UnitBossUltra", "save") => Some((saves::unit_boss_ultra_save, false)),
        ("UnitCaptive", "save") => Some((saves::unit_captive_save, false)),
        ("UnitDamager", "save") => Some((saves::unit_damager_save, false)),
        ("UnitDron", "save") => Some((movement::unit_dron_save, false)),
        ("UnitDron", "forces") => Some((movement::unit_dron_forces, false)),
        ("UnitEncl", "animate") => Some((animation::unit_encl_animate, false)),
        ("UnitEqd", "animate") => Some((animation::unit_eqd_animate, false)),
        ("UnitGutsy", "forces") => Some((movement::unit_gutsy_forces, false)),
        ("UnitHellhound", "look") => Some((animation::unit_hellhound_look, false)),
        ("UnitHellhound", "animate") => Some((animation::unit_hellhound_animate, false)),
        ("UnitNecros", "forces") => Some((movement::unit_necros_forces, false)),
        ("UnitPet", "forces") => Some((movement::unit_pet_forces, false)),
        ("UnitPet", "visDetails") => Some((movement::unit_pet_vis_details, false)),
        ("UnitPet", "visCelUnit") => Some((movement::unit_pet_vis_cel_unit, false)),
        ("UnitPlayer", "dropTeleObj") => Some((player::unit_player_drop_tele_obj, false)),
        ("UnitPlayer", "lookInvis") => Some((player::unit_player_look_invis, false)),
        ("UnitPlayer", "setWeaponPos") => Some((player::unit_player_set_weapon_pos, false)),
        ("UnitPlayer", "anim") => Some((player::unit_player_anim, false)),
        ("UnitPlayer", "sndStep") => Some((player::unit_player_snd_step, false)),
        ("UnitPlayer", "sndFall") => Some((player::unit_player_snd_fall, false)),
        ("UnitPonPon", "save") => Some((saves::unit_pon_pon_save, false)),
        ("UnitProtect", "animate") => Some((animation::unit_protect_animate, false)),
        ("UnitRaider", "save") => Some((animation::unit_raider_save, false)),
        ("UnitRaider", "setWeaponPos") => Some((animation::unit_raider_set_weapon_pos, false)),
        ("UnitRaider", "animate") => Some((animation::unit_raider_animate, false)),
        ("UnitRanger", "animate") => Some((animation::unit_ranger_animate, false)),
        ("UnitSpectre", "forces") => Some((movement::unit_spectre_forces, false)),
        ("UnitSpectre", "command") => Some((movement::unit_spectre_command, false)),
        ("UnitSpriteBot", "forces") => Some((movement::unit_sprite_bot_forces, false)),
        ("UnitTrap", "save") => Some((saves::unit_trap_save, false)),
        ("UnitTrigger", "save") => Some((saves::unit_trigger_save, false)),
        ("UnitTurret", "save") => Some((saves::unit_turret_save, false)),
        ("UnitVortex", "forces") => Some((movement::unit_vortex_forces, false)),
        ("UnitZombie", "save") => Some((saves::unit_zombie_save, false)),
        ("UnitZombie", "vykop") => Some((saves::unit_zombie_vykop, false)),
        ("Bullet", "setNull") => Some((weapons::bullet_set_null, false)),
        ("Bullet", "err") => Some((weapons::bullet_err, false)),
        ("MagSymbol", "setNull") => Some((weapons::mag_symbol_set_null, false)),
        ("MagSymbol", "err") => Some((weapons::mag_symbol_err, false)),
        ("Trasser", "trass") => Some((weapons::trasser_trass, false)),
        ("WClub", "addVisual") => Some((weapons::w_club_add_visual, false)),
        ("WClub", "remVisual") => Some((weapons::w_club_rem_visual, false)),
        ("WClub", "weaponAttack") => Some((weapons::w_club_weapon_attack, false)),
        ("WClub", "crash") => Some((weapons::w_club_crash, false)),
        ("WThrow", "setNull") => Some((weapons::w_throw_set_null, false)),
        ("Weapon", "setPers") => Some((weapons::weapon_set_pers, false)),
        ("Weapon", "isLine") => Some((weapons::weapon_is_line, false)),
        ("Weapon", "setAmmo") => Some((weapons::weapon_set_ammo, false)),
        _ => None,
    }
}
