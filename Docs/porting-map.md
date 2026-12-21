# Карта переноса AS3 → Rust

[Порядок переноса по уровням и прямые вызовы](porting-levels.md)

Включены классы пакета `fe` и `visualPlayer` из базового `pfe.swf`. Сгенерированные клипы `pfe_fla`, Flash UI, DLC и вариант pfe60 вне реестра. Номер строки относится к локальной выгрузке `extracted/pfe/scripts`. Точки в имени класса соответствуют каталогам.

Всего классов **147**, методов и конструкторов **1769**. Счётчики отражают разметку, а объём работы у методов разный.

| Состояние | Методов | Критерий |
|---|---:|---|
| Сверено | 6 | Есть проверка поведения против AIR |
| Перенесено | 90 | Все известные ветки реализованы |
| Сгенерировано | 461 | Есть перевод тела на Rust. Подключение зависимостей и сверка учитываются отдельно |
| Частично | 40 | Перенесена часть поведения |
| В плане | 5 | Ближайшие задачи |
| Без отметки | 1167 | Соответствие пока не указано |

## Реализация

У методов с машинным переводом показываем статус «Сгенерировано». В таблице ниже сохранены и отдельные частичные реализации клиента.

| Уровень | AS3 | Статус | Rust | Что охвачено |
|---|---|---|---|---|
| 0 | `fe.AllData.AllData` L7041 | Перенесено | [data::new](../crates/remains-data/src/classes/layouts.rs#L14) | Instance defaults. Shared fields are initialized separately. |
| 0 | `fe.GameData.GameData` L2707 | Перенесено | [data::new](../crates/remains-data/src/classes/layouts.rs#L30) | Instance defaults. Shared fields are initialized separately. |
| 0 | `fe.Pt.Pt` L31 | Перенесено | [data::new](../crates/remains-data/src/classes/layouts.rs#L118) | Instance defaults. Shared fields are initialized separately. |
| 0 | `fe.Res.Res` L33 | Перенесено | [data::new](../crates/remains-data/src/classes/layouts.rs#L137) | Instance defaults. Shared fields are initialized separately. |
| 0 | `fe.Snd.Snd` L408 | Перенесено | [data::new](../crates/remains-data/src/classes/layouts.rs#L179) | Instance defaults. Shared fields are initialized separately. |
| 0 | `fe.TextLoader.TextLoader` L32 | Перенесено | [data::text](../crates/remains-data/src/classes/display.rs#L48) | Queue text load with optional plugin cache key and error callback. |
| 0 | `fe.graph.Displ.Displ` L56 | Перенесено | [data::displacement](../crates/remains-data/src/classes/display.rs#L222) | Menu displacement bitmap, filters, wave sprites and optional masked clouds. |
| 0 | `fe.graph.GrLoader.GrLoader` L27 | Перенесено | [data::graphics](../crates/remains-data/src/classes/display.rs#L73) | Count and queue a graphics request for the owning renderer. |
| 0 | `fe.inter.Camera.Camera` L64 | Перенесено | [data::new](../crates/remains-data/src/classes/display.rs#L5) | Associate the camera with the owning world. |
| 0 | `fe.inter.Consol.Consol` L71 | Перенесено | [data::console](../crates/remains-data/src/classes/display.rs#L140) | History, input actions and hidden help and item lists. |
| 0 | `fe.inter.Sats.Sats` L53 | Перенесено | [data::sats](../crates/remains-data/src/classes/display.rs#L123) | Hide the view, attach tracer and radius in order and initialize queues. |
| 0 | `fe.loc.Form.Form` L44 | Сверено | [data::new](../crates/remains-data/src/classes/world.rs#L72) | AIR -Level0, sampled cases. Optional definition, positive durability, geometry and layer flags. |
| 0 | `fe.loc.LandAct.LandAct` L102 | Сверено | [data::new](../crates/remains-data/src/classes/world.rs#L123) | AIR -Level0, sampled cases. Land metadata, access, environment and water options. |
| 0 | `fe.loc.Quest.Quest` L85 | Сверено | [data::add](../crates/remains-data/src/classes/world.rs#L179) | AIR -Level0, sampled cases. Saved progress, triggers, localized text and indexed children. |
| 0 | `fe.loc.Room.Room` L28 | Сверено | [data::new](../crates/remains-data/src/classes/world.rs#L96) | AIR -Level0, sampled cases. Template coordinates, selection rules and test overrides. |
| 0 | `fe.loc.Tile.Tile` L104 | Сверено | [data::new](../crates/remains-data/src/classes/world.rs#L55) | AIR -Level0, sampled cases. Grid coordinates and physical cell bounds. |
| 0 | `fe.rooms.RoomsCamp.RoomsCamp` L855 | Перенесено | [data::new](../crates/remains-data/src/classes/layouts.rs#L1698) | Instance defaults. Shared fields are initialized separately. |
| 0 | `fe.rooms.RoomsCanter.RoomsCanter` L6711 | Перенесено | [data::new](../crates/remains-data/src/classes/layouts.rs#L1710) | Instance defaults. Shared fields are initialized separately. |
| 0 | `fe.rooms.RoomsEncl.RoomsEncl` L3248 | Перенесено | [data::new](../crates/remains-data/src/classes/layouts.rs#L1722) | Instance defaults. Shared fields are initialized separately. |
| 0 | `fe.rooms.RoomsMane.RoomsMane` L5894 | Перенесено | [data::new](../crates/remains-data/src/classes/layouts.rs#L1734) | Instance defaults. Shared fields are initialized separately. |
| 0 | `fe.rooms.RoomsMbase.RoomsMbase` L4319 | Перенесено | [data::new](../crates/remains-data/src/classes/layouts.rs#L1746) | Instance defaults. Shared fields are initialized separately. |
| 0 | `fe.rooms.RoomsPi.RoomsPi` L4879 | Перенесено | [data::new](../crates/remains-data/src/classes/layouts.rs#L1758) | Instance defaults. Shared fields are initialized separately. |
| 0 | `fe.rooms.RoomsPlant.RoomsPlant` L5737 | Перенесено | [data::new](../crates/remains-data/src/classes/layouts.rs#L1770) | Instance defaults. Shared fields are initialized separately. |
| 0 | `fe.rooms.RoomsProb.RoomsProb` L6862 | Перенесено | [data::new](../crates/remains-data/src/classes/layouts.rs#L1782) | Instance defaults. Shared fields are initialized separately. |
| 0 | `fe.rooms.RoomsSerial.RoomsSerial` L6832 | Перенесено | [data::new](../crates/remains-data/src/classes/layouts.rs#L1798) | Instance defaults. Shared fields are initialized separately. |
| 0 | `fe.rooms.RoomsSerial2.RoomsSerial2` L7661 | Перенесено | [data::new](../crates/remains-data/src/classes/layouts.rs#L1817) | Instance defaults. Shared fields are initialized separately. |
| 0 | `fe.rooms.RoomsSewer.RoomsSewer` L3790 | Перенесено | [data::new](../crates/remains-data/src/classes/layouts.rs#L1829) | Instance defaults. Shared fields are initialized separately. |
| 0 | `fe.rooms.RoomsStable.RoomsStable` L4680 | Перенесено | [data::new](../crates/remains-data/src/classes/layouts.rs#L1841) | Instance defaults. Shared fields are initialized separately. |
| 0 | `fe.serv.BlitAnim.BlitAnim` L3681 | Сверено | [data::new](../crates/remains-data/src/classes/world.rs#L144) | AIR -Level0, sampled cases. Sprite row, frame range, restart, speed and flags. |
| 0 | `fe.serv.LootGen.LootGen` L24 | Перенесено | [data::new](../crates/remains-data/src/classes/layouts.rs#L2064) | Instance defaults. Shared fields are initialized separately. |
| 0 | `fe.weapon.Trasser.Trasser` L51 | Перенесено | [data::new](../crates/remains-data/src/classes/layouts.rs#L3932) | Instance defaults. Shared fields are initialized separately. |
| 0 | `visualPlayer.visualPlayer` L23 | Перенесено | [data::new](../crates/remains-data/src/classes/display.rs#L15) | Bind named children from the first frame of the local symbol. |
| 1 | `fe.MainMenu.funAboutOk` L729 | Сгенерировано | [logic::MainMenu_funAboutOk](../crates/remains-logic/src/generated/block_22.rs#L705) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.funOut` L235 | Сгенерировано | [logic::MainMenu_funOut](../crates/remains-logic/src/generated/block_22.rs#L205) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.funOver` L229 | Сгенерировано | [logic::MainMenu_funOver](../crates/remains-logic/src/generated/block_22.rs#L174) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.infoMode` L669 | Сгенерировано | [logic::MainMenu_infoMode](../crates/remains-logic/src/generated/block_22.rs#L658) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.log` L799 | Сгенерировано | [logic::MainMenu_log](../crates/remains-logic/src/generated/block_22.rs#L725) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.mainLoadOff` L412 | Сгенерировано | [logic::MainMenu_mainLoadOff](../crates/remains-logic/src/generated/block_22.rs#L376) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.mainMenuOn` L118 | Сгенерировано | [logic::MainMenu_mainMenuOn](../crates/remains-logic/src/generated/block_22.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.mainNewOff` L530 | Сгенерировано | [logic::MainMenu_mainNewOff](../crates/remains-logic/src/generated/block_22.rs#L471) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.selectHandler` L475 | Сгенерировано | [logic::MainMenu_selectHandler](../crates/remains-logic/src/generated/block_22.rs#L463) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.setLangButtons` L241 | Сгенерировано | [logic::MainMenu_setLangButtons](../crates/remains-logic/src/generated/block_22.rs#L236) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.setMainButton` L310 | Сгенерировано | [logic::MainMenu_setMainButton](../crates/remains-logic/src/generated/block_22.rs#L312) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.setScrollInfo` L335 | Сгенерировано | [logic::MainMenu_setScrollInfo](../crates/remains-logic/src/generated/block_22.rs#L340) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.showButtons` L708 | Сгенерировано | [logic::MainMenu_showButtons](../crates/remains-logic/src/generated/block_22.rs#L673) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.updNewMode` L640 | Сгенерировано | [logic::MainMenu_updNewMode](../crates/remains-logic/src/generated/block_22.rs#L563) | Native control flow with dynamic properties. |
| 1 | `fe.Obj.Obj` L62 | Перенесено | [data::new](../crates/remains-data/src/classes/objects.rs#L33) | Initialize the inherited point and object defaults. |
| 1 | `fe.Obj.areaTest` L287 | Перенесено | [data::overlaps](../crates/remains-data/src/classes/objects.rs#L38) | Exact edge contact does not intersect. |
| 1 | `fe.Obj.bindMove` L259 | Перенесено | [data::bind_move](../crates/remains-data/src/classes/objects.rs#L45) | Recompute bounds from the bottom center. |
| 1 | `fe.Obj.checkStay` L192 | Перенесено | [data::check_stay](../crates/remains-data/src/classes/objects.rs#L104) | Empty base hook. |
| 1 | `fe.Obj.command` L221 | Перенесено | [data::command](../crates/remains-data/src/classes/objects.rs#L55) | Focus the camera on this point for the show command. |
| 1 | `fe.Obj.copy` L269 | Перенесено | [data::copy_placement](../crates/remains-data/src/classes/objects.rs#L64) | Copy placement and direction without transferring identity or graphics. |
| 1 | `fe.Obj.die` L188 | Перенесено | [data::die](../crates/remains-data/src/classes/objects.rs#L106) | Empty base hook. |
| 1 | `fe.Obj.getRasst2` L196 | Перенесено | [data::distance_squared](../crates/remains-data/src/classes/objects.rs#L77) | Player target uses three quarters of its height. |
| 1 | `fe.Obj.locout` L296 | Перенесено | [data::leave_location](../crates/remains-data/src/classes/objects.rs#L108) | Empty base hook. |
| 1 | `fe.Obj.norma` L248 | Перенесено | [data::cap_length](../crates/remains-data/src/classes/objects.rs#L94) | Limit a vector without scaling short vectors up. |
| 1 | `fe.Obj.save` L216 | Перенесено | [data::save](../crates/remains-data/src/classes/objects.rs#L112) | Base objects have no persistent state. |
| 1 | `fe.Obj.setArmor` L67 | Перенесено | [data::set_armor](../crates/remains-data/src/classes/objects.rs#L133) | Choose preview, work, alicorn or normal armor and fall back to frame one. |
| 1 | `fe.Obj.setColor` L117 | Перенесено | [data::set_color](../crates/remains-data/src/classes/objects.rs#L154) | Visibility and color transform for each appearance layer. |
| 1 | `fe.Obj.setEye` L168 | Перенесено | [data::set_eye](../crates/remains-data/src/classes/objects.rs#L178) | Select the configured eye frame. |
| 1 | `fe.Obj.setHair` L173 | Перенесено | [data::set_hair](../crates/remains-data/src/classes/objects.rs#L182) | Select the configured hair frame. |
| 1 | `fe.Obj.setMorda` L105 | Перенесено | [data::set_face](../crates/remains-data/src/classes/objects.rs#L186) | Select the player's expression or the neutral frame. |
| 1 | `fe.Obj.setVisState` L184 | Перенесено | [data::set_visual_state](../crates/remains-data/src/classes/objects.rs#L110) | Empty base hook. |
| 1 | `fe.Obj.setVisible` L154 | Перенесено | [data::set_mane_visible](../crates/remains-data/src/classes/objects.rs#L190) | An active PipBuck overrides normal mane visibility. |
| 1 | `fe.Obj.udarBullet` L282 | Перенесено | [data::bullet_hit](../crates/remains-data/src/classes/objects.rs#L116) | Base objects do not receive bullet damage. |
| 1 | `fe.Pt.addVisual` L36 | Перенесено | [data::add_visual](../crates/remains-data/src/classes/objects.rs#L5) | Reparent the sprite at the front of its layer in an active location. |
| 1 | `fe.Pt.remVisual` L44 | Перенесено | [data::remove_visual](../crates/remains-data/src/classes/objects.rs#L17) | Detach only the current visual. |
| 1 | `fe.Pt.setNull` L52 | Перенесено | [data::set_null](../crates/remains-data/src/classes/objects.rs#L28) | Empty base hook. |
| 1 | `fe.Pt.step` L65 | Перенесено | [data::step](../crates/remains-data/src/classes/objects.rs#L26) | Empty base hook. |
| 1 | `fe.Res.advText` L266 | Сгенерировано | [logic::Res_advText](../crates/remains-logic/src/generated/block_16.rs#L71) | Native control flow with dynamic properties. |
| 1 | `fe.Res.formatText` L380 | Сгенерировано | [logic::Res_formatText](../crates/remains-logic/src/generated/block_16.rs#L534) | Native control flow with dynamic properties. |
| 1 | `fe.Res.gameTime` L385 | Сгенерировано | [logic::Res_gameTime](../crates/remains-logic/src/generated/block_16.rs#L545) | Native control flow with dynamic properties. |
| 1 | `fe.Res.getClass` L432 | Сгенерировано | [logic::Res_getClass](../crates/remains-logic/src/generated/block_16.rs#L766) | Native control flow with dynamic properties. |
| 1 | `fe.Res.getDate` L342 | Сгенерировано | [logic::Res_getDate](../crates/remains-logic/src/generated/block_16.rs#L391) | Native control flow with dynamic properties. |
| 1 | `fe.Res.getVis` L412 | Сгенерировано | [logic::Res_getVis](../crates/remains-logic/src/generated/block_16.rs#L710) | Native control flow with dynamic properties. |
| 1 | `fe.Res.istxt` L38 | Сгенерировано | [logic::Res_istxt](../crates/remains-logic/src/generated/block_16.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.Res.lpName` L337 | Сгенерировано | [logic::Res_lpName](../crates/remains-logic/src/generated/block_16.rs#L373) | Native control flow with dynamic properties. |
| 1 | `fe.Res.namesArr` L313 | Сгенерировано | [logic::Res_namesArr](../crates/remains-logic/src/generated/block_16.rs#L312) | Native control flow with dynamic properties. |
| 1 | `fe.Res.numb` L348 | Сгенерировано | [logic::Res_numb](../crates/remains-logic/src/generated/block_16.rs#L471) | Native control flow with dynamic properties. |
| 1 | `fe.Res.rainbow` L394 | Сгенерировано | [logic::Res_rainbow](../crates/remains-logic/src/generated/block_16.rs#L633) | Native control flow with dynamic properties. |
| 1 | `fe.Res.repText` L273 | Сгенерировано | [logic::Res_repText](../crates/remains-logic/src/generated/block_16.rs#L108) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.initSnd` L447 | Сгенерировано | [logic::Snd_initSnd](../crates/remains-logic/src/generated/block_16.rs#L887) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.loadMusic` L478 | Сгенерировано | [logic::Snd_loadMusic](../crates/remains-logic/src/generated/block_16.rs#L1008) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.musicLoaded` L515 | Сгенерировано | [logic::Snd_musicLoaded](../crates/remains-logic/src/generated/block_16.rs#L1113) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.onIOError` L503 | Сгенерировано | [logic::Snd_onIOError](../crates/remains-logic/src/generated/block_16.rs#L1106) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.pan` L442 | Сгенерировано | [logic::Snd_pan](../crates/remains-logic/src/generated/block_16.rs#L876) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.playMusic` L582 | Сгенерировано | [logic::Snd_playMusic](../crates/remains-logic/src/generated/block_16.rs#L1294) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.ps` L637 | Сгенерировано | [logic::Snd_ps](../crates/remains-logic/src/generated/block_16.rs#L1443) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.pshum` L670 | Сгенерировано | [logic::Snd_pshum](../crates/remains-logic/src/generated/block_16.rs#L1604) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.resLoaded` L522 | Сгенерировано | [logic::Snd_resLoaded](../crates/remains-logic/src/generated/block_16.rs#L1142) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.resetShum` L696 | Сгенерировано | [logic::Snd_resetShum](../crates/remains-logic/src/generated/block_16.rs#L1673) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.save` L413 | Сгенерировано | [logic::Snd_save](../crates/remains-logic/src/generated/block_16.rs#L850) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.stopMusic` L614 | Сгенерировано | [logic::Snd_stopMusic](../crates/remains-logic/src/generated/block_16.rs#L1427) | Native control flow with dynamic properties. |
| 1 | `fe.TextLoader.funProgress` L83 | Перенесено | [data::progress](../crates/remains-data/src/classes/playback.rs#L43) | Publish the same fraction to the loader and the world. |
| 1 | `fe.World.consolOnOff` L813 | Сгенерировано | [logic::World_consolOnOff](../crates/remains-logic/src/generated/block_22.rs#L929) | Native control flow with dynamic properties. |
| 1 | `fe.World.cur` L1397 | Сгенерировано | [logic::World_cur](../crates/remains-logic/src/generated/block_22.rs#L951) | Native control flow with dynamic properties. |
| 1 | `fe.World.gc` L1500 | Сгенерировано | [logic::World_gc](../crates/remains-logic/src/generated/block_22.rs#L1079) | Native control flow with dynamic properties. |
| 1 | `fe.World.getLoadScreen` L1542 | Сгенерировано | [logic::World_getLoadScreen](../crates/remains-logic/src/generated/block_22.rs#L1089) | Native control flow with dynamic properties. |
| 1 | `fe.World.getSave` L1687 | Сгенерировано | [logic::World_getSave](../crates/remains-logic/src/generated/block_22.rs#L1146) | Native control flow with dynamic properties. |
| 1 | `fe.World.initLangs` L493 | Сгенерировано | [logic::World_initLangs](../crates/remains-logic/src/generated/block_22.rs#L742) | Native control flow with dynamic properties. |
| 1 | `fe.World.offLoadScreen` L1554 | Сгенерировано | [logic::World_offLoadScreen](../crates/remains-logic/src/generated/block_22.rs#L1115) | Native control flow with dynamic properties. |
| 1 | `fe.World.possiblyOut` L1448 | Сгенерировано | [logic::World_possiblyOut](../crates/remains-logic/src/generated/block_22.rs#L1039) | Native control flow with dynamic properties. |
| 1 | `fe.World.quake` L1419 | Сгенерировано | [logic::World_quake](../crates/remains-logic/src/generated/block_22.rs#L993) | Native control flow with dynamic properties. |
| 1 | `fe.World.roomsLoadOk` L754 | Сгенерировано | [logic::World_roomsLoadOk](../crates/remains-logic/src/generated/block_22.rs#L907) | Native control flow with dynamic properties. |
| 1 | `fe.World.textsLoadOk` L541 | Сгенерировано | [logic::World_textsLoadOk](../crates/remains-logic/src/generated/block_22.rs#L890) | Native control flow with dynamic properties. |
| 1 | `fe.World.time___metr` L1490 | Сгенерировано | [logic::World_time___metr](../crates/remains-logic/src/generated/block_22.rs#L1061) | Native control flow with dynamic properties. |
| 1 | `fe.World.waitLoadClick` L1548 | Сгенерировано | [logic::World_waitLoadClick](../crates/remains-logic/src/generated/block_22.rs#L1100) | Native control flow with dynamic properties. |
| 1 | `fe.graph.BackObj.onoff` L177 | Сгенерировано | [logic::BackObj_onoff](../crates/remains-logic/src/generated/block_17.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Displ.anim` L92 | Сгенерировано | [logic::Displ_anim](../crates/remains-logic/src/generated/block_17.rs#L55) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.allProgress` L260 | Сгенерировано | [logic::Grafon_allProgress](../crates/remains-logic/src/generated/block_17.rs#L401) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.createCursor` L279 | Сгенерировано | [logic::Grafon_createCursor](../crates/remains-logic/src/generated/block_17.rs#L442) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.decal` L1247 | Сгенерировано | [logic::Grafon_decal](../crates/remains-logic/src/generated/block_17.rs#L780) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.drawSats` L921 | Сгенерировано | [logic::Grafon_drawSats](../crates/remains-logic/src/generated/block_17.rs#L748) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.getObj` L291 | Сгенерировано | [logic::Grafon_getObj](../crates/remains-logic/src/generated/block_17.rs#L489) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.gwall` L1310 | Сгенерировано | [logic::Grafon_gwall](../crates/remains-logic/src/generated/block_17.rs#L1161) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.onSats` L927 | Сгенерировано | [logic::Grafon_onSats](../crates/remains-logic/src/generated/block_17.rs#L763) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.paint` L1319 | Сгенерировано | [logic::Grafon_paint](../crates/remains-logic/src/generated/block_17.rs#L1195) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.setFonSize` L313 | Сгенерировано | [logic::Grafon_setFonSize](../crates/remains-logic/src/generated/block_17.rs#L512) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.setLight` L671 | Сгенерировано | [logic::Grafon_setLight](../crates/remains-logic/src/generated/block_17.rs#L613) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.setMCT` L748 | Сгенерировано | [logic::Grafon_setMCT](../crates/remains-logic/src/generated/block_17.rs#L692) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.specEffect` L1382 | Сгенерировано | [logic::Grafon_specEffect](../crates/remains-logic/src/generated/block_17.rs#L1429) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.warShadow` L343 | Сгенерировано | [logic::Grafon_warShadow](../crates/remains-logic/src/generated/block_17.rs#L593) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Part.Part` L61 | Сгенерировано | [logic::Part_Part](../crates/remains-logic/src/generated/block_17.rs#L1657) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Part.blit` L102 | Сгенерировано | [logic::Part_blit](../crates/remains-logic/src/generated/block_17.rs#L1663) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Part.initVis` L109 | Сгенерировано | [logic::Part_initVis](../crates/remains-logic/src/generated/block_17.rs#L1685) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Appear.chBut` L345 | Сгенерировано | [logic::Appear_chBut](../crates/remains-logic/src/generated/block_19.rs#L334) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Appear.changeHair1` L338 | Сгенерировано | [logic::Appear_changeHair1](../crates/remains-logic/src/generated/block_19.rs#L312) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Appear.funcOff` L163 | Сгенерировано | [logic::Appear_funcOff](../crates/remains-logic/src/generated/block_19.rs#L128) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Appear.funcOn` L142 | Сгенерировано | [logic::Appear_funcOn](../crates/remains-logic/src/generated/block_19.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Appear.setColors` L219 | Сгенерировано | [logic::Appear_setColors](../crates/remains-logic/src/generated/block_19.rs#L258) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Appear.setRGB` L305 | Сгенерировано | [logic::Appear_setRGB](../crates/remains-logic/src/generated/block_19.rs#L284) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Camera.setKoord` L98 | Перенесено | [data::screen_position](../crates/remains-data/src/classes/playback.rs#L32) | Transform both coordinates using the view zoom and offsets. |
| 1 | `fe.inter.Consol.off` L151 | Сгенерировано | [logic::Consol_off](../crates/remains-logic/src/generated/block_18.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.checkKey` L451 | Сгенерировано | [logic::Ctr_checkKey](../crates/remains-logic/src/generated/block_18.rs#L361) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.clearAll` L325 | Сгенерировано | [logic::Ctr_clearAll](../crates/remains-logic/src/generated/block_18.rs#L11) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.gotoDef` L397 | Сгенерировано | [logic::Ctr_gotoDef](../crates/remains-logic/src/generated/block_18.rs#L216) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.onKeyboardUpEvent` L789 | Сгенерировано | [logic::Ctr_onKeyboardUpEvent](../crates/remains-logic/src/generated/block_18.rs#L714) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.onMiddleMouseUp1` L624 | Сгенерировано | [logic::Ctr_onMiddleMouseUp1](../crates/remains-logic/src/generated/block_18.rs#L700) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.onMouseMove1` L522 | Сгенерировано | [logic::Ctr_onMouseMove1](../crates/remains-logic/src/generated/block_18.rs#L596) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.onMouseUp1` L568 | Сгенерировано | [logic::Ctr_onMouseUp1](../crates/remains-logic/src/generated/block_18.rs#L665) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.onRightMouse` L576 | Сгенерировано | [logic::Ctr_onRightMouse](../crates/remains-logic/src/generated/block_18.rs#L679) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.onRightMouseUp1` L599 | Сгенерировано | [logic::Ctr_onRightMouseUp1](../crates/remains-logic/src/generated/block_18.rs#L686) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.permissKey` L496 | Сгенерировано | [logic::Ctr_permissKey](../crates/remains-logic/src/generated/block_18.rs#L482) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.requestKey` L505 | Сгенерировано | [logic::Ctr_requestKey](../crates/remains-logic/src/generated/block_18.rs#L574) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.requestOk` L512 | Сгенерировано | [logic::Ctr_requestOk](../crates/remains-logic/src/generated/block_18.rs#L584) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.retKey` L474 | Сгенерировано | [logic::Ctr_retKey](../crates/remains-logic/src/generated/block_18.rs#L409) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.save` L419 | Сгенерировано | [logic::Ctr_save](../crates/remains-logic/src/generated/block_18.rs#L322) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.setKeyboard` L331 | Сгенерировано | [logic::Ctr_setKeyboard](../crates/remains-logic/src/generated/block_18.rs#L118) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.step` L349 | Сгенерировано | [logic::Ctr_step](../crates/remains-logic/src/generated/block_18.rs#L135) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.updateKeys` L380 | Сгенерировано | [logic::Ctr_updateKeys](../crates/remains-logic/src/generated/block_18.rs#L188) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.allOff` L764 | Сгенерировано | [logic::GUI_allOff](../crates/remains-logic/src/generated/block_19.rs#L645) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.diflock` L1499 | Сгенерировано | [logic::GUI_diflock](../crates/remains-logic/src/generated/block_19.rs#L1515) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.hpBarBoss` L1696 | Сгенерировано | [logic::GUI_hpBarBoss](../crates/remains-logic/src/generated/block_19.rs#L1613) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.hpBarOnOff` L759 | Сгенерировано | [logic::GUI_hpBarOnOff](../crates/remains-logic/src/generated/block_19.rs#L618) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.remStr` L1643 | Сгенерировано | [logic::GUI_remStr](../crates/remains-logic/src/generated/block_19.rs#L1579) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.resizeScreen` L310 | Сгенерировано | [logic::GUI_resizeScreen](../crates/remains-logic/src/generated/block_19.rs#L441) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.scrollClick` L1737 | Сгенерировано | [logic::GUI_scrollClick](../crates/remains-logic/src/generated/block_19.rs#L1638) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setEffects` L1143 | Сгенерировано | [logic::GUI_setEffects](../crates/remains-logic/src/generated/block_19.rs#L1139) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setHolder` L780 | Сгенерировано | [logic::GUI_setHolder](../crates/remains-logic/src/generated/block_19.rs#L723) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setHp` L938 | Сгенерировано | [logic::GUI_setHp](../crates/remains-logic/src/generated/block_19.rs#L917) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setOd` L888 | Сгенерировано | [logic::GUI_setOd](../crates/remains-logic/src/generated/block_19.rs#L869) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setOtstup` L1066 | Сгенерировано | [logic::GUI_setOtstup](../crates/remains-logic/src/generated/block_19.rs#L1102) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setSats` L2113 | Сгенерировано | [logic::GUI_setSats](../crates/remains-logic/src/generated/block_19.rs#L1656) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setStatus` L657 | Сгенерировано | [logic::GUI_setStatus](../crates/remains-logic/src/generated/block_19.rs#L592) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setXp` L1060 | Сгенерировано | [logic::GUI_setXp](../crates/remains-logic/src/generated/block_19.rs#L1072) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.assignKey` L439 | Сгенерировано | [logic::PipBuck_assignKey](../crates/remains-logic/src/generated/block_20.rs#L163) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.helpShow` L451 | Сгенерировано | [logic::PipBuck_helpShow](../crates/remains-logic/src/generated/block_20.rs#L180) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.helpUnshow` L457 | Сгенерировано | [logic::PipBuck_helpUnshow](../crates/remains-logic/src/generated/block_20.rs#L193) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.massShow` L462 | Сгенерировано | [logic::PipBuck_massShow](../crates/remains-logic/src/generated/block_20.rs#L201) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.massUnshow` L468 | Сгенерировано | [logic::PipBuck_massUnshow](../crates/remains-logic/src/generated/block_20.rs#L214) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.med` L585 | Сгенерировано | [logic::PipBuck_med](../crates/remains-logic/src/generated/block_20.rs#L295) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.resizeScreen` L356 | Сгенерировано | [logic::PipBuck_resizeScreen](../crates/remains-logic/src/generated/block_20.rs#L79) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.ritem3` L572 | Сгенерировано | [logic::PipBuck_ritem3](../crates/remains-logic/src/generated/block_20.rs#L222) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.setArmor` L598 | Сгенерировано | [logic::PipBuck_setArmor](../crates/remains-logic/src/generated/block_20.rs#L319) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.setButtons` L206 | Сгенерировано | [logic::PipBuck_setButtons](../crates/remains-logic/src/generated/block_20.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.addVar` L212 | Сгенерировано | [logic::PipPage_addVar](../crates/remains-logic/src/generated/block_20.rs#L519) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.blue` L207 | Сгенерировано | [logic::PipPage_blue](../crates/remains-logic/src/generated/block_20.rs#L504) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.checkCat` L1619 | Сгенерировано | [logic::PipPage_checkCat](../crates/remains-logic/src/generated/block_20.rs#L840) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.checkQuest` L1508 | Сгенерировано | [logic::PipPage_checkQuest](../crates/remains-logic/src/generated/block_20.rs#L682) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.itemClick` L970 | Сгенерировано | [logic::PipPage_itemClick](../crates/remains-logic/src/generated/block_20.rs#L668) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.itemRightClick` L974 | Сгенерировано | [logic::PipPage_itemRightClick](../crates/remains-logic/src/generated/block_20.rs#L675) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.mass` L202 | Сгенерировано | [logic::PipPage_mass](../crates/remains-logic/src/generated/block_20.rs#L489) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.pink` L197 | Сгенерировано | [logic::PipPage_pink](../crates/remains-logic/src/generated/block_20.rs#L474) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.red` L192 | Сгенерировано | [logic::PipPage_red](../crates/remains-logic/src/generated/block_20.rs#L459) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.scroll` L1676 | Сгенерировано | [logic::PipPage_scroll](../crates/remains-logic/src/generated/block_20.rs#L878) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.selCat` L1595 | Сгенерировано | [logic::PipPage_selCat](../crates/remains-logic/src/generated/block_20.rs#L768) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.setButtons` L889 | Сгенерировано | [logic::PipPage_setButtons](../crates/remains-logic/src/generated/block_20.rs#L578) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.setSigns` L957 | Сгенерировано | [logic::PipPage_setSigns](../crates/remains-logic/src/generated/block_20.rs#L642) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.setStatItem` L962 | Сгенерировано | [logic::PipPage_setStatItem](../crates/remains-logic/src/generated/block_20.rs#L652) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.setStyle` L158 | Сгенерировано | [logic::PipPage_setStyle](../crates/remains-logic/src/generated/block_20.rs#L360) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.setSubPages` L953 | Сгенерировано | [logic::PipPage_setSubPages](../crates/remains-logic/src/generated/block_20.rs#L637) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.statInfo` L966 | Сгенерировано | [logic::PipPage_statInfo](../crates/remains-logic/src/generated/block_20.rs#L661) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.step` L1680 | Сгенерировано | [logic::PipPage_step](../crates/remains-logic/src/generated/block_20.rs#L885) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.yel` L187 | Сгенерировано | [logic::PipPage_yel](../crates/remains-logic/src/generated/block_20.rs#L444) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageInfo.funCenter` L810 | Сгенерировано | [logic::PipPageInfo_funCenter](../crates/remains-logic/src/generated/block_21.rs#L144) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageInfo.funWMapClick` L852 | Сгенерировано | [logic::PipPageInfo_funWMapClick](../crates/remains-logic/src/generated/block_21.rs#L278) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageInfo.funWMapOver` L857 | Сгенерировано | [logic::PipPageInfo_funWMapOver](../crates/remains-logic/src/generated/block_21.rs#L289) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageInfo.getParam` L461 | Сгенерировано | [logic::PipPageInfo_getParam](../crates/remains-logic/src/generated/block_21.rs#L27) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageInfo.isKol` L295 | Сгенерировано | [logic::PipPageInfo_isKol](../crates/remains-logic/src/generated/block_21.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageInfo.onMouseDown` L787 | Сгенерировано | [logic::PipPageInfo_onMouseDown](../crates/remains-logic/src/generated/block_21.rs#L132) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageInfo.setMapSize` L816 | Сгенерировано | [logic::PipPageInfo_setMapSize](../crates/remains-logic/src/generated/block_21.rs#L177) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageInv.step` L717 | Сгенерировано | [logic::PipPageInv_step](../crates/remains-logic/src/generated/block_21.rs#L296) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageMed.setStatItem` L197 | Сгенерировано | [logic::PipPageMed_setStatItem](../crates/remains-logic/src/generated/block_21.rs#L354) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageOpt.selectHandler` L731 | Сгенерировано | [logic::PipPageOpt_selectHandler](../crates/remains-logic/src/generated/block_21.rs#L448) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageOpt.setVisKey` L436 | Сгенерировано | [logic::PipPageOpt_setVisKey](../crates/remains-logic/src/generated/block_21.rs#L405) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageStat.unselSkill` L761 | Сгенерировано | [logic::PipPageStat_unselSkill](../crates/remains-logic/src/generated/block_21.rs#L456) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageVault.checkAmmo` L246 | Сгенерировано | [logic::PipPageVault_checkAmmo](../crates/remains-logic/src/generated/block_21.rs#L495) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageVault.nsClick` L211 | Сгенерировано | [logic::PipPageVault_nsClick](../crates/remains-logic/src/generated/block_21.rs#L487) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageVend.nsClick` L748 | Сгенерировано | [logic::PipPageVend_nsClick](../crates/remains-logic/src/generated/block_21.rs#L656) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageVend.unselBuy` L727 | Сгенерировано | [logic::PipPageVend_unselBuy](../crates/remains-logic/src/generated/block_21.rs#L577) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageWork.setStatItem` L285 | Сгенерировано | [logic::PipPageWork_setStatItem](../crates/remains-logic/src/generated/block_21.rs#L664) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Sats.drawUnit` L360 | Сгенерировано | [logic::Sats_drawUnit](../crates/remains-logic/src/generated/block_19.rs#L1727) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Sats.getReady` L297 | Сгенерировано | [logic::Sats_getReady](../crates/remains-logic/src/generated/block_19.rs#L1671) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Sats.mOut` L411 | Сгенерировано | [logic::Sats_mOut](../crates/remains-logic/src/generated/block_19.rs#L1914) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Sats.mOver` L394 | Сгенерировано | [logic::Sats_mOver](../crates/remains-logic/src/generated/block_19.rs#L1855) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Sats.offUnits` L428 | Сгенерировано | [logic::Sats_offUnits](../crates/remains-logic/src/generated/block_19.rs#L1973) | Native control flow with dynamic properties. |
| 1 | `fe.inter.SatsCel.run` L50 | Сгенерировано | [logic::SatsCel_run](../crates/remains-logic/src/generated/block_19.rs#L2031) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Stand.itemOut` L576 | Сгенерировано | [logic::Stand_itemOut](../crates/remains-logic/src/generated/block_19.rs#L2214) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Stand.resizeScreen` L648 | Сгенерировано | [logic::Stand_resizeScreen](../crates/remains-logic/src/generated/block_19.rs#L2222) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Stand.setButtons` L483 | Сгенерировано | [logic::Stand_setButtons](../crates/remains-logic/src/generated/block_19.rs#L2179) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Stand.showWeapon` L426 | Сгенерировано | [logic::Stand_showWeapon](../crates/remains-logic/src/generated/block_19.rs#L2058) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Area.save` L250 | Перенесено | [data::save](../crates/remains-data/src/classes/objects.rs#L209) | Persist only the enabled flag. |
| 1 | `fe.loc.Area.setSize` L376 | Перенесено | [data::set_size](../crates/remains-data/src/classes/objects.rs#L197) | Areas are anchored at the lower left corner. |
| 1 | `fe.loc.Bonus.save` L58 | Перенесено | [data::save](../crates/remains-data/src/classes/objects.rs#L226) | Persist the pickup state. |
| 1 | `fe.loc.Bonus.setSize` L49 | Перенесено | [data::set_size](../crates/remains-data/src/classes/objects.rs#L216) | Pickup bounds are centered around the point. |
| 1 | `fe.loc.Box.addVisual` L460 | Сгенерировано | [logic::Box_addVisual](../crates/remains-logic/src/generated/block_06.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.attDoor` L695 | Сгенерировано | [logic::Box_attDoor](../crates/remains-logic/src/generated/block_06.rs#L87) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.attMoln` L730 | Сгенерировано | [logic::Box_attMoln](../crates/remains-logic/src/generated/block_06.rs#L274) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.checkShelf` L1191 | Сгенерировано | [logic::Box_checkShelf](../crates/remains-logic/src/generated/block_06.rs#L426) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.checkShelf` L1191 | Частично | [sim::run](../crates/remains-sim/src/objects.rs#L75) | Solid cells, one-way tops and resting boxes. |
| 1 | `fe.loc.Box.collisionTile` L1260 | Сгенерировано | [logic::Box_collisionTile](../crates/remains-logic/src/generated/block_06.rs#L549) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.collisionTile` L1260 | Частично | [sim::run](../crates/remains-sim/src/objects.rs#L75) | Solid cells, one-way tops and resting boxes. |
| 1 | `fe.loc.Box.forces` L889 | Сгенерировано | [logic::Box_forces](../crates/remains-logic/src/generated/block_06.rs#L340) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.forces` L889 | Частично | [sim::tick](../crates/remains-sim/src/objects.rs#L43) | Physical motion, excluding levitation, damage and effects. |
| 1 | `fe.loc.Box.remVisual` L496 | Сгенерировано | [logic::Box_remVisual](../crates/remains-logic/src/generated/block_06.rs#L54) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.runVis` L1248 | Сгенерировано | [logic::Box_runVis](../crates/remains-logic/src/generated/block_06.rs#L525) | Native control flow with dynamic properties. |
| 1 | `fe.loc.CheckPoint.addVisual` L146 | Сгенерировано | [logic::CheckPoint_addVisual](../crates/remains-logic/src/generated/block_06.rs#L670) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Form.setForms` L110 | Перенесено | [import::from_xml](../crates/remains-import/src/materials.rs#L74) | Index full material definitions by layer and id. |
| 1 | `fe.loc.Game.Encounter` L405 | Перенесено | [data::encounter](../crates/remains-data/src/classes/campaign.rs#L217) | Redirect initial encounters and storm stages. |
| 1 | `fe.loc.Game.Game` L53 | Перенесено | [data::new](../crates/remains-data/src/classes/campaign.rs#L150) | Build independent land and trial indexes and attach loaded room banks. |
| 1 | `fe.loc.Game.addLimit` L696 | Перенесено | [data::add_limit](../crates/remains-data/src/classes/campaign.rs#L188) | Select a temporary or persistent counter. |
| 1 | `fe.loc.Game.addNote` L666 | Перенесено | [data::add_note](../crates/remains-data/src/classes/campaign.rs#L178) | Suppress duplicate notes using their trigger. |
| 1 | `fe.loc.Game.beginGame` L443 | Перенесено | [data::begin_game](../crates/remains-data/src/classes/campaign.rs#L170) | The original hook has an empty body. |
| 1 | `fe.loc.Game.checkTravel` L483 | Перенесено | [data::can_travel](../crates/remains-data/src/classes/campaign.rs#L230) | Grave lock and destination restrictions for each ending. |
| 1 | `fe.loc.Game.getLimit` L681 | Перенесено | [data::limit](../crates/remains-data/src/classes/campaign.rs#L203) | Lazily cache the trigger value for a missing or zero limit. |
| 1 | `fe.loc.Game.setTrigger` L676 | Перенесено | [data::set_trigger](../crates/remains-data/src/classes/campaign.rs#L173) | Preserve dynamic trigger values. |
| 1 | `fe.loc.Game.upLandLevel` L474 | Перенесено | [data::advance_land](../crates/remains-data/src/classes/campaign.rs#L248) | Advance the active land at most once until its flag resets. |
| 1 | `fe.loc.Land.createMap` L1138 | Перенесено | [data::create_map](../crates/remains-data/src/classes/terrain.rs#L160) | One transparent pixel per cell across the exclusive land bounds. |
| 1 | `fe.loc.Land.drawMap` L1518 | Перенесено | [data::draw_map](../crates/remains-data/src/classes/terrain.rs#L184) | Layer zero in X/Y order. Room painting is supplied by Location. |
| 1 | `fe.loc.Land.getAll` L1541 | Перенесено | [data::total](../crates/remains-data/src/classes/terrain.rs#L216) | Sum each occupied room in X/Y/Z order. |
| 1 | `fe.loc.Land.prepareRooms` L153 | Перенесено | [data::prepare_rooms](../crates/remains-data/src/classes/terrain.rs#L155) | Retain source order including duplicate template names. |
| 1 | `fe.loc.Land.saveObjs` L1189 | Перенесено | [data::save_objects](../crates/remains-data/src/classes/terrain.rs#L221) | Delegate to each location except on random lands. |
| 1 | `fe.loc.LandAct.calcProbs` L252 | Перенесено | [data::count_trials](../crates/remains-data/src/classes/campaign.rs#L39) | A defined trigger counts even when its value is zero. |
| 1 | `fe.loc.LandAct.load` L278 | Перенесено | [data::load](../crates/remains-data/src/classes/campaign.rs#L27) | Restore present fields without revoking access granted by the map. |
| 1 | `fe.loc.LandAct.save` L267 | Перенесено | [data::save](../crates/remains-data/src/classes/campaign.rs#L16) | Checkpoint, land stage and progress flags. |
| 1 | `fe.loc.LandLoader.ioErrorHandler` L81 | Перенесено | [data::io_error](../crates/remains-data/src/classes/playback.rs#L51) | Append a single line without discarding earlier messages. |
| 1 | `fe.loc.Location.addEnSpawn` L914 | Сгенерировано | [logic::Location_addEnSpawn](../crates/remains-logic/src/generated/block_05.rs#L59) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.addPlayer` L342 | Сгенерировано | [logic::Location_addPlayer](../crates/remains-logic/src/generated/block_05.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.addSignPost` L904 | Сгенерировано | [logic::Location_addSignPost](../crates/remains-logic/src/generated/block_05.rs#L23) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.budilo` L2858 | Сгенерировано | [logic::Location_budilo](../crates/remains-logic/src/generated/block_05.rs#L3161) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.collisionUnit` L2339 | Сгенерировано | [logic::Location_collisionUnit](../crates/remains-logic/src/generated/block_05.rs#L2466) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.colorFilter` L713 | Перенесено | [import::color_filter](../crates/remains-import/src/textures.rs#L119) | RGB multipliers for all named presets and the identity fallback. |
| 1 | `fe.loc.Location.drawMapObj` L2816 | Сгенерировано | [logic::Location_drawMapObj](../crates/remains-logic/src/generated/block_05.rs#L3005) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.electroCheck` L2884 | Сгенерировано | [logic::Location_electroCheck](../crates/remains-logic/src/generated/block_05.rs#L3304) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.getAbsTile` L2330 | Сгенерировано | [logic::Location_getAbsTile](../crates/remains-logic/src/generated/block_05.rs#L2395) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.getTile` L2321 | Сгенерировано | [logic::Location_getTile](../crates/remains-logic/src/generated/block_05.rs#L2351) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.insKontur` L2456 | Сгенерировано | [logic::Location_insKontur](../crates/remains-logic/src/generated/block_05.rs#L2605) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.isAct` L2243 | Сгенерировано | [logic::Location_isAct](../crates/remains-logic/src/generated/block_05.rs#L2330) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.lighting2` L3256 | Сгенерировано | [logic::Location_lighting2](../crates/remains-logic/src/generated/block_05.rs#L3370) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.mainFrame` L977 | Сгенерировано | [logic::Location_mainFrame](../crates/remains-logic/src/generated/block_05.rs#L249) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.newGrenade` L3509 | Сгенерировано | [logic::Location_newGrenade](../crates/remains-logic/src/generated/block_05.rs#L3484) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.randomCid` L1726 | Сгенерировано | [logic::Location_randomCid](../crates/remains-logic/src/generated/block_05.rs#L1493) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.randomUnit` L1425 | Сгенерировано | [logic::Location_randomUnit](../crates/remains-logic/src/generated/block_05.rs#L459) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.remGrenade` L3530 | Сгенерировано | [logic::Location_remGrenade](../crates/remains-logic/src/generated/block_05.rs#L3531) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.resetUnits` L2238 | Сгенерировано | [logic::Location_resetUnits](../crates/remains-logic/src/generated/block_05.rs#L2316) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.robocellActivate` L2897 | Сгенерировано | [logic::Location_robocellActivate](../crates/remains-logic/src/generated/block_05.rs#L3343) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.setKolEn` L1037 | Сгенерировано | [logic::Location_setKolEn](../crates/remains-logic/src/generated/block_05.rs#L386) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.setNoObj` L936 | Сгенерировано | [logic::Location_setNoObj](../crates/remains-logic/src/generated/block_05.rs#L129) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.showSign` L3499 | Сгенерировано | [logic::Location_showSign](../crates/remains-logic/src/generated/block_05.rs#L3467) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.testTile` L2685 | Сгенерировано | [logic::Location_testTile](../crates/remains-logic/src/generated/block_05.rs#L2894) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.uslBontur` L2491 | Сгенерировано | [logic::Location_uslBontur](../crates/remains-logic/src/generated/block_05.rs#L2782) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.uslKontur` L2473 | Сгенерировано | [logic::Location_uslKontur](../crates/remains-logic/src/generated/block_05.rs#L2654) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.uslPontur` L2482 | Сгенерировано | [logic::Location_uslPontur](../crates/remains-logic/src/generated/block_05.rs#L2718) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Loot.checkShelf` L511 | Сгенерировано | [logic::Loot_checkShelf](../crates/remains-logic/src/generated/block_06.rs#L721) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Loot.shine` L262 | Сгенерировано | [logic::Loot_shine](../crates/remains-logic/src/generated/block_06.rs#L699) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Probation.checkAllCon` L158 | Сгенерировано | [logic::Probation_checkAllCon](../crates/remains-logic/src/generated/block_06.rs#L827) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Probation.resetWave` L368 | Сгенерировано | [logic::Probation_resetWave](../crates/remains-logic/src/generated/block_06.rs#L995) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Quest.inc` L292 | Перенесено | [data::increment](../crates/remains-data/src/classes/campaign.rs#L71) | Apply signed item changes to the task and each matching child. |
| 1 | `fe.loc.Quest.isResult` L549 | Перенесено | [data::reveal_results](../crates/remains-data/src/classes/campaign.rs#L84) | Reveal result steps only after all preceding steps finish. |
| 1 | `fe.loc.Quest.save` L271 | Перенесено | [data::save](../crates/remains-data/src/classes/campaign.rs#L110) | Preserve child progress by identifier for QuestLog::add. |
| 1 | `fe.loc.Quest.showSub` L594 | Перенесено | [data::show_child](../crates/remains-data/src/classes/campaign.rs#L97) | Ignore absent or empty child identifiers. |
| 1 | `fe.loc.Tile.getMaxY` L311 | Перенесено | [data::surface_y](../crates/remains-data/src/classes/terrain.rs#L85) | Flat and sloped tiles with clamped edges. |
| 1 | `fe.loc.Tile.hole` L260 | Перенесено | [data::hole](../crates/remains-data/src/classes/terrain.rs#L99) | Report whether clearing the cell removed solid geometry. |
| 1 | `fe.loc.Tile.inForm` L115 | Перенесено | [data::apply_form](../crates/remains-data/src/classes/terrain.rs#L53) | Apply the foreground, background, both sprites, geometry and durability. |
| 1 | `fe.loc.Tile.mainFrame` L299 | Перенесено | [data::main_frame](../crates/remains-data/src/classes/terrain.rs#L122) | Border cell using the selected base material. |
| 1 | `fe.loc.Tile.setZForm` L281 | Перенесено | [data::set_quarter](../crates/remains-data/src/classes/terrain.rs#L113) | Quarter-height cut with the original opacity change. |
| 1 | `fe.loc.Tile.udar` L340 | Перенесено | [data::damage](../crates/remains-data/src/classes/terrain.rs#L104) | Threshold equality permits damage. Destruction is handled by the caller. |
| 1 | `fe.loc.Tile.updVisi` L271 | Перенесено | [data::update_visibility](../crates/remains-data/src/classes/terrain.rs#L137) | Visibility increases by a tenth and drops immediately to lower targets. |
| 1 | `fe.loc.Trap.addVisual` L118 | Сгенерировано | [logic::Trap_addVisual](../crates/remains-logic/src/generated/block_06.rs#L1013) | Native control flow with dynamic properties. |
| 1 | `fe.rooms.Rooms.Rooms` L2778 | Перенесено | [data::new](../crates/remains-data/src/classes/terrain.rs#L6) | Register the 29 named banks using local resource keys. |
| 1 | `fe.serv.BlitAnim.restart` L3735 | Перенесено | [data::restart](../crates/remains-data/src/classes/playback.rs#L5) | Clear stop and restore the first frame. |
| 1 | `fe.serv.BlitAnim.setStab` L3741 | Перенесено | [data::set_stab](../crates/remains-data/src/classes/playback.rs#L11) | Manual frame selection uses an absolute fraction. |
| 1 | `fe.serv.BlitAnim.step` L3715 | Перенесено | [data::step](../crates/remains-data/src/classes/playback.rs#L16) | Preserve fractional overshoot until the next tick. |
| 1 | `fe.serv.Interact.getChance` L1248 | Сгенерировано | [logic::Interact_getChance](../crates/remains-logic/src/generated/block_07.rs#L24) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Interact.moveTo` L1889 | Сгенерировано | [logic::Interact_moveTo](../crates/remains-logic/src/generated/block_07.rs#L65) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Interact.off` L1547 | Сгенерировано | [logic::Interact_off](../crates/remains-logic/src/generated/block_07.rs#L57) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Interact.receipt` L1955 | Сгенерировано | [logic::Interact_receipt](../crates/remains-logic/src/generated/block_07.rs#L235) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Interact.save` L599 | Сгенерировано | [logic::Interact_save](../crates/remains-logic/src/generated/block_07.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Item.getMultPrice` L376 | Сгенерировано | [logic::Item_getMultPrice](../crates/remains-logic/src/generated/block_07.rs#L415) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Item.getPrice` L350 | Сгенерировано | [logic::Item_getPrice](../crates/remains-logic/src/generated/block_07.rs#L317) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Item.itemTip` L314 | Сгенерировано | [logic::Item_itemTip](../crates/remains-logic/src/generated/block_07.rs#L241) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Item.save` L522 | Сгенерировано | [logic::Item_save](../crates/remains-logic/src/generated/block_07.rs#L448) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Item.trade` L536 | Сгенерировано | [logic::Item_trade](../crates/remains-logic/src/generated/block_07.rs#L466) | Native control flow with dynamic properties. |
| 1 | `fe.serv.LootGen.getRandom` L117 | Сгенерировано | [logic::LootGen_getRandom](../crates/remains-logic/src/generated/block_07.rs#L808) | Native control flow with dynamic properties. |
| 1 | `fe.serv.LootGen.init` L29 | Сгенерировано | [logic::LootGen_init](../crates/remains-logic/src/generated/block_07.rs#L482) | Native control flow with dynamic properties. |
| 1 | `fe.serv.LootGen.isrnd` L1080 | Сгенерировано | [logic::LootGen_isrnd](../crates/remains-logic/src/generated/block_07.rs#L1027) | Native control flow with dynamic properties. |
| 1 | `fe.serv.NPC.landing` L197 | Сгенерировано | [logic::NPC_landing](../crates/remains-logic/src/generated/block_07.rs#L1083) | Native control flow with dynamic properties. |
| 1 | `fe.serv.NPC.save` L95 | Сгенерировано | [logic::NPC_save](../crates/remains-logic/src/generated/block_07.rs#L1042) | Native control flow with dynamic properties. |
| 1 | `fe.serv.NPC.setIco` L474 | Сгенерировано | [logic::NPC_setIco](../crates/remains-logic/src/generated/block_07.rs#L1091) | Native control flow with dynamic properties. |
| 1 | `fe.serv.NPC.setInter` L102 | Сгенерировано | [logic::NPC_setInter](../crates/remains-logic/src/generated/block_07.rs#L1054) | Native control flow with dynamic properties. |
| 1 | `fe.serv.NPC.trig` L129 | Сгенерировано | [logic::NPC_trig](../crates/remains-logic/src/generated/block_07.rs#L1069) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Script.analiz` L64 | Сгенерировано | [logic::Script_analiz](../crates/remains-logic/src/generated/block_07.rs#L1121) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Vendor.reset` L260 | Сгенерировано | [logic::Vendor_reset](../crates/remains-logic/src/generated/block_07.rs#L1264) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Armor.needComp` L350 | Сгенерировано | [logic::Armor_needComp](../crates/remains-logic/src/generated/block_08.rs#L60) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Armor.setArmor` L297 | Сгенерировано | [logic::Armor_setArmor](../crates/remains-logic/src/generated/block_08.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Coord.rndOpened` L41 | Сгенерировано | [logic::Coord_rndOpened](../crates/remains-logic/src/generated/block_08.rs#L81) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Effect.getXmlParam` L67 | Сгенерировано | [logic::Effect_getXmlParam](../crates/remains-logic/src/generated/block_10.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Effect.visEff` L255 | Сгенерировано | [logic::Effect_visEff](../crates/remains-logic/src/generated/block_10.rs#L100) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Invent.addAllAmmo` L1640 | Сгенерировано | [logic::Invent_addAllAmmo](../crates/remains-logic/src/generated/block_08.rs#L464) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Invent.checkKol` L1412 | Сгенерировано | [logic::Invent_checkKol](../crates/remains-logic/src/generated/block_08.rs#L359) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Invent.getKolAmmos` L1561 | Сгенерировано | [logic::Invent_getKolAmmos](../crates/remains-logic/src/generated/block_08.rs#L426) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Invent.getMed` L151 | Сгенерировано | [logic::Invent_getMed](../crates/remains-logic/src/generated/block_08.rs#L133) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Invent.plusItem` L1350 | Сгенерировано | [logic::Invent_plusItem](../crates/remains-logic/src/generated/block_08.rs#L297) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Invent.save` L1786 | Сгенерировано | [logic::Invent_save](../crates/remains-logic/src/generated/block_08.rs#L502) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Invent.takeScript` L1553 | Сгенерировано | [logic::Invent_takeScript](../crates/remains-logic/src/generated/block_08.rs#L406) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Mine.setVis` L248 | Сгенерировано | [logic::Mine_setVis](../crates/remains-logic/src/generated/block_10.rs#L167) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.checkHP` L1954 | Сгенерировано | [logic::Pers_checkHP](../crates/remains-logic/src/generated/block_08.rs#L1450) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.defaultParams` L842 | Сгенерировано | [logic::Pers_defaultParams](../crates/remains-logic/src/generated/block_08.rs#L820) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.dopusk` L2347 | Сгенерировано | [logic::Pers_dopusk](../crates/remains-logic/src/generated/block_08.rs#L1521) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.getLockMaster` L2356 | Сгенерировано | [logic::Pers_getLockMaster](../crates/remains-logic/src/generated/block_08.rs#L1551) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.getLockTip` L2314 | Сгенерировано | [logic::Pers_getLockTip](../crates/remains-logic/src/generated/block_08.rs#L1490) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.getPostSkLevel` L1054 | Сгенерировано | [logic::Pers_getPostSkLevel](../crates/remains-logic/src/generated/block_08.rs#L1043) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.getSkBonus` L1020 | Сгенерировано | [logic::Pers_getSkBonus](../crates/remains-logic/src/generated/block_08.rs#L995) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.getSkLevel` L995 | Сгенерировано | [logic::Pers_getSkLevel](../crates/remains-logic/src/generated/block_08.rs#L972) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.healAll` L1945 | Сгенерировано | [logic::Pers_healAll](../crates/remains-logic/src/generated/block_08.rs#L1440) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.setAllSt` L1604 | Сгенерировано | [logic::Pers_setAllSt](../crates/remains-logic/src/generated/block_08.rs#L1258) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.setBegFactor` L1575 | Сгенерировано | [logic::Pers_setBegFactor](../crates/remains-logic/src/generated/block_08.rs#L1166) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.setFactor` L1586 | Сгенерировано | [logic::Pers_setFactor](../crates/remains-logic/src/generated/block_08.rs#L1200) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.setGlobalDif` L759 | Сгенерировано | [logic::Pers_setGlobalDif](../crates/remains-logic/src/generated/block_08.rs#L695) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.setPonpon` L1613 | Сгенерировано | [logic::Pers_setPonpon](../crates/remains-logic/src/generated/block_08.rs#L1368) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.setRoboowl` L2369 | Сгенерировано | [logic::Pers_setRoboowl](../crates/remains-logic/src/generated/block_08.rs#L1569) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.skillIsPost` L1045 | Сгенерировано | [logic::Pers_skillIsPost](../crates/remains-logic/src/generated/block_08.rs#L1018) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.xpProgress` L1144 | Сгенерировано | [logic::Pers_xpProgress](../crates/remains-logic/src/generated/block_08.rs#L1090) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.xpProgress06` L1154 | Сгенерировано | [logic::Pers_xpProgress06](../crates/remains-logic/src/generated/block_08.rs#L1147) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Spell.cast_cryst` L322 | Сгенерировано | [logic::Spell_cast_cryst](../crates/remains-logic/src/generated/block_10.rs#L227) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Spell.cast_mshit` L310 | Сгенерировано | [logic::Spell_cast_mshit](../crates/remains-logic/src/generated/block_10.rs#L199) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Spell.step` L171 | Сгенерировано | [logic::Spell_step](../crates/remains-logic/src/generated/block_10.rs#L186) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.animate` L2936 | Сгенерировано | [logic::Unit_animate](../crates/remains-logic/src/generated/block_09.rs#L1006) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.blit` L2863 | Сгенерировано | [logic::Unit_blit](../crates/remains-logic/src/generated/block_09.rs#L978) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.checkShelf` L2713 | Сгенерировано | [logic::Unit_checkShelf](../crates/remains-logic/src/generated/block_09.rs#L785) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.checkShelf` L2713 | Частично | [sim::move_y](../crates/remains-sim/src/lib.rs#L676) | One-way object tops in AIR order, including moving supports. |
| 1 | `fe.unit.Unit.checkTrig` L1499 | Сгенерировано | [logic::Unit_checkTrig](../crates/remains-logic/src/generated/block_09.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.collisionTile` L2568 | Сгенерировано | [logic::Unit_collisionTile](../crates/remains-logic/src/generated/block_09.rs#L621) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.collisionTile` L2568 | Частично | [sim::blocked](../crates/remains-sim/src/lib.rs#L297) | Solid geometry only, no interactive objects. |
| 1 | `fe.unit.Unit.control` L1867 | Сгенерировано | [logic::Unit_control](../crates/remains-logic/src/generated/block_09.rs#L424) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.dopTest` L4062 | Сгенерировано | [logic::Unit_dopTest](../crates/remains-logic/src/generated/block_09.rs#L1300) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.emergence` L1910 | Сгенерировано | [logic::Unit_emergence](../crates/remains-logic/src/generated/block_09.rs#L429) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.err` L1756 | Сгенерировано | [logic::Unit_err](../crates/remains-logic/src/generated/block_09.rs#L415) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.hack` L4298 | Сгенерировано | [logic::Unit_hack](../crates/remains-logic/src/generated/block_09.rs#L1401) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.incStat` L4507 | Сгенерировано | [logic::Unit_incStat](../crates/remains-logic/src/generated/block_09.rs#L1408) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.isMeet` L4522 | Сгенерировано | [logic::Unit_isMeet](../crates/remains-logic/src/generated/block_09.rs#L1440) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.isNoResBoss` L1743 | Сгенерировано | [logic::Unit_isNoResBoss](../crates/remains-logic/src/generated/block_09.rs#L362) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.isrnd` L4855 | Сгенерировано | [logic::Unit_isrnd](../crates/remains-logic/src/generated/block_09.rs#L1606) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.listen` L4532 | Сгенерировано | [logic::Unit_listen](../crates/remains-logic/src/generated/block_09.rs#L1490) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.otbros` L4242 | Сгенерировано | [logic::Unit_otbros](../crates/remains-logic/src/generated/block_09.rs#L1308) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.otryv` L2828 | Сгенерировано | [logic::Unit_otryv](../crates/remains-logic/src/generated/block_09.rs#L972) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.remEffect` L3401 | Сгенерировано | [logic::Unit_remEffect](../crates/remains-logic/src/generated/block_09.rs#L1144) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.run2` L2476 | Сгенерировано | [logic::Unit_run2](../crates/remains-logic/src/generated/block_09.rs#L441) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.setHeroVulners` L1674 | Сгенерировано | [logic::Unit_setHeroVulners](../crates/remains-logic/src/generated/block_09.rs#L275) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.setHpbarPos` L3021 | Сгенерировано | [logic::Unit_setHpbarPos](../crates/remains-logic/src/generated/block_09.rs#L1030) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.setLevel` L1598 | Сгенерировано | [logic::Unit_setLevel](../crates/remains-logic/src/generated/block_09.rs#L44) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.setPunchWeaponPos` L3296 | Сгенерировано | [logic::Unit_setPunchWeaponPos](../crates/remains-logic/src/generated/block_09.rs#L1106) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.setSkillParam` L3413 | Сгенерировано | [logic::Unit_setSkillParam](../crates/remains-logic/src/generated/block_09.rs#L1169) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.setVisPos` L2969 | Частично | [client::set_pose](../crates/remains-client/src/graphics.rs#L200) | Foot anchor and facing, without camera effects. |
| 1 | `fe.unit.Unit.setVisPos` L2969 | Сгенерировано | [logic::Unit_setVisPos](../crates/remains-logic/src/generated/block_09.rs#L1016) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.setWeaponPos` L3288 | Сгенерировано | [logic::Unit_setWeaponPos](../crates/remains-logic/src/generated/block_09.rs#L1079) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.sit` L2510 | Сгенерировано | [logic::Unit_sit](../crates/remains-logic/src/generated/block_09.rs#L580) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.sit` L2510 | Частично | [sim::control](../crates/remains-sim/src/lib.rs#L380) | Movement, dash and flight. Special abilities and equipment effects pending. |
| 1 | `fe.unit.Unit.sndFall` L2940 | Сгенерировано | [logic::Unit_sndFall](../crates/remains-logic/src/generated/block_09.rs#L1011) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitAIRobot.jump` L579 | Сгенерировано | [logic::UnitAIRobot_jump](../crates/remains-logic/src/generated/block_14.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitAlicorn.castNomater` L1098 | Сгенерировано | [logic::UnitAlicorn_castNomater](../crates/remains-logic/src/generated/block_13.rs#L100) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitAlicorn.dropTeleObj` L1195 | Сгенерировано | [logic::UnitAlicorn_dropTeleObj](../crates/remains-logic/src/generated/block_13.rs#L167) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitAlicorn.jump` L484 | Сгенерировано | [logic::UnitAlicorn_jump](../crates/remains-logic/src/generated/block_13.rs#L81) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitAlicorn.setWeaponPos` L237 | Сгенерировано | [logic::UnitAlicorn_setWeaponPos](../crates/remains-logic/src/generated/block_13.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitAlicorn.superSilaVse` L1134 | Сгенерировано | [logic::UnitAlicorn_superSilaVse](../crates/remains-logic/src/generated/block_13.rs#L108) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitAlicorn.upTeleObj` L1173 | Сгенерировано | [logic::UnitAlicorn_upTeleObj](../crates/remains-logic/src/generated/block_13.rs#L117) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitAnt.jump` L195 | Сгенерировано | [logic::UnitAnt_jump](../crates/remains-logic/src/generated/block_13.rs#L246) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitAnt.setVisPos` L98 | Сгенерировано | [logic::UnitAnt_setVisPos](../crates/remains-logic/src/generated/block_13.rs#L190) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBat.animate` L72 | Сгенерировано | [logic::UnitBat_animate](../crates/remains-logic/src/generated/block_13.rs#L312) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBloat.animate` L197 | Сгенерировано | [logic::UnitBloat_animate](../crates/remains-logic/src/generated/block_13.rs#L365) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBloatEmitter.setNull` L42 | Сгенерировано | [logic::UnitBloatEmitter_setNull](../crates/remains-logic/src/generated/block_13.rs#L377) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBloatEmitter.setVisPos` L36 | Сгенерировано | [logic::UnitBloatEmitter_setVisPos](../crates/remains-logic/src/generated/block_13.rs#L370) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossAlicorn.command` L743 | Сгенерировано | [logic::UnitBossAlicorn_command](../crates/remains-logic/src/generated/block_15.rs#L118) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossAlicorn.dropTeleObj` L646 | Сгенерировано | [logic::UnitBossAlicorn_dropTeleObj](../crates/remains-logic/src/generated/block_15.rs#L95) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossAlicorn.setVisPos` L276 | Сгенерировано | [logic::UnitBossAlicorn_setVisPos](../crates/remains-logic/src/generated/block_15.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossAlicorn.upTeleObj` L624 | Сгенерировано | [logic::UnitBossAlicorn_upTeleObj](../crates/remains-logic/src/generated/block_15.rs#L56) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossDron.castShit` L272 | Сгенерировано | [logic::UnitBossDron_castShit](../crates/remains-logic/src/generated/block_15.rs#L181) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossDron.command` L315 | Сгенерировано | [logic::UnitBossDron_command](../crates/remains-logic/src/generated/block_15.rs#L230) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossDron.setVisPos` L146 | Сгенерировано | [logic::UnitBossDron_setVisPos](../crates/remains-logic/src/generated/block_15.rs#L135) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossEncl.command` L315 | Сгенерировано | [logic::UnitBossEncl_command](../crates/remains-logic/src/generated/block_15.rs#L264) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossEncl.setWeaponPos` L166 | Сгенерировано | [logic::UnitBossEncl_setWeaponPos](../crates/remains-logic/src/generated/block_15.rs#L247) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossNecr.command` L754 | Сгенерировано | [logic::UnitBossNecr_command](../crates/remains-logic/src/generated/block_15.rs#L373) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossNecr.jump` L263 | Сгенерировано | [logic::UnitBossNecr_jump](../crates/remains-logic/src/generated/block_15.rs#L298) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossNecr.setVis` L729 | Сгенерировано | [logic::UnitBossNecr_setVis](../crates/remains-logic/src/generated/block_15.rs#L349) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossNecr.setWeaponPos` L214 | Сгенерировано | [logic::UnitBossNecr_setWeaponPos](../crates/remains-logic/src/generated/block_15.rs#L281) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossRaider.animate` L133 | Сгенерировано | [logic::UnitBossRaider_animate](../crates/remains-logic/src/generated/block_15.rs#L390) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossRaider.command` L573 | Сгенерировано | [logic::UnitBossRaider_command](../crates/remains-logic/src/generated/block_15.rs#L594) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossRaider.jump` L266 | Сгенерировано | [logic::UnitBossRaider_jump](../crates/remains-logic/src/generated/block_15.rs#L522) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossRaider.setWeaponPos` L193 | Сгенерировано | [logic::UnitBossRaider_setWeaponPos](../crates/remains-logic/src/generated/block_15.rs#L505) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossUltra.castShit` L451 | Сгенерировано | [logic::UnitBossUltra_castShit](../crates/remains-logic/src/generated/block_15.rs#L679) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossUltra.command` L503 | Сгенерировано | [logic::UnitBossUltra_command](../crates/remains-logic/src/generated/block_15.rs#L728) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossUltra.setVisPos` L222 | Сгенерировано | [logic::UnitBossUltra_setVisPos](../crates/remains-logic/src/generated/block_15.rs#L611) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossUltra.setWeaponPos` L240 | Сгенерировано | [logic::UnitBossUltra_setWeaponPos](../crates/remains-logic/src/generated/block_15.rs#L662) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitCaptive.animate` L99 | Сгенерировано | [logic::UnitCaptive_animate](../crates/remains-logic/src/generated/block_13.rs#L418) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitDamager.setCel` L382 | Сгенерировано | [logic::UnitDamager_setCel](../crates/remains-logic/src/generated/block_14.rs#L145) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitDamager.setLevel` L216 | Сгенерировано | [logic::UnitDamager_setLevel](../crates/remains-logic/src/generated/block_14.rs#L23) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitDamager.setVis` L279 | Сгенерировано | [logic::UnitDamager_setVis](../crates/remains-logic/src/generated/block_14.rs#L111) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitDestr.setLevel` L59 | Сгенерировано | [logic::UnitDestr_setLevel](../crates/remains-logic/src/generated/block_14.rs#L162) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitDron.animate` L152 | Сгенерировано | [logic::UnitDron_animate](../crates/remains-logic/src/generated/block_14.rs#L169) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitDron.setWeaponPos` L173 | Сгенерировано | [logic::UnitDron_setWeaponPos](../crates/remains-logic/src/generated/block_14.rs#L252) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitEqd.setWeaponPos` L116 | Сгенерировано | [logic::UnitEqd_setWeaponPos](../crates/remains-logic/src/generated/block_14.rs#L277) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitFish.animate` L68 | Сгенерировано | [logic::UnitFish_animate](../crates/remains-logic/src/generated/block_13.rs#L423) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitFish.jump` L126 | Сгенерировано | [logic::UnitFish_jump](../crates/remains-logic/src/generated/block_13.rs#L498) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitGutsy.jump` L113 | Сгенерировано | [logic::UnitGutsy_jump](../crates/remains-logic/src/generated/block_14.rs#L362) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitGutsy.setWeaponPos` L104 | Сгенерировано | [logic::UnitGutsy_setWeaponPos](../crates/remains-logic/src/generated/block_14.rs#L290) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitHellhound.jump` L86 | Сгенерировано | [logic::UnitHellhound_jump](../crates/remains-logic/src/generated/block_13.rs#L527) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitMWall.addVisual` L42 | Сгенерировано | [logic::UnitMWall_addVisual](../crates/remains-logic/src/generated/block_14.rs#L393) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitMWall.visDetails` L54 | Сгенерировано | [logic::UnitMWall_visDetails](../crates/remains-logic/src/generated/block_14.rs#L425) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitMerc.setVisPos` L77 | Сгенерировано | [logic::UnitMerc_setVisPos](../crates/remains-logic/src/generated/block_13.rs#L579) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitMonstrik.jump` L156 | Сгенерировано | [logic::UnitMonstrik_jump](../crates/remains-logic/src/generated/block_13.rs#L623) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitMsp.animate` L107 | Сгенерировано | [logic::UnitMsp_animate](../crates/remains-logic/src/generated/block_13.rs#L740) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitMsp.jump` L141 | Сгенерировано | [logic::UnitMsp_jump](../crates/remains-logic/src/generated/block_13.rs#L812) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitMsp.setLevel` L154 | Сгенерировано | [logic::UnitMsp_setLevel](../crates/remains-logic/src/generated/block_13.rs#L830) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitMsp.setVisPos` L75 | Сгенерировано | [logic::UnitMsp_setVisPos](../crates/remains-logic/src/generated/block_13.rs#L689) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitNPC.animate` L243 | Сгенерировано | [logic::UnitNPC_animate](../crates/remains-logic/src/generated/block_13.rs#L903) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitNPC.hide` L283 | Сгенерировано | [logic::UnitNPC_hide](../crates/remains-logic/src/generated/block_13.rs#L1002) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPet.setLevel` L199 | Сгенерировано | [logic::UnitPet_setLevel](../crates/remains-logic/src/generated/block_13.rs#L1019) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPet.setWeaponPos` L227 | Сгенерировано | [logic::UnitPet_setWeaponPos](../crates/remains-logic/src/generated/block_13.rs#L1156) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.castSpell` L1722 | Сгенерировано | [logic::UnitPlayer_castSpell](../crates/remains-logic/src/generated/block_10.rs#L345) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.clearAddictions` L3099 | Сгенерировано | [logic::UnitPlayer_clearAddictions](../crates/remains-logic/src/generated/block_10.rs#L449) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.controlOn` L2054 | Сгенерировано | [logic::UnitPlayer_controlOn](../crates/remains-logic/src/generated/block_10.rs#L393) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.endAllEffect` L3086 | Сгенерировано | [logic::UnitPlayer_endAllEffect](../crates/remains-logic/src/generated/block_10.rs#L432) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.getInvAmmo` L3718 | Сгенерировано | [logic::UnitPlayer_getInvAmmo](../crates/remains-logic/src/generated/block_10.rs#L690) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.getStayFrame` L4724 | Частично | [client::advance](../crates/remains-client/src/animation.rs#L43) | Locomotion and stance changes. No combat, aim or idle variants. |
| 1 | `fe.unit.UnitPlayer.getStayFrame` L4724 | Сгенерировано | [logic::UnitPlayer_getStayFrame](../crates/remains-logic/src/generated/block_10.rs#L958) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.observation` L3108 | Сгенерировано | [logic::UnitPlayer_observation](../crates/remains-logic/src/generated/block_10.rs#L467) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.otbrosTele` L1621 | Сгенерировано | [logic::UnitPlayer_otbrosTele](../crates/remains-logic/src/generated/block_10.rs#L316) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.raddamage` L3229 | Сгенерировано | [logic::UnitPlayer_raddamage](../crates/remains-logic/src/generated/block_10.rs#L622) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.refreshVis` L4943 | Сгенерировано | [logic::UnitPlayer_refreshVis](../crates/remains-logic/src/generated/block_10.rs#L1125) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.setFilters` L4095 | Сгенерировано | [logic::UnitPlayer_setFilters](../crates/remains-logic/src/generated/block_10.rs#L821) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.setPunchWeaponPos` L3868 | Сгенерировано | [logic::UnitPlayer_setPunchWeaponPos](../crates/remains-logic/src/generated/block_10.rs#L779) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.setSpeeds` L523 | Сгенерировано | [logic::UnitPlayer_setSpeeds](../crates/remains-logic/src/generated/block_10.rs#L256) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.setSpeeds` L523 | Частично | [sim::walk](../crates/remains-sim/src/pers.rs#L65) | Walking and running caps, before equipment effects. |
| 1 | `fe.unit.UnitPlayer.spellDisact` L1726 | Сгенерировано | [logic::UnitPlayer_spellDisact](../crates/remains-logic/src/generated/block_10.rs#L352) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.stopAnim` L4719 | Сгенерировано | [logic::UnitPlayer_stopAnim](../crates/remains-logic/src/generated/block_10.rs#L948) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.testFunction` L388 | Сгенерировано | [logic::UnitPlayer_testFunction](../crates/remains-logic/src/generated/block_10.rs#L239) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.throwForceRelat` L1890 | Сгенерировано | [logic::UnitPlayer_throwForceRelat](../crates/remains-logic/src/generated/block_10.rs#L358) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.unlurk` L3050 | Сгенерировано | [logic::UnitPlayer_unlurk](../crates/remains-logic/src/generated/block_10.rs#L415) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPon.weaponLevit` L63 | Сгенерировано | [logic::UnitPon_weaponLevit](../crates/remains-logic/src/generated/block_10.rs#L1170) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPonPon.animate` L127 | Сгенерировано | [logic::UnitPonPon_animate](../crates/remains-logic/src/generated/block_10.rs#L1211) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitProtect.jump` L130 | Сгенерировано | [logic::UnitProtect_jump](../crates/remains-logic/src/generated/block_14.rs#L443) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitProtect.setWeaponPos` L124 | Сгенерировано | [logic::UnitProtect_setWeaponPos](../crates/remains-logic/src/generated/block_14.rs#L430) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitRaider.jump` L575 | Сгенерировано | [logic::UnitRaider_jump](../crates/remains-logic/src/generated/block_13.rs#L1196) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitRobobrain.animate` L26 | Сгенерировано | [logic::UnitRobobrain_animate](../crates/remains-logic/src/generated/block_14.rs#L491) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitRobobrain.setWeaponPos` L51 | Сгенерировано | [logic::UnitRobobrain_setWeaponPos](../crates/remains-logic/src/generated/block_14.rs#L533) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitRoller.animate` L88 | Сгенерировано | [logic::UnitRoller_animate](../crates/remains-logic/src/generated/block_14.rs#L561) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitRoller.jump` L125 | Сгенерировано | [logic::UnitRoller_jump](../crates/remains-logic/src/generated/block_14.rs#L649) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitRoller.setVisPos` L73 | Сгенерировано | [logic::UnitRoller_setVisPos](../crates/remains-logic/src/generated/block_14.rs#L546) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitScythe.animate` L64 | Сгенерировано | [logic::UnitScythe_animate](../crates/remains-logic/src/generated/block_14.rs#L672) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitScythe.forces` L53 | Сгенерировано | [logic::UnitScythe_forces](../crates/remains-logic/src/generated/block_14.rs#L667) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitScythe.getNapr` L82 | Сгенерировано | [logic::UnitScythe_getNapr](../crates/remains-logic/src/generated/block_14.rs#L724) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitSentinel.animate` L72 | Сгенерировано | [logic::UnitSentinel_animate](../crates/remains-logic/src/generated/block_14.rs#L758) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitSentinel.jump` L103 | Сгенерировано | [logic::UnitSentinel_jump](../crates/remains-logic/src/generated/block_14.rs#L813) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitSentinel.setWeaponPos` L97 | Сгенерировано | [logic::UnitSentinel_setWeaponPos](../crates/remains-logic/src/generated/block_14.rs#L800) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitSlime.setVis` L124 | Сгенерировано | [logic::UnitSlime_setVis](../crates/remains-logic/src/generated/block_13.rs#L1319) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitSlime.setVisPos` L104 | Сгенерировано | [logic::UnitSlime_setVisPos](../crates/remains-logic/src/generated/block_13.rs#L1294) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitSpectre.animate` L74 | Сгенерировано | [logic::UnitSpectre_animate](../crates/remains-logic/src/generated/block_13.rs#L1347) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitSpectre.udarBullet` L60 | Сгенерировано | [logic::UnitSpectre_udarBullet](../crates/remains-logic/src/generated/block_13.rs#L1337) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitSpriteBot.animate` L82 | Сгенерировано | [logic::UnitSpriteBot_animate](../crates/remains-logic/src/generated/block_14.rs#L874) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitSpriteBot.setWeaponPos` L66 | Сгенерировано | [logic::UnitSpriteBot_setWeaponPos](../crates/remains-logic/src/generated/block_14.rs#L861) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitSpriteBot.zlo` L86 | Сгенерировано | [logic::UnitSpriteBot_zlo](../crates/remains-logic/src/generated/block_14.rs#L879) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderHead.command` L443 | Сгенерировано | [logic::UnitThunderHead_command](../crates/remains-logic/src/generated/block_15.rs#L891) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderHead.dieTurret` L219 | Сгенерировано | [logic::UnitThunderHead_dieTurret](../crates/remains-logic/src/generated/block_15.rs#L745) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderHead.dopTest` L273 | Сгенерировано | [logic::UnitThunderHead_dopTest](../crates/remains-logic/src/generated/block_15.rs#L849) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderHead.makeNoise` L439 | Сгенерировано | [logic::UnitThunderHead_makeNoise](../crates/remains-logic/src/generated/block_15.rs#L882) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderHead.run` L233 | Сгенерировано | [logic::UnitThunderHead_run](../crates/remains-logic/src/generated/block_15.rs#L765) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderHead.setLevel` L257 | Сгенерировано | [logic::UnitThunderHead_setLevel](../crates/remains-logic/src/generated/block_15.rs#L808) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderHead.setVisPos` L224 | Сгенерировано | [logic::UnitThunderHead_setVisPos](../crates/remains-logic/src/generated/block_15.rs#L756) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderHead.vzdrzhne` L489 | Сгенерировано | [logic::UnitThunderHead_vzdrzhne](../crates/remains-logic/src/generated/block_15.rs#L911) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderTurret.animate` L109 | Сгенерировано | [logic::UnitThunderTurret_animate](../crates/remains-logic/src/generated/block_15.rs#L1004) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderTurret.makeNoise` L134 | Сгенерировано | [logic::UnitThunderTurret_makeNoise](../crates/remains-logic/src/generated/block_15.rs#L1043) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderTurret.mega` L40 | Сгенерировано | [logic::UnitThunderTurret_mega](../crates/remains-logic/src/generated/block_15.rs#L947) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderTurret.setHpbarPos` L138 | Сгенерировано | [logic::UnitThunderTurret_setHpbarPos](../crates/remains-logic/src/generated/block_15.rs#L1052) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderTurret.setLevel` L90 | Сгенерировано | [logic::UnitThunderTurret_setLevel](../crates/remains-logic/src/generated/block_15.rs#L967) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderTurret.setVisPos` L123 | Сгенерировано | [logic::UnitThunderTurret_setVisPos](../crates/remains-logic/src/generated/block_15.rs#L1020) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTrain.control` L54 | Сгенерировано | [logic::UnitTrain_control](../crates/remains-logic/src/generated/block_15.rs#L1081) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTrain.die` L65 | Сгенерировано | [logic::UnitTrain_die](../crates/remains-logic/src/generated/block_15.rs#L1087) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTrain.setLevel` L78 | Сгенерировано | [logic::UnitTrain_setLevel](../crates/remains-logic/src/generated/block_15.rs#L1103) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTrain.visDetails` L70 | Сгенерировано | [logic::UnitTrain_visDetails](../crates/remains-logic/src/generated/block_15.rs#L1095) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTransmitter.setVisPos` L74 | Сгенерировано | [logic::UnitTransmitter_setVisPos](../crates/remains-logic/src/generated/block_14.rs#L897) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTrap.setVis` L53 | Сгенерировано | [logic::UnitTrap_setVis](../crates/remains-logic/src/generated/block_14.rs#L906) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTrigger.areaTest` L336 | Сгенерировано | [logic::UnitTrigger_areaTest](../crates/remains-logic/src/generated/block_14.rs#L1046) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTrigger.setArea` L312 | Сгенерировано | [logic::UnitTrigger_setArea](../crates/remains-logic/src/generated/block_14.rs#L993) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTrigger.setLevel` L153 | Сгенерировано | [logic::UnitTrigger_setLevel](../crates/remains-logic/src/generated/block_14.rs#L925) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTrigger.setVis` L300 | Сгенерировано | [logic::UnitTrigger_setVis](../crates/remains-logic/src/generated/block_14.rs#L975) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTurret.animate` L294 | Сгенерировано | [logic::UnitTurret_animate](../crates/remains-logic/src/generated/block_14.rs#L1237) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTurret.setLevel` L271 | Сгенерировано | [logic::UnitTurret_setLevel](../crates/remains-logic/src/generated/block_14.rs#L1101) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTurret.setVisPos` L288 | Сгенерировано | [logic::UnitTurret_setVisPos](../crates/remains-logic/src/generated/block_14.rs#L1230) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTurret.setWeaponPos` L422 | Сгенерировано | [logic::UnitTurret_setWeaponPos](../crates/remains-logic/src/generated/block_14.rs#L1370) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitVortex.animate` L95 | Сгенерировано | [logic::UnitVortex_animate](../crates/remains-logic/src/generated/block_14.rs#L1423) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitZombie.command` L357 | Сгенерировано | [logic::UnitZombie_command](../crates/remains-logic/src/generated/block_13.rs#L1404) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitZombie.jump` L388 | Сгенерировано | [logic::UnitZombie_jump](../crates/remains-logic/src/generated/block_13.rs#L1418) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitZombie.setWeaponPos` L175 | Сгенерировано | [logic::UnitZombie_setWeaponPos](../crates/remains-logic/src/generated/block_13.rs#L1379) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitZombie.superSilaVse` L1209 | Сгенерировано | [logic::UnitZombie_superSilaVse](../crates/remains-logic/src/generated/block_13.rs#L1492) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitZombie.zakop` L414 | Сгенерировано | [logic::UnitZombie_zakop](../crates/remains-logic/src/generated/block_13.rs#L1462) | Native control flow with dynamic properties. |
| 1 | `fe.unit.VirtualUnit.udarBox` L55 | Сгенерировано | [logic::VirtualUnit_udarBox](../crates/remains-logic/src/generated/block_09.rs#L1631) | Native control flow with dynamic properties. |
| 1 | `fe.unit.VirtualUnit.udarUnit` L50 | Сгенерировано | [logic::VirtualUnit_udarUnit](../crates/remains-logic/src/generated/block_09.rs#L1621) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Bullet.accuracy` L311 | Сгенерировано | [logic::Bullet_accuracy](../crates/remains-logic/src/generated/block_12.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Bullet.udar` L392 | Сгенерировано | [logic::Bullet_udar](../crates/remains-logic/src/generated/block_12.rs#L50) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.SmartBullet.setCel` L26 | Сгенерировано | [logic::SmartBullet_setCel](../crates/remains-logic/src/generated/block_12.rs#L86) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WClub.animate` L729 | Сгенерировано | [logic::WClub_animate](../crates/remains-logic/src/generated/block_12.rs#L157) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WClub.resultDamage` L652 | Сгенерировано | [logic::WClub_resultDamage](../crates/remains-logic/src/generated/block_12.rs#L97) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WClub.resultRapid` L657 | Сгенерировано | [logic::WClub_resultRapid](../crates/remains-logic/src/generated/block_12.rs#L130) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WKick.animate` L120 | Сгенерировано | [logic::WKick_animate](../crates/remains-logic/src/generated/block_12.rs#L319) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WKick.attack` L111 | Сгенерировано | [logic::WKick_attack](../crates/remains-logic/src/generated/block_12.rs#L308) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WMagic.animate` L124 | Сгенерировано | [logic::WMagic_animate](../crates/remains-logic/src/generated/block_12.rs#L366) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WMagic.resultDamage` L100 | Сгенерировано | [logic::WMagic_resultDamage](../crates/remains-logic/src/generated/block_12.rs#L324) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WMagic.resultPrec` L105 | Сгенерировано | [logic::WMagic_resultPrec](../crates/remains-logic/src/generated/block_12.rs#L345) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WPaint.animate` L104 | Сгенерировано | [logic::WPaint_animate](../crates/remains-logic/src/generated/block_12.rs#L387) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WPunch.animate` L77 | Сгенерировано | [logic::WPunch_animate](../crates/remains-logic/src/generated/block_12.rs#L412) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WPunch.attack` L68 | Сгенерировано | [logic::WPunch_attack](../crates/remains-logic/src/generated/block_12.rs#L401) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WThrow.detonator` L297 | Сгенерировано | [logic::WThrow_detonator](../crates/remains-logic/src/generated/block_12.rs#L520) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WThrow.getAmmo` L268 | Сгенерировано | [logic::WThrow_getAmmo](../crates/remains-logic/src/generated/block_12.rs#L491) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WThrow.getRot` L122 | Сгенерировано | [logic::WThrow_getRot](../crates/remains-logic/src/generated/block_12.rs#L463) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WThrow.getVel` L117 | Сгенерировано | [logic::WThrow_getVel](../crates/remains-logic/src/generated/block_12.rs#L417) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WThrow.reloadWeapon` L264 | Сгенерировано | [logic::WThrow_reloadWeapon](../crates/remains-logic/src/generated/block_12.rs#L486) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.addVisual2` L944 | Сгенерировано | [logic::Weapon_addVisual2](../crates/remains-logic/src/generated/block_11.rs#L468) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.animate` L1966 | Сгенерировано | [logic::Weapon_animate](../crates/remains-logic/src/generated/block_11.rs#L1034) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.attackPos` L1389 | Сгенерировано | [logic::Weapon_attackPos](../crates/remains-logic/src/generated/block_11.rs#L490) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.avail` L1859 | Сгенерировано | [logic::Weapon_avail](../crates/remains-logic/src/generated/block_11.rs#L899) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.crash` L1890 | Сгенерировано | [logic::Weapon_crash](../crates/remains-logic/src/generated/block_11.rs#L1021) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.detonator` L1961 | Сгенерировано | [logic::Weapon_detonator](../crates/remains-logic/src/generated/block_11.rs#L1028) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.err` L396 | Сгенерировано | [logic::Weapon_err](../crates/remains-logic/src/generated/block_11.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.getAmmoParam` L863 | Сгенерировано | [logic::Weapon_getAmmoParam](../crates/remains-logic/src/generated/block_11.rs#L416) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.getBulXY` L1394 | Сгенерировано | [logic::Weapon_getBulXY](../crates/remains-logic/src/generated/block_11.rs#L506) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.getCharParam` L777 | Сгенерировано | [logic::Weapon_getCharParam](../crates/remains-logic/src/generated/block_11.rs#L291) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.getDopParam` L681 | Сгенерировано | [logic::Weapon_getDopParam](../crates/remains-logic/src/generated/block_11.rs#L136) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.getPhisParam` L709 | Сгенерировано | [logic::Weapon_getPhisParam](../crates/remains-logic/src/generated/block_11.rs#L177) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.getSndParam` L641 | Сгенерировано | [logic::Weapon_getSndParam](../crates/remains-logic/src/generated/block_11.rs#L82) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.getVisParam` L593 | Сгенерировано | [logic::Weapon_getVisParam](../crates/remains-logic/src/generated/block_11.rs#L26) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.repair` L1881 | Сгенерировано | [logic::Weapon_repair](../crates/remains-logic/src/generated/block_11.rs#L1005) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.resultDamage` L1626 | Сгенерировано | [logic::Weapon_resultDamage](../crates/remains-logic/src/generated/block_11.rs#L589) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.resultPrec` L1631 | Сгенерировано | [logic::Weapon_resultPrec](../crates/remains-logic/src/generated/block_11.rs#L622) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.resultRapid` L1636 | Сгенерировано | [logic::Weapon_resultRapid](../crates/remains-logic/src/generated/block_11.rs#L655) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.setBullet` L1666 | Сгенерировано | [logic::Weapon_setBullet](../crates/remains-logic/src/generated/block_11.rs#L665) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.status` L1826 | Сгенерировано | [logic::Weapon_status](../crates/remains-logic/src/generated/block_11.rs#L822) | Native control flow with dynamic properties. |
| 2 | `fe.graph.BackObj.BackObj` L41 | Частично | [import::decoration](../crates/remains-import/src/materials.rs#L147) | XML positions, layer, scale, opacity and fixed frame. No randomized mirroring or light switches. |
| 2 | `fe.graph.Grafon.drawBackWall` L714 | Частично | [import::backdrop](../crates/remains-import/src/textures.rs#L251) | Repeat the room wall or default concrete, excluding sky and cutout variants. |
| 2 | `fe.graph.Grafon.drawWater` L933 | Частично | [import::water](../crates/remains-import/src/player/scenery.rs#L281) | Surface and submerged frames for each room type. Destruction updates pending. |
| 2 | `fe.inter.Appear.colorToTransform` L290 | Частично | [import::palette](../crates/remains-import/src/player/mod.rs#L102) | Default RGB multipliers without the appearance editor. |
| 2 | `fe.loc.Tile.dec` L204 | Частично | [import::decode](../crates/remains-import/src/materials.rs#L195) | Tile codes and mirror variants. |
| 2 | `fe.unit.Unit.checkStairs` L2585 | Частично | [sim::climb](../crates/remains-sim/src/terrain.rs#L89) | Ladder alignment, ascent, descent and release. |
| 2 | `fe.unit.Unit.collisionAll` L2541 | Частично | [sim::blocked](../crates/remains-sim/src/lib.rs#L297) | Solid geometry only, no interactive objects. |
| 2 | `fe.unit.Unit.forces` L1915 | Частично | [sim::forces](../crates/remains-sim/src/lib.rs#L305) | Gravity, flight drag and water. Perks pending. |
| 2 | `fe.unit.UnitPlayer.forces` L710 | Частично | [sim::forces](../crates/remains-sim/src/lib.rs#L305) | Gravity, flight drag and water. Perks pending. |
| 2 | `fe.unit.UnitPlayer.otherVisual` L4780 | Частично | [import::scene](../crates/remains-import/src/player/mod.rs#L203) | Colored layers and PipBuck attachment. Equipment pending. |
| 2 | `fe.unit.UnitPlayer.sit` L2069 | Частично | [sim::control](../crates/remains-sim/src/lib.rs#L380) | Movement, dash and flight. Special abilities and equipment effects pending. |
| 2 | `fe.unit.UnitPon.setWeaponPos` L22 | Частично | [sim::weapon_anchor](../crates/remains-sim/src/pony.rs#L40) | Body and telekinetic anchors. No equipment rendering. |
| 2 | `fe.unit.UnitPon.sndStep` L82 | Частично | [sim::step](../crates/remains-sim/src/pony.rs#L15) | Deterministic gait cues, before material and random variant selection. |
| 3 | `fe.inter.Appear.setTransforms` L229 | Частично | [import::palette](../crates/remains-import/src/player/mod.rs#L102) | Default RGB multipliers without the appearance editor. |
| 3 | `fe.loc.Location.buildLoc` L349 | Частично | [import::visit_rooms](../crates/remains-import/src/lib.rs#L132) | Room coordinates, tiles, backdrops, water and decoration placement. |
| 3 | `fe.unit.Unit.unsit` L2532 | Частично | [sim::control](../crates/remains-sim/src/lib.rs#L380) | Movement, dash and flight. Special abilities and equipment effects pending. |
| 4 | `fe.unit.Unit.outLoc` L1882 | Частично | [sim::tick_land](../crates/remains-sim/src/travel.rs#L79) | Open XY exits only. Doors and scripted restrictions pending. |
| 5 | `fe.inter.Camera.setZoom` L104 | Частично | [client::cycle](../crates/remains-client/src/camera.rs#L28) | Native view, cover and fit using the logical stage. No menu persistence. |
| 6 | `fe.graph.Grafon.drawLoc` L357 | Частично | [import::lights](../crates/remains-import/src/player/scenery.rs#L229) | Static light overlays from the corresponding back_*_l clips. No dynamic occlusion. |
| 6 | `fe.graph.Grafon.drawLoc` L357 | Частично | [import::compose](../crates/remains-import/src/textures.rs#L289) | Material fills, back objects, layered stair and ladder clips. Border masks pending. |
| 6 | `fe.inter.Camera.calc` L162 | Частично | [client::tick](../crates/remains-client/src/camera.rs#L18) | Player tracking, small upward motion damping and vertical offset. Aim and shake pending. |
| 6 | `fe.inter.Camera.setLoc` L70 | Частично | [client::enter](../crates/remains-client/src/camera.rs#L12) | Recenter at spawn and room transitions. The opening land uses fixed dimensions. |
| 6 | `fe.loc.Box.checkWater` L1144 | Частично | [sim::tick](../crates/remains-sim/src/objects.rs#L43) | Physical motion, excluding levitation, damage and effects. |
| 6 | `fe.loc.Box.run` L969 | Частично | [sim::run](../crates/remains-sim/src/objects.rs#L75) | Solid cells, one-way tops and resting boxes. |
| 7 | `fe.unit.Pers.invMassParam` L2077 | Частично | [sim::burden](../crates/remains-sim/src/pers.rs#L29) | Movement thresholds outside base and training rooms. |
| 7 | `fe.unit.UnitPlayer.animate` L4148 | Частично | [client::advance](../crates/remains-client/src/animation.rs#L43) | Locomotion and stance changes. No combat, aim or idle variants. |
| 10 | `fe.unit.Unit.checkWater` L2627 | Частично | [sim::check_water](../crates/remains-sim/src/terrain.rs#L17) | Two immersion probes. Oxygen and hazards pending. |
| 15 | `fe.loc.Land.gotoLoc` L1303 | Частично | [sim::tick_land](../crates/remains-sim/src/travel.rs#L79) | Open XY exits only. Doors and scripted restrictions pending. |
| 15 | `fe.unit.Unit.run` L2029 | Частично | [sim::run](../crates/remains-sim/src/lib.rs#L550) | Substeps and axis resolution for the player. |
| 15 | `fe.unit.Unit.step` L1761 | Частично | [sim::tick](../crates/remains-sim/src/lib.rs#L200) | Fixed player tick only, no entity scheduling or effects. |
| 15 | `fe.unit.UnitPlayer.outLoc` L540 | Частично | [sim::tick_land](../crates/remains-sim/src/travel.rs#L79) | Open XY exits only. Doors and scripted restrictions pending. |
| 17 | `fe.unit.UnitPlayer.UnitPlayer` L329 | Частично | [import::load](../crates/remains-import/src/player/mod.rs#L275) | Base visual only, loaded from the local SWF. |
| 18 | `fe.loc.Box.Box` L118 | Частично | [import::definition](../crates/remains-import/src/objects.rs#L33) | Physical definitions. Container contents and scripts pending. |
| 18 | `fe.loc.Box.step` L534 | Частично | [sim::tick](../crates/remains-sim/src/objects.rs#L43) | Physical motion, excluding levitation, damage and effects. |
| 18 | `fe.unit.UnitPlayer.control` L2078 | Частично | [sim::control](../crates/remains-sim/src/lib.rs#L380) | Movement, dash and flight. Special abilities and equipment effects pending. |
| 18 | `fe.unit.UnitPlayer.control` L2078 | Частично | [sim::climb](../crates/remains-sim/src/terrain.rs#L89) | Ladder alignment, ascent, descent and release. |
| 19 | `fe.loc.Location.createObj` L1980 | Частично | [import::placement](../crates/remains-import/src/objects.rs#L75) | Fixed XML placements of Box objects. |
| 19 | `fe.loc.Location.preStep` L2203 | Частично | [sim::spawn](../crates/remains-sim/src/objects.rs#L190) | Settle the room before the first visible frame. |
| 19 | `fe.loc.Location.step` L3347 | Частично | [sim::step_objects](../crates/remains-sim/src/lib.rs#L227) | Resolve the player's weight before stepping boxes. |
| 19 | `fe.unit.UnitPlayer.actions` L891 | Частично | [sim::actions](../crates/remains-sim/src/lib.rs#L343) | Dash cooldown and movement stamina. |
| 22 | `fe.loc.Land.buildSpecifLand` L684 | Частично | [import::placed_rooms](../crates/remains-import/src/lib.rs#L141) | Fixed opening rooms. No procedural generation. |
| 26 | `fe.World.step` L1227 | Частично | [sim::tick](../crates/remains-sim/src/lib.rs#L200) | Fixed player tick only, no entity scheduling or effects. |

## В плане

- Уровень 2 · `fe.loc.Location.setDoor` L800 — Размещение дверей
- Уровень 3 · `fe.unit.UnitPlayer.setWeaponPos` L3516 — Точка крепления оружия
- Уровень 4 · `fe.unit.Unit.getXmlParam` L964 — Параметры тела и скорости из данных персонажа
- Уровень 9 · `fe.unit.UnitPlayer.changeArmor` L3748 — Выбор слоёв экипировки
- Уровень 22 · `fe.loc.Location.setObjects` L1012 — Объекты и триггеры комнаты

## Обновление

Над функцией Rust поставьте строку вида `// @as3 partial fe.unit.Unit.run | Player motion only.` Имена методов разделяются пробелами. Допустимы `partial`, `ported`, `verified`. Статус `generated` выставляет генератор уровня 1. Для `verified` укажите проверку в комментарии. Перенесённые задачи удалите из NEXT в генераторе.

После `cargo fmt` запустите `python tools/porting_map.py`. Опция `--check` проверяет актуальность без записи. Требуются Python 3.9+ и [локальная выгрузка FFDec](extraction.md). Для сборки клиента они не нужны.

## Указатель классов

В скобках указано число методов с реализацией в Rust и общее число методов. Раскройте класс для поиска оставшихся методов.

<details><summary>fe.AllData (1/1)</summary>

- **Перенесено** — `AllData`

</details>

<details><summary>fe.GameData (1/1)</summary>

- **Перенесено** — `GameData`

</details>

<details><summary>fe.MainMenu (14/42)</summary>

- **Сгенерировано** — `mainMenuOn`, `funOver`, `funOut`, `setLangButtons`, `setMainButton`, `setScrollInfo`, `mainLoadOff`, `selectHandler`, `mainNewOff`, `updNewMode`, `infoMode`, `showButtons`, `funAboutOk`, `log`
- **Без отметки** — `MainMenu`, `mainMenuOff`, `funNewGame`, `funLoadGame`, `funContGame`, `setMainLang`, `setMenuSize`, `resizeDisplay`, `mainLoadOn`, `funLoadCancel`, `funLoadSlot`, `funOverSlot`, `funLoadFile`, `completeHandler`, `mainNewOn`, `funAdv`, `funAdvR`, `funNewCancel`, `funNewOk`, `funNewVid`, `funVidOk`, `funNewDif`, `infoOpt`, `funOpt`, `funLang`, `funAbout`, `step`, `mainStep`

</details>

<details><summary>fe.Obj (19/22)</summary>

- **Перенесено** — `Obj`, `setArmor`, `setMorda`, `setColor`, `setVisible`, `setEye`, `setHair`, `setVisState`, `die`, `checkStay`, `getRasst2`, `save`, `command`, `norma`, `bindMove`, `copy`, `udarBullet`, `areaTest`, `locout`
- **Без отметки** — `remVisual`, `ggModum`, `err`

</details>

<details><summary>fe.Pt (5/6)</summary>

- **Перенесено** — `Pt`, `addVisual`, `remVisual`, `setNull`, `step`
- **Без отметки** — `err`

</details>

<details><summary>fe.Res (13/18)</summary>

- **Сгенерировано** — `istxt`, `advText`, `repText`, `namesArr`, `lpName`, `getDate`, `numb`, `formatText`, `gameTime`, `rainbow`, `getVis`, `getClass`
- **Перенесено** — `Res`
- **Без отметки** — `txt`, `guiText`, `pipText`, `messText`, `addKeys`

</details>

<details><summary>fe.Snd (13/18)</summary>

- **Сгенерировано** — `save`, `pan`, `initSnd`, `loadMusic`, `onIOError`, `musicLoaded`, `resLoaded`, `playMusic`, `stopMusic`, `ps`, `pshum`, `resetShum`
- **Перенесено** — `Snd`
- **Без отметки** — `load`, `mmLoaded`, `combatMusic`, `updateMusicVol`, `step`

</details>

<details><summary>fe.TextLoader (2/4)</summary>

- **Перенесено** — `TextLoader`, `funProgress`
- **Без отметки** — `onCompleteLoadText`, `onErrorLoadText`

</details>

<details><summary>fe.World (14/40)</summary>

- **Сгенерировано** — `initLangs`, `textsLoadOk`, `roomsLoadOk`, `consolOnOff`, `cur`, `quake`, `possiblyOut`, `time___metr`, `gc`, `getLoadScreen`, `waitLoadClick`, `offLoadScreen`, `getSave`
- **Частично** — `step`
- **Без отметки** — `World`, `onCompleteLoadLang`, `onErrorLoadLang`, `defuxLang`, `init2`, `onDeactivate`, `resizeScreen`, `newGame`, `newGame1`, `newGame2`, `loadGame`, `ativateLand`, `ativateLoc`, `redrawLoc`, `exitLand`, `exitStep`, `ggDieStep`, `showError`, `setLoadScreen`, `showScene`, `unshowScene`, `endgame`, `saveToObj`, `saveGame`, `saveConfig`, `weaponWrite`

</details>

<details><summary>fe.graph.BackObj (2/2)</summary>

- **Сгенерировано** — `onoff`
- **Частично** — `BackObj`

</details>

<details><summary>fe.graph.Displ (2/2)</summary>

- **Сгенерировано** — `anim`
- **Перенесено** — `Displ`

</details>

<details><summary>fe.graph.Emitter (0/4)</summary>

- **Без отметки** — `Emitter`, `init`, `emit`, `cast`

</details>

<details><summary>fe.graph.GrLoader (1/3)</summary>

- **Перенесено** — `GrLoader`
- **Без отметки** — `funLoaded`, `funProgress`

</details>

<details><summary>fe.graph.Grafon (16/25)</summary>

- **Сгенерировано** — `allProgress`, `createCursor`, `getObj`, `setFonSize`, `warShadow`, `setLight`, `setMCT`, `drawSats`, `onSats`, `decal`, `gwall`, `paint`, `specEffect`
- **Частично** — `drawLoc`, `drawBackWall`, `drawWater`
- **Без отметки** — `Grafon`, `checkLoaded`, `createCursors`, `drawFon`, `drawAllObjs`, `drawKusok`, `getSpriteList`, `tileDie`, `dyrka`

</details>

<details><summary>fe.graph.Material (0/1)</summary>

- **Без отметки** — `Material`

</details>

<details><summary>fe.graph.Part (3/6)</summary>

- **Сгенерировано** — `Part`, `blit`, `initVis`
- **Без отметки** — `setNull`, `initBlit`, `step`

</details>

<details><summary>fe.inter.Appear (8/22)</summary>

- **Сгенерировано** — `funcOn`, `funcOff`, `setColors`, `setRGB`, `changeHair1`, `chBut`
- **Частично** — `setTransforms`, `colorToTransform`
- **Без отметки** — `Appear`, `setLang`, `attach`, `detach`, `buttonOk`, `buttonCancel`, `buttonDef`, `save`, `saveOst`, `load`, `chColor`, `changeHandler`, `openHandler`, `setColor`

</details>

<details><summary>fe.inter.Camera (5/5)</summary>

- **Частично** — `setLoc`, `setZoom`, `calc`
- **Перенесено** — `Camera`, `setKoord`

</details>

<details><summary>fe.inter.Consol (2/6)</summary>

- **Сгенерировано** — `off`
- **Перенесено** — `Consol`
- **Без отметки** — `onKeyboardDownEvent`, `onButEnter`, `onButClose`, `analis`

</details>

<details><summary>fe.inter.Ctr (17/24)</summary>

- **Сгенерировано** — `clearAll`, `setKeyboard`, `step`, `updateKeys`, `gotoDef`, `save`, `checkKey`, `retKey`, `permissKey`, `requestKey`, `requestOk`, `onMouseMove1`, `onMouseUp1`, `onRightMouse`, `onRightMouseUp1`, `onMiddleMouseUp1`, `onKeyboardUpEvent`
- **Без отметки** — `Ctr`, `load`, `onMouseDown1`, `onRightMouseDown1`, `onMiddleMouseDown1`, `onMouseWheel1`, `onKeyboardDownEvent`

</details>

<details><summary>fe.inter.GUI (15/44)</summary>

- **Сгенерировано** — `resizeScreen`, `setStatus`, `hpBarOnOff`, `allOff`, `setHolder`, `setOd`, `setHp`, `setXp`, `setOtstup`, `setEffects`, `diflock`, `remStr`, `hpBarBoss`, `scrollClick`, `setSats`
- **Без отметки** — `GUI`, `showSelector`, `setFavs`, `setSelector`, `unshowSelector`, `allOn`, `setWeapon`, `setItems`, `setVisibility`, `setMana`, `setPet`, `offCelObj`, `setTopText`, `setCelObj`, `dif`, `setAll`, `showPortCel`, `infoText`, `infoEffText`, `bulb`, `floatText`, `messText`, `informText`, `dialog`, `showHelp`, `dialText`, `impMess`, `critHP`, `step`

</details>

<details><summary>fe.inter.PipBuck (10/24)</summary>

- **Сгенерировано** — `setButtons`, `resizeScreen`, `assignKey`, `helpShow`, `helpUnshow`, `massShow`, `massUnshow`, `ritem3`, `med`, `setArmor`
- **Без отметки** — `PipBuck`, `updateLang`, `toNormalMode`, `pageClick`, `pipClose`, `snd`, `onoff`, `supply`, `setPage`, `allItems`, `setRPanel`, `ritem1`, `ritem2`, `step`

</details>

<details><summary>fe.inter.PipPage (19/37)</summary>

- **Сгенерировано** — `setStyle`, `yel`, `red`, `pink`, `mass`, `blue`, `addVar`, `setButtons`, `setSubPages`, `setSigns`, `setStatItem`, `statInfo`, `itemClick`, `itemRightClick`, `checkQuest`, `selCat`, `checkCat`, `scroll`, `step`
- **Без отметки** — `PipPage`, `effStr`, `infoStr`, `updateLang`, `page2Click`, `setStatus`, `setStatItems`, `setIco`, `infoItem`, `craftInfo`, `infoQuest`, `factor`, `setTopText`, `initCats`, `setCats`, `selCatEvent`, `statScroll`, `onMouseWheel1`

</details>

<details><summary>fe.inter.PipPageApp (0/4)</summary>

- **Без отметки** — `PipPageApp`, `funVidOk`, `funVidCancel`, `setSubPages`

</details>

<details><summary>fe.inter.PipPageInfo (7/19)</summary>

- **Сгенерировано** — `isKol`, `getParam`, `onMouseDown`, `funCenter`, `setMapSize`, `funWMapClick`, `funWMapOver`
- **Без отметки** — `PipPageInfo`, `setSubPages`, `setStatItem`, `statInfo`, `infoUnit`, `vulner`, `itemClick`, `transOk`, `onMouseUp`, `funZoomP`, `funZoomM`, `scroll`

</details>

<details><summary>fe.inter.PipPageInv (1/11)</summary>

- **Сгенерировано** — `step`
- **Без отметки** — `PipPageInv`, `setSubPages`, `showBottext`, `setStatItem`, `statInfo`, `itemClick`, `itemRightClick`, `assignKey`, `showH`, `buttonOk`

</details>

<details><summary>fe.inter.PipPageMed (1/7)</summary>

- **Сгенерировано** — `setStatItem`
- **Без отметки** — `PipPageMed`, `setSubPages`, `statInfo`, `page2Click`, `showBottext`, `itemClick`

</details>

<details><summary>fe.inter.PipPageOpt (2/18)</summary>

- **Сгенерировано** — `setVisKey`, `selectHandler`
- **Без отметки** — `PipPageOpt`, `saveObj`, `showSaveInfo`, `setSubPages`, `setStatItem`, `showSetKey`, `unshowSetKey`, `setStatus`, `updateLang`, `optScroll`, `optCheck`, `itemClick`, `transOk`, `completeHandler`, `gotoDef`, `statInfo`

</details>

<details><summary>fe.inter.PipPageStat (1/12)</summary>

- **Сгенерировано** — `unselSkill`
- **Без отметки** — `PipPageStat`, `setSubPages`, `setSigns`, `setStatItem`, `statInfo`, `selSkill`, `showBottext`, `itemClick`, `itemRightClick`, `transOk`, `gotoDef`

</details>

<details><summary>fe.inter.PipPageVault (2/13)</summary>

- **Сгенерировано** — `nsClick`, `checkAmmo`
- **Без отметки** — `PipPageVault`, `setSubPages`, `showBottext`, `setStatItem`, `statInfo`, `chKol`, `nsCh`, `itemClick`, `itemRightClick`, `sbrosHlam`, `transOk`

</details>

<details><summary>fe.inter.PipPageVend (2/17)</summary>

- **Сгенерировано** — `unselBuy`, `nsClick`
- **Без отметки** — `PipPageVend`, `setSubPages`, `setSigns`, `page2Click`, `showBottext`, `setStatItem`, `statInfo`, `selBuy`, `nsCh`, `itemClick`, `itemRightClick`, `transOk`, `trade`, `sell`, `sellAll`

</details>

<details><summary>fe.inter.PipPageWork (1/8)</summary>

- **Сгенерировано** — `setStatItem`
- **Без отметки** — `PipPageWork`, `setSubPages`, `statInfo`, `showBottext`, `checkScheme`, `minusCraftComp`, `itemClick`

</details>

<details><summary>fe.inter.Sats (6/17)</summary>

- **Сгенерировано** — `getReady`, `drawUnit`, `mOver`, `mOut`, `offUnits`
- **Перенесено** — `Sats`
- **Без отметки** — `onoff`, `step`, `step2`, `clearAll`, `setCel`, `unsetCel`, `act`, `getPrec`, `getUnits`, `mMove`, `trass`

</details>

<details><summary>fe.inter.SatsCel (1/3)</summary>

- **Сгенерировано** — `run`
- **Без отметки** — `SatsCel`, `remove`

</details>

<details><summary>fe.inter.Stand (4/16)</summary>

- **Сгенерировано** — `showWeapon`, `setButtons`, `itemOut`, `resizeScreen`
- **Без отметки** — `Stand`, `standClose`, `standBut`, `createWeaponLists`, `createArtList`, `createArmorList`, `showMass`, `showWeaponList`, `itemClick`, `itemOver`, `itemOver2`, `onoff`

</details>

<details><summary>fe.loc.Area (2/8)</summary>

- **Перенесено** — `save`, `setSize`
- **Без отметки** — `Area`, `command`, `step`, `setLift`, `damTiles`, `teleport`

</details>

<details><summary>fe.loc.Bonus (2/5)</summary>

- **Перенесено** — `setSize`, `save`
- **Без отметки** — `Bonus`, `step`, `take`

</details>

<details><summary>fe.loc.Box (12/29)</summary>

- **Сгенерировано** — `addVisual`, `remVisual`, `attDoor`, `attMoln`, `forces`, `checkShelf`, `runVis`, `collisionTile`
- **Частично** — `Box`, `step`, `run`, `checkWater`
- **Без отметки** — `save`, `command`, `setNull`, `setVisState`, `initDoor`, `setDoor`, `udarBullet`, `damage`, `die`, `attDrop`, `checkStay`, `collisionAll`, `bindUnit`, `bindMove`, `sound`, `initFun`, `funGenerator`

</details>

<details><summary>fe.loc.CheckPoint (1/10)</summary>

- **Сгенерировано** — `addVisual`
- **Без отметки** — `CheckPoint`, `remVisual`, `save`, `command`, `activate`, `teleport`, `areaActivate`, `deactivate`, `step`

</details>

<details><summary>fe.loc.Form (2/2)</summary>

- **Перенесено** — `setForms`
- **Сверено** — `Form`

</details>

<details><summary>fe.loc.Game (9/25)</summary>

- **Перенесено** — `Game`, `Encounter`, `beginGame`, `upLandLevel`, `checkTravel`, `addNote`, `setTrigger`, `getLimit`, `addLimit`
- **Без отметки** — `save`, `init`, `changeDif`, `enterToCurLand`, `gotoLand`, `beginMission`, `gotoNextLevel`, `refillVendors`, `addQuest`, `showQuest`, `closeQuest`, `checkQuests`, `incQuests`, `runScript`, `getScript`, `gameTime`

</details>

<details><summary>fe.loc.Land (7/26)</summary>

- **Частично** — `buildSpecifLand`, `gotoLoc`
- **Перенесено** — `prepareRooms`, `createMap`, `saveObjs`, `drawMap`, `getAll`
- **Без отметки** — `Land`, `buildRandomLand`, `buildProbs`, `buildProb`, `newRandomProb`, `newTipLoc`, `newRandomLoc`, `newLoc`, `setLocDif`, `enterLand`, `setGGToSpawnPoint`, `ativateLoc`, `gotoXY`, `gotoProb`, `gotoCheckPoint`, `refill`, `artBabah`, `artStep`, `step`

</details>

<details><summary>fe.loc.LandAct (4/4)</summary>

- **Перенесено** — `calcProbs`, `save`, `load`
- **Сверено** — `LandAct`

</details>

<details><summary>fe.loc.LandLoader (1/3)</summary>

- **Перенесено** — `ioErrorHandler`
- **Без отметки** — `LandLoader`, `onCompleteLoadRooms`

</details>

<details><summary>fe.loc.Location (31/74)</summary>

- **Сгенерировано** — `addPlayer`, `addSignPost`, `addEnSpawn`, `setNoObj`, `mainFrame`, `setKolEn`, `randomUnit`, `randomCid`, `resetUnits`, `isAct`, `getTile`, `getAbsTile`, `collisionUnit`, `insKontur`, `uslKontur`, `uslPontur`, `uslBontur`, `testTile`, `drawMapObj`, `budilo`, `electroCheck`, `robocellActivate`, `lighting2`, `showSign`, `newGrenade`, `remGrenade`
- **Частично** — `buildLoc`, `createObj`, `preStep`, `step`
- **Перенесено** — `colorFilter`
- **В плане** — `setDoor`, `setObjects`
- **Без отметки** — `Location`, `setRandomUnits`, `putRandomLoot`, `createUnit`, `createPhoenix`, `createTransmitter`, `createSur`, `createHidden`, `createClouds`, `createCheck`, `createExit`, `createDoorProb`, `createXpBonuses`, `reactivate`, `out`, `addObj`, `remObj`, `isLine`, `tileKontur`, `hitTile`, `dieTile`, `rebuild`, `recalcWater`, `drawMap`, `allAct`, `signal`, `allon`, `alloff`, `enemySpawn`, `waveSpawn`, `earthQuake`, `createHealBonus`, `gwalls`, `lightAll`, `lighting`, `takeXP`, `stepInvis`, `getAll`, `openAllPrize`, `getDist`, `saveObjs`

</details>

<details><summary>fe.loc.Loot (2/10)</summary>

- **Сгенерировано** — `shine`, `checkShelf`
- **Без отметки** — `Loot`, `addVisual`, `toTake`, `take`, `step`, `run`, `checkStay`, `checkWater`

</details>

<details><summary>fe.loc.Probation (2/16)</summary>

- **Сгенерировано** — `checkAllCon`, `resetWave`
- **Без отметки** — `Probation`, `prepare`, `check`, `closeProb`, `over`, `out`, `showHelp`, `activateProb`, `defaultProb`, `doorsOnOff`, `beginWave`, `createWave`, `checkWave`, `step`

</details>

<details><summary>fe.loc.Quest (5/12)</summary>

- **Перенесено** — `save`, `inc`, `isResult`, `showSub`
- **Сверено** — `Quest`
- **Без отметки** — `deposit`, `check`, `chGive`, `chReport`, `isClosed`, `closeSub`, `close`

</details>

<details><summary>fe.loc.Room (1/1)</summary>

- **Сверено** — `Room`

</details>

<details><summary>fe.loc.Tile (9/10)</summary>

- **Частично** — `dec`
- **Перенесено** — `inForm`, `hole`, `updVisi`, `setZForm`, `mainFrame`, `getMaxY`, `udar`
- **Сверено** — `Tile`
- **Без отметки** — `die`

</details>

<details><summary>fe.loc.Trap (1/8)</summary>

- **Сгенерировано** — `addVisual`
- **Без отметки** — `Trap`, `getXmlParam`, `remVisual`, `step`, `bindTile`, `die`, `attKorp`

</details>

<details><summary>fe.rooms.Rooms (1/1)</summary>

- **Перенесено** — `Rooms`

</details>

<details><summary>fe.rooms.RoomsCamp (1/1)</summary>

- **Перенесено** — `RoomsCamp`

</details>

<details><summary>fe.rooms.RoomsCanter (1/1)</summary>

- **Перенесено** — `RoomsCanter`

</details>

<details><summary>fe.rooms.RoomsEncl (1/1)</summary>

- **Перенесено** — `RoomsEncl`

</details>

<details><summary>fe.rooms.RoomsMane (1/1)</summary>

- **Перенесено** — `RoomsMane`

</details>

<details><summary>fe.rooms.RoomsMbase (1/1)</summary>

- **Перенесено** — `RoomsMbase`

</details>

<details><summary>fe.rooms.RoomsPi (1/1)</summary>

- **Перенесено** — `RoomsPi`

</details>

<details><summary>fe.rooms.RoomsPlant (1/1)</summary>

- **Перенесено** — `RoomsPlant`

</details>

<details><summary>fe.rooms.RoomsProb (1/1)</summary>

- **Перенесено** — `RoomsProb`

</details>

<details><summary>fe.rooms.RoomsSerial (1/1)</summary>

- **Перенесено** — `RoomsSerial`

</details>

<details><summary>fe.rooms.RoomsSerial2 (1/1)</summary>

- **Перенесено** — `RoomsSerial2`

</details>

<details><summary>fe.rooms.RoomsSewer (1/1)</summary>

- **Перенесено** — `RoomsSewer`

</details>

<details><summary>fe.rooms.RoomsStable (1/1)</summary>

- **Перенесено** — `RoomsStable`

</details>

<details><summary>fe.serv.BlitAnim (4/4)</summary>

- **Перенесено** — `step`, `restart`, `setStab`
- **Сверено** — `BlitAnim`

</details>

<details><summary>fe.serv.Desintegr (0/2)</summary>

- **Без отметки** — `Desintegr`, `step`

</details>

<details><summary>fe.serv.Interact (5/31)</summary>

- **Сгенерировано** — `save`, `getChance`, `off`, `moveTo`, `receipt`
- **Без отметки** — `Interact`, `step`, `update`, `setAct`, `act`, `actOsn`, `dieCont`, `load`, `setDoor`, `explosion`, `discharge`, `alarm`, `alarm2`, `robocellFail`, `genRobot`, `needRuna`, `useRuna`, `allAct`, `beginAct`, `shine`, `signal`, `command`, `move`, `sound`, `replic`, `loot`

</details>

<details><summary>fe.serv.Item (5/7)</summary>

- **Сгенерировано** — `itemTip`, `getPrice`, `getMultPrice`, `save`, `trade`
- **Без отметки** — `Item`, `checkAuto`

</details>

<details><summary>fe.serv.LootGen (4/9)</summary>

- **Сгенерировано** — `init`, `getRandom`, `isrnd`
- **Перенесено** — `LootGen`
- **Без отметки** — `newLoot`, `lootId`, `lootCont`, `lootDrop`, `replic`

</details>

<details><summary>fe.serv.NPC (5/14)</summary>

- **Сгенерировано** — `save`, `setInter`, `trig`, `landing`, `setIco`
- **Без отметки** — `NPC`, `init`, `refresh`, `activate`, `pip`, `check`, `setStatus`, `repair`, `patient`

</details>

<details><summary>fe.serv.Script (1/5)</summary>

- **Сгенерировано** — `analiz`
- **Без отметки** — `Script`, `start`, `step`, `com`

</details>

<details><summary>fe.serv.Vendor (1/5)</summary>

- **Сгенерировано** — `reset`
- **Без отметки** — `Vendor`, `setRndBuys`, `refill`, `save`

</details>

<details><summary>fe.unit.Armor (2/7)</summary>

- **Сгенерировано** — `setArmor`, `needComp`
- **Без отметки** — `Armor`, `getXmlParam`, `damage`, `repair`, `upgrade`

</details>

<details><summary>fe.unit.Coord (1/3)</summary>

- **Сгенерировано** — `rndOpened`
- **Без отметки** — `Coord`, `step`

</details>

<details><summary>fe.unit.Effect (2/9)</summary>

- **Сгенерировано** — `getXmlParam`, `visEff`
- **Без отметки** — `Effect`, `setEff`, `checkT`, `unsetEff`, `secEffect`, `stepEffect`, `step`

</details>

<details><summary>fe.unit.Invent (7/38)</summary>

- **Сгенерировано** — `getMed`, `plusItem`, `checkKol`, `takeScript`, `getKolAmmos`, `addAllAmmo`, `save`
- **Без отметки** — `Invent`, `nextItem`, `usePotion`, `useItem`, `useFav`, `addWeapon`, `remWeapon`, `updWeapon`, `respectWeapon`, `repWeapon`, `repairWeapon`, `favItem`, `addArmor`, `addSpell`, `addAllSpells`, `take`, `plus`, `minusItem`, `calcMass`, `calcWeaponMass`, `damageItems`, `retMass`, `drop`, `useRollup`, `addMin`, `addBegin`, `addAllWeapon`, `addAllItem`, `addAllArmor`, `addAll`, `addLoad`

</details>

<details><summary>fe.unit.Mine (1/11)</summary>

- **Сгенерировано** — `setVis`
- **Без отметки** — `Mine`, `putLoc`, `setLevel`, `setNull`, `save`, `dropLoot`, `remine`, `activate`, `die`, `control`

</details>

<details><summary>fe.unit.Pers (19/47)</summary>

- **Сгенерировано** — `setGlobalDif`, `defaultParams`, `getSkLevel`, `getSkBonus`, `skillIsPost`, `getPostSkLevel`, `xpProgress`, `xpProgress06`, `setBegFactor`, `setFactor`, `setAllSt`, `setPonpon`, `healAll`, `checkHP`, `getLockTip`, `dopusk`, `getLockMaster`, `setRoboowl`
- **Частично** — `invMassParam`
- **Без отметки** — `Pers`, `save`, `expa`, `getWeapLevel`, `getSkillLevel`, `setForcLevel`, `upLevel`, `recalcXP`, `addSkillPoint`, `addSkill`, `upSkill`, `setSkill`, `addPerk`, `autoPump`, `perkPoss`, `setSkillParam`, `trauma`, `damage`, `die`, `bloodDamage`, `manaDamage`, `heal`, `traumaParameters`, `armorParameters`, `setParameters`, `setInvParameters`, `getLockPickTime`, `repTex`

</details>

<details><summary>fe.unit.Spell (3/13)</summary>

- **Сгенерировано** — `step`, `cast_mshit`, `cast_cryst`
- **Без отметки** — `Spell`, `cast`, `cast_mwall`, `cast_kdash`, `cast_blast`, `cast_slow`, `cast_moon`, `gwall`, `cast_gwall`, `cast_invulner`

</details>

<details><summary>fe.unit.Unit (36/87)</summary>

- **Сгенерировано** — `checkTrig`, `setLevel`, `setHeroVulners`, `isNoResBoss`, `err`, `control`, `emergence`, `run2`, `sit`, `collisionTile`, `checkShelf`, `otryv`, `blit`, `animate`, `sndFall`, `setVisPos`, `setHpbarPos`, `setWeaponPos`, `setPunchWeaponPos`, `remEffect`, `setSkillParam`, `dopTest`, `otbros`, `hack`, `incStat`, `isMeet`, `listen`, `isrnd`
- **Частично** — `step`, `outLoc`, `forces`, `run`, `unsit`, `collisionAll`, `checkStairs`, `checkWater`
- **В плане** — `getXmlParam`
- **Без отметки** — `Unit`, `create`, `initIcos`, `initIco`, `save`, `getXmlWeapon`, `getName`, `putLoc`, `setHero`, `setNull`, `setPos`, `checkDiagon`, `teleport`, `initBlit`, `addVisual`, `remVisual`, `sndRunPlay`, `newPart`, `visDetails`, `sound`, `actions`, `makeNoise`, `attKorp`, `crash`, `destroyWall`, `explosion`, `addEffect`, `setEffParams`, `damage`, `damageWall`, `heal`, `udarBullet`, `udarUnit`, `udarBox`, `alarma`, `budilo`, `die`, `exterminate`, `expl`, `dropLoot`, `initBurn`, `runScript`, `getTileVisi`, `look`, `findCel`, `setCel`, `findGrenades`, `findLevit`, `command`, `replic`

</details>

<details><summary>fe.unit.UnitAIRobot (1/12)</summary>

- **Сгенерировано** — `jump`
- **Без отметки** — `UnitAIRobot`, `setHero`, `getWeapon`, `save`, `expl`, `damage`, `budilo`, `alarma`, `control`, `actPort`, `attack`

</details>

<details><summary>fe.unit.UnitAlicorn (6/25)</summary>

- **Сгенерировано** — `setWeaponPos`, `jump`, `castNomater`, `superSilaVse`, `upTeleObj`, `dropTeleObj`
- **Без отметки** — `UnitAlicorn`, `getXmlParam`, `setLevel`, `putLoc`, `save`, `animate`, `budilo`, `telepat`, `damage`, `alarma`, `die`, `setNull`, `control`, `castShit`, `superSila`, `findBox`, `throwTele`, `actPort`, `visDetails`

</details>

<details><summary>fe.unit.UnitAnt (2/11)</summary>

- **Сгенерировано** — `setVisPos`, `jump`
- **Без отметки** — `UnitAnt`, `setHero`, `getXmlParam`, `alarma`, `expl`, `animate`, `control`, `checkStairs`, `attack`

</details>

<details><summary>fe.unit.UnitBat (1/6)</summary>

- **Сгенерировано** — `animate`
- **Без отметки** — `UnitBat`, `setHero`, `setNull`, `alarma`, `control`

</details>

<details><summary>fe.unit.UnitBloat (1/12)</summary>

- **Сгенерировано** — `animate`
- **Без отметки** — `UnitBloat`, `getXmlParam`, `setHero`, `setNull`, `save`, `otbros`, `emit`, `expl`, `dropLoot`, `incStat`, `control`

</details>

<details><summary>fe.unit.UnitBloatEmitter (2/7)</summary>

- **Сгенерировано** — `setVisPos`, `setNull`
- **Без отметки** — `UnitBloatEmitter`, `emit`, `expl`, `dropLoot`, `control`

</details>

<details><summary>fe.unit.UnitBossAlicorn (4/20)</summary>

- **Сгенерировано** — `setVisPos`, `upTeleObj`, `dropTeleObj`, `command`
- **Без отметки** — `UnitBossAlicorn`, `setLevel`, `dropLoot`, `setWeaponPos`, `expl`, `putLoc`, `setNull`, `animate`, `emit`, `teleport`, `udarBullet`, `control`, `attack`, `findBox`, `throwTele`, `die`

</details>

<details><summary>fe.unit.UnitBossDron (3/12)</summary>

- **Сгенерировано** — `setVisPos`, `castShit`, `command`
- **Без отметки** — `UnitBossDron`, `dropLoot`, `setLevel`, `expl`, `setNull`, `animate`, `emit`, `control`, `attack`

</details>

<details><summary>fe.unit.UnitBossEncl (2/12)</summary>

- **Сгенерировано** — `setWeaponPos`, `command`
- **Без отметки** — `UnitBossEncl`, `die`, `putLoc`, `setLevel`, `animate`, `dropLoot`, `emit`, `setNull`, `control`, `attack`

</details>

<details><summary>fe.unit.UnitBossNecr (4/16)</summary>

- **Сгенерировано** — `setWeaponPos`, `jump`, `setVis`, `command`
- **Без отметки** — `UnitBossNecr`, `setLevel`, `animate`, `damage`, `setNull`, `control`, `die`, `castProtect`, `spawn`, `castCurse`, `resetProtect`, `dropLoot`

</details>

<details><summary>fe.unit.UnitBossRaider (4/14)</summary>

- **Сгенерировано** — `animate`, `setWeaponPos`, `jump`, `command`
- **Без отметки** — `UnitBossRaider`, `save`, `setLevel`, `dropLoot`, `damage`, `emit`, `setNull`, `control`, `attack`, `quake`

</details>

<details><summary>fe.unit.UnitBossUltra (4/15)</summary>

- **Сгенерировано** — `setVisPos`, `setWeaponPos`, `castShit`, `command`
- **Без отметки** — `UnitBossUltra`, `dropLoot`, `setLevel`, `expl`, `putLoc`, `setNull`, `save`, `animate`, `emit`, `control`, `attack`

</details>

<details><summary>fe.unit.UnitCaptive (1/6)</summary>

- **Сгенерировано** — `animate`
- **Без отметки** — `UnitCaptive`, `save`, `command`, `free`, `control`

</details>

<details><summary>fe.unit.UnitDamager (3/16)</summary>

- **Сгенерировано** — `setLevel`, `setVis`, `setCel`
- **Без отметки** — `UnitDamager`, `setWeapon`, `save`, `getXmlParam`, `putLoc`, `setStatus`, `expl`, `disarm`, `dropLoot`, `iExpl`, `activate`, `command`, `control`

</details>

<details><summary>fe.unit.UnitDestr (1/3)</summary>

- **Сгенерировано** — `setLevel`
- **Без отметки** — `UnitDestr`, `control`

</details>

<details><summary>fe.unit.UnitDron (2/9)</summary>

- **Сгенерировано** — `animate`, `setWeaponPos`
- **Без отметки** — `UnitDron`, `save`, `expl`, `forces`, `alarma`, `control`, `udarBullet`

</details>

<details><summary>fe.unit.UnitEncl (0/5)</summary>

- **Без отметки** — `UnitEncl`, `addVisual`, `setLevel`, `attack`, `animate`

</details>

<details><summary>fe.unit.UnitEqd (1/4)</summary>

- **Сгенерировано** — `setWeaponPos`
- **Без отметки** — `UnitEqd`, `dropLoot`, `animate`

</details>

<details><summary>fe.unit.UnitFish (2/7)</summary>

- **Сгенерировано** — `animate`, `jump`
- **Без отметки** — `UnitFish`, `setHero`, `setNull`, `alarma`, `control`

</details>

<details><summary>fe.unit.UnitGutsy (2/8)</summary>

- **Сгенерировано** — `setWeaponPos`, `jump`
- **Без отметки** — `UnitGutsy`, `forces`, `setLevel`, `setNull`, `animate`, `attack`

</details>

<details><summary>fe.unit.UnitHellhound (1/9)</summary>

- **Сгенерировано** — `jump`
- **Без отметки** — `UnitHellhound`, `getXmlParam`, `putLoc`, `checkJump`, `control`, `checkStairs`, `look`, `animate`

</details>

<details><summary>fe.unit.UnitMWall (2/7)</summary>

- **Сгенерировано** — `addVisual`, `visDetails`
- **Без отметки** — `UnitMWall`, `expl`, `control`, `setNull`, `die`

</details>

<details><summary>fe.unit.UnitMerc (1/8)</summary>

- **Сгенерировано** — `setVisPos`
- **Без отметки** — `UnitMerc`, `addVisual`, `remVisual`, `setWeaponPos`, `dropLoot`, `attack`, `animate`

</details>

<details><summary>fe.unit.UnitMonstrik (1/8)</summary>

- **Сгенерировано** — `jump`
- **Без отметки** — `UnitMonstrik`, `setHero`, `alarma`, `expl`, `animate`, `control`, `attack`

</details>

<details><summary>fe.unit.UnitMsp (4/9)</summary>

- **Сгенерировано** — `setVisPos`, `animate`, `jump`, `setLevel`
- **Без отметки** — `UnitMsp`, `putLoc`, `expl`, `dropLoot`, `control`

</details>

<details><summary>fe.unit.UnitNPC (2/10)</summary>

- **Сгенерировано** — `animate`, `hide`
- **Без отметки** — `UnitNPC`, `addVisual`, `setInter`, `npcFun`, `command`, `analiz`, `findCel`, `control`

</details>

<details><summary>fe.unit.UnitNecros (0/5)</summary>

- **Без отметки** — `UnitNecros`, `forces`, `expl`, `animate`, `control`

</details>

<details><summary>fe.unit.UnitPet (2/21)</summary>

- **Сгенерировано** — `setLevel`, `setWeaponPos`
- **Без отметки** — `UnitPet`, `expl`, `step`, `forces`, `heal`, `setNull`, `animate`, `visDetails`, `getFlyPoint`, `visCelUnit`, `findCel`, `goto`, `atk`, `call`, `recall`, `die`, `resurrect`, `repair`, `control`

</details>

<details><summary>fe.unit.UnitPhoenix (0/9)</summary>

- **Без отметки** — `UnitPhoenix`, `damage`, `die`, `expl`, `animate`, `command`, `setNull`, `tame`, `control`

</details>

<details><summary>fe.unit.UnitPlayer (26/74)</summary>

- **Сгенерировано** — `testFunction`, `setSpeeds`, `otbrosTele`, `castSpell`, `spellDisact`, `throwForceRelat`, `controlOn`, `unlurk`, `endAllEffect`, `clearAddictions`, `observation`, `raddamage`, `getInvAmmo`, `setPunchWeaponPos`, `setFilters`, `stopAnim`, `getStayFrame`, `refreshVis`
- **Частично** — `UnitPlayer`, `outLoc`, `forces`, `actions`, `sit`, `control`, `animate`, `otherVisual`
- **В плане** — `setWeaponPos`, `changeArmor`
- **Без отметки** — `attach`, `setNull`, `inLoc`, `addVisual`, `setLocPos`, `actPort`, `alicornPort`, `checkPort`, `manaSpell`, `bindChain`, `actTele`, `throwTele`, `dropTeleObj`, `actAction`, `crackAction`, `chit`, `controlOff`, `lookInvis`, `lineCel`, `lurk`, `setAddictions`, `heal`, `udarUnit`, `damage`, `electroDamage`, `udarBox`, `die`, `resurect`, `changeWeapon`, `changePaintWeapon`, `changeWeaponNow`, `changeSpell`, `armorAbil`, `callPet`, `uncallPet`, `alicornOn`, `alicornOff`, `ratOn`, `ratOff`, `anim`, `chSloy`, `visDetails`, `showElectroBlock`, `replic`, `sndStep`, `sndFall`

</details>

<details><summary>fe.unit.UnitPon (3/6)</summary>

- **Сгенерировано** — `weaponLevit`
- **Частично** — `setWeaponPos`, `sndStep`
- **Без отметки** — `UnitPon`, `sndFall`, `command`

</details>

<details><summary>fe.unit.UnitPonPon (1/6)</summary>

- **Сгенерировано** — `animate`
- **Без отметки** — `UnitPonPon`, `setNull`, `save`, `command`, `control`

</details>

<details><summary>fe.unit.UnitProtect (2/6)</summary>

- **Сгенерировано** — `setWeaponPos`, `jump`
- **Без отметки** — `UnitProtect`, `dropLoot`, `setHero`, `animate`

</details>

<details><summary>fe.unit.UnitRaider (1/18)</summary>

- **Сгенерировано** — `jump`
- **Без отметки** — `UnitRaider`, `getXmlParam`, `setHero`, `save`, `setWeaponPos`, `animate`, `alarma`, `dropLoot`, `emit`, `actions`, `setNull`, `checkJump`, `control`, `damage`, `replic`, `attack`, `command`

</details>

<details><summary>fe.unit.UnitRanger (0/3)</summary>

- **Без отметки** — `UnitRanger`, `attack`, `animate`

</details>

<details><summary>fe.unit.UnitRobobrain (2/3)</summary>

- **Сгенерировано** — `animate`, `setWeaponPos`
- **Без отметки** — `UnitRobobrain`

</details>

<details><summary>fe.unit.UnitRoller (3/9)</summary>

- **Сгенерировано** — `setVisPos`, `animate`, `jump`
- **Без отметки** — `UnitRoller`, `expl`, `dropLoot`, `setNull`, `control`, `attack`

</details>

<details><summary>fe.unit.UnitScythe (3/8)</summary>

- **Сгенерировано** — `forces`, `animate`, `getNapr`
- **Без отметки** — `UnitScythe`, `setNull`, `putLoc`, `run`, `control`

</details>

<details><summary>fe.unit.UnitSentinel (3/9)</summary>

- **Сгенерировано** — `animate`, `setWeaponPos`, `jump`
- **Без отметки** — `UnitSentinel`, `dropLoot`, `setLevel`, `expl`, `setNull`, `attack`

</details>

<details><summary>fe.unit.UnitSlaver (0/1)</summary>

- **Без отметки** — `UnitSlaver`

</details>

<details><summary>fe.unit.UnitSlime (2/8)</summary>

- **Сгенерировано** — `setVisPos`, `setVis`
- **Без отметки** — `UnitSlime`, `setNull`, `putLoc`, `setCel`, `activate`, `control`

</details>

<details><summary>fe.unit.UnitSpectre (2/6)</summary>

- **Сгенерировано** — `udarBullet`, `animate`
- **Без отметки** — `UnitSpectre`, `forces`, `command`, `control`

</details>

<details><summary>fe.unit.UnitSpriteBot (3/9)</summary>

- **Сгенерировано** — `setWeaponPos`, `animate`, `zlo`
- **Без отметки** — `UnitSpriteBot`, `expl`, `forces`, `setNull`, `alarma`, `control`

</details>

<details><summary>fe.unit.UnitThunderHead (8/17)</summary>

- **Сгенерировано** — `dieTurret`, `setVisPos`, `run`, `setLevel`, `dopTest`, `makeNoise`, `command`, `vzdrzhne`
- **Без отметки** — `UnitThunderHead`, `putLoc`, `setNull`, `createTurret`, `setUgolPos`, `control`, `animate`, `emit`, `vsos`

</details>

<details><summary>fe.unit.UnitThunderTurret (6/10)</summary>

- **Сгенерировано** — `mega`, `setLevel`, `animate`, `setVisPos`, `makeNoise`, `setHpbarPos`
- **Без отметки** — `UnitThunderTurret`, `run`, `control`, `expl`

</details>

<details><summary>fe.unit.UnitTrain (4/6)</summary>

- **Сгенерировано** — `control`, `die`, `visDetails`, `setLevel`
- **Без отметки** — `UnitTrain`, `setNull`

</details>

<details><summary>fe.unit.UnitTransmitter (1/6)</summary>

- **Сгенерировано** — `setVisPos`
- **Без отметки** — `UnitTransmitter`, `putLoc`, `expl`, `locout`, `control`

</details>

<details><summary>fe.unit.UnitTrap (1/7)</summary>

- **Сгенерировано** — `setVis`
- **Без отметки** — `UnitTrap`, `expl`, `disarm`, `save`, `klac`, `control`

</details>

<details><summary>fe.unit.UnitTrigger (4/16)</summary>

- **Сгенерировано** — `setLevel`, `setVis`, `setArea`, `areaTest`
- **Без отметки** — `UnitTrigger`, `save`, `getXmlParam`, `putLoc`, `setDamager`, `setStatus`, `die`, `expl`, `disarm`, `rearm`, `activate`, `control`

</details>

<details><summary>fe.unit.UnitTurret (4/17)</summary>

- **Сгенерировано** — `setLevel`, `setVisPos`, `animate`, `setWeaponPos`
- **Без отметки** — `UnitTurret`, `save`, `putLoc`, `setPos`, `alarma`, `setNull`, `hack`, `expl`, `otryv`, `command`, `damage`, `findCel`, `control`

</details>

<details><summary>fe.unit.UnitVortex (1/8)</summary>

- **Сгенерировано** — `animate`
- **Без отметки** — `UnitVortex`, `expl`, `forces`, `destroyWall`, `setNull`, `alarma`, `control`

</details>

<details><summary>fe.unit.UnitZebra (0/5)</summary>

- **Без отметки** — `UnitZebra`, `animate`, `control`, `damage`, `showThis`

</details>

<details><summary>fe.unit.UnitZombie (5/28)</summary>

- **Сгенерировано** — `setWeaponPos`, `command`, `jump`, `zakop`, `superSilaVse`
- **Без отметки** — `UnitZombie`, `setHero`, `getXmlParam`, `setLevel`, `save`, `setPos`, `animate`, `alarma`, `die`, `actions`, `setNull`, `initBurn`, `vykop`, `checkJump`, `destroyWall`, `resurrect`, `quake`, `control`, `setSuper`, `findSuper`, `superSila`, `superSila2`, `dropLoot`

</details>

<details><summary>fe.unit.VirtualUnit (2/6)</summary>

- **Сгенерировано** — `udarUnit`, `udarBox`
- **Без отметки** — `VirtualUnit`, `damage`, `udarBullet`, `die`

</details>

<details><summary>fe.weapon.Bullet (2/19)</summary>

- **Сгенерировано** — `accuracy`, `udar`
- **Без отметки** — `Bullet`, `step`, `setNull`, `err`, `bindMove`, `popadalo`, `run`, `sound`, `explosion`, `iExpl`, `explRun`, `explDestroy`, `explGas`, `explBlast`, `explBullet`, `explVis`, `explLiquid`

</details>

<details><summary>fe.weapon.MagSymbol (0/5)</summary>

- **Без отметки** — `MagSymbol`, `step`, `setNull`, `spellCast`, `err`

</details>

<details><summary>fe.weapon.PhisBullet (0/6)</summary>

- **Без отметки** — `PhisBullet`, `step`, `sensor`, `checkWater`, `popadalo`, `run`

</details>

<details><summary>fe.weapon.SmartBullet (1/3)</summary>

- **Сгенерировано** — `setCel`
- **Без отметки** — `SmartBullet`, `step`

</details>

<details><summary>fe.weapon.Trasser (1/3)</summary>

- **Перенесено** — `Trasser`
- **Без отметки** — `trass`, `run`

</details>

<details><summary>fe.weapon.WClub (3/12)</summary>

- **Сгенерировано** — `resultDamage`, `resultRapid`, `animate`
- **Без отметки** — `WClub`, `addVisual`, `remVisual`, `setPers`, `lineCel`, `actions`, `shoot`, `weaponAttack`, `crash`

</details>

<details><summary>fe.weapon.WKick (2/4)</summary>

- **Сгенерировано** — `attack`, `animate`
- **Без отметки** — `WKick`, `actions`

</details>

<details><summary>fe.weapon.WMagic (3/7)</summary>

- **Сгенерировано** — `resultDamage`, `resultPrec`, `animate`
- **Без отметки** — `WMagic`, `attack`, `setPers`, `shoot`

</details>

<details><summary>fe.weapon.WPaint (1/6)</summary>

- **Сгенерировано** — `animate`
- **Без отметки** — `WPaint`, `lineCel`, `actions`, `attack`, `setPaint`

</details>

<details><summary>fe.weapon.WPunch (2/4)</summary>

- **Сгенерировано** — `attack`, `animate`
- **Без отметки** — `WPunch`, `actions`

</details>

<details><summary>fe.weapon.WThrow (5/11)</summary>

- **Сгенерировано** — `getVel`, `getRot`, `reloadWeapon`, `getAmmo`, `detonator`
- **Без отметки** — `WThrow`, `attack`, `shoot`, `setTrass`, `animate`, `setNull`

</details>

<details><summary>fe.weapon.Weapon (20/40)</summary>

- **Сгенерировано** — `err`, `getVisParam`, `getSndParam`, `getDopParam`, `getPhisParam`, `getCharParam`, `getAmmoParam`, `addVisual2`, `attackPos`, `getBulXY`, `resultDamage`, `resultPrec`, `resultRapid`, `setBullet`, `status`, `avail`, `repair`, `crash`, `detonator`, `animate`
- **Без отметки** — `Weapon`, `create`, `getXmlParam`, `updVariant`, `step`, `addVisual`, `setNull`, `setPers`, `actions`, `attack`, `weaponAttack`, `checkAvail`, `shoot`, `setTrass`, `isLine`, `reloadWeapon`, `setAmmo`, `unloadWeapon`, `initReload`, `write`

</details>

<details><summary>visualPlayer (1/1)</summary>

- **Перенесено** — `visualPlayer`

</details>
