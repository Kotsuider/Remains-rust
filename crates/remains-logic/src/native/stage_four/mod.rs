//! Level 4 methods.
#![allow(
    unused_assignments,
    unused_parens,
    clippy::collapsible_if,
    clippy::redundant_closure_call
)]
use super::{arg, arg_i32, arg_num, get_bool, get_num, is_nullish, to_i32};
use crate::{Flow, Method, Result, Runtime, V, V::*, s};
mod abilities;
mod appearance;
mod enemies;
mod equipment;
mod hud;
mod locations;
mod particles;
mod player;
mod resources;
mod targeting;
mod units;
mod visuals;
mod weapons;
pub(super) fn lookup(name: &str, method: &str) -> Option<(Method, bool)> {
    match (name, method) {
        ("MainMenu", "infoOpt") => Some((resources::main_menu_info_opt, false)),
        ("Res", "guiText") => Some((resources::res_gui_text, true)),
        ("Res", "pipText") => Some((resources::res_pip_text, true)),
        ("Emitter", "cast") => Some((particles::emitter_cast, false)),
        ("GrLoader", "funLoaded") => Some((particles::gr_loader_fun_loaded, false)),
        ("Part", "step") => Some((particles::part_step, false)),
        ("Appear", "load") => Some((appearance::appear_load, false)),
        ("Appear", "chColor") => Some((appearance::appear_ch_color, false)),
        ("Appear", "changeHandler") => Some((appearance::appear_change_handler, false)),
        ("Appear", "openHandler") => Some((appearance::appear_open_handler, false)),
        ("Ctr", "Ctr") => Some((appearance::ctr_ctr, false)),
        ("GUI", "setItems") => Some((hud::gui_set_items, false)),
        ("GUI", "setTopText") => Some((hud::gui_set_top_text, false)),
        ("GUI", "infoText") => Some((hud::gui_info_text, false)),
        ("GUI", "infoEffText") => Some((hud::gui_info_eff_text, false)),
        ("PipBuck", "setPage") => Some((hud::pip_buck_set_page, false)),
        ("PipPage", "page2Click") => Some((hud::pip_page_page2_click, false)),
        ("PipPage", "setTopText") => Some((hud::pip_page_set_top_text, false)),
        ("PipPage", "selCatEvent") => Some((hud::pip_page_sel_cat_event, false)),
        ("PipPageOpt", "setStatus") => Some((hud::pip_page_opt_set_status, false)),
        ("PipPageStat", "gotoDef") => Some((hud::pip_page_stat_goto_def, false)),
        ("Sats", "clearAll") => Some((targeting::sats_clear_all, false)),
        ("Sats", "act") => Some((targeting::sats_act, false)),
        ("Stand", "createWeaponLists") => Some((targeting::stand_create_weapon_lists, false)),
        ("Stand", "createArtList") => Some((targeting::stand_create_art_list, false)),
        ("Stand", "createArmorList") => Some((targeting::stand_create_armor_list, false)),
        ("Area", "Area") => Some((locations::area_area, false)),
        ("Location", "Location") => Some((locations::location_location, false)),
        ("Location", "rebuild") => Some((locations::location_rebuild, false)),
        ("Trap", "getXmlParam") => Some((locations::trap_get_xml_param, false)),
        ("Armor", "getXmlParam") => Some((equipment::armor_get_xml_param, false)),
        ("Spell", "Spell") => Some((equipment::spell_spell, false)),
        ("Unit", "getXmlParam") => Some((units::unit_get_xml_param, false)),
        ("Unit", "setPos") => Some((units::unit_set_pos, false)),
        ("Unit", "outLoc") => Some((units::unit_out_loc, false)),
        ("Unit", "alarma") => Some((units::unit_alarma, false)),
        ("Unit", "initBurn") => Some((units::unit_init_burn, false)),
        ("Unit", "findCel") => Some((units::unit_find_cel, false)),
        ("UnitAIRobot", "setHero") => Some((enemies::unit_ai_robot_set_hero, false)),
        ("UnitAlicorn", "telepat") => Some((abilities::unit_alicorn_telepat, false)),
        ("UnitAlicorn", "castShit") => Some((abilities::unit_alicorn_cast_shit, false)),
        ("UnitAnt", "setHero") => Some((enemies::unit_ant_set_hero, false)),
        ("UnitBat", "setHero") => Some((enemies::unit_bat_set_hero, false)),
        ("UnitBloat", "setHero") => Some((enemies::unit_bloat_set_hero, false)),
        ("UnitEncl", "addVisual") => Some((visuals::unit_encl_add_visual, false)),
        ("UnitFish", "setHero") => Some((enemies::unit_fish_set_hero, false)),
        ("UnitMWall", "control") => Some((abilities::unit_m_wall_control, false)),
        ("UnitMWall", "setNull") => Some((abilities::unit_m_wall_set_null, false)),
        ("UnitMerc", "addVisual") => Some((visuals::unit_merc_add_visual, false)),
        ("UnitMerc", "remVisual") => Some((visuals::unit_merc_rem_visual, false)),
        ("UnitMerc", "setWeaponPos") => Some((visuals::unit_merc_set_weapon_pos, false)),
        ("UnitMonstrik", "setHero") => Some((enemies::unit_monstrik_set_hero, false)),
        ("UnitNPC", "findCel") => Some((abilities::unit_npc_find_cel, false)),
        ("UnitPet", "findCel") => Some((abilities::unit_pet_find_cel, false)),
        ("UnitPet", "atk") => Some((abilities::unit_pet_atk, false)),
        ("UnitPlayer", "setNull") => Some((player::unit_player_set_null, false)),
        ("UnitPlayer", "addVisual") => Some((player::unit_player_add_visual, false)),
        ("UnitPlayer", "controlOff") => Some((player::unit_player_control_off, false)),
        ("UnitPlayer", "changeWeaponNow") => Some((player::unit_player_change_weapon_now, false)),
        ("UnitZebra", "animate") => Some((visuals::unit_zebra_animate, false)),
        ("UnitZombie", "setHero") => Some((enemies::unit_zombie_set_hero, false)),
        ("VirtualUnit", "die") => Some((abilities::virtual_unit_die, false)),
        ("WClub", "setPers") => Some((weapons::w_club_set_pers, false)),
        ("WMagic", "setPers") => Some((weapons::w_magic_set_pers, false)),
        ("WPaint", "setPaint") => Some((weapons::w_paint_set_paint, false)),
        ("WThrow", "setTrass") => Some((weapons::w_throw_set_trass, false)),
        ("Weapon", "getXmlParam") => Some((weapons::weapon_get_xml_param, false)),
        ("Weapon", "setTrass") => Some((weapons::weapon_set_trass, false)),
        ("Weapon", "reloadWeapon") => Some((weapons::weapon_reload_weapon, false)),
        _ => None,
    }
}
