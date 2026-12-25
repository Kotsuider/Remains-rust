//! Native Rust implementations of AS3 methods.
//!
//! Submodules follow the functional blocks in the level plans and
//! exposes readable `snake_case` functions plus pure typed helpers where
//! applicable. `Runtime` dispatch checks `lookup` here first and falls back
//! to `crate::generated::lookup` for blocks that have not been migrated yet.

use crate::{Method, Result, Runtime, V};

mod audio;
mod base;
mod bosses;
mod box_obj;
mod creatures;
mod graphics;
mod input;
mod items;
mod location;
mod pipbuck;
mod pipbuck_pages;
mod player;
mod projectiles;
mod resources;
mod robots;
#[cfg(not(feature = "level-five-reference"))]
mod stage_five;
#[cfg(not(feature = "level-four-reference"))]
mod stage_four;
#[cfg(not(feature = "level-three-reference"))]
mod stage_three;
#[cfg(not(feature = "level-two-reference"))]
mod stage_two;
mod stats;
mod ui;
mod units;
mod weapons;
mod world;

pub use base::color_filter;
pub use location::collision_unit_grid;

/// Dispatch table for rewritten level-one methods: `(class_name, method_name) -> (fn, is_static)`.
pub(crate) fn lookup(name: &str, method: &str) -> Option<(Method, bool)> {
    #[cfg(not(feature = "level-three-reference"))]
    if let Some(method) = stage_three::lookup(name, method) {
        return Some(method);
    }
    #[cfg(not(feature = "level-four-reference"))]
    if let Some(method) = stage_four::lookup(name, method) {
        return Some(method);
    }
    #[cfg(not(feature = "level-five-reference"))]
    if let Some(method) = stage_five::lookup(name, method) {
        return Some(method);
    }
    match (name, method) {
        ("Location", "colorFilter") => Some((base::transform, false)),
        ("Tile", "hole") => Some((base::hole, false)),
        ("Tile", "getMaxY") => Some((base::surface_y, false)),
        ("Tile", "inForm") => Some((base::in_form, false)),
        ("Camera", "setKoord") => Some((base::set_coordinates, false)),
        ("Game", "addNote") => Some((base::add_note, false)),
        ("Obj", "command") => Some((base::command, false)),
        ("Obj", "norma") => Some((base::limit_vector, false)),
        ("Obj", "getRasst2") => Some((base::distance_squared, false)),
        ("Obj", "udarBullet") => Some((base::bullet_hit_default, false)),
        ("Obj", "die" | "setVisState" | "Obj" | "checkStay" | "locout") => {
            Some((base::empty, false))
        }
        ("Obj", "save") => Some((base::save, false)),
        ("Trasser", "Trasser") => Some((base::empty, false)),
        ("BlitAnim", "BlitAnim") => Some((base::empty, false)),
        // Block 05: Location
        ("Location", "addPlayer") => Some((location::location_add_player, false)),
        ("Location", "addSignPost") => Some((location::location_add_sign_post, false)),
        ("Location", "addEnSpawn") => Some((location::location_add_en_spawn, false)),
        ("Location", "setNoObj") => Some((location::location_set_no_obj, false)),
        ("Location", "mainFrame") => Some((location::location_main_frame, false)),
        ("Location", "setKolEn") => Some((location::location_set_kol_en, false)),
        ("Location", "randomUnit") => Some((location::location_random_unit, false)),
        ("Location", "randomCid") => Some((location::location_random_cid, false)),
        ("Location", "resetUnits") => Some((location::location_reset_units, false)),
        ("Location", "isAct") => Some((location::location_is_act, false)),
        ("Location", "getTile") => Some((location::location_get_tile, false)),
        ("Location", "getAbsTile") => Some((location::location_get_abs_tile, false)),
        ("Location", "collisionUnit") => Some((location::location_collision_unit, false)),
        ("Location", "insKontur") => Some((location::location_ins_kontur, false)),
        ("Location", "uslKontur") => Some((location::location_usl_kontur, false)),
        ("Location", "uslPontur") => Some((location::location_usl_pontur, false)),
        ("Location", "uslBontur") => Some((location::location_usl_bontur, false)),
        ("Location", "testTile") => Some((location::location_test_tile, false)),
        ("Location", "drawMapObj") => Some((location::location_draw_map_obj, false)),
        ("Location", "budilo") => Some((location::location_budilo, false)),
        ("Location", "electroCheck") => Some((location::location_electro_check, false)),
        ("Location", "robocellActivate") => Some((location::location_robocell_activate, false)),
        ("Location", "lighting") => Some((location::location_lighting, false)),
        ("Location", "lighting2") => Some((location::location_lighting2, false)),
        ("Location", "showSign") => Some((location::location_show_sign, false)),
        ("Location", "newGrenade") => Some((location::location_new_grenade, false)),
        ("Location", "remGrenade") => Some((location::location_rem_grenade, false)),
        // Block 06: Box & room objects
        ("Box", "addVisual") => Some((box_obj::box_add_visual, false)),
        ("Box", "remVisual") => Some((box_obj::box_rem_visual, false)),
        ("Box", "attDoor") => Some((box_obj::box_att_door, false)),
        ("Box", "attMoln") => Some((box_obj::box_att_moln, false)),
        ("Box", "forces") => Some((box_obj::box_forces, false)),
        ("Box", "checkShelf") => Some((box_obj::box_check_shelf, false)),
        ("Box", "runVis") => Some((box_obj::box_run_vis, false)),
        ("Box", "collisionTile") => Some((box_obj::box_collision_tile, false)),
        ("CheckPoint", "addVisual") => Some((box_obj::check_point_add_visual, false)),
        ("Loot", "shine") => Some((box_obj::loot_shine, false)),
        ("Loot", "checkShelf") => Some((box_obj::loot_check_shelf, false)),
        ("Probation", "checkAllCon") => Some((box_obj::probation_check_all_con, false)),
        ("Probation", "resetWave") => Some((box_obj::probation_reset_wave, false)),
        ("Trap", "addVisual") => Some((box_obj::trap_add_visual, false)),
        // Block 07: items, loot, interact, NPC, script & vendor
        ("Interact", "save") => Some((items::interact_save, false)),
        ("Interact", "getChance") => Some((items::interact_get_chance, false)),
        ("Interact", "off") => Some((items::interact_off, false)),
        ("Interact", "moveTo") => Some((items::interact_move_to, false)),
        ("Interact", "receipt") => Some((items::interact_receipt, false)),
        ("Item", "itemTip") => Some((items::item_item_tip, false)),
        ("Item", "getPrice") => Some((items::item_get_price, false)),
        ("Item", "getMultPrice") => Some((items::item_get_mult_price, false)),
        ("Item", "save") => Some((items::item_save, false)),
        ("Item", "trade") => Some((items::item_trade, false)),
        ("LootGen", "init") => Some((items::loot_gen_init, true)),
        ("LootGen", "getRandom") => Some((items::loot_gen_get_random, true)),
        ("LootGen", "isrnd") => Some((items::loot_gen_isrnd, true)),
        ("NPC", "save") => Some((items::npc_save, false)),
        ("NPC", "setInter") => Some((items::npc_set_inter, false)),
        ("NPC", "trig") => Some((items::npc_trig, false)),
        ("NPC", "landing") => Some((items::npc_landing, false)),
        ("NPC", "setIco") => Some((items::npc_set_ico, false)),
        ("Script", "analiz") => Some((items::script_analiz, false)),
        ("Vendor", "reset") => Some((items::vendor_reset, false)),
        // Block 08: armor, coord, inventory & stats (Pers)
        ("Armor", "setArmor") => Some((stats::armor_set_armor, false)),
        ("Armor", "needComp") => Some((stats::armor_need_comp, false)),
        ("Coord", "rndOpened") => Some((stats::coord_rnd_opened, false)),
        ("Invent", "getMed") => Some((stats::invent_get_med, false)),
        ("Invent", "plusItem") => Some((stats::invent_plus_item, false)),
        ("Invent", "checkKol") => Some((stats::invent_check_kol, false)),
        ("Invent", "takeScript") => Some((stats::invent_take_script, false)),
        ("Invent", "getKolAmmos") => Some((stats::invent_get_kol_ammos, false)),
        ("Invent", "addAllAmmo") => Some((stats::invent_add_all_ammo, false)),
        ("Invent", "save") => Some((stats::invent_save, false)),
        ("Pers", "setGlobalDif") => Some((stats::pers_set_global_dif, false)),
        ("Pers", "defaultParams") => Some((stats::pers_default_params, false)),
        ("Pers", "getSkLevel") => Some((stats::pers_get_sk_level, false)),
        ("Pers", "getSkBonus") => Some((stats::pers_get_sk_bonus, false)),
        ("Pers", "skillIsPost") => Some((stats::pers_skill_is_post, false)),
        ("Pers", "getPostSkLevel") => Some((stats::pers_get_post_sk_level, false)),
        ("Pers", "xpProgress") => Some((stats::pers_xp_progress, false)),
        ("Pers", "xpProgress06") => Some((stats::pers_xp_progress06, false)),
        ("Pers", "setBegFactor") => Some((stats::pers_set_beg_factor, false)),
        ("Pers", "setFactor") => Some((stats::pers_set_factor, false)),
        ("Pers", "setAllSt") => Some((stats::pers_set_all_st, false)),
        ("Pers", "setPonpon") => Some((stats::pers_set_ponpon, false)),
        ("Pers", "healAll") => Some((stats::pers_heal_all, false)),
        ("Pers", "checkHP") => Some((stats::pers_check_hp, false)),
        ("Pers", "getLockTip") => Some((stats::pers_get_lock_tip, false)),
        ("Pers", "dopusk") => Some((stats::pers_dopusk, false)),
        ("Pers", "getLockMaster") => Some((stats::pers_get_lock_master, false)),
        ("Pers", "setRoboowl") => Some((stats::pers_set_roboowl, false)),
        // Block 09: shared Unit & VirtualUnit logic
        ("Unit", "checkTrig") => Some((units::unit_check_trig, false)),
        ("Unit", "setLevel") => Some((units::unit_set_level, false)),
        ("Unit", "setHeroVulners") => Some((units::unit_set_hero_vulners, false)),
        ("Unit", "isNoResBoss") => Some((units::unit_is_no_res_boss, false)),
        ("Unit", "err") => Some((units::unit_err, false)),
        ("Unit", "control") => Some((units::unit_control, false)),
        ("Unit", "emergence") => Some((units::unit_emergence, false)),
        ("Unit", "run2") => Some((units::unit_run2, false)),
        ("Unit", "sit") => Some((units::unit_sit, false)),
        ("Unit", "collisionTile") => Some((units::unit_collision_tile, false)),
        ("Unit", "checkShelf") => Some((units::unit_check_shelf, false)),
        ("Unit", "otryv") => Some((units::unit_otryv, false)),
        ("Unit", "blit") => Some((units::unit_blit, false)),
        ("Unit", "animate") => Some((units::unit_animate, false)),
        ("Unit", "sndFall") => Some((units::unit_snd_fall, false)),
        ("Unit", "setVisPos") => Some((units::unit_set_vis_pos, false)),
        ("Unit", "setHpbarPos") => Some((units::unit_set_hpbar_pos, false)),
        ("Unit", "setWeaponPos") => Some((units::unit_set_weapon_pos, false)),
        ("Unit", "setPunchWeaponPos") => Some((units::unit_set_punch_weapon_pos, false)),
        ("Unit", "remEffect") => Some((units::unit_rem_effect, false)),
        ("Unit", "setSkillParam") => Some((units::unit_set_skill_param, false)),
        ("Unit", "dopTest") => Some((units::unit_dop_test, false)),
        ("Unit", "otbros") => Some((units::unit_otbros, false)),
        ("Unit", "hack") => Some((units::unit_hack, false)),
        ("Unit", "incStat") => Some((units::unit_inc_stat, false)),
        ("Unit", "isMeet") => Some((units::unit_is_meet, false)),
        ("Unit", "listen") => Some((units::unit_listen, false)),
        ("Unit", "isrnd") => Some((units::unit_isrnd, false)),
        ("VirtualUnit", "udarUnit") => Some((units::virtual_unit_udar_unit, false)),
        ("VirtualUnit", "udarBox") => Some((units::virtual_unit_udar_box, false)),
        // Block 10: player, effects, mines, spells & pony
        ("Effect", "getXmlParam") => Some((player::effect_get_xml_param, false)),
        ("Effect", "visEff") => Some((player::effect_vis_eff, false)),
        ("Mine", "setVis") => Some((player::mine_set_vis, false)),
        ("Spell", "step") => Some((player::spell_step, false)),
        ("Spell", "cast_mshit") => Some((player::spell_cast_mshit, false)),
        ("Spell", "cast_cryst") => Some((player::spell_cast_cryst, false)),
        ("UnitPlayer", "testFunction") => Some((player::unit_player_test_function, false)),
        ("UnitPlayer", "setSpeeds") => Some((player::unit_player_set_speeds, false)),
        ("UnitPlayer", "otbrosTele") => Some((player::unit_player_otbros_tele, false)),
        ("UnitPlayer", "castSpell") => Some((player::unit_player_cast_spell, false)),
        ("UnitPlayer", "spellDisact") => Some((player::unit_player_spell_disact, false)),
        ("UnitPlayer", "throwForceRelat") => Some((player::unit_player_throw_force_relat, false)),
        ("UnitPlayer", "controlOn") => Some((player::unit_player_control_on, false)),
        ("UnitPlayer", "unlurk") => Some((player::unit_player_unlurk, false)),
        ("UnitPlayer", "endAllEffect") => Some((player::unit_player_end_all_effect, false)),
        ("UnitPlayer", "clearAddictions") => Some((player::unit_player_clear_addictions, false)),
        ("UnitPlayer", "observation") => Some((player::unit_player_observation, false)),
        ("UnitPlayer", "raddamage") => Some((player::unit_player_raddamage, false)),
        ("UnitPlayer", "getInvAmmo") => Some((player::unit_player_get_inv_ammo, false)),
        ("UnitPlayer", "setPunchWeaponPos") => {
            Some((player::unit_player_set_punch_weapon_pos, false))
        }
        ("UnitPlayer", "setFilters") => Some((player::unit_player_set_filters, false)),
        ("UnitPlayer", "stopAnim") => Some((player::unit_player_stop_anim, false)),
        ("UnitPlayer", "getStayFrame") => Some((player::unit_player_get_stay_frame, false)),
        ("UnitPlayer", "refreshVis") => Some((player::unit_player_refresh_vis, false)),
        ("UnitPon", "weaponLevit") => Some((player::unit_pon_weapon_levit, false)),
        ("UnitPonPon", "animate") => Some((player::unit_pon_pon_animate, false)),
        // Block 11: weapons
        ("Weapon", "err") => Some((weapons::weapon_err, false)),
        ("Weapon", "getVisParam") => Some((weapons::weapon_get_vis_param, false)),
        ("Weapon", "getSndParam") => Some((weapons::weapon_get_snd_param, false)),
        ("Weapon", "getDopParam") => Some((weapons::weapon_get_dop_param, false)),
        ("Weapon", "getPhisParam") => Some((weapons::weapon_get_phis_param, false)),
        ("Weapon", "getCharParam") => Some((weapons::weapon_get_char_param, false)),
        ("Weapon", "getAmmoParam") => Some((weapons::weapon_get_ammo_param, false)),
        ("Weapon", "addVisual2") => Some((weapons::weapon_add_visual2, false)),
        ("Weapon", "attackPos") => Some((weapons::weapon_attack_pos, false)),
        ("Weapon", "getBulXY") => Some((weapons::weapon_get_bul_xy, false)),
        ("Weapon", "resultDamage") => Some((weapons::weapon_result_damage, false)),
        ("Weapon", "resultPrec") => Some((weapons::weapon_result_prec, false)),
        ("Weapon", "resultRapid") => Some((weapons::weapon_result_rapid, false)),
        ("Weapon", "setBullet") => Some((weapons::weapon_set_bullet, false)),
        ("Weapon", "status") => Some((weapons::weapon_status, false)),
        ("Weapon", "avail") => Some((weapons::weapon_avail, false)),
        ("Weapon", "repair") => Some((weapons::weapon_repair, false)),
        ("Weapon", "crash") => Some((weapons::weapon_crash, false)),
        ("Weapon", "detonator") => Some((weapons::weapon_detonator, false)),
        ("Weapon", "animate") => Some((weapons::weapon_animate, false)),
        // Block 12: projectiles & special attacks
        ("Bullet", "accuracy") => Some((projectiles::bullet_accuracy, false)),
        ("Bullet", "udar") => Some((projectiles::bullet_udar, false)),
        ("SmartBullet", "setCel") => Some((projectiles::smart_bullet_set_cel, false)),
        ("WClub", "resultDamage") => Some((projectiles::wclub_result_damage, false)),
        ("WClub", "resultRapid") => Some((projectiles::wclub_result_rapid, false)),
        ("WClub", "animate") => Some((projectiles::wclub_animate, false)),
        ("WKick", "attack") => Some((projectiles::wkick_attack, false)),
        ("WKick", "animate") => Some((projectiles::wkick_animate, false)),
        ("WMagic", "resultDamage") => Some((projectiles::wmagic_result_damage, false)),
        ("WMagic", "resultPrec") => Some((projectiles::wmagic_result_prec, false)),
        ("WMagic", "animate") => Some((projectiles::wmagic_animate, false)),
        ("WPaint", "animate") => Some((projectiles::wpaint_animate, false)),
        ("WPunch", "attack") => Some((projectiles::wpunch_attack, false)),
        ("WPunch", "animate") => Some((projectiles::wpunch_animate, false)),
        ("WThrow", "getVel") => Some((projectiles::wthrow_get_vel, false)),
        ("WThrow", "getRot") => Some((projectiles::wthrow_get_rot, false)),
        ("WThrow", "reloadWeapon") => Some((projectiles::wthrow_reload_weapon, false)),
        ("WThrow", "getAmmo") => Some((projectiles::wthrow_get_ammo, false)),
        ("WThrow", "detonator") => Some((projectiles::wthrow_detonator, false)),
        // Block 13: characters & creatures
        ("UnitAlicorn", "setWeaponPos") => Some((creatures::unit_alicorn_set_weapon_pos, false)),
        ("UnitAlicorn", "jump") => Some((creatures::unit_alicorn_jump, false)),
        ("UnitAlicorn", "castNomater") => Some((creatures::unit_alicorn_cast_nomater, false)),
        ("UnitAlicorn", "superSilaVse") => Some((creatures::unit_alicorn_super_sila_vse, false)),
        ("UnitAlicorn", "upTeleObj") => Some((creatures::unit_alicorn_up_tele_obj, false)),
        ("UnitAlicorn", "dropTeleObj") => Some((creatures::unit_alicorn_drop_tele_obj, false)),
        ("UnitAnt", "setVisPos") => Some((creatures::unit_ant_set_vis_pos, false)),
        ("UnitAnt", "jump") => Some((creatures::unit_ant_jump, false)),
        ("UnitBat", "animate") => Some((creatures::unit_bat_animate, false)),
        ("UnitBloat", "animate") => Some((creatures::unit_bloat_animate, false)),
        ("UnitBloatEmitter", "setVisPos") => {
            Some((creatures::unit_bloat_emitter_set_vis_pos, false))
        }
        ("UnitBloatEmitter", "setNull") => Some((creatures::unit_bloat_emitter_set_null, false)),
        ("UnitCaptive", "animate") => Some((creatures::unit_captive_animate, false)),
        ("UnitFish", "animate") => Some((creatures::unit_fish_animate, false)),
        ("UnitFish", "jump") => Some((creatures::unit_fish_jump, false)),
        ("UnitHellhound", "jump") => Some((creatures::unit_hellhound_jump, false)),
        ("UnitMerc", "setVisPos") => Some((creatures::unit_merc_set_vis_pos, false)),
        ("UnitMonstrik", "jump") => Some((creatures::unit_monstrik_jump, false)),
        ("UnitMsp", "setVisPos") => Some((creatures::unit_msp_set_vis_pos, false)),
        ("UnitMsp", "animate") => Some((creatures::unit_msp_animate, false)),
        ("UnitMsp", "jump") => Some((creatures::unit_msp_jump, false)),
        ("UnitMsp", "setLevel") => Some((creatures::unit_msp_set_level, false)),
        ("UnitNPC", "animate") => Some((creatures::unit_npc_animate, false)),
        ("UnitNPC", "hide") => Some((creatures::unit_npc_hide, false)),
        ("UnitPet", "setLevel") => Some((creatures::unit_pet_set_level, false)),
        ("UnitPet", "setWeaponPos") => Some((creatures::unit_pet_set_weapon_pos, false)),
        ("UnitRaider", "jump") => Some((creatures::unit_raider_jump, false)),
        ("UnitSlime", "setVisPos") => Some((creatures::unit_slime_set_vis_pos, false)),
        ("UnitSlime", "setVis") => Some((creatures::unit_slime_set_vis, false)),
        ("UnitSpectre", "udarBullet") => Some((creatures::unit_spectre_udar_bullet, false)),
        ("UnitSpectre", "animate") => Some((creatures::unit_spectre_animate, false)),
        ("UnitZombie", "setWeaponPos") => Some((creatures::unit_zombie_set_weapon_pos, false)),
        ("UnitZombie", "command") => Some((creatures::unit_zombie_command, false)),
        ("UnitZombie", "jump") => Some((creatures::unit_zombie_jump, false)),
        ("UnitZombie", "zakop") => Some((creatures::unit_zombie_zakop, false)),
        ("UnitZombie", "superSilaVse") => Some((creatures::unit_zombie_super_sila_vse, false)),
        // Block 14: robots & mechanisms
        ("UnitAIRobot", "jump") => Some((robots::unit_ai_robot_jump, false)),
        ("UnitDamager", "setLevel") => Some((robots::unit_damager_set_level, false)),
        ("UnitDamager", "setVis") => Some((robots::unit_damager_set_vis, false)),
        ("UnitDamager", "setCel") => Some((robots::unit_damager_set_cel, false)),
        ("UnitDestr", "setLevel") => Some((robots::unit_destr_set_level, false)),
        ("UnitDron", "animate") => Some((robots::unit_dron_animate, false)),
        ("UnitDron", "setWeaponPos") => Some((robots::unit_dron_set_weapon_pos, false)),
        ("UnitEqd", "setWeaponPos") => Some((robots::unit_eqd_set_weapon_pos, false)),
        ("UnitGutsy", "setWeaponPos") => Some((robots::unit_gutsy_set_weapon_pos, false)),
        ("UnitGutsy", "jump") => Some((robots::unit_gutsy_jump, false)),
        ("UnitMWall", "addVisual") => Some((robots::unit_mwall_add_visual, false)),
        ("UnitMWall", "visDetails") => Some((robots::unit_mwall_vis_details, false)),
        ("UnitProtect", "setWeaponPos") => Some((robots::unit_protect_set_weapon_pos, false)),
        ("UnitProtect", "jump") => Some((robots::unit_protect_jump, false)),
        ("UnitRobobrain", "animate") => Some((robots::unit_robobrain_animate, false)),
        ("UnitRobobrain", "setWeaponPos") => Some((robots::unit_robobrain_set_weapon_pos, false)),
        ("UnitRoller", "setVisPos") => Some((robots::unit_roller_set_vis_pos, false)),
        ("UnitRoller", "animate") => Some((robots::unit_roller_animate, false)),
        ("UnitRoller", "jump") => Some((robots::unit_roller_jump, false)),
        ("UnitScythe", "forces") => Some((robots::unit_scythe_forces, false)),
        ("UnitScythe", "animate") => Some((robots::unit_scythe_animate, false)),
        ("UnitScythe", "getNapr") => Some((robots::unit_scythe_get_napr, false)),
        ("UnitSentinel", "animate") => Some((robots::unit_sentinel_animate, false)),
        ("UnitSentinel", "setWeaponPos") => Some((robots::unit_sentinel_set_weapon_pos, false)),
        ("UnitSentinel", "jump") => Some((robots::unit_sentinel_jump, false)),
        ("UnitSpriteBot", "setWeaponPos") => Some((robots::unit_sprite_bot_set_weapon_pos, false)),
        ("UnitSpriteBot", "animate") => Some((robots::unit_sprite_bot_animate, false)),
        ("UnitSpriteBot", "zlo") => Some((robots::unit_sprite_bot_zlo, false)),
        ("UnitTransmitter", "setVisPos") => Some((robots::unit_transmitter_set_vis_pos, false)),
        ("UnitTrap", "setVis") => Some((robots::unit_trap_set_vis, false)),
        ("UnitTrigger", "setLevel") => Some((robots::unit_trigger_set_level, false)),
        ("UnitTrigger", "setVis") => Some((robots::unit_trigger_set_vis, false)),
        ("UnitTrigger", "setArea") => Some((robots::unit_trigger_set_area, false)),
        ("UnitTrigger", "areaTest") => Some((robots::unit_trigger_area_test, false)),
        ("UnitTurret", "setLevel") => Some((robots::unit_turret_set_level, false)),
        ("UnitTurret", "setVisPos") => Some((robots::unit_turret_set_vis_pos, false)),
        ("UnitTurret", "animate") => Some((robots::unit_turret_animate, false)),
        ("UnitTurret", "setWeaponPos") => Some((robots::unit_turret_set_weapon_pos, false)),
        ("UnitVortex", "animate") => Some((robots::unit_vortex_animate, false)),
        // Block 15: bosses & train
        ("UnitBossAlicorn", "setVisPos") => Some((bosses::unit_boss_alicorn_set_vis_pos, false)),
        ("UnitBossAlicorn", "upTeleObj") => Some((bosses::unit_boss_alicorn_up_tele_obj, false)),
        ("UnitBossAlicorn", "dropTeleObj") => {
            Some((bosses::unit_boss_alicorn_drop_tele_obj, false))
        }
        ("UnitBossAlicorn", "command") => Some((bosses::unit_boss_alicorn_command, false)),
        ("UnitBossDron", "setVisPos") => Some((bosses::unit_boss_dron_set_vis_pos, false)),
        ("UnitBossDron", "castShit") => Some((bosses::unit_boss_dron_cast_shit, false)),
        ("UnitBossDron", "command") => Some((bosses::unit_boss_dron_command, false)),
        ("UnitBossEncl", "setWeaponPos") => Some((bosses::unit_boss_encl_set_weapon_pos, false)),
        ("UnitBossEncl", "command") => Some((bosses::unit_boss_encl_command, false)),
        ("UnitBossNecr", "setWeaponPos") => Some((bosses::unit_boss_necr_set_weapon_pos, false)),
        ("UnitBossNecr", "jump") => Some((bosses::unit_boss_necr_jump, false)),
        ("UnitBossNecr", "setVis") => Some((bosses::unit_boss_necr_set_vis, false)),
        ("UnitBossNecr", "command") => Some((bosses::unit_boss_necr_command, false)),
        ("UnitBossRaider", "animate") => Some((bosses::unit_boss_raider_animate, false)),
        ("UnitBossRaider", "setWeaponPos") => {
            Some((bosses::unit_boss_raider_set_weapon_pos, false))
        }
        ("UnitBossRaider", "jump") => Some((bosses::unit_boss_raider_jump, false)),
        ("UnitBossRaider", "command") => Some((bosses::unit_boss_raider_command, false)),
        ("UnitBossUltra", "setVisPos") => Some((bosses::unit_boss_ultra_set_vis_pos, false)),
        ("UnitBossUltra", "setWeaponPos") => Some((bosses::unit_boss_ultra_set_weapon_pos, false)),
        ("UnitBossUltra", "castShit") => Some((bosses::unit_boss_ultra_cast_shit, false)),
        ("UnitBossUltra", "command") => Some((bosses::unit_boss_ultra_command, false)),
        ("UnitThunderHead", "dieTurret") => Some((bosses::unit_thunder_head_die_turret, false)),
        ("UnitThunderHead", "setVisPos") => Some((bosses::unit_thunder_head_set_vis_pos, false)),
        ("UnitThunderHead", "run") => Some((bosses::unit_thunder_head_run, false)),
        ("UnitThunderHead", "setLevel") => Some((bosses::unit_thunder_head_set_level, false)),
        ("UnitThunderHead", "dopTest") => Some((bosses::unit_thunder_head_dop_test, false)),
        ("UnitThunderHead", "makeNoise") => Some((bosses::unit_thunder_head_make_noise, false)),
        ("UnitThunderHead", "command") => Some((bosses::unit_thunder_head_command, false)),
        ("UnitThunderHead", "vzdrzhne") => Some((bosses::unit_thunder_head_vzdrzhne, false)),
        ("UnitThunderTurret", "mega") => Some((bosses::unit_thunder_turret_mega, false)),
        ("UnitThunderTurret", "setLevel") => Some((bosses::unit_thunder_turret_set_level, false)),
        ("UnitThunderTurret", "animate") => Some((bosses::unit_thunder_turret_animate, false)),
        ("UnitThunderTurret", "setVisPos") => {
            Some((bosses::unit_thunder_turret_set_vis_pos, false))
        }
        ("UnitThunderTurret", "makeNoise") => Some((bosses::unit_thunder_turret_make_noise, false)),
        ("UnitThunderTurret", "setHpbarPos") => {
            Some((bosses::unit_thunder_turret_set_hpbar_pos, false))
        }
        ("UnitTrain", "control") => Some((bosses::unit_train_control, false)),
        ("UnitTrain", "die") => Some((bosses::unit_train_die, false)),
        ("UnitTrain", "visDetails") => Some((bosses::unit_train_vis_details, false)),
        ("UnitTrain", "setLevel") => Some((bosses::unit_train_set_level, false)),
        // Block 16: Res & Snd static helpers
        ("Res", "istxt") => Some((resources::res_istxt, true)),
        ("Res", "advText") => Some((resources::res_adv_text, true)),
        ("Res", "repText") => Some((resources::res_rep_text, true)),
        ("Res", "namesArr") => Some((resources::res_names_arr, true)),
        ("Res", "lpName") => Some((resources::res_lp_name, true)),
        ("Res", "getDate") => Some((resources::res_get_date, true)),
        ("Res", "numb") => Some((resources::res_numb, true)),
        ("Res", "formatText") => Some((resources::res_format_text, true)),
        ("Res", "gameTime") => Some((resources::res_game_time, true)),
        ("Res", "rainbow") => Some((resources::res_rainbow, true)),
        ("Res", "getVis") => Some((resources::res_get_vis, true)),
        ("Res", "getClass") => Some((resources::res_get_class, true)),
        ("Snd", "save") => Some((resources::snd_save, true)),
        ("Snd", "pan") => Some((resources::snd_pan, true)),
        ("Snd", "initSnd") => Some((resources::snd_init_snd, true)),
        ("Snd", "loadMusic") => Some((resources::snd_load_music, true)),
        ("Snd", "onIOError") => Some((resources::snd_on_io_error, true)),
        ("Snd", "musicLoaded") => Some((resources::snd_music_loaded, true)),
        ("Snd", "resLoaded") => Some((resources::snd_res_loaded, true)),
        ("Snd", "playMusic") => Some((resources::snd_play_music, true)),
        ("Snd", "combatMusic") => Some((audio::combat_music, true)),
        ("Snd", "mmLoaded") => Some((audio::menu_loaded, true)),
        ("Snd", "updateMusicVol") => Some((audio::update_volume, true)),
        ("Snd", "step") => Some((audio::step, true)),
        ("Snd", "stopMusic") => Some((resources::snd_stop_music, true)),
        ("Snd", "ps") => Some((resources::snd_ps, true)),
        ("Snd", "pshum") => Some((resources::snd_pshum, true)),
        ("Snd", "resetShum") => Some((resources::snd_reset_shum, true)),
        // Block 17: graphics, display, background & particles
        ("BackObj", "onoff") => Some((graphics::back_obj_onoff, false)),
        ("Displ", "anim") => Some((graphics::displ_anim, false)),
        ("Grafon", "allProgress") => Some((graphics::grafon_all_progress, false)),
        ("Grafon", "createCursor") => Some((graphics::grafon_create_cursor, false)),
        ("Grafon", "getObj") => Some((graphics::grafon_get_obj, false)),
        ("Grafon", "setFonSize") => Some((graphics::grafon_set_fon_size, false)),
        ("Grafon", "warShadow") => Some((graphics::grafon_war_shadow, false)),
        ("Grafon", "setLight") => Some((graphics::grafon_set_light, false)),
        ("Grafon", "setMCT") => Some((graphics::grafon_set_mct, false)),
        ("Grafon", "drawSats") => Some((graphics::grafon_draw_sats, false)),
        ("Grafon", "onSats") => Some((graphics::grafon_on_sats, false)),
        ("Grafon", "decal") => Some((graphics::grafon_decal, false)),
        ("Grafon", "gwall") => Some((graphics::grafon_gwall, false)),
        ("Grafon", "paint") => Some((graphics::grafon_paint, false)),
        ("Grafon", "specEffect") => Some((graphics::grafon_spec_effect, false)),
        ("Part", "Part") => Some((graphics::part_ctor, false)),
        ("Part", "blit") => Some((graphics::part_blit, false)),
        ("Part", "initVis") => Some((graphics::part_init_vis, false)),
        // Block 18: input & console
        ("Consol", "off") => Some((input::consol_off, false)),
        ("Ctr", "clearAll") => Some((input::ctr_clear_all, false)),
        ("Ctr", "setKeyboard") => Some((input::ctr_set_keyboard, false)),
        ("Ctr", "step") => Some((input::ctr_step, false)),
        ("Ctr", "updateKeys") => Some((input::ctr_update_keys, false)),
        ("Ctr", "gotoDef") => Some((input::ctr_goto_def, false)),
        ("Ctr", "save") => Some((input::ctr_save, false)),
        ("Ctr", "checkKey") => Some((input::ctr_check_key, false)),
        ("Ctr", "retKey") => Some((input::ctr_ret_key, false)),
        ("Ctr", "permissKey") => Some((input::ctr_permiss_key, false)),
        ("Ctr", "requestKey") => Some((input::ctr_request_key, false)),
        ("Ctr", "requestOk") => Some((input::ctr_request_ok, false)),
        ("Ctr", "onMouseMove1") => Some((input::ctr_on_mouse_move1, false)),
        ("Ctr", "onMouseUp1") => Some((input::ctr_on_mouse_up1, false)),
        ("Ctr", "onRightMouse") => Some((input::ctr_on_right_mouse, false)),
        ("Ctr", "onRightMouseUp1") => Some((input::ctr_on_right_mouse_up1, false)),
        ("Ctr", "onMiddleMouseUp1") => Some((input::ctr_on_middle_mouse_up1, false)),
        ("Ctr", "onKeyboardUpEvent") => Some((input::ctr_on_keyboard_up_event, false)),
        // Block 19: UI, Appear, Sats & Stand
        ("Appear", "funcOn") => Some((ui::appear_func_on, false)),
        ("Appear", "funcOff") => Some((ui::appear_func_off, false)),
        ("Appear", "setColors") => Some((ui::appear_set_colors, false)),
        ("Appear", "setRGB") => Some((ui::appear_set_rgb, false)),
        ("Appear", "changeHair1") => Some((ui::appear_change_hair1, false)),
        ("Appear", "chBut") => Some((ui::appear_ch_but, false)),
        ("GUI", "resizeScreen") => Some((ui::gui_resize_screen, false)),
        ("GUI", "setStatus") => Some((ui::gui_set_status, false)),
        ("GUI", "hpBarOnOff") => Some((ui::gui_hp_bar_on_off, false)),
        ("GUI", "allOff") => Some((ui::gui_all_off, false)),
        ("GUI", "setHolder") => Some((ui::gui_set_holder, false)),
        ("GUI", "setOd") => Some((ui::gui_set_od, false)),
        ("GUI", "setHp") => Some((ui::gui_set_hp, false)),
        ("GUI", "setXp") => Some((ui::gui_set_xp, false)),
        ("GUI", "setOtstup") => Some((ui::gui_set_otstup, false)),
        ("GUI", "setEffects") => Some((ui::gui_set_effects, false)),
        ("GUI", "diflock") => Some((ui::gui_diflock, false)),
        ("GUI", "remStr") => Some((ui::gui_rem_str, false)),
        ("GUI", "hpBarBoss") => Some((ui::gui_hp_bar_boss, false)),
        ("GUI", "scrollClick") => Some((ui::gui_scroll_click, false)),
        ("GUI", "setSats") => Some((ui::gui_set_sats, false)),
        ("Sats", "getReady") => Some((ui::sats_get_ready, false)),
        ("Sats", "drawUnit") => Some((ui::sats_draw_unit, false)),
        ("Sats", "mOver") => Some((ui::sats_m_over, false)),
        ("Sats", "mOut") => Some((ui::sats_m_out, false)),
        ("Sats", "offUnits") => Some((ui::sats_off_units, false)),
        ("SatsCel", "run") => Some((ui::sats_cel_run, false)),
        ("Stand", "showWeapon") => Some((ui::stand_show_weapon, false)),
        ("Stand", "setButtons") => Some((ui::stand_set_buttons, false)),
        ("Stand", "itemOut") => Some((ui::stand_item_out, false)),
        ("Stand", "resizeScreen") => Some((ui::stand_resize_screen, false)),
        // Block 20: PipBuck core
        ("PipBuck", "setButtons") => Some((pipbuck::pipbuck_set_buttons, false)),
        ("PipBuck", "resizeScreen") => Some((pipbuck::pipbuck_resize_screen, false)),
        ("PipBuck", "assignKey") => Some((pipbuck::pipbuck_assign_key, false)),
        ("PipBuck", "helpShow") => Some((pipbuck::pipbuck_help_show, false)),
        ("PipBuck", "helpUnshow") => Some((pipbuck::pipbuck_help_unshow, false)),
        ("PipBuck", "massShow") => Some((pipbuck::pipbuck_mass_show, false)),
        ("PipBuck", "massUnshow") => Some((pipbuck::pipbuck_mass_unshow, false)),
        ("PipBuck", "ritem3") => Some((pipbuck::pipbuck_ritem3, false)),
        ("PipBuck", "med") => Some((pipbuck::pipbuck_med, false)),
        ("PipBuck", "setArmor") => Some((pipbuck::pipbuck_set_armor, false)),
        ("PipPage", "setStyle") => Some((pipbuck::pippage_set_style, true)),
        ("PipPage", "yel") => Some((pipbuck::pippage_yel, true)),
        ("PipPage", "red") => Some((pipbuck::pippage_red, true)),
        ("PipPage", "pink") => Some((pipbuck::pippage_pink, true)),
        ("PipPage", "mass") => Some((pipbuck::pippage_mass, true)),
        ("PipPage", "blue") => Some((pipbuck::pippage_blue, true)),
        ("PipPage", "addVar") => Some((pipbuck::pippage_add_var, true)),
        ("PipPage", "setButtons") => Some((pipbuck::pippage_set_buttons, false)),
        ("PipPage", "setSubPages") => Some((pipbuck::pippage_set_sub_pages, false)),
        ("PipPage", "setSigns") => Some((pipbuck::pippage_set_signs, false)),
        ("PipPage", "setStatItem") => Some((pipbuck::pippage_set_stat_item, false)),
        ("PipPage", "statInfo") => Some((pipbuck::pippage_stat_info, false)),
        ("PipPage", "itemClick") => Some((pipbuck::pippage_item_click, false)),
        ("PipPage", "itemRightClick") => Some((pipbuck::pippage_item_right_click, false)),
        ("PipPage", "checkQuest") => Some((pipbuck::pippage_check_quest, false)),
        ("PipPage", "selCat") => Some((pipbuck::pippage_sel_cat, false)),
        ("PipPage", "checkCat") => Some((pipbuck::pippage_check_cat, false)),
        ("PipPage", "scroll") => Some((pipbuck::pippage_scroll, false)),
        ("PipPage", "step") => Some((pipbuck::pippage_step, false)),
        // Block 21: PipBuck pages
        ("PipPageInfo", "isKol") => Some((pipbuck_pages::info_is_kol, false)),
        ("PipPageInfo", "getParam") => Some((pipbuck_pages::info_get_param, false)),
        ("PipPageInfo", "onMouseDown") => Some((pipbuck_pages::info_on_mouse_down, false)),
        ("PipPageInfo", "funCenter") => Some((pipbuck_pages::info_fun_center, false)),
        ("PipPageInfo", "setMapSize") => Some((pipbuck_pages::info_set_map_size, false)),
        ("PipPageInfo", "funWMapClick") => Some((pipbuck_pages::info_fun_wmap_click, false)),
        ("PipPageInfo", "funWMapOver") => Some((pipbuck_pages::info_fun_wmap_over, false)),
        ("PipPageInv", "step") => Some((pipbuck_pages::inv_step, false)),
        ("PipPageMed", "setStatItem") => Some((pipbuck_pages::med_set_stat_item, false)),
        ("PipPageOpt", "setVisKey") => Some((pipbuck_pages::opt_set_vis_key, false)),
        ("PipPageOpt", "selectHandler") => Some((pipbuck_pages::opt_select_handler, false)),
        ("PipPageStat", "unselSkill") => Some((pipbuck_pages::stat_unsel_skill, false)),
        ("PipPageVault", "nsClick") => Some((pipbuck_pages::vault_ns_click, false)),
        ("PipPageVault", "checkAmmo") => Some((pipbuck_pages::vault_check_ammo, false)),
        ("PipPageVend", "unselBuy") => Some((pipbuck_pages::vend_unsel_buy, false)),
        ("PipPageVend", "nsClick") => Some((pipbuck_pages::vend_ns_click, false)),
        ("PipPageWork", "setStatItem") => Some((pipbuck_pages::work_set_stat_item, false)),
        // Block 22: MainMenu & World
        ("MainMenu", "mainMenuOn") => Some((world::main_menu_on, false)),
        ("MainMenu", "funOver") => Some((world::main_menu_fun_over, false)),
        ("MainMenu", "funOut") => Some((world::main_menu_fun_out, false)),
        ("MainMenu", "setLangButtons") => Some((world::main_menu_set_lang_buttons, false)),
        ("MainMenu", "setMainButton") => Some((world::main_menu_set_main_button, false)),
        ("MainMenu", "setScrollInfo") => Some((world::main_menu_set_scroll_info, false)),
        ("MainMenu", "mainLoadOff") => Some((world::main_menu_main_load_off, false)),
        ("MainMenu", "selectHandler") => Some((world::main_menu_select_handler, false)),
        ("MainMenu", "mainNewOff") => Some((world::main_menu_main_new_off, false)),
        ("MainMenu", "updNewMode") => Some((world::main_menu_upd_new_mode, false)),
        ("MainMenu", "infoMode") => Some((world::main_menu_info_mode, false)),
        ("MainMenu", "showButtons") => Some((world::main_menu_show_buttons, false)),
        ("MainMenu", "funAboutOk") => Some((world::main_menu_fun_about_ok, false)),
        ("MainMenu", "log") => Some((world::main_menu_log, false)),
        ("World", "initLangs") => Some((world::world_init_langs, false)),
        ("World", "textsLoadOk") => Some((world::world_texts_load_ok, false)),
        ("World", "roomsLoadOk") => Some((world::world_rooms_load_ok, false)),
        ("World", "consolOnOff") => Some((world::world_consol_on_off, false)),
        ("World", "cur") => Some((world::world_cur, false)),
        ("World", "quake") => Some((world::world_quake, false)),
        ("World", "possiblyOut") => Some((world::world_possibly_out, false)),
        ("World", "time___metr") => Some((world::world_time_metr, false)),
        ("World", "gc") => Some((world::world_gc, false)),
        ("World", "getLoadScreen") => Some((world::world_get_load_screen, false)),
        ("World", "waitLoadClick") => Some((world::world_wait_load_click, false)),
        ("World", "offLoadScreen") => Some((world::world_off_load_screen, false)),
        ("World", "getSave") => Some((world::world_get_save, false)),
        #[cfg(not(feature = "level-two-reference"))]
        _ => stage_two::lookup(name, method),
        #[cfg(feature = "level-two-reference")]
        _ => None,
    }
}

/// Convert an AS3 `Number` to `i32` using exact wrapping truncation semantics.
#[inline]
pub(crate) fn to_i32(value: f64) -> i32 {
    (value.trunc() % 4_294_967_296.0) as i64 as i32
}

/// Convert an AS3 `Number` to `u32` using exact wrapping truncation semantics.
#[inline]
pub(crate) fn to_u32(value: f64) -> u32 {
    (value.trunc() % 4_294_967_296.0) as i64 as u32
}

/// Return the `idx`-th argument or `V::U` if omitted.
#[inline]
pub(crate) fn arg(args: &[V], idx: usize) -> V {
    args.get(idx).cloned().unwrap_or(V::U)
}

/// Return the `idx`-th argument coerced to `f64`, using `default` if omitted.
#[inline]
pub(crate) fn arg_num(c: &Runtime, args: &[V], idx: usize, default: f64) -> f64 {
    args.get(idx).map_or(default, |v| c.num(v.clone()))
}

/// Return the `idx`-th argument coerced to `i32`, using `default` if omitted.
#[inline]
pub(crate) fn arg_i32(c: &Runtime, args: &[V], idx: usize, default: i32) -> i32 {
    args.get(idx).map_or(default, |v| to_i32(c.num(v.clone())))
}

/// Return the `idx`-th argument coerced to `bool`, using `default` if omitted.
#[inline]
pub(crate) fn arg_bool(c: &Runtime, args: &[V], idx: usize, default: bool) -> bool {
    args.get(idx).map_or(default, |v| c.truth(v.clone()))
}

/// Return the `idx`-th argument coerced to `String` (`None` for `null`/`undefined`).
#[inline]
pub(crate) fn arg_opt_str(c: &Runtime, args: &[V], idx: usize) -> Option<String> {
    match args.get(idx) {
        None | Some(V::Null | V::U) => None,
        Some(v) => Some(c.text(v.clone())),
    }
}

/// Read a property and coerce it to `f64`.
#[inline]
pub(crate) fn get_num(c: &Runtime, obj: &V, key: &str) -> Result<f64> {
    Ok(c.num(c.get(obj.clone(), key)?))
}

/// Read a property and coerce it to `bool`.
#[inline]
pub(crate) fn get_bool(c: &Runtime, obj: &V, key: &str) -> Result<bool> {
    Ok(c.truth(c.get(obj.clone(), key)?))
}

/// Read a property and coerce it to `i32`.
#[inline]
pub(crate) fn get_i32(c: &Runtime, obj: &V, key: &str) -> Result<i32> {
    Ok(to_i32(c.num(c.get(obj.clone(), key)?)))
}

/// Read a property and check whether it is AS3 `null` or `undefined`.
#[inline]
pub(crate) fn is_nullish(v: &V) -> bool {
    matches!(v, V::Null | V::U)
}

/// Set a property on `obj` and discard the returned value.
#[inline]
pub(crate) fn set_prop(c: &Runtime, obj: &V, key: &str, value: V) -> Result<()> {
    c.set(obj.clone(), key, value)?;
    Ok(())
}

/// Set multiple properties on `obj` to the same boolean value.
#[inline]
pub(crate) fn set_bools(c: &Runtime, obj: &V, keys: &[&str], value: bool) -> Result<()> {
    for &key in keys {
        c.set(obj.clone(), key, V::B(value))?;
    }
    Ok(())
}

/// Test whether `v` is an instance of `class_name` (equivalent to AS3 `is`).
#[inline]
pub(crate) fn is_instance(c: &Runtime, v: &V, class_name: &str) -> bool {
    matches!(c.cast(v.clone(), class_name, true), V::B(true))
}

/// Cast `v` to `class_name`, returning `V::Null` on mismatch (equivalent to AS3 `as`).
#[inline]
pub(crate) fn as_instance(c: &Runtime, v: &V, class_name: &str) -> V {
    c.cast(v.clone(), class_name, false)
}

#[cfg(test)]
pub(crate) mod test_util {
    use super::*;
    use crate::Flow;

    /// Unwrap `Err(Flow::Return(v))` into `Ok(v)` so direct legacy calls match `Runtime::call`.
    pub(crate) fn unwrap_return(res: Result<V>) -> Result<V> {
        match res {
            Err(Flow::Return(v)) => Ok(v),
            other => other,
        }
    }

    /// Invoke the legacy generated implementation for `(class_name, method_name)` directly.
    pub(crate) fn call_legacy(
        c: &Runtime,
        class_name: &str,
        method_name: &str,
        me: V,
        args: &[V],
    ) -> Result<V> {
        let (f, is_static) = crate::generated::lookup(class_name, method_name)
            .unwrap_or_else(|| panic!("missing legacy method {class_name}.{method_name}"));
        let receiver = if is_static { c.class(class_name) } else { me };
        unwrap_return(f(c, receiver, args))
    }

    /// Compare two `V` values treating `NaN == NaN` as equal for deterministic assertions.
    pub(crate) fn values_eq(a: &V, b: &V) -> bool {
        match (a, b) {
            (V::N(x), V::N(y)) if x.is_nan() && y.is_nan() => true,
            _ => a == b,
        }
    }

    /// Assert that two `Result<V>` results match (including `NaN == NaN` and error variants).
    pub(crate) fn assert_same_result(got: &Result<V>, expected: &Result<V>, label: &str) {
        match (got, expected) {
            (Ok(a), Ok(b)) => assert!(
                values_eq(a, b),
                "{label}: return mismatch: native={a:?}, legacy={b:?}"
            ),
            (Err(Flow::Error(a)), Err(Flow::Error(b))) => {
                assert_eq!(a, b, "{label}: error mismatch")
            }
            (Err(Flow::Unbound(a)), Err(Flow::Unbound(b))) => {
                assert_eq!(a, b, "{label}: unbound mismatch")
            }
            (Err(Flow::Limit), Err(Flow::Limit)) => {}
            _ => panic!("{label}: result kind mismatch: native={got:?}, legacy={expected:?}"),
        }
    }

    /// Assert that a property has the same value across two runtimes/objects.
    pub(crate) fn assert_same_prop(
        c_native: &Runtime,
        o_native: &V,
        c_legacy: &Runtime,
        o_legacy: &V,
        key: &str,
        label: &str,
    ) {
        let a = c_native.get(o_native.clone(), key).unwrap();
        let b = c_legacy.get(o_legacy.clone(), key).unwrap();
        assert!(
            values_eq(&a, &b),
            "{label}.{key}: mismatch: native={a:?}, legacy={b:?}"
        );
    }

    /// Snapshot an object's properties by key as debug strings for deep state comparison.
    pub(crate) fn snapshot_props(c: &Runtime, obj: &V) -> Vec<(String, String)> {
        let V::Id(id) = c.resolve(obj.clone()) else {
            return vec![];
        };
        let rows = c.rows.borrow();
        let Some(row) = rows.get(id) else {
            return vec![];
        };
        row.props
            .iter()
            .map(|(k, v)| (k.clone(), format!("{v:?}")))
            .collect()
    }
}
