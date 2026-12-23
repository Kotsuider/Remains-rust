//! Level 5 methods.
#![allow(
    unused_assignments,
    unused_parens,
    clippy::collapsible_if,
    clippy::redundant_closure_call
)]
use super::{arg, arg_bool, arg_i32, arg_num, get_bool, get_num, is_nullish, to_i32};
use crate::{Flow, Method, Result, Runtime, V, V::*, s};
mod appearance;
mod enemies;
mod equipment;
mod graphics;
mod hud;
mod info;
mod menu;
mod player;
mod settings;
mod status;
mod targeting;
mod trade;
mod units;
mod weapons;
mod world;
pub(super) fn lookup(name: &str, method: &str) -> Option<(Method, bool)> {
    match (name, method) {
        ("MainMenu", "mainMenuOff") => Some((menu::main_menu_main_menu_off, false)),
        ("MainMenu", "funLoadFile") => Some((menu::main_menu_fun_load_file, false)),
        ("MainMenu", "funAbout") => Some((menu::main_menu_fun_about, false)),
        ("World", "exitLand") => Some((menu::world_exit_land, false)),
        ("World", "showError") => Some((menu::world_show_error, false)),
        ("World", "setLoadScreen") => Some((menu::world_set_load_screen, false)),
        ("Emitter", "emit") => Some((graphics::emitter_emit, true)),
        ("Grafon", "drawAllObjs") => Some((graphics::grafon_draw_all_objs, false)),
        ("Appear", "setLang") => Some((appearance::appear_set_lang, false)),
        ("Appear", "detach") => Some((appearance::appear_detach, false)),
        ("Appear", "buttonCancel") => Some((appearance::appear_button_cancel, false)),
        ("Appear", "buttonDef") => Some((appearance::appear_button_def, false)),
        ("Appear", "save") => Some((appearance::appear_save, false)),
        ("Camera", "setZoom") => Some((graphics::camera_set_zoom, false)),
        ("GUI", "GUI") => Some((hud::gui_gui, false)),
        ("GUI", "showSelector") => Some((hud::gui_show_selector, false)),
        ("GUI", "setCelObj") => Some((hud::gui_set_cel_obj, false)),
        ("GUI", "setAll") => Some((hud::gui_set_all, false)),
        ("PipBuck", "updateLang") => Some((hud::pip_buck_update_lang, false)),
        ("PipBuck", "pageClick") => Some((hud::pip_buck_page_click, false)),
        ("PipBuck", "supply") => Some((hud::pip_buck_supply, false)),
        ("PipPage", "PipPage") => Some((info::pip_page_pip_page, false)),
        ("PipPage", "effStr") => Some((info::pip_page_eff_str, true)),
        ("PipPage", "updateLang") => Some((info::pip_page_update_lang, false)),
        ("PipPage", "craftInfo") => Some((info::pip_page_craft_info, false)),
        ("PipPage", "infoQuest") => Some((info::pip_page_info_quest, false)),
        ("PipPage", "factor") => Some((info::pip_page_factor, false)),
        ("PipPageInfo", "setSubPages") => Some((info::pip_page_info_set_sub_pages, false)),
        ("PipPageInfo", "setStatItem") => Some((info::pip_page_info_set_stat_item, false)),
        ("PipPageInfo", "vulner") => Some((info::pip_page_info_vulner, false)),
        ("PipPageInfo", "itemClick") => Some((info::pip_page_info_item_click, false)),
        ("PipPageInv", "setStatItem") => Some((status::pip_page_inv_set_stat_item, false)),
        ("PipPageInv", "buttonOk") => Some((status::pip_page_inv_button_ok, false)),
        ("PipPageMed", "statInfo") => Some((status::pip_page_med_stat_info, false)),
        ("PipPageMed", "showBottext") => Some((status::pip_page_med_show_bottext, false)),
        ("PipPageOpt", "saveObj") => Some((settings::pip_page_opt_save_obj, true)),
        ("PipPageOpt", "showSaveInfo") => Some((settings::pip_page_opt_show_save_info, true)),
        ("PipPageOpt", "setStatItem") => Some((settings::pip_page_opt_set_stat_item, false)),
        ("PipPageOpt", "showSetKey") => Some((settings::pip_page_opt_show_set_key, false)),
        ("PipPageOpt", "completeHandler") => Some((settings::pip_page_opt_complete_handler, false)),
        ("PipPageStat", "setStatItem") => Some((status::pip_page_stat_set_stat_item, false)),
        ("PipPageStat", "selSkill") => Some((status::pip_page_stat_sel_skill, false)),
        ("PipPageStat", "showBottext") => Some((status::pip_page_stat_show_bottext, false)),
        ("PipPageVend", "showBottext") => Some((trade::pip_page_vend_show_bottext, false)),
        ("PipPageVend", "setStatItem") => Some((trade::pip_page_vend_set_stat_item, false)),
        ("PipPageVend", "selBuy") => Some((trade::pip_page_vend_sel_buy, false)),
        ("PipPageWork", "setSubPages") => Some((trade::pip_page_work_set_sub_pages, false)),
        ("PipPageWork", "showBottext") => Some((trade::pip_page_work_show_bottext, false)),
        ("PipPageWork", "checkScheme") => Some((trade::pip_page_work_check_scheme, false)),
        ("Sats", "step2") => Some((targeting::sats_step2, false)),
        ("Sats", "setCel") => Some((targeting::sats_set_cel, false)),
        ("Sats", "getUnits") => Some((targeting::sats_get_units, false)),
        ("Sats", "trass") => Some((targeting::sats_trass, false)),
        ("Land", "newLoc") => Some((world::land_new_loc, false)),
        ("Probation", "Probation") => Some((world::probation_probation, false)),
        ("Trap", "Trap") => Some((world::trap_trap, false)),
        ("Interact", "update") => Some((world::interact_update, false)),
        ("Interact", "setDoor") => Some((world::interact_set_door, false)),
        ("Item", "Item") => Some((world::item_item, false)),
        ("Item", "checkAuto") => Some((world::item_check_auto, false)),
        ("Armor", "Armor") => Some((equipment::armor_armor, false)),
        ("Armor", "upgrade") => Some((equipment::armor_upgrade, false)),
        ("Invent", "nextItem") => Some((equipment::invent_next_item, false)),
        ("Invent", "repWeapon") => Some((equipment::invent_rep_weapon, false)),
        ("Invent", "repairWeapon") => Some((equipment::invent_repair_weapon, false)),
        ("Invent", "favItem") => Some((equipment::invent_fav_item, false)),
        ("Invent", "retMass") => Some((equipment::invent_ret_mass, false)),
        ("Pers", "addSkill") => Some((units::pers_add_skill, false)),
        ("Pers", "trauma") => Some((units::pers_trauma, false)),
        ("Pers", "repTex") => Some((units::pers_rep_tex, false)),
        ("Unit", "setNull") => Some((units::unit_set_null, false)),
        ("Unit", "heal") => Some((units::unit_heal, false)),
        ("Unit", "expl") => Some((units::unit_expl, false)),
        ("UnitAIRobot", "alarma") => Some((enemies::unit_ai_robot_alarma, false)),
        ("UnitAlicorn", "getXmlParam") => Some((enemies::unit_alicorn_get_xml_param, false)),
        ("UnitAlicorn", "budilo") => Some((enemies::unit_alicorn_budilo, false)),
        ("UnitAlicorn", "alarma") => Some((enemies::unit_alicorn_alarma, false)),
        ("UnitAnt", "getXmlParam") => Some((enemies::unit_ant_get_xml_param, false)),
        ("UnitBloat", "getXmlParam") => Some((enemies::unit_bloat_get_xml_param, false)),
        ("UnitDamager", "getXmlParam") => Some((enemies::unit_damager_get_xml_param, false)),
        ("UnitDron", "alarma") => Some((enemies::unit_dron_alarma, false)),
        ("UnitHellhound", "getXmlParam") => Some((enemies::unit_hellhound_get_xml_param, false)),
        ("UnitPet", "heal") => Some((units::unit_pet_heal, false)),
        ("UnitPet", "resurrect") => Some((units::unit_pet_resurrect, false)),
        ("UnitPlayer", "inLoc") => Some((player::unit_player_in_loc, false)),
        ("UnitPlayer", "heal") => Some((player::unit_player_heal, false)),
        ("UnitPlayer", "changePaintWeapon") => {
            Some((player::unit_player_change_paint_weapon, false))
        }
        ("UnitPlayer", "changeSpell") => Some((player::unit_player_change_spell, false)),
        ("UnitPlayer", "chSloy") => Some((player::unit_player_ch_sloy, false)),
        ("UnitProtect", "setHero") => Some((enemies::unit_protect_set_hero, false)),
        ("UnitRaider", "getXmlParam") => Some((enemies::unit_raider_get_xml_param, false)),
        ("UnitRaider", "alarma") => Some((enemies::unit_raider_alarma, false)),
        ("UnitSpriteBot", "alarma") => Some((enemies::unit_sprite_bot_alarma, false)),
        ("UnitTrigger", "getXmlParam") => Some((enemies::unit_trigger_get_xml_param, false)),
        ("UnitTurret", "setPos") => Some((enemies::unit_turret_set_pos, false)),
        ("UnitTurret", "findCel") => Some((enemies::unit_turret_find_cel, false)),
        ("UnitVortex", "alarma") => Some((enemies::unit_vortex_alarma, false)),
        ("UnitZombie", "getXmlParam") => Some((enemies::unit_zombie_get_xml_param, false)),
        ("UnitZombie", "setPos") => Some((enemies::unit_zombie_set_pos, false)),
        ("UnitZombie", "alarma") => Some((enemies::unit_zombie_alarma, false)),
        ("UnitZombie", "initBurn") => Some((enemies::unit_zombie_init_burn, false)),
        ("WThrow", "attack") => Some((weapons::w_throw_attack, false)),
        ("Weapon", "Weapon") => Some((weapons::weapon_weapon, false)),
        ("Weapon", "updVariant") => Some((weapons::weapon_upd_variant, false)),
        ("Weapon", "checkAvail") => Some((weapons::weapon_check_avail, false)),
        ("Weapon", "unloadWeapon") => Some((weapons::weapon_unload_weapon, false)),
        ("Weapon", "write") => Some((weapons::weapon_write, false)),
        _ => None,
    }
}
