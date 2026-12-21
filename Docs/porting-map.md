# Карта переноса AS3 → Rust

[Порядок переноса по уровням и прямые вызовы](porting-levels.md)

Включены классы пакета `fe` и `visualPlayer` из базового `pfe.swf`. Сгенерированные клипы `pfe_fla`, Flash UI, DLC и вариант pfe60 вне реестра. Номер строки относится к локальной выгрузке `extracted/pfe/scripts`. Точки в имени класса соответствуют каталогам.

Всего классов **147**, методов и конструкторов **1769**. Счётчики отражают разметку, а объём работы у методов разный.

| Состояние | Методов | Критерий |
|---|---:|---|
| Сверено | 6 | Есть проверка поведения против AIR |
| Перенесено | 553 | Все известные ветки реализованы |
| Сгенерировано | 0 | Есть перевод тела на Rust. Подключение зависимостей и сверка учитываются отдельно |
| Частично | 40 | Перенесена часть поведения |
| В плане | 5 | Ближайшие задачи |
| Без отметки | 1165 | Соответствие пока не указано |

## Реализация

Сводный статус выбирается по самой полной реализации (идиоматичная реализация приоритетнее эталонного машинного перевода в `generated/`). В таблице ниже сохранены все аннотированные реализации, включая эталоны.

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
| 1 | `fe.MainMenu.funAboutOk` L713 | Сгенерировано | [logic::MainMenu_funAboutOk](../crates/remains-logic/src/generated/block_22.rs#L705) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.funAboutOk` L713 | Перенесено | [logic::main_menu_fun_about_ok](../crates/remains-logic/src/native/world.rs#L398) | Close the about dialog and remove its cancel click listener. |
| 1 | `fe.MainMenu.funOut` L233 | Сгенерировано | [logic::MainMenu_funOut](../crates/remains-logic/src/generated/block_22.rs#L205) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.funOut` L233 | Перенесено | [logic::main_menu_fun_out](../crates/remains-logic/src/native/world.rs#L164) | Restore a main menu button background after hover. |
| 1 | `fe.MainMenu.funOver` L227 | Сгенерировано | [logic::MainMenu_funOver](../crates/remains-logic/src/generated/block_22.rs#L174) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.funOver` L227 | Перенесено | [logic::main_menu_fun_over](../crates/remains-logic/src/native/world.rs#L159) | Highlight a main menu button background on hover. |
| 1 | `fe.MainMenu.infoMode` L653 | Сгенерировано | [logic::MainMenu_infoMode](../crates/remains-logic/src/generated/block_22.rs#L658) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.infoMode` L653 | Перенесено | [logic::main_menu_info_mode](../crates/remains-logic/src/native/world.rs#L378) | Copy the hovered difficulty button description into the dialog readout. |
| 1 | `fe.MainMenu.log` L783 | Сгенерировано | [logic::MainMenu_log](../crates/remains-logic/src/generated/block_22.rs#L725) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.log` L783 | Перенесено | [logic::main_menu_log](../crates/remains-logic/src/native/world.rs#L408) | Append a semicolon-delimited message to the loading log text field. |
| 1 | `fe.MainMenu.mainLoadOff` L404 | Сгенерировано | [logic::MainMenu_mainLoadOff](../crates/remains-logic/src/generated/block_22.rs#L376) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.mainLoadOff` L404 | Перенесено | [logic::main_menu_main_load_off](../crates/remains-logic/src/native/world.rs#L234) | Hide the load dialog, detach button/slot listeners, and re-enable animation. |
| 1 | `fe.MainMenu.mainMenuOn` L118 | Сгенерировано | [logic::MainMenu_mainMenuOn](../crates/remains-logic/src/generated/block_22.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.mainMenuOn` L118 | Перенесено | [logic::main_menu_on](../crates/remains-logic/src/native/world.rs#L105) | Attach main menu button/file listeners and mount the menu if needed. |
| 1 | `fe.MainMenu.mainNewOff` L516 | Сгенерировано | [logic::MainMenu_mainNewOff](../crates/remains-logic/src/generated/block_22.rs#L471) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.mainNewOff` L516 | Перенесено | [logic::main_menu_main_new_off](../crates/remains-logic/src/native/world.rs#L306) | Hide the new-game dialog, detach listeners, and re-enable animation. |
| 1 | `fe.MainMenu.selectHandler` L465 | Сгенерировано | [logic::MainMenu_selectHandler](../crates/remains-logic/src/generated/block_22.rs#L463) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.selectHandler` L465 | Перенесено | [logic::main_menu_select_handler](../crates/remains-logic/src/native/world.rs#L299) | Trigger loading the selected save file. |
| 1 | `fe.MainMenu.setLangButtons` L239 | Сгенерировано | [logic::MainMenu_setLangButtons](../crates/remains-logic/src/generated/block_22.rs#L236) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.setLangButtons` L239 | Перенесено | [logic::main_menu_set_lang_buttons](../crates/remains-logic/src/native/world.rs#L169) | Build language selection buttons when multiple languages exist. |
| 1 | `fe.MainMenu.setMainButton` L304 | Сгенерировано | [logic::MainMenu_setMainButton](../crates/remains-logic/src/generated/block_22.rs#L312) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.setMainButton` L304 | Перенесено | [logic::main_menu_set_main_button](../crates/remains-logic/src/native/world.rs#L205) | Set main button label and toggle fallback text based on glow width. |
| 1 | `fe.MainMenu.setScrollInfo` L329 | Сгенерировано | [logic::MainMenu_setScrollInfo](../crates/remains-logic/src/generated/block_22.rs#L340) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.setScrollInfo` L329 | Перенесено | [logic::main_menu_set_scroll_info](../crates/remains-logic/src/native/world.rs#L219) | Show and configure the info scrollbar when text overflows vertically. |
| 1 | `fe.MainMenu.showButtons` L692 | Сгенерировано | [logic::MainMenu_showButtons](../crates/remains-logic/src/generated/block_22.rs#L673) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.showButtons` L692 | Перенесено | [logic::main_menu_show_buttons](../crates/remains-logic/src/native/world.rs#L387) | Toggle visibility of all primary main menu buttons and language bar. |
| 1 | `fe.MainMenu.updNewMode` L624 | Сгенерировано | [logic::MainMenu_updNewMode](../crates/remains-logic/src/generated/block_22.rs#L563) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.updNewMode` L624 | Перенесено | [logic::main_menu_upd_new_mode](../crates/remains-logic/src/native/world.rs#L356) | Highlight the currently selected new-game difficulty button. |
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
| 1 | `fe.Res.advText` L266 | Перенесено | [logic::res_adv_text](../crates/remains-logic/src/native/resources.rs#L243) | Return the advice string at the requested index, or `""` if missing. |
| 1 | `fe.Res.formatText` L378 | Сгенерировано | [logic::Res_formatText](../crates/remains-logic/src/generated/block_16.rs#L534) | Native control flow with dynamic properties. |
| 1 | `fe.Res.formatText` L378 | Перенесено | [logic::res_format_text](../crates/remains-logic/src/native/resources.rs#L333) | Replace CRLF sequences with HTML `<br>` tags. |
| 1 | `fe.Res.gameTime` L383 | Сгенерировано | [logic::Res_gameTime](../crates/remains-logic/src/generated/block_16.rs#L545) | Native control flow with dynamic properties. |
| 1 | `fe.Res.gameTime` L383 | Перенесено | [logic::res_game_time](../crates/remains-logic/src/native/resources.rs#L342) | Format elapsed milliseconds as `H:MM:SS`. |
| 1 | `fe.Res.getClass` L428 | Сгенерировано | [logic::Res_getClass](../crates/remains-logic/src/generated/block_16.rs#L766) | Native control flow with dynamic properties. |
| 1 | `fe.Res.getClass` L428 | Перенесено | [logic::res_get_class](../crates/remains-logic/src/native/resources.rs#L384) | Resolve a class by primary name, optional secondary name, or fallback class. |
| 1 | `fe.Res.getDate` L342 | Сгенерировано | [logic::Res_getDate](../crates/remains-logic/src/generated/block_16.rs#L391) | Native control flow with dynamic properties. |
| 1 | `fe.Res.getDate` L342 | Перенесено | [logic::res_get_date](../crates/remains-logic/src/native/resources.rs#L321) | Format a millisecond Unix timestamp as `YYYY.MM.DD  H:MM`. |
| 1 | `fe.Res.getVis` L408 | Сгенерировано | [logic::Res_getVis](../crates/remains-logic/src/generated/block_16.rs#L710) | Native control flow with dynamic properties. |
| 1 | `fe.Res.getVis` L408 | Перенесено | [logic::res_get_vis](../crates/remains-logic/src/native/resources.rs#L368) | Resolve a visual class by name (with fallback) and instantiate it. |
| 1 | `fe.Res.istxt` L38 | Сгенерировано | [logic::Res_istxt](../crates/remains-logic/src/generated/block_16.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.Res.istxt` L38 | Перенесено | [logic::res_istxt](../crates/remains-logic/src/native/resources.rs#L229) | Check whether a text entry with the given type and id exists in `Res.d` or `Res.e`. |
| 1 | `fe.Res.lpName` L337 | Сгенерировано | [logic::Res_lpName](../crates/remains-logic/src/generated/block_16.rs#L373) | Native control flow with dynamic properties. |
| 1 | `fe.Res.lpName` L337 | Перенесено | [logic::res_lp_name](../crates/remains-logic/src/native/resources.rs#L311) | Replace all `@lp` tokens with the current player character name. |
| 1 | `fe.Res.namesArr` L313 | Сгенерировано | [logic::Res_namesArr](../crates/remains-logic/src/generated/block_16.rs#L312) | Native control flow with dynamic properties. |
| 1 | `fe.Res.namesArr` L313 | Перенесено | [logic::res_names_arr](../crates/remains-logic/src/native/resources.rs#L289) | Return an array of name strings for the given `<name id="...">` entry, or `null`. |
| 1 | `fe.Res.numb` L348 | Сгенерировано | [logic::Res_numb](../crates/remains-logic/src/generated/block_16.rs#L471) | Native control flow with dynamic properties. |
| 1 | `fe.Res.numb` L348 | Перенесено | [logic::res_numb](../crates/remains-logic/src/native/resources.rs#L327) | Format a number rounded to one decimal place (omitting `.0`). |
| 1 | `fe.Res.rainbow` L392 | Сгенерировано | [logic::Res_rainbow](../crates/remains-logic/src/generated/block_16.rs#L633) | Native control flow with dynamic properties. |
| 1 | `fe.Res.rainbow` L392 | Перенесено | [logic::res_rainbow](../crates/remains-logic/src/native/resources.rs#L348) | Wrap each character of a string in cycling rainbow `<span>` tags. |
| 1 | `fe.Res.repText` L273 | Сгенерировано | [logic::Res_repText](../crates/remains-logic/src/generated/block_16.rs#L108) | Native control flow with dynamic properties. |
| 1 | `fe.Res.repText` L273 | Перенесено | [logic::res_rep_text](../crates/remains-logic/src/native/resources.rs#L251) | Pick a random dialogue replica line, apply profanity/gender filters, and substitute `@lp`. |
| 1 | `fe.Snd.initSnd` L447 | Сгенерировано | [logic::Snd_initSnd](../crates/remains-logic/src/generated/block_16.rs#L887) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.initSnd` L447 | Перенесено | [logic::snd_init_snd](../crates/remains-logic/src/native/resources.rs#L427) | Load menu music and external sound resource packs into `Snd`. |
| 1 | `fe.Snd.loadMusic` L478 | Сгенерировано | [logic::Snd_loadMusic](../crates/remains-logic/src/generated/block_16.rs#L1008) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.loadMusic` L478 | Перенесено | [logic::snd_load_music](../crates/remains-logic/src/native/resources.rs#L481) | Start loading all music tracks listed in `Snd.d.music.s`. |
| 1 | `fe.Snd.musicLoaded` L515 | Сгенерировано | [logic::Snd_musicLoaded](../crates/remains-logic/src/generated/block_16.rs#L1113) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.musicLoaded` L515 | Перенесено | [logic::snd_music_loaded](../crates/remains-logic/src/native/resources.rs#L538) | Increment loaded music counter and detach load event listeners. |
| 1 | `fe.Snd.onIOError` L503 | Сгенерировано | [logic::Snd_onIOError](../crates/remains-logic/src/generated/block_16.rs#L1106) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.onIOError` L503 | Перенесено | [logic::snd_on_io_error](../crates/remains-logic/src/native/resources.rs#L533) | Ignore sound IO error events. |
| 1 | `fe.Snd.pan` L442 | Сгенерировано | [logic::Snd_pan](../crates/remains-logic/src/generated/block_16.rs#L876) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.pan` L442 | Перенесено | [logic::snd_pan](../crates/remains-logic/src/native/resources.rs#L421) | Map an X coordinate to stereo pan around center 250 with span 500. |
| 1 | `fe.Snd.playMusic` L582 | Сгенерировано | [logic::Snd_playMusic](../crates/remains-logic/src/generated/block_16.rs#L1294) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.playMusic` L582 | Перенесено | [logic::snd_play_music](../crates/remains-logic/src/native/resources.rs#L622) | Crossfade to and start playing the named music track if loaded. |
| 1 | `fe.Snd.ps` L637 | Сгенерировано | [logic::Snd_ps](../crates/remains-logic/src/generated/block_16.rs#L1443) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.ps` L637 | Перенесено | [logic::snd_ps](../crates/remains-logic/src/native/resources.rs#L689) | Play a sound effect (picking a random variant for arrays) with spatial pan and volume jitter. |
| 1 | `fe.Snd.pshum` L670 | Сгенерировано | [logic::Snd_pshum](../crates/remains-logic/src/generated/block_16.rs#L1604) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.pshum` L670 | Перенесено | [logic::snd_pshum](../crates/remains-logic/src/native/resources.rs#L727) | Register or raise the target volume of a looping ambient noise entry in `Snd.shumArr`. |
| 1 | `fe.Snd.resLoaded` L522 | Сгенерировано | [logic::Snd_resLoaded](../crates/remains-logic/src/generated/block_16.rs#L1142) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.resLoaded` L522 | Перенесено | [logic::snd_res_loaded](../crates/remains-logic/src/native/resources.rs#L566) | Register loaded SWF sound effects (single or variant arrays) into `Snd.snd`. |
| 1 | `fe.Snd.resetShum` L696 | Сгенерировано | [logic::Snd_resetShum](../crates/remains-logic/src/generated/block_16.rs#L1673) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.resetShum` L696 | Перенесено | [logic::snd_reset_shum](../crates/remains-logic/src/native/resources.rs#L753) | No-op ambient noise reset hook. |
| 1 | `fe.Snd.save` L413 | Сгенерировано | [logic::Snd_save](../crates/remains-logic/src/generated/block_16.rs#L850) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.save` L413 | Перенесено | [logic::snd_save](../crates/remains-logic/src/native/resources.rs#L410) | Snapshot sound volume settings into a plain object. |
| 1 | `fe.Snd.stopMusic` L614 | Сгенерировано | [logic::Snd_stopMusic](../crates/remains-logic/src/generated/block_16.rs#L1427) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.stopMusic` L614 | Перенесено | [logic::snd_stop_music](../crates/remains-logic/src/native/resources.rs#L675) | Stop the currently playing music channel, if any. |
| 1 | `fe.TextLoader.funProgress` L83 | Перенесено | [data::progress](../crates/remains-data/src/classes/playback.rs#L43) | Publish the same fraction to the loader and the world. |
| 1 | `fe.World.consolOnOff` L811 | Сгенерировано | [logic::World_consolOnOff](../crates/remains-logic/src/generated/block_22.rs#L929) | Native control flow with dynamic properties. |
| 1 | `fe.World.consolOnOff` L811 | Перенесено | [logic::world_consol_on_off](../crates/remains-logic/src/native/world.rs#L520) | Toggle the debug console overlay and focus its input box when opened. |
| 1 | `fe.World.cur` L1395 | Сгенерировано | [logic::World_cur](../crates/remains-logic/src/generated/block_22.rs#L951) | Native control flow with dynamic properties. |
| 1 | `fe.World.cur` L1395 | Перенесено | [logic::world_cur](../crates/remains-logic/src/native/world.rs#L535) | Update the active mouse cursor accounting for UI overlays and combat state. |
| 1 | `fe.World.gc` L1498 | Сгенерировано | [logic::World_gc](../crates/remains-logic/src/generated/block_22.rs#L1079) | Native control flow with dynamic properties. |
| 1 | `fe.World.gc` L1498 | Перенесено | [logic::world_gc](../crates/remains-logic/src/native/world.rs#L612) | Hint the runtime to pause garbage collection if imminent. |
| 1 | `fe.World.getLoadScreen` L1540 | Сгенерировано | [logic::World_getLoadScreen](../crates/remains-logic/src/generated/block_22.rs#L1089) | Native control flow with dynamic properties. |
| 1 | `fe.World.getLoadScreen` L1540 | Перенесено | [logic::world_get_load_screen](../crates/remains-logic/src/native/world.rs#L622) | Return the default loading screen index (-1). |
| 1 | `fe.World.getSave` L1685 | Сгенерировано | [logic::World_getSave](../crates/remains-logic/src/generated/block_22.rs#L1146) | Native control flow with dynamic properties. |
| 1 | `fe.World.getSave` L1685 | Перенесено | [logic::world_get_save](../crates/remains-logic/src/native/world.rs#L656) | Return the save slot data object if the slot holds a `SharedObject`. |
| 1 | `fe.World.initLangs` L493 | Сгенерировано | [logic::World_initLangs](../crates/remains-logic/src/generated/block_22.rs#L742) | Native control flow with dynamic properties. |
| 1 | `fe.World.initLangs` L493 | Перенесено | [logic::world_init_langs](../crates/remains-logic/src/native/world.rs#L418) | Populate available languages from XML and instantiate text loaders. |
| 1 | `fe.World.offLoadScreen` L1552 | Сгенерировано | [logic::World_offLoadScreen](../crates/remains-logic/src/generated/block_22.rs#L1115) | Native control flow with dynamic properties. |
| 1 | `fe.World.offLoadScreen` L1552 | Перенесено | [logic::world_off_load_screen](../crates/remains-logic/src/native/world.rs#L635) | Hide the loading overlay, reset its sub-widgets, and clear click request. |
| 1 | `fe.World.possiblyOut` L1446 | Сгенерировано | [logic::World_possiblyOut](../crates/remains-logic/src/generated/block_22.rs#L1039) | Native control flow with dynamic properties. |
| 1 | `fe.World.possiblyOut` L1446 | Перенесено | [logic::world_possibly_out](../crates/remains-logic/src/native/world.rs#L581) | Return exit-readiness status (2: blocked, 1: delayed, 0: clear). |
| 1 | `fe.World.quake` L1417 | Сгенерировано | [logic::World_quake](../crates/remains-logic/src/generated/block_22.rs#L993) | Native control flow with dynamic properties. |
| 1 | `fe.World.quake` L1417 | Перенесено | [logic::world_quake](../crates/remains-logic/src/native/world.rs#L562) | Add camera shake offsets clamped to `[-20, 20]` when shaking is enabled. |
| 1 | `fe.World.roomsLoadOk` L752 | Сгенерировано | [logic::World_roomsLoadOk](../crates/remains-logic/src/generated/block_22.rs#L907) | Native control flow with dynamic properties. |
| 1 | `fe.World.roomsLoadOk` L752 | Перенесено | [logic::world_rooms_load_ok](../crates/remains-logic/src/native/world.rs#L505) | Track loaded room batches and mark all lands ready when complete. |
| 1 | `fe.World.textsLoadOk` L541 | Сгенерировано | [logic::World_textsLoadOk](../crates/remains-logic/src/generated/block_22.rs#L890) | Native control flow with dynamic properties. |
| 1 | `fe.World.textsLoadOk` L541 | Перенесено | [logic::world_texts_load_ok](../crates/remains-logic/src/native/world.rs#L482) | Apply loaded localization dictionary or fall back to the default language. |
| 1 | `fe.World.time___metr` L1488 | Сгенерировано | [logic::World_time___metr](../crates/remains-logic/src/generated/block_22.rs#L1061) | Native control flow with dynamic properties. |
| 1 | `fe.World.time___metr` L1488 | Перенесено | [logic::world_time_metr](../crates/remains-logic/src/native/world.rs#L596) | Record elapsed timer deltas and optionally trace labeled intervals. |
| 1 | `fe.World.waitLoadClick` L1546 | Сгенерировано | [logic::World_waitLoadClick](../crates/remains-logic/src/generated/block_22.rs#L1100) | Native control flow with dynamic properties. |
| 1 | `fe.World.waitLoadClick` L1546 | Перенесено | [logic::world_wait_load_click](../crates/remains-logic/src/native/world.rs#L627) | Start animating and show the continue-click prompt on the load screen. |
| 1 | `fe.graph.BackObj.onoff` L177 | Сгенерировано | [logic::BackObj_onoff](../crates/remains-logic/src/generated/block_17.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.graph.BackObj.onoff` L177 | Перенесено | [logic::back_obj_onoff](../crates/remains-logic/src/native/graphics.rs#L174) | Switch background object frame across visual, erase, and light layers. |
| 1 | `fe.graph.Displ.anim` L92 | Сгенерировано | [logic::Displ_anim](../crates/remains-logic/src/generated/block_17.rs#L55) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Displ.anim` L92 | Перенесено | [logic::displ_anim](../crates/remains-logic/src/native/graphics.rs#L201) | Advance menu displacement waves, blink timer, weapon bob, rings, and lightning. |
| 1 | `fe.graph.Grafon.allProgress` L258 | Сгенерировано | [logic::Grafon_allProgress](../crates/remains-logic/src/generated/block_17.rs#L401) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.allProgress` L258 | Перенесено | [logic::grafon_all_progress](../crates/remains-logic/src/native/graphics.rs#L308) | Average progressLoad across all registered graphics loaders. |
| 1 | `fe.graph.Grafon.createCursor` L277 | Сгенерировано | [logic::Grafon_createCursor](../crates/remains-logic/src/generated/block_17.rs#L442) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.createCursor` L277 | Перенесено | [logic::grafon_create_cursor](../crates/remains-logic/src/native/graphics.rs#L323) | Instantiate a cursor bitmap class and register it with Mouse. |
| 1 | `fe.graph.Grafon.decal` L1235 | Сгенерировано | [logic::Grafon_decal](../crates/remains-logic/src/generated/block_17.rs#L780) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.decal` L1235 | Перенесено | [logic::grafon_decal](../crates/remains-logic/src/native/graphics.rs#L526) | Stamp an erase and/or color decal onto frontBmp while preserving alpha. |
| 1 | `fe.graph.Grafon.drawSats` L909 | Сгенерировано | [logic::Grafon_drawSats](../crates/remains-logic/src/generated/block_17.rs#L748) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.drawSats` L909 | Перенесено | [logic::grafon_draw_sats](../crates/remains-logic/src/native/graphics.rs#L506) | Clear satsBmp and snapshot the current visual container into it. |
| 1 | `fe.graph.Grafon.getObj` L289 | Сгенерировано | [logic::Grafon_getObj](../crates/remains-logic/src/generated/block_17.rs#L489) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.getObj` L289 | Перенесено | [logic::grafon_get_obj](../crates/remains-logic/src/native/graphics.rs#L347) | Look up a resource object by name from the specified graphics loader. |
| 1 | `fe.graph.Grafon.gwall` L1298 | Сгенерировано | [logic::Grafon_gwall](../crates/remains-logic/src/generated/block_17.rs#L1161) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.gwall` L1298 | Перенесено | [logic::grafon_gwall](../crates/remains-logic/src/native/graphics.rs#L635) | Draw a ground-wall tile clip onto frontBmp at the given tile grid position. |
| 1 | `fe.graph.Grafon.onSats` L915 | Сгенерировано | [logic::Grafon_onSats](../crates/remains-logic/src/generated/block_17.rs#L763) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.onSats` L915 | Перенесено | [logic::grafon_on_sats](../crates/remains-logic/src/native/graphics.rs#L517) | Toggle visibility between cached sats bitmap and live object layer 2. |
| 1 | `fe.graph.Grafon.paint` L1307 | Сгенерировано | [logic::Grafon_paint](../crates/remains-logic/src/generated/block_17.rs#L1195) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.paint` L1307 | Перенесено | [logic::grafon_paint](../crates/remains-logic/src/native/graphics.rs#L651) | Stamp a brush stroke onto backBmp while preserving the region's alpha channel. |
| 1 | `fe.graph.Grafon.setFonSize` L311 | Сгенерировано | [logic::Grafon_setFonSize](../crates/remains-logic/src/generated/block_17.rs#L512) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.setFonSize` L311 | Перенесено | [logic::grafon_set_fon_size](../crates/remains-logic/src/native/graphics.rs#L357) | Position and scale the background display object to cover the viewport. |
| 1 | `fe.graph.Grafon.setLight` L669 | Сгенерировано | [logic::Grafon_setLight](../crates/remains-logic/src/generated/block_17.rs#L613) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.setLight` L669 | Перенесено | [logic::grafon_set_light](../crates/remains-logic/src/native/graphics.rs#L425) | Rasterize per-tile visibility alpha into the light BitmapData. |
| 1 | `fe.graph.Grafon.setMCT` L740 | Сгенерировано | [logic::Grafon_setMCT](../crates/remains-logic/src/generated/block_17.rs#L692) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.setMCT` L740 | Перенесено | [logic::grafon_set_mct](../crates/remains-logic/src/native/graphics.rs#L476) | Set the four corner sub-clip frames from tile kont or pont indices. |
| 1 | `fe.graph.Grafon.specEffect` L1368 | Сгенерировано | [logic::Grafon_specEffect](../crates/remains-logic/src/generated/block_17.rs#L1429) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.specEffect` L1368 | Перенесено | [logic::grafon_spec_effect](../crates/remains-logic/src/native/graphics.rs#L726) | Apply or clear screen-space color-matrix and blur filters. |
| 1 | `fe.graph.Grafon.warShadow` L341 | Сгенерировано | [logic::Grafon_warShadow](../crates/remains-logic/src/generated/block_17.rs#L593) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.warShadow` L341 | Перенесено | [logic::grafon_war_shadow](../crates/remains-logic/src/native/graphics.rs#L401) | Toggle light layer color transform and blend mode for infravision. |
| 1 | `fe.graph.Part.Part` L61 | Сгенерировано | [logic::Part_Part](../crates/remains-logic/src/generated/block_17.rs#L1657) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Part.Part` L61 | Перенесено | [logic::part_ctor](../crates/remains-logic/src/native/graphics.rs#L753) | Empty constructor for Part display objects. |
| 1 | `fe.graph.Part.blit` L102 | Сгенерировано | [logic::Part_blit](../crates/remains-logic/src/generated/block_17.rs#L1663) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Part.blit` L102 | Перенесено | [logic::part_blit](../crates/remains-logic/src/native/graphics.rs#L758) | Copy the requested horizontal frame strip from blitData into visData. |
| 1 | `fe.graph.Part.initVis` L109 | Сгенерировано | [logic::Part_initVis](../crates/remains-logic/src/generated/block_17.rs#L1685) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Part.initVis` L109 | Перенесено | [logic::part_init_vis](../crates/remains-logic/src/native/graphics.rs#L776) | Instantiate a Part MovieClip, pick its frame/playback mode, and apply transform. |
| 1 | `fe.inter.Appear.chBut` L345 | Сгенерировано | [logic::Appear_chBut](../crates/remains-logic/src/generated/block_19.rs#L334) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Appear.chBut` L345 | Перенесено | [logic::appear_ch_but](../crates/remains-logic/src/native/ui.rs#L471) | Cycle eye or hair style index with wrap-around and redraw preview. |
| 1 | `fe.inter.Appear.changeHair1` L338 | Сгенерировано | [logic::Appear_changeHair1](../crates/remains-logic/src/generated/block_19.rs#L312) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Appear.changeHair1` L338 | Перенесено | [logic::appear_change_hair1](../crates/remains-logic/src/native/ui.rs#L462) | Toggle hair layer visibility and redraw character preview. |
| 1 | `fe.inter.Appear.funcOff` L163 | Сгенерировано | [logic::Appear_funcOff](../crates/remains-logic/src/generated/block_19.rs#L128) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Appear.funcOff` L163 | Перенесено | [logic::appear_func_off](../crates/remains-logic/src/native/ui.rs#L417) | Remove event listeners from all appearance dialog controls if attached. |
| 1 | `fe.inter.Appear.funcOn` L142 | Сгенерировано | [logic::Appear_funcOn](../crates/remains-logic/src/generated/block_19.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Appear.funcOn` L142 | Перенесено | [logic::appear_func_on](../crates/remains-logic/src/native/ui.rs#L410) | Register event listeners on all appearance dialog controls. |
| 1 | `fe.inter.Appear.setColors` L219 | Сгенерировано | [logic::Appear_setColors](../crates/remains-logic/src/generated/block_19.rs#L258) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Appear.setColors` L219 | Перенесено | [logic::appear_set_colors](../crates/remains-logic/src/native/ui.rs#L433) | Sync color pickers and hair checkbox from stored values. |
| 1 | `fe.inter.Appear.setRGB` L305 | Сгенерировано | [logic::Appear_setRGB](../crates/remains-logic/src/generated/block_19.rs#L284) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Appear.setRGB` L305 | Перенесено | [logic::appear_set_rgb](../crates/remains-logic/src/native/ui.rs#L448) | Update R/G/B offset readout labels from the active color transform. |
| 1 | `fe.inter.Camera.setKoord` L98 | Перенесено | [data::screen_position](../crates/remains-data/src/classes/playback.rs#L32) | Transform both coordinates using the view zoom and offsets. |
| 1 | `fe.inter.Consol.off` L151 | Сгенерировано | [logic::Consol_off](../crates/remains-logic/src/generated/block_18.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Consol.off` L151 | Перенесено | [logic::consol_off](../crates/remains-logic/src/native/input.rs#L125) | Hide the console by setting visoff to true. |
| 1 | `fe.inter.Ctr.checkKey` L443 | Сгенерировано | [logic::Ctr_checkKey](../crates/remains-logic/src/generated/block_18.rs#L361) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.checkKey` L443 | Перенесено | [logic::ctr_check_key](../crates/remains-logic/src/native/input.rs#L239) | Clear any existing a1/a2 binding matching the given key string. |
| 1 | `fe.inter.Ctr.clearAll` L317 | Сгенерировано | [logic::Ctr_clearAll](../crates/remains-logic/src/generated/block_18.rs#L11) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.clearAll` L317 | Перенесено | [logic::ctr_clear_all](../crates/remains-logic/src/native/input.rs#L131) | Clear all held action key flags to false. |
| 1 | `fe.inter.Ctr.gotoDef` L389 | Сгенерировано | [logic::Ctr_gotoDef](../crates/remains-logic/src/generated/block_18.rs#L216) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.gotoDef` L389 | Перенесено | [logic::ctr_goto_def](../crates/remains-logic/src/native/input.rs#L196) | Populate keyObj and keyIds from default bindings in keyXML. |
| 1 | `fe.inter.Ctr.onKeyboardUpEvent` L777 | Сгенерировано | [logic::Ctr_onKeyboardUpEvent](../crates/remains-logic/src/generated/block_18.rs#L714) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.onKeyboardUpEvent` L777 | Перенесено | [logic::ctr_on_keyboard_up_event](../crates/remains-logic/src/native/input.rs#L380) | Clear keyDowns, release bound action, and reset double-tap timer. |
| 1 | `fe.inter.Ctr.onMiddleMouseUp1` L616 | Сгенерировано | [logic::Ctr_onMiddleMouseUp1](../crates/remains-logic/src/generated/block_18.rs#L700) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.onMiddleMouseUp1` L616 | Перенесено | [logic::ctr_on_middle_mouse_up1](../crates/remains-logic/src/native/input.rs#L374) | Release the action bound to the middle mouse button. |
| 1 | `fe.inter.Ctr.onMouseMove1` L514 | Сгенерировано | [logic::Ctr_onMouseMove1](../crates/remains-logic/src/generated/block_18.rs#L596) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.onMouseMove1` L514 | Перенесено | [logic::ctr_on_mouse_move1](../crates/remains-logic/src/native/input.rs#L315) | Update camera target coordinates and GUI hover fades from mouse position. |
| 1 | `fe.inter.Ctr.onMouseUp1` L560 | Сгенерировано | [logic::Ctr_onMouseUp1](../crates/remains-logic/src/generated/block_18.rs#L665) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.onMouseUp1` L560 | Перенесено | [logic::ctr_on_mouse_up1](../crates/remains-logic/src/native/input.rs#L357) | Release the action bound to the left mouse button. |
| 1 | `fe.inter.Ctr.onRightMouse` L568 | Сгенерировано | [logic::Ctr_onRightMouse](../crates/remains-logic/src/generated/block_18.rs#L679) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.onRightMouse` L568 | Перенесено | [logic::ctr_on_right_mouse](../crates/remains-logic/src/native/input.rs#L363) | No-op right mouse button handler. |
| 1 | `fe.inter.Ctr.onRightMouseUp1` L591 | Сгенерировано | [logic::Ctr_onRightMouseUp1](../crates/remains-logic/src/generated/block_18.rs#L686) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.onRightMouseUp1` L591 | Перенесено | [logic::ctr_on_right_mouse_up1](../crates/remains-logic/src/native/input.rs#L368) | Release the action bound to the right mouse button. |
| 1 | `fe.inter.Ctr.permissKey` L488 | Сгенерировано | [logic::Ctr_permissKey](../crates/remains-logic/src/generated/block_18.rs#L482) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.permissKey` L488 | Перенесено | [logic::ctr_permiss_key](../crates/remains-logic/src/native/input.rs#L289) | Return whether a key code is allowed to be bound by the user. |
| 1 | `fe.inter.Ctr.requestKey` L497 | Сгенерировано | [logic::Ctr_requestKey](../crates/remains-logic/src/generated/block_18.rs#L574) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.requestKey` L497 | Перенесено | [logic::ctr_request_key](../crates/remains-logic/src/native/input.rs#L295) | Begin waiting for a key press and store the callback function. |
| 1 | `fe.inter.Ctr.requestOk` L504 | Сгенерировано | [logic::Ctr_requestOk](../crates/remains-logic/src/generated/block_18.rs#L584) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.requestOk` L504 | Перенесено | [logic::ctr_request_ok](../crates/remains-logic/src/native/input.rs#L304) | Record the captured key binding and invoke setkeyFun if set. |
| 1 | `fe.inter.Ctr.retKey` L466 | Сгенерировано | [logic::Ctr_retKey](../crates/remains-logic/src/generated/block_18.rs#L409) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.retKey` L466 | Перенесено | [logic::ctr_ret_key](../crates/remains-logic/src/native/input.rs#L262) | Format the display label for a bound action id. |
| 1 | `fe.inter.Ctr.save` L411 | Сгенерировано | [logic::Ctr_save](../crates/remains-logic/src/generated/block_18.rs#L322) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.save` L411 | Перенесено | [logic::ctr_save](../crates/remains-logic/src/native/input.rs#L224) | Snapshot keyIds into a new Array of {a1, a2} binding objects. |
| 1 | `fe.inter.Ctr.setKeyboard` L323 | Сгенерировано | [logic::Ctr_setKeyboard](../crates/remains-logic/src/generated/block_18.rs#L118) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.setKeyboard` L323 | Перенесено | [logic::ctr_set_keyboard](../crates/remains-logic/src/native/input.rs#L137) | Map QWERTY/AZERTY key fields based on keyboardMode. |
| 1 | `fe.inter.Ctr.step` L341 | Сгенерировано | [logic::Ctr_step](../crates/remains-logic/src/generated/block_18.rs#L135) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.step` L341 | Перенесено | [logic::ctr_step](../crates/remains-logic/src/native/input.rs#L157) | Advance double-tap timers and expire scroll-wheel bindings. |
| 1 | `fe.inter.Ctr.updateKeys` L372 | Сгенерировано | [logic::Ctr_updateKeys](../crates/remains-logic/src/generated/block_18.rs#L188) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.updateKeys` L372 | Перенесено | [logic::ctr_update_keys](../crates/remains-logic/src/native/input.rs#L179) | Rebuild the keys lookup table from keyObj bindings (a1 and a2). |
| 1 | `fe.inter.GUI.allOff` L762 | Сгенерировано | [logic::GUI_allOff](../crates/remains-logic/src/generated/block_19.rs#L645) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.allOff` L762 | Перенесено | [logic::gui_all_off](../crates/remains-logic/src/native/ui.rs#L588) | Deactivate the HUD and hide all bar, text, effect, and boss widgets. |
| 1 | `fe.inter.GUI.diflock` L1497 | Сгенерировано | [logic::GUI_diflock](../crates/remains-logic/src/generated/block_19.rs#L1515) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.diflock` L1497 | Перенесено | [logic::gui_diflock](../crates/remains-logic/src/native/ui.rs#L873) | Format a lockpick chance percentage with difficulty color span. |
| 1 | `fe.inter.GUI.hpBarBoss` L1694 | Сгенерировано | [logic::GUI_hpBarBoss](../crates/remains-logic/src/generated/block_19.rs#L1613) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.hpBarBoss` L1694 | Перенесено | [logic::gui_hp_bar_boss](../crates/remains-logic/src/native/ui.rs#L903) | Show or hide the boss HP bar and update its fill scale. |
| 1 | `fe.inter.GUI.hpBarOnOff` L757 | Сгенерировано | [logic::GUI_hpBarOnOff](../crates/remains-logic/src/generated/block_19.rs#L618) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.hpBarOnOff` L757 | Перенесено | [logic::gui_hp_bar_on_off](../crates/remains-logic/src/native/ui.rs#L575) | Toggle visibility of HP, mana, and XP bars respecting active flag. |
| 1 | `fe.inter.GUI.remStr` L1641 | Сгенерировано | [logic::GUI_remStr](../crates/remains-logic/src/generated/block_19.rs#L1579) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.remStr` L1641 | Перенесено | [logic::gui_rem_str](../crates/remains-logic/src/native/ui.rs#L880) | Remove the oldest line from the info log and decrement line count. |
| 1 | `fe.inter.GUI.resizeScreen` L308 | Сгенерировано | [logic::GUI_resizeScreen](../crates/remains-logic/src/generated/block_19.rs#L441) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.resizeScreen` L308 | Перенесено | [logic::gui_resize_screen](../crates/remains-logic/src/native/ui.rs#L509) | Reposition and scale HUD, message box, dialogue, and overlays. |
| 1 | `fe.inter.GUI.scrollClick` L1735 | Сгенерировано | [logic::GUI_scrollClick](../crates/remains-logic/src/generated/block_19.rs#L1638) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.scrollClick` L1735 | Перенесено | [logic::gui_scroll_click](../crates/remains-logic/src/native/ui.rs#L916) | Clear controller input flags and stop mouse event propagation. |
| 1 | `fe.inter.GUI.setEffects` L1141 | Сгенерировано | [logic::GUI_setEffects](../crates/remains-logic/src/generated/block_19.rs#L1139) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setEffects` L1141 | Перенесено | [logic::gui_set_effects](../crates/remains-logic/src/native/ui.rs#L758) | Populate HUD status effect slots for cut, poison, shit, and active effects. |
| 1 | `fe.inter.GUI.setHolder` L778 | Сгенерировано | [logic::GUI_setHolder](../crates/remains-logic/src/generated/block_19.rs#L723) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setHolder` L778 | Перенесено | [logic::gui_set_holder](../crates/remains-logic/src/native/ui.rs#L603) | Format the current weapon magazine and reserve ammo HTML readout. |
| 1 | `fe.inter.GUI.setHp` L936 | Сгенерировано | [logic::GUI_setHp](../crates/remains-logic/src/generated/block_19.rs#L917) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setHp` L936 | Перенесено | [logic::gui_set_hp](../crates/remains-logic/src/native/ui.rs#L676) | Update HP, heal preview, radiation, low-HP pulse, and drad alpha. |
| 1 | `fe.inter.GUI.setOd` L886 | Сгенерировано | [logic::GUI_setOd](../crates/remains-logic/src/generated/block_19.rs#L869) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setOd` L886 | Перенесено | [logic::gui_set_od](../crates/remains-logic/src/native/ui.rs#L647) | Update action-point bar visibility, timer, and current/preview scales. |
| 1 | `fe.inter.GUI.setOtstup` L1064 | Сгенерировано | [logic::GUI_setOtstup](../crates/remains-logic/src/generated/block_19.rs#L1102) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setOtstup` L1064 | Перенесено | [logic::gui_set_otstup](../crates/remains-logic/src/native/ui.rs#L737) | Adjust vertical offsets for item and mana indicators. |
| 1 | `fe.inter.GUI.setSats` L2111 | Сгенерировано | [logic::GUI_setSats](../crates/remains-logic/src/generated/block_19.rs#L1656) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setSats` L2111 | Перенесено | [logic::gui_set_sats](../crates/remains-logic/src/native/ui.rs#L925) | Toggle SATS overlay visibility respecting GUI active flag. |
| 1 | `fe.inter.GUI.setStatus` L655 | Сгенерировано | [logic::GUI_setStatus](../crates/remains-logic/src/generated/block_19.rs#L592) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setStatus` L655 | Перенесено | [logic::gui_set_status](../crates/remains-logic/src/native/ui.rs#L564) | Update status indicator visibility unless disabled by nomed trigger. |
| 1 | `fe.inter.GUI.setXp` L1058 | Сгенерировано | [logic::GUI_setXp](../crates/remains-logic/src/generated/block_19.rs#L1072) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setXp` L1058 | Перенесено | [logic::gui_set_xp](../crates/remains-logic/src/native/ui.rs#L725) | Update the XP bar horizontal scale from current level progress. |
| 1 | `fe.inter.PipBuck.assignKey` L431 | Сгенерировано | [logic::PipBuck_assignKey](../crates/remains-logic/src/generated/block_20.rs#L163) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.assignKey` L431 | Перенесено | [logic::pipbuck_assign_key](../crates/remains-logic/src/native/pipbuck.rs#L199) | Forward hotkey assignment to the inventory page while PipBuck is active. |
| 1 | `fe.inter.PipBuck.helpShow` L443 | Сгенерировано | [logic::PipBuck_helpShow](../crates/remains-logic/src/generated/block_20.rs#L180) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.helpShow` L443 | Перенесено | [logic::pipbuck_help_show](../crates/remains-logic/src/native/pipbuck.rs#L212) | Show the PipBuck help tooltip with `helpText`. |
| 1 | `fe.inter.PipBuck.helpUnshow` L449 | Сгенерировано | [logic::PipBuck_helpUnshow](../crates/remains-logic/src/generated/block_20.rs#L193) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.helpUnshow` L449 | Перенесено | [logic::pipbuck_help_unshow](../crates/remains-logic/src/native/pipbuck.rs#L217) | Hide the PipBuck help tooltip. |
| 1 | `fe.inter.PipBuck.massShow` L454 | Сгенерировано | [logic::PipBuck_massShow](../crates/remains-logic/src/generated/block_20.rs#L201) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.massShow` L454 | Перенесено | [logic::pipbuck_mass_show](../crates/remains-logic/src/native/pipbuck.rs#L224) | Show the PipBuck help tooltip with `massText`. |
| 1 | `fe.inter.PipBuck.massUnshow` L460 | Сгенерировано | [logic::PipBuck_massUnshow](../crates/remains-logic/src/generated/block_20.rs#L214) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.massUnshow` L460 | Перенесено | [logic::pipbuck_mass_unshow](../crates/remains-logic/src/native/pipbuck.rs#L229) | Hide the PipBuck mass tooltip. |
| 1 | `fe.inter.PipBuck.med` L577 | Сгенерировано | [logic::PipBuck_med](../crates/remains-logic/src/generated/block_20.rs#L295) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.med` L577 | Перенесено | [logic::pipbuck_med](../crates/remains-logic/src/native/pipbuck.rs#L255) | Return the CSS color class for a medical ratio (<25% red, <50% orange). |
| 1 | `fe.inter.PipBuck.resizeScreen` L348 | Сгенерировано | [logic::PipBuck_resizeScreen](../crates/remains-logic/src/generated/block_20.rs#L79) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.resizeScreen` L348 | Перенесено | [logic::pipbuck_resize_screen](../crates/remains-logic/src/native/pipbuck.rs#L167) | Center or scale the PipBuck visual container for the screen size. |
| 1 | `fe.inter.PipBuck.ritem3` L564 | Сгенерировано | [logic::PipBuck_ritem3](../crates/remains-logic/src/generated/block_20.rs#L222) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.ritem3` L564 | Перенесено | [logic::pipbuck_ritem3](../crates/remains-logic/src/native/pipbuck.rs#L236) | Update a right-hand PipBuck item slot with rounded current/max mass HTML. |
| 1 | `fe.inter.PipBuck.setArmor` L590 | Сгенерировано | [logic::PipBuck_setArmor](../crates/remains-logic/src/generated/block_20.rs#L319) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.setArmor` L590 | Перенесено | [logic::pipbuck_set_armor](../crates/remains-logic/src/native/pipbuck.rs#L262) | Record the equipped armor ID and look up its `hideMane` XML flag. |
| 1 | `fe.inter.PipBuck.setButtons` L200 | Сгенерировано | [logic::PipBuck_setButtons](../crates/remains-logic/src/generated/block_20.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.setButtons` L200 | Перенесено | [logic::pipbuck_set_buttons](../crates/remains-logic/src/native/pipbuck.rs#L142) | Highlight the active PipBuck tab button and group pages 6..=9 under tab 4. |
| 1 | `fe.inter.PipPage.addVar` L208 | Сгенерировано | [logic::PipPage_addVar](../crates/remains-logic/src/generated/block_20.rs#L519) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.addVar` L208 | Перенесено | [logic::pippage_add_var](../crates/remains-logic/src/native/pipbuck.rs#L321) | Substitute `#1`..`#5` placeholders with XML `s1`..`s5` attributes in yellow spans. |
| 1 | `fe.inter.PipPage.blue` L203 | Сгенерировано | [logic::PipPage_blue](../crates/remains-logic/src/generated/block_20.rs#L504) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.blue` L203 | Перенесено | [logic::pippage_blue](../crates/remains-logic/src/native/pipbuck.rs#L316) | Wrap text in a blue PipBuck span. |
| 1 | `fe.inter.PipPage.checkCat` L1605 | Сгенерировано | [logic::PipPage_checkCat](../crates/remains-logic/src/generated/block_20.rs#L840) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.checkCat` L1605 | Перенесено | [logic::pippage_check_cat](../crates/remains-logic/src/native/pipbuck.rs#L489) | Check whether a category matches `curTip` (wildcard empty/null, string, or array). |
| 1 | `fe.inter.PipPage.checkQuest` L1496 | Сгенерировано | [logic::PipPage_checkQuest](../crates/remains-logic/src/generated/block_20.rs#L682) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.checkQuest` L1496 | Перенесено | [logic::pippage_check_quest](../crates/remains-logic/src/native/pipbuck.rs#L407) | Verify quest XML prerequisites for land access, trigger state, and skill level. |
| 1 | `fe.inter.PipPage.itemClick` L960 | Сгенерировано | [logic::PipPage_itemClick](../crates/remains-logic/src/generated/block_20.rs#L668) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.itemClick` L960 | Перенесено | [logic::pippage_item_click](../crates/remains-logic/src/native/pipbuck.rs#L397) | No-op base hook for PipPage subclasses. |
| 1 | `fe.inter.PipPage.itemRightClick` L964 | Сгенерировано | [logic::PipPage_itemRightClick](../crates/remains-logic/src/generated/block_20.rs#L675) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.itemRightClick` L964 | Перенесено | [logic::pippage_item_right_click](../crates/remains-logic/src/native/pipbuck.rs#L402) | No-op base hook for PipPage subclasses. |
| 1 | `fe.inter.PipPage.mass` L198 | Сгенерировано | [logic::PipPage_mass](../crates/remains-logic/src/generated/block_20.rs#L489) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.mass` L198 | Перенесено | [logic::pippage_mass](../crates/remains-logic/src/native/pipbuck.rs#L311) | Wrap text in a mass-colored PipBuck span. |
| 1 | `fe.inter.PipPage.pink` L193 | Сгенерировано | [logic::PipPage_pink](../crates/remains-logic/src/generated/block_20.rs#L474) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.pink` L193 | Перенесено | [logic::pippage_pink](../crates/remains-logic/src/native/pipbuck.rs#L306) | Wrap text in a pink PipBuck span. |
| 1 | `fe.inter.PipPage.red` L188 | Сгенерировано | [logic::PipPage_red](../crates/remains-logic/src/generated/block_20.rs#L459) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.red` L188 | Перенесено | [logic::pippage_red](../crates/remains-logic/src/native/pipbuck.rs#L301) | Wrap text in a red PipBuck span. |
| 1 | `fe.inter.PipPage.scroll` L1662 | Сгенерировано | [logic::PipPage_scroll](../crates/remains-logic/src/generated/block_20.rs#L878) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.scroll` L1662 | Перенесено | [logic::pippage_scroll](../crates/remains-logic/src/native/pipbuck.rs#L509) | No-op base hook for PipPage subclasses. |
| 1 | `fe.inter.PipPage.selCat` L1581 | Сгенерировано | [logic::PipPage_selCat](../crates/remains-logic/src/generated/block_20.rs#L768) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.selCat` L1581 | Перенесено | [logic::pippage_sel_cat](../crates/remains-logic/src/native/pipbuck.rs#L454) | Highlight the selected category button and resolve `curTip` from `tips[page2][n]`. |
| 1 | `fe.inter.PipPage.setButtons` L881 | Сгенерировано | [logic::PipPage_setButtons](../crates/remains-logic/src/generated/block_20.rs#L578) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.setButtons` L881 | Перенесено | [logic::pippage_set_buttons](../crates/remains-logic/src/native/pipbuck.rs#L346) | Update frames for the five sub-page tab buttons using `page2` and `signs`. |
| 1 | `fe.inter.PipPage.setSigns` L947 | Сгенерировано | [logic::PipPage_setSigns](../crates/remains-logic/src/generated/block_20.rs#L642) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.setSigns` L947 | Перенесено | [logic::pippage_set_signs](../crates/remains-logic/src/native/pipbuck.rs#L381) | Reset the six sub-page notification flags to zero. |
| 1 | `fe.inter.PipPage.setStatItem` L952 | Сгенерировано | [logic::PipPage_setStatItem](../crates/remains-logic/src/generated/block_20.rs#L652) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.setStatItem` L952 | Перенесено | [logic::pippage_set_stat_item](../crates/remains-logic/src/native/pipbuck.rs#L387) | No-op base hook for PipPage subclasses. |
| 1 | `fe.inter.PipPage.setStyle` L154 | Сгенерировано | [logic::PipPage_setStyle](../crates/remains-logic/src/generated/block_20.rs#L360) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.setStyle` L154 | Перенесено | [logic::pippage_set_style](../crates/remains-logic/src/native/pipbuck.rs#L283) | Build and attach the standard PipBuck CSS StyleSheet to a TextField. |
| 1 | `fe.inter.PipPage.setSubPages` L943 | Сгенерировано | [logic::PipPage_setSubPages](../crates/remains-logic/src/generated/block_20.rs#L637) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.setSubPages` L943 | Перенесено | [logic::pippage_set_sub_pages](../crates/remains-logic/src/native/pipbuck.rs#L376) | No-op base hook for PipPage subclasses. |
| 1 | `fe.inter.PipPage.statInfo` L956 | Сгенерировано | [logic::PipPage_statInfo](../crates/remains-logic/src/generated/block_20.rs#L661) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.statInfo` L956 | Перенесено | [logic::pippage_stat_info](../crates/remains-logic/src/native/pipbuck.rs#L392) | No-op base hook for PipPage subclasses. |
| 1 | `fe.inter.PipPage.step` L1666 | Сгенерировано | [logic::PipPage_step](../crates/remains-logic/src/generated/block_20.rs#L885) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.step` L1666 | Перенесено | [logic::pippage_step](../crates/remains-logic/src/native/pipbuck.rs#L514) | No-op base hook for PipPage subclasses. |
| 1 | `fe.inter.PipPage.yel` L183 | Сгенерировано | [logic::PipPage_yel](../crates/remains-logic/src/generated/block_20.rs#L444) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.yel` L183 | Перенесено | [logic::pippage_yel](../crates/remains-logic/src/native/pipbuck.rs#L296) | Wrap text in a yellow PipBuck span. |
| 1 | `fe.inter.PipPageInfo.funCenter` L810 | Сгенерировано | [logic::PipPageInfo_funCenter](../crates/remains-logic/src/generated/block_21.rs#L144) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageInfo.funCenter` L810 | Перенесено | [logic::info_fun_center](../crates/remains-logic/src/native/pipbuck_pages.rs#L101) | Center the visible map on the player marker. |
| 1 | `fe.inter.PipPageInfo.funWMapClick` L852 | Сгенерировано | [logic::PipPageInfo_funWMapClick](../crates/remains-logic/src/generated/block_21.rs#L278) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageInfo.funWMapClick` L852 | Перенесено | [logic::info_fun_wmap_click](../crates/remains-logic/src/native/pipbuck_pages.rs#L153) | Trace the clicked world-map marker's name. |
| 1 | `fe.inter.PipPageInfo.funWMapOver` L857 | Сгенерировано | [logic::PipPageInfo_funWMapOver](../crates/remains-logic/src/generated/block_21.rs#L289) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageInfo.funWMapOver` L857 | Перенесено | [logic::info_fun_wmap_over](../crates/remains-logic/src/native/pipbuck_pages.rs#L161) | No-op hover handler for world-map markers. |
| 1 | `fe.inter.PipPageInfo.getParam` L461 | Сгенерировано | [logic::PipPageInfo_getParam](../crates/remains-logic/src/generated/block_21.rs#L27) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageInfo.getParam` L461 | Перенесено | [logic::info_get_param](../crates/remains-logic/src/native/pipbuck_pages.rs#L74) | Read an XML attribute from a child tag with optional fallback node. |
| 1 | `fe.inter.PipPageInfo.isKol` L295 | Сгенерировано | [logic::PipPageInfo_isKol](../crates/remains-logic/src/generated/block_21.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageInfo.isKol` L295 | Перенесено | [logic::info_is_kol](../crates/remains-logic/src/native/pipbuck_pages.rs#L66) | Check whether an item has non-negative quantity or belongs to category "1". |
| 1 | `fe.inter.PipPageInfo.onMouseDown` L787 | Сгенерировано | [logic::PipPageInfo_onMouseDown](../crates/remains-logic/src/generated/block_21.rs#L132) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageInfo.onMouseDown` L787 | Перенесено | [logic::info_on_mouse_down](../crates/remains-logic/src/native/pipbuck_pages.rs#L93) | Start dragging the visible map container. |
| 1 | `fe.inter.PipPageInfo.setMapSize` L816 | Сгенерировано | [logic::PipPageInfo_setMapSize](../crates/remains-logic/src/generated/block_21.rs#L177) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageInfo.setMapSize` L816 | Перенесено | [logic::info_set_map_size](../crates/remains-logic/src/native/pipbuck_pages.rs#L117) | Clamp map scale, rescale map around a pivot, and reposition player marker. |
| 1 | `fe.inter.PipPageInv.step` L717 | Сгенерировано | [logic::PipPageInv_step](../crates/remains-logic/src/generated/block_21.rs#L296) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageInv.step` L717 | Перенесено | [logic::inv_step](../crates/remains-logic/src/native/pipbuck_pages.rs#L166) | Advance hover timer and clear new-item marker once it expires. |
| 1 | `fe.inter.PipPageMed.setStatItem` L197 | Сгенерировано | [logic::PipPageMed_setStatItem](../crates/remains-logic/src/generated/block_21.rs#L354) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageMed.setStatItem` L197 | Перенесено | [logic::med_set_stat_item](../crates/remains-logic/src/native/pipbuck_pages.rs#L201) | Populate a medical list row MovieClip from an entry object. |
| 1 | `fe.inter.PipPageOpt.selectHandler` L729 | Сгенерировано | [logic::PipPageOpt_selectHandler](../crates/remains-logic/src/generated/block_21.rs#L448) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageOpt.selectHandler` L729 | Перенесено | [logic::opt_select_handler](../crates/remains-logic/src/native/pipbuck_pages.rs#L268) | Trigger loading of the selected options file. |
| 1 | `fe.inter.PipPageOpt.setVisKey` L434 | Сгенерировано | [logic::PipPageOpt_setVisKey](../crates/remains-logic/src/generated/block_21.rs#L405) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageOpt.setVisKey` L434 | Перенесено | [logic::opt_set_vis_key](../crates/remains-logic/src/native/pipbuck_pages.rs#L239) | Display a key binding label or fall back to a key frame. |
| 1 | `fe.inter.PipPageStat.unselSkill` L759 | Сгенерировано | [logic::PipPageStat_unselSkill](../crates/remains-logic/src/generated/block_21.rs#L456) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageStat.unselSkill` L759 | Перенесено | [logic::stat_unsel_skill](../crates/remains-logic/src/native/pipbuck_pages.rs#L275) | Decrement a skill's allocated level and refund one skill point. |
| 1 | `fe.inter.PipPageVault.checkAmmo` L244 | Сгенерировано | [logic::PipPageVault_checkAmmo](../crates/remains-logic/src/generated/block_21.rs#L495) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageVault.checkAmmo` L244 | Перенесено | [logic::vault_check_ammo](../crates/remains-logic/src/native/pipbuck_pages.rs#L296) | Check whether an ammo item matches any compatible weapon in inventory. |
| 1 | `fe.inter.PipPageVault.nsClick` L209 | Сгенерировано | [logic::PipPageVault_nsClick](../crates/remains-logic/src/generated/block_21.rs#L487) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageVault.nsClick` L209 | Перенесено | [logic::vault_ns_click](../crates/remains-logic/src/native/pipbuck_pages.rs#L290) | Stop propagation of a vault mouse click event. |
| 1 | `fe.inter.PipPageVend.nsClick` L746 | Сгенерировано | [logic::PipPageVend_nsClick](../crates/remains-logic/src/generated/block_21.rs#L656) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageVend.nsClick` L746 | Перенесено | [logic::vend_ns_click](../crates/remains-logic/src/native/pipbuck_pages.rs#L361) | Stop propagation of a vendor mouse click event. |
| 1 | `fe.inter.PipPageVend.unselBuy` L725 | Сгенерировано | [logic::PipPageVend_unselBuy](../crates/remains-logic/src/generated/block_21.rs#L577) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageVend.unselBuy` L725 | Перенесено | [logic::vend_unsel_buy](../crates/remains-logic/src/native/pipbuck_pages.rs#L331) | Remove selected quantity from a vendor row and adjust total buy/sell price. |
| 1 | `fe.inter.PipPageWork.setStatItem` L285 | Сгенерировано | [logic::PipPageWork_setStatItem](../crates/remains-logic/src/generated/block_21.rs#L664) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageWork.setStatItem` L285 | Перенесено | [logic::work_set_stat_item](../crates/remains-logic/src/native/pipbuck_pages.rs#L367) | Populate a workbench list row MovieClip according to the active sub-page. |
| 1 | `fe.inter.Sats.drawUnit` L358 | Сгенерировано | [logic::Sats_drawUnit](../crates/remains-logic/src/generated/block_19.rs#L1727) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Sats.drawUnit` L358 | Перенесено | [logic::sats_draw_unit](../crates/remains-logic/src/native/ui.rs#L957) | Snapshot a unit visual into a tinted clickable bitmap MovieClip. |
| 1 | `fe.inter.Sats.getReady` L295 | Сгенерировано | [logic::Sats_getReady](../crates/remains-logic/src/generated/block_19.rs#L1671) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Sats.getReady` L295 | Перенесено | [logic::sats_get_ready](../crates/remains-logic/src/native/ui.rs#L941) | Return whether the head of the SATS queue is ready to fire. |
| 1 | `fe.inter.Sats.mOut` L409 | Сгенерировано | [logic::Sats_mOut](../crates/remains-logic/src/generated/block_19.rs#L1914) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Sats.mOut` L409 | Перенесено | [logic::sats_m_out](../crates/remains-logic/src/native/ui.rs#L1017) | Clear SATS target highlight and hide its info tooltip on pointer exit. |
| 1 | `fe.inter.Sats.mOver` L392 | Сгенерировано | [logic::Sats_mOver](../crates/remains-logic/src/generated/block_19.rs#L1855) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Sats.mOver` L392 | Перенесено | [logic::sats_m_over](../crates/remains-logic/src/native/ui.rs#L1012) | Highlight a SATS target clip and reveal its info tooltip on hover. |
| 1 | `fe.inter.Sats.offUnits` L426 | Сгенерировано | [logic::Sats_offUnits](../crates/remains-logic/src/generated/block_19.rs#L1973) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Sats.offUnits` L426 | Перенесено | [logic::sats_off_units](../crates/remains-logic/src/native/ui.rs#L1022) | Remove SATS unit overlays, detach listeners, and hide queue reticles. |
| 1 | `fe.inter.SatsCel.run` L50 | Сгенерировано | [logic::SatsCel_run](../crates/remains-logic/src/generated/block_19.rs#L2031) | Native control flow with dynamic properties. |
| 1 | `fe.inter.SatsCel.run` L50 | Перенесено | [logic::sats_cel_run](../crates/remains-logic/src/native/ui.rs#L1059) | Sync a SATS target reticle to the center of its linked unit. |
| 1 | `fe.inter.Stand.itemOut` L570 | Сгенерировано | [logic::Stand_itemOut](../crates/remains-logic/src/generated/block_19.rs#L2214) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Stand.itemOut` L570 | Перенесено | [logic::stand_item_out](../crates/remains-logic/src/native/ui.rs#L1168) | Hide the stand item info tooltip on pointer exit. |
| 1 | `fe.inter.Stand.resizeScreen` L642 | Сгенерировано | [logic::Stand_resizeScreen](../crates/remains-logic/src/generated/block_19.rs#L2222) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Stand.resizeScreen` L642 | Перенесено | [logic::stand_resize_screen](../crates/remains-logic/src/native/ui.rs#L1174) | Center or uniformly scale the weapon stand viewport. |
| 1 | `fe.inter.Stand.setButtons` L479 | Сгенерировано | [logic::Stand_setButtons](../crates/remains-logic/src/generated/block_19.rs#L2179) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Stand.setButtons` L479 | Перенесено | [logic::stand_set_buttons](../crates/remains-logic/src/native/ui.rs#L1141) | Highlight the active stand page tab button. |
| 1 | `fe.inter.Stand.showWeapon` L422 | Сгенерировано | [logic::Stand_showWeapon](../crates/remains-logic/src/generated/block_19.rs#L2058) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Stand.showWeapon` L422 | Перенесено | [logic::stand_show_weapon](../crates/remains-logic/src/native/ui.rs#L1079) | Configure weapon slot visuals, stars, filters, and dim state. |
| 1 | `fe.loc.Area.save` L246 | Перенесено | [data::save](../crates/remains-data/src/classes/objects.rs#L209) | Persist only the enabled flag. |
| 1 | `fe.loc.Area.setSize` L372 | Перенесено | [data::set_size](../crates/remains-data/src/classes/objects.rs#L197) | Areas are anchored at the lower left corner. |
| 1 | `fe.loc.Bonus.save` L58 | Перенесено | [data::save](../crates/remains-data/src/classes/objects.rs#L226) | Persist the pickup state. |
| 1 | `fe.loc.Bonus.setSize` L49 | Перенесено | [data::set_size](../crates/remains-data/src/classes/objects.rs#L216) | Pickup bounds are centered around the point. |
| 1 | `fe.loc.Box.addVisual` L460 | Сгенерировано | [logic::Box_addVisual](../crates/remains-logic/src/generated/block_06.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.addVisual` L460 | Перенесено | [logic::box_add_visual](../crates/remains-logic/src/native/box_obj.rs#L194) | Attach box shadow and visual display objects to active room layers. |
| 1 | `fe.loc.Box.attDoor` L689 | Сгенерировано | [logic::Box_attDoor](../crates/remains-logic/src/generated/block_06.rs#L87) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.attDoor` L689 | Перенесено | [logic::box_att_door](../crates/remains-logic/src/native/box_obj.rs#L225) | Check whether units or floor objects block a closing door, activating overlapping mines. |
| 1 | `fe.loc.Box.attMoln` L724 | Сгенерировано | [logic::Box_attMoln](../crates/remains-logic/src/generated/block_06.rs#L274) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.attMoln` L724 | Перенесено | [logic::box_att_moln](../crates/remains-logic/src/native/box_obj.rs#L263) | Strike every active unit overlapping this electrified box. |
| 1 | `fe.loc.Box.checkShelf` L1183 | Сгенерировано | [logic::Box_checkShelf](../crates/remains-logic/src/generated/block_06.rs#L426) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.checkShelf` L1183 | Перенесено | [logic::box_check_shelf](../crates/remains-logic/src/native/box_obj.rs#L320) | Find the first supporting shelf box crossed by a downward step from Y2. |
| 1 | `fe.loc.Box.checkShelf` L1183 | Частично | [sim::run](../crates/remains-sim/src/objects.rs#L75) | Solid cells, one-way tops and resting boxes. |
| 1 | `fe.loc.Box.collisionTile` L1248 | Сгенерировано | [logic::Box_collisionTile](../crates/remains-logic/src/generated/block_06.rs#L549) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.collisionTile` L1248 | Перенесено | [logic::box_collision_tile](../crates/remains-logic/src/native/box_obj.rs#L339) | Test whether a shifted box collides with a solid or shelf tile. |
| 1 | `fe.loc.Box.collisionTile` L1248 | Частично | [sim::run](../crates/remains-sim/src/objects.rs#L75) | Solid cells, one-way tops and resting boxes. |
| 1 | `fe.loc.Box.forces` L883 | Сгенерировано | [logic::Box_forces](../crates/remains-logic/src/generated/block_06.rs#L340) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.forces` L883 | Перенесено | [logic::box_forces](../crates/remains-logic/src/native/box_obj.rs#L279) | Apply gravity and water/levitation damping to a box. |
| 1 | `fe.loc.Box.forces` L883 | Частично | [sim::tick](../crates/remains-sim/src/objects.rs#L43) | Physical motion, excluding levitation, damage and effects. |
| 1 | `fe.loc.Box.remVisual` L496 | Сгенерировано | [logic::Box_remVisual](../crates/remains-logic/src/generated/block_06.rs#L54) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.remVisual` L496 | Перенесено | [logic::box_rem_visual](../crates/remains-logic/src/native/box_obj.rs#L218) | Detach box visual and shadow display objects from their parents. |
| 1 | `fe.loc.Box.runVis` L1236 | Сгенерировано | [logic::Box_runVis](../crates/remains-logic/src/generated/block_06.rs#L525) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.runVis` L1236 | Перенесено | [logic::box_run_vis](../crates/remains-logic/src/native/box_obj.rs#L325) | Synchronize visual and shadow sprite positions with box coordinates. |
| 1 | `fe.loc.CheckPoint.addVisual` L146 | Сгенерировано | [logic::CheckPoint_addVisual](../crates/remains-logic/src/generated/block_06.rs#L670) | Native control flow with dynamic properties. |
| 1 | `fe.loc.CheckPoint.addVisual` L146 | Перенесено | [logic::check_point_add_visual](../crates/remains-logic/src/native/box_obj.rs#L381) | Attach checkpoint visual display object when not hidden. |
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
| 1 | `fe.loc.Land.createMap` L1104 | Перенесено | [data::create_map](../crates/remains-data/src/classes/terrain.rs#L160) | One transparent pixel per cell across the exclusive land bounds. |
| 1 | `fe.loc.Land.drawMap` L1478 | Перенесено | [data::draw_map](../crates/remains-data/src/classes/terrain.rs#L184) | Layer zero in X/Y order. Room painting is supplied by Location. |
| 1 | `fe.loc.Land.getAll` L1497 | Перенесено | [data::total](../crates/remains-data/src/classes/terrain.rs#L216) | Sum each occupied room in X/Y/Z order. |
| 1 | `fe.loc.Land.prepareRooms` L153 | Перенесено | [data::prepare_rooms](../crates/remains-data/src/classes/terrain.rs#L155) | Retain source order including duplicate template names. |
| 1 | `fe.loc.Land.saveObjs` L1155 | Перенесено | [data::save_objects](../crates/remains-data/src/classes/terrain.rs#L221) | Delegate to each location except on random lands. |
| 1 | `fe.loc.LandAct.calcProbs` L252 | Перенесено | [data::count_trials](../crates/remains-data/src/classes/campaign.rs#L39) | A defined trigger counts even when its value is zero. |
| 1 | `fe.loc.LandAct.load` L278 | Перенесено | [data::load](../crates/remains-data/src/classes/campaign.rs#L27) | Restore present fields without revoking access granted by the map. |
| 1 | `fe.loc.LandAct.save` L267 | Перенесено | [data::save](../crates/remains-data/src/classes/campaign.rs#L16) | Checkpoint, land stage and progress flags. |
| 1 | `fe.loc.LandLoader.ioErrorHandler` L81 | Перенесено | [data::io_error](../crates/remains-data/src/classes/playback.rs#L51) | Append a single line without discarding earlier messages. |
| 1 | `fe.loc.Location.addEnSpawn` L912 | Сгенерировано | [logic::Location_addEnSpawn](../crates/remains-logic/src/generated/block_05.rs#L59) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.addEnSpawn` L912 | Перенесено | [logic::location_add_en_spawn](../crates/remains-logic/src/native/location.rs#L237) | Register an enemy spawn point in world or tile coordinates. |
| 1 | `fe.loc.Location.addPlayer` L340 | Сгенерировано | [logic::Location_addPlayer](../crates/remains-logic/src/generated/block_05.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.addPlayer` L340 | Перенесено | [logic::location_add_player](../crates/remains-logic/src/native/location.rs#L210) | Register player and default pet on location. |
| 1 | `fe.loc.Location.addSignPost` L902 | Сгенерировано | [logic::Location_addSignPost](../crates/remains-logic/src/generated/block_05.rs#L23) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.addSignPost` L902 | Перенесено | [logic::location_add_sign_post](../crates/remains-logic/src/native/location.rs#L221) | Create and place a signpost MovieClip at tile coords. |
| 1 | `fe.loc.Location.budilo` L2826 | Сгенерировано | [logic::Location_budilo](../crates/remains-logic/src/generated/block_05.rs#L3161) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.budilo` L2826 | Перенесено | [logic::location_budilo](../crates/remains-logic/src/native/location.rs#L1028) | Alert nearby idle units within hearing range of a noise point. |
| 1 | `fe.loc.Location.collisionUnit` L2321 | Сгенерировано | [logic::Location_collisionUnit](../crates/remains-logic/src/generated/block_05.rs#L2466) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.collisionUnit` L2321 | Перенесено | [logic::location_collision_unit](../crates/remains-logic/src/native/location.rs#L826) | Check whether a unit bounding box intersects any solid tile. |
| 1 | `fe.loc.Location.colorFilter` L711 | Перенесено | [import::color_filter](../crates/remains-import/src/textures.rs#L119) | RGB multipliers for all named presets and the identity fallback. |
| 1 | `fe.loc.Location.drawMapObj` L2788 | Сгенерировано | [logic::Location_drawMapObj](../crates/remains-logic/src/generated/block_05.rs#L3005) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.drawMapObj` L2788 | Перенесено | [logic::location_draw_map_obj](../crates/remains-logic/src/native/location.rs#L987) | Rasterize an object's footprint onto a minimap bitmap. |
| 1 | `fe.loc.Location.electroCheck` L2852 | Сгенерировано | [logic::Location_electroCheck](../crates/remains-logic/src/generated/block_05.rs#L3304) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.electroCheck` L2852 | Перенесено | [logic::location_electro_check](../crates/remains-logic/src/native/location.rs#L1059) | Recompute maximum active electro damage from closed boxes. |
| 1 | `fe.loc.Location.getAbsTile` L2312 | Сгенерировано | [logic::Location_getAbsTile](../crates/remains-logic/src/generated/block_05.rs#L2395) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.getAbsTile` L2312 | Перенесено | [logic::location_get_abs_tile](../crates/remains-logic/src/native/location.rs#L803) | Return the tile at world pixel coordinates or fallback tile. |
| 1 | `fe.loc.Location.getTile` L2303 | Сгенерировано | [logic::Location_getTile](../crates/remains-logic/src/generated/block_05.rs#L2351) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.getTile` L2303 | Перенесено | [logic::location_get_tile](../crates/remains-logic/src/native/location.rs#L792) | Return the tile at grid indices or fallback sentinel tile. |
| 1 | `fe.loc.Location.insKontur` L2432 | Сгенерировано | [logic::Location_insKontur](../crates/remains-logic/src/generated/block_05.rs#L2605) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.insKontur` L2432 | Перенесено | [logic::location_ins_kontur](../crates/remains-logic/src/native/location.rs#L886) | Classify contour corner orientation code from neighbor flags. |
| 1 | `fe.loc.Location.isAct` L2225 | Сгенерировано | [logic::Location_isAct](../crates/remains-logic/src/generated/block_05.rs#L2330) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.isAct` L2225 | Перенесено | [logic::location_is_act](../crates/remains-logic/src/native/location.rs#L780) | Return whether a unit is active (pets always active, else sost < 4). |
| 1 | `fe.loc.Location.lighting2` L3214 | Сгенерировано | [logic::Location_lighting2](../crates/remains-logic/src/generated/block_05.rs#L3370) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.lighting2` L3214 | Перенесено | [logic::location_lighting2](../crates/remains-logic/src/native/location.rs#L1091) | Step interior tile visibility and write updated alpha pixels. |
| 1 | `fe.loc.Location.mainFrame` L975 | Сгенерировано | [logic::Location_mainFrame](../crates/remains-logic/src/generated/block_05.rs#L249) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.mainFrame` L975 | Перенесено | [logic::location_main_frame](../crates/remains-logic/src/native/location.rs#L302) | Update border tiles along all four room edges. |
| 1 | `fe.loc.Location.newGrenade` L3463 | Сгенерировано | [logic::Location_newGrenade](../crates/remains-logic/src/generated/block_05.rs#L3484) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.newGrenade` L3463 | Перенесено | [logic::location_new_grenade](../crates/remains-logic/src/native/location.rs#L1159) | Store grenade in slot 0 or all empty slots 1..10. |
| 1 | `fe.loc.Location.randomCid` L1712 | Сгенерировано | [logic::Location_randomCid](../crates/remains-logic/src/generated/block_05.rs#L1493) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.randomCid` L1712 | Перенесено | [logic::location_random_cid](../crates/remains-logic/src/native/location.rs#L591) | Pick a random subtype/variant ID for a unit or mine archetype. |
| 1 | `fe.loc.Location.randomUnit` L1411 | Сгенерировано | [logic::Location_randomUnit](../crates/remains-logic/src/generated/block_05.rs#L459) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.randomUnit` L1411 | Перенесено | [logic::location_random_unit](../crates/remains-logic/src/native/location.rs#L374) | Pick a random enemy or trap archetype for this location. |
| 1 | `fe.loc.Location.remGrenade` L3482 | Сгенерировано | [logic::Location_remGrenade](../crates/remains-logic/src/generated/block_05.rs#L3531) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.remGrenade` L3482 | Перенесено | [logic::location_rem_grenade](../crates/remains-logic/src/native/location.rs#L1176) | Clear grenade from slot 0 or all matching slots 1..10. |
| 1 | `fe.loc.Location.resetUnits` L2220 | Сгенерировано | [logic::Location_resetUnits](../crates/remains-logic/src/generated/block_05.rs#L2316) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.resetUnits` L2220 | Перенесено | [logic::location_reset_units](../crates/remains-logic/src/native/location.rs#L771) | Filter location units list to keep only active units. |
| 1 | `fe.loc.Location.robocellActivate` L2865 | Сгенерировано | [logic::Location_robocellActivate](../crates/remains-logic/src/generated/block_05.rs#L3343) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.robocellActivate` L2865 | Перенесено | [logic::location_robocell_activate](../crates/remains-logic/src/native/location.rs#L1080) | Trigger robot generation on all robocell interactables. |
| 1 | `fe.loc.Location.setKolEn` L1031 | Сгенерировано | [logic::Location_setKolEn](../crates/remains-logic/src/generated/block_05.rs#L386) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.setKolEn` L1031 | Перенесено | [logic::location_set_kol_en](../crates/remains-logic/src/native/location.rs#L352) | Roll enemy spawn counts for a slot or global spawner. |
| 1 | `fe.loc.Location.setNoObj` L934 | Сгенерировано | [logic::Location_setNoObj](../crates/remains-logic/src/generated/block_05.rs#L129) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.setNoObj` L934 | Перенесено | [logic::location_set_no_obj](../crates/remains-logic/src/native/location.rs#L259) | Mark horizontal and vertical tile spans as unplaceable. |
| 1 | `fe.loc.Location.showSign` L3453 | Сгенерировано | [logic::Location_showSign](../crates/remains-logic/src/generated/block_05.rs#L3467) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.showSign` L3453 | Перенесено | [logic::location_show_sign](../crates/remains-logic/src/native/location.rs#L1149) | Toggle visibility on all signposts and store sign_vis state. |
| 1 | `fe.loc.Location.testTile` L2661 | Сгенерировано | [logic::Location_testTile](../crates/remains-logic/src/generated/block_05.rs#L2894) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.testTile` L2661 | Перенесено | [logic::location_test_tile](../crates/remains-logic/src/native/location.rs#L937) | Test whether a tile is clear of obstacles and living solid units. |
| 1 | `fe.loc.Location.uslBontur` L2467 | Сгенерировано | [logic::Location_uslBontur](../crates/remains-logic/src/generated/block_05.rs#L2782) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.uslBontur` L2467 | Перенесено | [logic::location_usl_bontur](../crates/remains-logic/src/native/location.rs#L920) | Test whether a cell matches back wall filter, is solid, or has a shelf. |
| 1 | `fe.loc.Location.uslKontur` L2449 | Сгенерировано | [logic::Location_uslKontur](../crates/remains-logic/src/generated/block_05.rs#L2654) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.uslKontur` L2449 | Перенесено | [logic::location_usl_kontur](../crates/remains-logic/src/native/location.rs#L894) | Test whether a cell is out of bounds, solid wall, or has a door. |
| 1 | `fe.loc.Location.uslPontur` L2458 | Сгенерировано | [logic::Location_uslPontur](../crates/remains-logic/src/generated/block_05.rs#L2718) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.uslPontur` L2458 | Перенесено | [logic::location_usl_pontur](../crates/remains-logic/src/native/location.rs#L907) | Test whether a cell is out of bounds, has a back wall, or has a shelf. |
| 1 | `fe.loc.Loot.checkShelf` L511 | Сгенерировано | [logic::Loot_checkShelf](../crates/remains-logic/src/generated/block_06.rs#L721) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Loot.checkShelf` L511 | Перенесено | [logic::loot_check_shelf](../crates/remains-logic/src/native/box_obj.rs#L403) | Find the first supporting non-wall shelf box crossed by a downward step from Y. |
| 1 | `fe.loc.Loot.shine` L262 | Сгенерировано | [logic::Loot_shine](../crates/remains-logic/src/generated/block_06.rs#L699) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Loot.shine` L262 | Перенесено | [logic::loot_shine](../crates/remains-logic/src/native/box_obj.rs#L392) | Spawn a hardlight lootShine overlay on the loot visual sprite. |
| 1 | `fe.loc.Probation.checkAllCon` L158 | Сгенерировано | [logic::Probation_checkAllCon](../crates/remains-logic/src/generated/block_06.rs#L827) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Probation.checkAllCon` L158 | Перенесено | [logic::probation_check_all_con](../crates/remains-logic/src/native/box_obj.rs#L408) | Evaluate all XML box, unit, and wave completion conditions. |
| 1 | `fe.loc.Probation.resetWave` L368 | Сгенерировано | [logic::Probation_resetWave](../crates/remains-logic/src/generated/block_06.rs#L995) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Probation.resetWave` L368 | Перенесено | [logic::probation_reset_wave](../crates/remains-logic/src/native/box_obj.rs#L471) | Stop the active wave and disable all wave-spawned units. |
| 1 | `fe.loc.Quest.inc` L292 | Перенесено | [data::increment](../crates/remains-data/src/classes/campaign.rs#L71) | Apply signed item changes to the task and each matching child. |
| 1 | `fe.loc.Quest.isResult` L549 | Перенесено | [data::reveal_results](../crates/remains-data/src/classes/campaign.rs#L84) | Reveal result steps only after all preceding steps finish. |
| 1 | `fe.loc.Quest.save` L271 | Перенесено | [data::save](../crates/remains-data/src/classes/campaign.rs#L110) | Preserve child progress by identifier for QuestLog::add. |
| 1 | `fe.loc.Quest.showSub` L590 | Перенесено | [data::show_child](../crates/remains-data/src/classes/campaign.rs#L97) | Ignore absent or empty child identifiers. |
| 1 | `fe.loc.Tile.getMaxY` L309 | Перенесено | [data::surface_y](../crates/remains-data/src/classes/terrain.rs#L85) | Flat and sloped tiles with clamped edges. |
| 1 | `fe.loc.Tile.hole` L258 | Перенесено | [data::hole](../crates/remains-data/src/classes/terrain.rs#L99) | Report whether clearing the cell removed solid geometry. |
| 1 | `fe.loc.Tile.inForm` L115 | Перенесено | [data::apply_form](../crates/remains-data/src/classes/terrain.rs#L53) | Apply the foreground, background, both sprites, geometry and durability. |
| 1 | `fe.loc.Tile.mainFrame` L297 | Перенесено | [data::main_frame](../crates/remains-data/src/classes/terrain.rs#L122) | Border cell using the selected base material. |
| 1 | `fe.loc.Tile.setZForm` L279 | Перенесено | [data::set_quarter](../crates/remains-data/src/classes/terrain.rs#L113) | Quarter-height cut with the original opacity change. |
| 1 | `fe.loc.Tile.udar` L338 | Перенесено | [data::damage](../crates/remains-data/src/classes/terrain.rs#L104) | Threshold equality permits damage. Destruction is handled by the caller. |
| 1 | `fe.loc.Tile.updVisi` L269 | Перенесено | [data::update_visibility](../crates/remains-data/src/classes/terrain.rs#L137) | Visibility increases by a tenth and drops immediately to lower targets. |
| 1 | `fe.loc.Trap.addVisual` L118 | Сгенерировано | [logic::Trap_addVisual](../crates/remains-logic/src/generated/block_06.rs#L1013) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Trap.addVisual` L118 | Перенесено | [logic::trap_add_visual](../crates/remains-logic/src/native/box_obj.rs#L484) | Attach primary and secondary trap visual display objects to room layers. |
| 1 | `fe.rooms.Rooms.Rooms` L2778 | Перенесено | [data::new](../crates/remains-data/src/classes/terrain.rs#L6) | Register the 29 named banks using local resource keys. |
| 1 | `fe.serv.BlitAnim.restart` L3735 | Перенесено | [data::restart](../crates/remains-data/src/classes/playback.rs#L5) | Clear stop and restore the first frame. |
| 1 | `fe.serv.BlitAnim.setStab` L3741 | Перенесено | [data::set_stab](../crates/remains-data/src/classes/playback.rs#L11) | Manual frame selection uses an absolute fraction. |
| 1 | `fe.serv.BlitAnim.step` L3715 | Перенесено | [data::step](../crates/remains-data/src/classes/playback.rs#L16) | Preserve fractional overshoot until the next tick. |
| 1 | `fe.serv.Interact.getChance` L1248 | Сгенерировано | [logic::Interact_getChance](../crates/remains-logic/src/generated/block_07.rs#L24) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Interact.getChance` L1248 | Перенесено | [logic::interact_get_chance](../crates/remains-logic/src/native/items.rs#L222) | Look up lockpick unlock chance for a difficulty delta. |
| 1 | `fe.serv.Interact.moveTo` L1889 | Сгенерировано | [logic::Interact_moveTo](../crates/remains-logic/src/generated/block_07.rs#L65) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Interact.moveTo` L1889 | Перенесено | [logic::interact_move_to](../crates/remains-logic/src/native/items.rs#L248) | Transition a moving interactable toward the requested movement state. |
| 1 | `fe.serv.Interact.off` L1547 | Сгенерировано | [logic::Interact_off](../crates/remains-logic/src/generated/block_07.rs#L57) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Interact.off` L1547 | Перенесено | [logic::interact_off](../crates/remains-logic/src/native/items.rs#L240) | Deactivate an interactable object and clear its lock state. |
| 1 | `fe.serv.Interact.receipt` L1955 | Сгенерировано | [logic::Interact_receipt](../crates/remains-logic/src/generated/block_07.rs#L235) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Interact.receipt` L1955 | Перенесено | [logic::interact_receipt](../crates/remains-logic/src/native/items.rs#L270) | Mark an interactable container as looted. |
| 1 | `fe.serv.Interact.save` L599 | Сгенерировано | [logic::Interact_save](../crates/remains-logic/src/generated/block_07.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Interact.save` L599 | Перенесено | [logic::interact_save](../crates/remains-logic/src/native/items.rs#L203) | Copy interactable save state properties into an output object. |
| 1 | `fe.serv.Item.getMultPrice` L376 | Сгенерировано | [logic::Item_getMultPrice](../crates/remains-logic/src/generated/block_07.rs#L415) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Item.getMultPrice` L376 | Перенесено | [logic::item_get_mult_price](../crates/remains-logic/src/native/items.rs#L351) | Compute the item's sell-to-buy price multiplier. |
| 1 | `fe.serv.Item.getPrice` L350 | Сгенерировано | [logic::Item_getPrice](../crates/remains-logic/src/generated/block_07.rs#L317) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Item.getPrice` L350 | Перенесено | [logic::item_get_price](../crates/remains-logic/src/native/items.rs#L303) | Calculate an item's price from XML base/variant price and multipliers. |
| 1 | `fe.serv.Item.itemTip` L314 | Сгенерировано | [logic::Item_itemTip](../crates/remains-logic/src/generated/block_07.rs#L241) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Item.itemTip` L314 | Перенесено | [logic::item_item_tip](../crates/remains-logic/src/native/items.rs#L276) | Resolve an item's XML definition and category tip from AllData. |
| 1 | `fe.serv.Item.save` L522 | Сгенерировано | [logic::Item_save](../crates/remains-logic/src/generated/block_07.rs#L448) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Item.save` L522 | Перенесено | [logic::item_save](../crates/remains-logic/src/native/items.rs#L365) | Serialize an item's save properties into a plain object. |
| 1 | `fe.serv.Item.trade` L536 | Сгенерировано | [logic::Item_trade](../crates/remains-logic/src/generated/block_07.rs#L466) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Item.trade` L536 | Перенесено | [logic::item_trade](../crates/remains-logic/src/native/items.rs#L379) | Commit a pending trade quantity by subtracting `bou` from `kol`. |
| 1 | `fe.serv.LootGen.getRandom` L117 | Сгенерировано | [logic::LootGen_getRandom](../crates/remains-logic/src/generated/block_07.rs#L808) | Native control flow with dynamic properties. |
| 1 | `fe.serv.LootGen.getRandom` L117 | Перенесено | [logic::loot_gen_get_random](../crates/remains-logic/src/native/items.rs#L542) | Pick a weighted random loot id matching optional filters. |
| 1 | `fe.serv.LootGen.init` L29 | Сгенерировано | [logic::LootGen_init](../crates/remains-logic/src/generated/block_07.rs#L482) | Native control flow with dynamic properties. |
| 1 | `fe.serv.LootGen.init` L29 | Перенесено | [logic::loot_gen_init](../crates/remains-logic/src/native/items.rs#L388) | Build categorized cumulative loot tables from AllData XML. |
| 1 | `fe.serv.LootGen.isrnd` L1062 | Сгенерировано | [logic::LootGen_isrnd](../crates/remains-logic/src/generated/block_07.rs#L1027) | Native control flow with dynamic properties. |
| 1 | `fe.serv.LootGen.isrnd` L1062 | Перенесено | [logic::loot_gen_isrnd](../crates/remains-logic/src/native/items.rs#L629) | Return true with the specified probability (default 0.5). |
| 1 | `fe.serv.NPC.landing` L197 | Сгенерировано | [logic::NPC_landing](../crates/remains-logic/src/generated/block_07.rs#L1083) | Native control flow with dynamic properties. |
| 1 | `fe.serv.NPC.landing` L197 | Перенесено | [logic::npc_landing](../crates/remains-logic/src/native/items.rs#L657) | Reset `calam` NPC reputation when landing. |
| 1 | `fe.serv.NPC.save` L95 | Сгенерировано | [logic::NPC_save](../crates/remains-logic/src/generated/block_07.rs#L1042) | Native control flow with dynamic properties. |
| 1 | `fe.serv.NPC.save` L95 | Перенесено | [logic::npc_save](../crates/remains-logic/src/native/items.rs#L635) | Save NPC reputation state into a plain object. |
| 1 | `fe.serv.NPC.setIco` L474 | Сгенерировано | [logic::NPC_setIco](../crates/remains-logic/src/generated/block_07.rs#L1091) | Native control flow with dynamic properties. |
| 1 | `fe.serv.NPC.setIco` L474 | Перенесено | [logic::npc_set_ico](../crates/remains-logic/src/native/items.rs#L665) | Switch the NPC owner's icon frame, ignoring runtime errors. |
| 1 | `fe.serv.NPC.setInter` L102 | Сгенерировано | [logic::NPC_setInter](../crates/remains-logic/src/generated/block_07.rs#L1054) | Native control flow with dynamic properties. |
| 1 | `fe.serv.NPC.setInter` L102 | Перенесено | [logic::npc_set_inter](../crates/remains-logic/src/native/items.rs#L641) | Configure interaction action timer for the `adoc` NPC. |
| 1 | `fe.serv.NPC.trig` L129 | Сгенерировано | [logic::NPC_trig](../crates/remains-logic/src/generated/block_07.rs#L1069) | Native control flow with dynamic properties. |
| 1 | `fe.serv.NPC.trig` L129 | Перенесено | [logic::npc_trig](../crates/remains-logic/src/native/items.rs#L650) | Look up a named game trigger value from World.w.game.triggers. |
| 1 | `fe.serv.Script.analiz` L64 | Сгенерировано | [logic::Script_analiz](../crates/remains-logic/src/generated/block_07.rs#L1121) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Script.analiz` L64 | Перенесено | [logic::script_analiz](../crates/remains-logic/src/native/items.rs#L685) | Parse a script XML action node and append it to `acts`. |
| 1 | `fe.serv.Vendor.reset` L258 | Сгенерировано | [logic::Vendor_reset](../crates/remains-logic/src/generated/block_07.rs#L1264) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Vendor.reset` L258 | Перенесено | [logic::vendor_reset](../crates/remains-logic/src/native/items.rs#L733) | Clear total bought amount and reset `bou` on all vendor buy entries. |
| 1 | `fe.unit.Armor.needComp` L350 | Сгенерировано | [logic::Armor_needComp](../crates/remains-logic/src/generated/block_08.rs#L60) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Armor.needComp` L350 | Перенесено | [logic::armor_need_comp](../crates/remains-logic/src/native/stats.rs#L398) | Return components needed for the next armor upgrade level. |
| 1 | `fe.unit.Armor.setArmor` L297 | Сгенерировано | [logic::Armor_setArmor](../crates/remains-logic/src/generated/block_08.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Armor.setArmor` L297 | Перенесено | [logic::armor_set_armor](../crates/remains-logic/src/native/stats.rs#L381) | Apply active armor stats scaled by durability to owner. |
| 1 | `fe.unit.Coord.rndOpened` L41 | Сгенерировано | [logic::Coord_rndOpened](../crates/remains-logic/src/generated/block_08.rs#L81) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Coord.rndOpened` L41 | Перенесено | [logic::coord_rnd_opened](../crates/remains-logic/src/native/stats.rs#L411) | Mark all slots opened then randomly close `kolClosed` slots. |
| 1 | `fe.unit.Effect.getXmlParam` L67 | Сгенерировано | [logic::Effect_getXmlParam](../crates/remains-logic/src/generated/block_10.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Effect.getXmlParam` L67 | Перенесено | [logic::effect_get_xml_param](../crates/remains-logic/src/native/player.rs#L246) | Populate effect properties from matching XML definition. |
| 1 | `fe.unit.Effect.visEff` L255 | Сгенерировано | [logic::Effect_visEff](../crates/remains-logic/src/generated/block_10.rs#L100) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Effect.visEff` L255 | Перенесено | [logic::effect_vis_eff](../crates/remains-logic/src/native/player.rs#L313) | Apply visual effects for shadow potion, inhibitor, and freezing. |
| 1 | `fe.unit.Invent.addAllAmmo` L1636 | Сгенерировано | [logic::Invent_addAllAmmo](../crates/remains-logic/src/generated/block_08.rs#L464) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Invent.addAllAmmo` L1636 | Перенесено | [logic::invent_add_all_ammo](../crates/remains-logic/src/native/stats.rs#L577) | Grant 10000 of every ammo and explosive item from `LootGen`. |
| 1 | `fe.unit.Invent.checkKol` L1410 | Сгенерировано | [logic::Invent_checkKol](../crates/remains-logic/src/generated/block_08.rs#L359) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Invent.checkKol` L1410 | Перенесено | [logic::invent_check_kol](../crates/remains-logic/src/native/stats.rs#L530) | Check whether inventory (plus vault at base) has enough stock. |
| 1 | `fe.unit.Invent.getKolAmmos` L1557 | Сгенерировано | [logic::Invent_getKolAmmos](../crates/remains-logic/src/generated/block_08.rs#L426) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Invent.getKolAmmos` L1557 | Перенесено | [logic::invent_get_kol_ammos](../crates/remains-logic/src/native/stats.rs#L558) | Reset and recount total ammo counts grouped by base type. |
| 1 | `fe.unit.Invent.getMed` L149 | Сгенерировано | [logic::Invent_getMed](../crates/remains-logic/src/generated/block_08.rs#L133) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Invent.getMed` L149 | Перенесено | [logic::invent_get_med](../crates/remains-logic/src/native/stats.rs#L448) | Find owned organ-healing item whose heal matches organ deficit. |
| 1 | `fe.unit.Invent.plusItem` L1348 | Сгенерировано | [logic::Invent_plusItem](../crates/remains-logic/src/generated/block_08.rs#L297) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Invent.plusItem` L1348 | Перенесено | [logic::invent_plus_item](../crates/remains-logic/src/native/stats.rs#L506) | Increment item count and update new-item badge and timestamp. |
| 1 | `fe.unit.Invent.save` L1782 | Сгенерировано | [logic::Invent_save](../crates/remains-logic/src/generated/block_08.rs#L502) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Invent.save` L1782 | Перенесено | [logic::invent_save](../crates/remains-logic/src/native/stats.rs#L586) | Serialize weapons, armors, favorites, items, vault, and equipment. |
| 1 | `fe.unit.Invent.takeScript` L1549 | Сгенерировано | [logic::Invent_takeScript](../crates/remains-logic/src/generated/block_08.rs#L406) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Invent.takeScript` L1549 | Перенесено | [logic::invent_take_script](../crates/remains-logic/src/native/stats.rs#L547) | Start the current land's item script for `id` if present. |
| 1 | `fe.unit.Mine.setVis` L248 | Сгенерировано | [logic::Mine_setVis](../crates/remains-logic/src/generated/block_10.rs#L167) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Mine.setVis` L248 | Перенесено | [logic::mine_set_vis](../crates/remains-logic/src/native/player.rs#L345) | Update mine visibility flags, sprite visibility, and alpha. |
| 1 | `fe.unit.Pers.checkHP` L1950 | Сгенерировано | [logic::Pers_checkHP](../crates/remains-logic/src/generated/block_08.rs#L1450) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.checkHP` L1950 | Перенесено | [logic::pers_check_hp](../crates/remains-logic/src/native/stats.rs#L883) | Clamp organ HP pools and mana down to their maximums. |
| 1 | `fe.unit.Pers.defaultParams` L842 | Сгенерировано | [logic::Pers_defaultParams](../crates/remains-logic/src/generated/block_08.rs#L820) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.defaultParams` L842 | Перенесено | [logic::pers_default_params](../crates/remains-logic/src/native/stats.rs#L695) | Reset baseline character stats, multipliers, and tables. |
| 1 | `fe.unit.Pers.dopusk` L2341 | Сгенерировано | [logic::Pers_dopusk](../crates/remains-logic/src/generated/block_08.rs#L1521) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.dopusk` L2341 | Перенесено | [logic::pers_dopusk](../crates/remains-logic/src/native/stats.rs#L914) | Return false if any vital organ HP is at or below `1.0`. |
| 1 | `fe.unit.Pers.getLockMaster` L2350 | Сгенерировано | [logic::Pers_getLockMaster](../crates/remains-logic/src/generated/block_08.rs#L1551) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.getLockMaster` L2350 | Перенесено | [logic::pers_get_lock_master](../crates/remains-logic/src/native/stats.rs#L924) | Return master threshold for lockpick (`1`) or hack (`2`). |
| 1 | `fe.unit.Pers.getLockTip` L2308 | Сгенерировано | [logic::Pers_getLockTip](../crates/remains-logic/src/generated/block_08.rs#L1490) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.getLockTip` L2308 | Перенесено | [logic::pers_get_lock_tip](../crates/remains-logic/src/native/stats.rs#L894) | Return effective skill rating for lock/interact type `1..=6`. |
| 1 | `fe.unit.Pers.getPostSkLevel` L1054 | Сгенерировано | [logic::Pers_getPostSkLevel](../crates/remains-logic/src/generated/block_08.rs#L1043) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.getPostSkLevel` L1054 | Перенесено | [logic::pers_get_post_sk_level](../crates/remains-logic/src/native/stats.rs#L756) | Compute post-skill level from `postSkTab` thresholds. |
| 1 | `fe.unit.Pers.getSkBonus` L1020 | Сгенерировано | [logic::Pers_getSkBonus](../crates/remains-logic/src/generated/block_08.rs#L995) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.getSkBonus` L1020 | Перенесено | [logic::pers_get_sk_bonus](../crates/remains-logic/src/native/stats.rs#L744) | Return bonus tier only on exact skill threshold values. |
| 1 | `fe.unit.Pers.getSkLevel` L995 | Сгенерировано | [logic::Pers_getSkLevel](../crates/remains-logic/src/generated/block_08.rs#L972) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.getSkLevel` L995 | Перенесено | [logic::pers_get_sk_level](../crates/remains-logic/src/native/stats.rs#L738) | Map skill points to tier `0..=5`. |
| 1 | `fe.unit.Pers.healAll` L1941 | Сгенерировано | [logic::Pers_healAll](../crates/remains-logic/src/generated/block_08.rs#L1440) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.healAll` L1941 | Перенесено | [logic::pers_heal_all](../crates/remains-logic/src/native/stats.rs#L872) | Restore all organ HP pools and mana to their maximums. |
| 1 | `fe.unit.Pers.setAllSt` L1600 | Сгенерировано | [logic::Pers_setAllSt](../crates/remains-logic/src/generated/block_08.rs#L1258) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.setAllSt` L1600 | Перенесено | [logic::pers_set_all_st](../crates/remains-logic/src/native/stats.rs#L830) | Recompute limb, blood, and mana injury stages `0..=4`. |
| 1 | `fe.unit.Pers.setBegFactor` L1571 | Сгенерировано | [logic::Pers_setBegFactor](../crates/remains-logic/src/generated/block_08.rs#L1166) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.setBegFactor` L1571 | Перенесено | [logic::pers_set_beg_factor](../crates/remains-logic/src/native/stats.rs#L789) | Record initial factor entry when its array is empty. |
| 1 | `fe.unit.Pers.setFactor` L1582 | Сгенерировано | [logic::Pers_setFactor](../crates/remains-logic/src/generated/block_08.rs#L1200) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.setFactor` L1582 | Перенесено | [logic::pers_set_factor](../crates/remains-logic/src/native/stats.rs#L801) | Append a non-identity stat modifier entry to `factor[name]`. |
| 1 | `fe.unit.Pers.setGlobalDif` L759 | Сгенерировано | [logic::Pers_setGlobalDif](../crates/remains-logic/src/generated/block_08.rs#L695) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.setGlobalDif` L759 | Перенесено | [logic::pers_set_global_dif](../crates/remains-logic/src/native/stats.rs#L668) | Apply global difficulty balance preset `0..=4`. |
| 1 | `fe.unit.Pers.setPonpon` L1609 | Сгенерировано | [logic::Pers_setPonpon](../crates/remains-logic/src/generated/block_08.rs#L1368) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.setPonpon` L1609 | Перенесено | [logic::pers_set_ponpon](../crates/remains-logic/src/native/stats.rs#L848) | Update paper-doll movie clip frames from injury stages. |
| 1 | `fe.unit.Pers.setRoboowl` L2363 | Сгенерировано | [logic::Pers_setRoboowl](../crates/remains-logic/src/generated/block_08.rs#L1569) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.setRoboowl` L2363 | Перенесено | [logic::pers_set_roboowl](../crates/remains-logic/src/native/stats.rs#L935) | Sync owl pet level, max HP, and HP ratio onto `Pers`. |
| 1 | `fe.unit.Pers.skillIsPost` L1045 | Сгенерировано | [logic::Pers_skillIsPost](../crates/remains-logic/src/generated/block_08.rs#L1018) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.skillIsPost` L1045 | Перенесено | [logic::pers_skill_is_post](../crates/remains-logic/src/native/stats.rs#L750) | Return whether the skill id is attack, defense, or knowl. |
| 1 | `fe.unit.Pers.xpProgress` L1142 | Сгенерировано | [logic::Pers_xpProgress](../crates/remains-logic/src/generated/block_08.rs#L1090) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.xpProgress` L1142 | Перенесено | [logic::pers_xp_progress](../crates/remains-logic/src/native/stats.rs#L775) | Compute cumulative XP required for `level`. |
| 1 | `fe.unit.Pers.xpProgress06` L1152 | Сгенерировано | [logic::Pers_xpProgress06](../crates/remains-logic/src/generated/block_08.rs#L1147) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.xpProgress06` L1152 | Перенесено | [logic::pers_xp_progress06](../crates/remains-logic/src/native/stats.rs#L782) | Compute legacy v0.6 cumulative XP required for `level`. |
| 1 | `fe.unit.Spell.cast_cryst` L322 | Сгенерировано | [logic::Spell_cast_cryst](../crates/remains-logic/src/generated/block_10.rs#L227) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Spell.cast_cryst` L322 | Перенесено | [logic::spell_cast_cryst](../crates/remains-logic/src/native/player.rs#L382) | Set crystal spell state and player cooldown timer. |
| 1 | `fe.unit.Spell.cast_mshit` L310 | Сгенерировано | [logic::Spell_cast_mshit](../crates/remains-logic/src/generated/block_10.rs#L199) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Spell.cast_mshit` L310 | Перенесено | [logic::spell_cast_mshit](../crates/remains-logic/src/native/player.rs#L365) | Assign magic shield HP on spell owner. |
| 1 | `fe.unit.Spell.step` L171 | Сгенерировано | [logic::Spell_step](../crates/remains-logic/src/generated/block_10.rs#L186) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Spell.step` L171 | Перенесено | [logic::spell_step](../crates/remains-logic/src/native/player.rs#L356) | Decrement active spell cooldown timer by one frame. |
| 1 | `fe.unit.Unit.animate` L2930 | Сгенерировано | [logic::Unit_animate](../crates/remains-logic/src/generated/block_09.rs#L1006) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.animate` L2930 | Перенесено | [logic::unit_animate](../crates/remains-logic/src/native/units.rs#L541) | Default no-op unit animation hook. |
| 1 | `fe.unit.Unit.blit` L2857 | Сгенерировано | [logic::Unit_blit](../crates/remains-logic/src/generated/block_09.rs#L978) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.blit` L2857 | Перенесено | [logic::unit_blit](../crates/remains-logic/src/native/units.rs#L527) | Copy the requested sprite-sheet frame cell into the unit's visual buffer. |
| 1 | `fe.unit.Unit.checkShelf` L2707 | Сгенерировано | [logic::Unit_checkShelf](../crates/remains-logic/src/generated/block_09.rs#L785) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.checkShelf` L2707 | Перенесено | [logic::unit_check_shelf](../crates/remains-logic/src/native/units.rs#L458) | Find the first supporting box shelf crossed by a vertical step. |
| 1 | `fe.unit.Unit.checkShelf` L2707 | Частично | [sim::move_y](../crates/remains-sim/src/lib.rs#L766) | One-way object tops in AIR order, including moving supports. |
| 1 | `fe.unit.Unit.checkTrig` L1497 | Сгенерировано | [logic::Unit_checkTrig](../crates/remains-logic/src/generated/block_09.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.checkTrig` L1497 | Перенесено | [logic::unit_check_trig](../crates/remains-logic/src/native/units.rs#L199) | Check whether a unit's spawn trigger and eco flag permit activation. |
| 1 | `fe.unit.Unit.collisionTile` L2562 | Сгенерировано | [logic::Unit_collisionTile](../crates/remains-logic/src/generated/block_09.rs#L621) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.collisionTile` L2562 | Перенесено | [logic::unit_collision_tile](../crates/remains-logic/src/native/units.rs#L410) | Test whether a unit collides with a tile given an offset. |
| 1 | `fe.unit.Unit.collisionTile` L2562 | Частично | [sim::blocked](../crates/remains-sim/src/lib.rs#L348) | Solid geometry only, no interactive objects. |
| 1 | `fe.unit.Unit.control` L1865 | Сгенерировано | [logic::Unit_control](../crates/remains-logic/src/generated/block_09.rs#L424) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.control` L1865 | Перенесено | [logic::unit_control](../crates/remains-logic/src/native/units.rs#L315) | Default no-op unit control hook. |
| 1 | `fe.unit.Unit.dopTest` L4054 | Сгенерировано | [logic::Unit_dopTest](../crates/remains-logic/src/generated/block_09.rs#L1300) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.dopTest` L4054 | Перенесено | [logic::unit_dop_test](../crates/remains-logic/src/native/units.rs#L677) | Default bullet hit acceptance hook. |
| 1 | `fe.unit.Unit.emergence` L1908 | Сгенерировано | [logic::Unit_emergence](../crates/remains-logic/src/generated/block_09.rs#L429) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.emergence` L1908 | Перенесено | [logic::unit_emergence](../crates/remains-logic/src/native/units.rs#L320) | Initialize emergence timer and duration in frames. |
| 1 | `fe.unit.Unit.err` L1754 | Сгенерировано | [logic::Unit_err](../crates/remains-logic/src/generated/block_09.rs#L415) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.err` L1754 | Перенесено | [logic::unit_err](../crates/remains-logic/src/native/units.rs#L309) | Format an error description string with the unit's name. |
| 1 | `fe.unit.Unit.hack` L4290 | Сгенерировано | [logic::Unit_hack](../crates/remains-logic/src/generated/block_09.rs#L1401) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.hack` L4290 | Перенесено | [logic::unit_hack](../crates/remains-logic/src/native/units.rs#L708) | Default no-op unit hack hook. |
| 1 | `fe.unit.Unit.incStat` L4499 | Сгенерировано | [logic::Unit_incStat](../crates/remains-logic/src/generated/block_09.rs#L1408) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.incStat` L4499 | Перенесено | [logic::unit_inc_stat](../crates/remains-logic/src/native/units.rs#L713) | Increment the frag counter trigger for this unit's identifier. |
| 1 | `fe.unit.Unit.isMeet` L4514 | Сгенерировано | [logic::Unit_isMeet](../crates/remains-logic/src/generated/block_09.rs#L1440) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.isMeet` L4514 | Перенесено | [logic::unit_is_meet](../crates/remains-logic/src/native/units.rs#L728) | Check whether another unit is active and present in the same location. |
| 1 | `fe.unit.Unit.isNoResBoss` L1741 | Сгенерировано | [logic::Unit_isNoResBoss](../crates/remains-logic/src/generated/block_09.rs#L362) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.isNoResBoss` L1741 | Перенесено | [logic::unit_is_no_res_boss](../crates/remains-logic/src/native/units.rs#L284) | Return whether boss resurrection is disabled for the current location and difficulty. |
| 1 | `fe.unit.Unit.isrnd` L4843 | Сгенерировано | [logic::Unit_isrnd](../crates/remains-logic/src/generated/block_09.rs#L1606) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.isrnd` L4843 | Перенесено | [logic::unit_isrnd](../crates/remains-logic/src/native/units.rs#L770) | Return true with probability equal to the given threshold. |
| 1 | `fe.unit.Unit.listen` L4524 | Сгенерировано | [logic::Unit_listen](../crates/remains-logic/src/generated/block_09.rs#L1490) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.listen` L4524 | Перенесено | [logic::unit_listen](../crates/remains-logic/src/native/units.rs#L746) | Compute how strongly this unit hears noise from another unit. |
| 1 | `fe.unit.Unit.otbros` L4234 | Сгенерировано | [logic::Unit_otbros](../crates/remains-logic/src/generated/block_09.rs#L1308) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.otbros` L4234 | Перенесено | [logic::unit_otbros](../crates/remains-logic/src/native/units.rs#L682) | Apply randomized knockback velocity from a bullet impulse. |
| 1 | `fe.unit.Unit.otryv` L2822 | Сгенерировано | [logic::Unit_otryv](../crates/remains-logic/src/generated/block_09.rs#L972) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.otryv` L2822 | Перенесено | [logic::unit_otryv](../crates/remains-logic/src/native/units.rs#L521) | Detach a fixed unit from its anchor. |
| 1 | `fe.unit.Unit.remEffect` L3393 | Сгенерировано | [logic::Unit_remEffect](../crates/remains-logic/src/generated/block_09.rs#L1144) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.remEffect` L3393 | Перенесено | [logic::unit_rem_effect](../crates/remains-logic/src/native/units.rs#L613) | Remove all active effects matching the given effect identifier. |
| 1 | `fe.unit.Unit.run2` L2474 | Сгенерировано | [logic::Unit_run2](../crates/remains-logic/src/generated/block_09.rs#L441) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.run2` L2474 | Перенесено | [logic::unit_run2](../crates/remains-logic/src/native/units.rs#L328) | Advance unit position, bounce off room boundaries, and refresh AABB bounds. |
| 1 | `fe.unit.Unit.setHeroVulners` L1672 | Сгенерировано | [logic::Unit_setHeroVulners](../crates/remains-logic/src/generated/block_09.rs#L275) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.setHeroVulners` L1672 | Перенесено | [logic::unit_set_hero_vulners](../crates/remains-logic/src/native/units.rs#L269) | Apply base and hero-class-specific damage vulnerability multipliers. |
| 1 | `fe.unit.Unit.setHpbarPos` L3015 | Сгенерировано | [logic::Unit_setHpbarPos](../crates/remains-logic/src/generated/block_09.rs#L1030) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.setHpbarPos` L3015 | Перенесено | [logic::unit_set_hpbar_pos](../crates/remains-logic/src/native/units.rs#L562) | Position and optionally scale the unit's health bar. |
| 1 | `fe.unit.Unit.setLevel` L1596 | Сгенерировано | [logic::Unit_setLevel](../crates/remains-logic/src/generated/block_09.rs#L44) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.setLevel` L1596 | Перенесено | [logic::unit_set_level](../crates/remains-logic/src/native/units.rs#L218) | Adjust unit level and rescale combat stats, armor, and observation. |
| 1 | `fe.unit.Unit.setPunchWeaponPos` L3288 | Сгенерировано | [logic::Unit_setPunchWeaponPos](../crates/remains-logic/src/generated/block_09.rs#L1106) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.setPunchWeaponPos` L3288 | Перенесено | [logic::unit_set_punch_weapon_pos](../crates/remains-logic/src/native/units.rs#L598) | Position and orient a punch weapon relative to the unit. |
| 1 | `fe.unit.Unit.setSkillParam` L3405 | Сгенерировано | [logic::Unit_setSkillParam](../crates/remains-logic/src/generated/block_09.rs#L1169) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.setSkillParam` L3405 | Перенесено | [logic::unit_set_skill_param](../crates/remains-logic/src/native/units.rs#L624) | Apply XML skill stat and resistance modifiers to the unit. |
| 1 | `fe.unit.Unit.setVisPos` L2963 | Частично | [client::set_pose](../crates/remains-client/src/graphics.rs#L229) | Foot anchor and facing, without camera effects. |
| 1 | `fe.unit.Unit.setVisPos` L2963 | Сгенерировано | [logic::Unit_setVisPos](../crates/remains-logic/src/generated/block_09.rs#L1016) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.setVisPos` L2963 | Перенесено | [logic::unit_set_vis_pos](../crates/remains-logic/src/native/units.rs#L551) | Sync the visual display object's position and facing scale with the unit. |
| 1 | `fe.unit.Unit.setWeaponPos` L3280 | Сгенерировано | [logic::Unit_setWeaponPos](../crates/remains-logic/src/generated/block_09.rs#L1079) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.setWeaponPos` L3280 | Перенесено | [logic::unit_set_weapon_pos](../crates/remains-logic/src/native/units.rs#L587) | Place default weapon and magic anchor points at the unit's center. |
| 1 | `fe.unit.Unit.sit` L2508 | Сгенерировано | [logic::Unit_sit](../crates/remains-logic/src/generated/block_09.rs#L580) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.sit` L2508 | Перенесено | [logic::unit_sit](../crates/remains-logic/src/native/units.rs#L385) | Toggle crouching state, swap hitbox dimensions, and update X1/X2/Y1 bounds. |
| 1 | `fe.unit.Unit.sit` L2508 | Частично | [sim::control](../crates/remains-sim/src/lib.rs#L431) | Movement, dash and flight. Special abilities and equipment effects pending. |
| 1 | `fe.unit.Unit.sndFall` L2934 | Сгенерировано | [logic::Unit_sndFall](../crates/remains-logic/src/generated/block_09.rs#L1011) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.sndFall` L2934 | Перенесено | [logic::unit_snd_fall](../crates/remains-logic/src/native/units.rs#L546) | Default no-op landing sound hook. |
| 1 | `fe.unit.UnitAIRobot.jump` L577 | Сгенерировано | [logic::UnitAIRobot_jump](../crates/remains-logic/src/generated/block_14.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitAIRobot.jump` L577 | Перенесено | [logic::unit_ai_robot_jump](../crates/remains-logic/src/native/robots.rs#L245) | Apply grounded vertical jump velocity scaled by argument. |
| 1 | `fe.unit.UnitAlicorn.castNomater` L1098 | Сгенерировано | [logic::UnitAlicorn_castNomater](../crates/remains-logic/src/generated/block_13.rs#L100) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitAlicorn.castNomater` L1098 | Перенесено | [logic::unit_alicorn_cast_nomater](../crates/remains-logic/src/native/creatures.rs#L300) | Disable materialization and reset immaterialize timers. |
| 1 | `fe.unit.UnitAlicorn.dropTeleObj` L1195 | Сгенерировано | [logic::UnitAlicorn_dropTeleObj](../crates/remains-logic/src/generated/block_13.rs#L167) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitAlicorn.dropTeleObj` L1195 | Перенесено | [logic::unit_alicorn_drop_tele_obj](../crates/remains-logic/src/native/creatures.rs#L345) | Release the currently levitated telekinesis object. |
| 1 | `fe.unit.UnitAlicorn.jump` L484 | Сгенерировано | [logic::UnitAlicorn_jump](../crates/remains-logic/src/generated/block_13.rs#L81) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitAlicorn.jump` L484 | Перенесено | [logic::unit_alicorn_jump](../crates/remains-logic/src/native/creatures.rs#L289) | Launch alicorn upward when not already airborne and mark flying. |
| 1 | `fe.unit.UnitAlicorn.setWeaponPos` L237 | Сгенерировано | [logic::UnitAlicorn_setWeaponPos](../crates/remains-logic/src/generated/block_13.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitAlicorn.setWeaponPos` L237 | Перенесено | [logic::unit_alicorn_set_weapon_pos](../crates/remains-logic/src/native/creatures.rs#L260) | Compute alicorn weapon and magic anchor from current animation frame. |
| 1 | `fe.unit.UnitAlicorn.superSilaVse` L1134 | Сгенерировано | [logic::UnitAlicorn_superSilaVse](../crates/remains-logic/src/generated/block_13.rs#L108) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitAlicorn.superSilaVse` L1134 | Перенесено | [logic::unit_alicorn_super_sila_vse](../crates/remains-logic/src/native/creatures.rs#L309) | End invisibility superpower when active. |
| 1 | `fe.unit.UnitAlicorn.upTeleObj` L1173 | Сгенерировано | [logic::UnitAlicorn_upTeleObj](../crates/remains-logic/src/generated/block_13.rs#L117) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitAlicorn.upTeleObj` L1173 | Перенесено | [logic::unit_alicorn_up_tele_obj](../crates/remains-logic/src/native/creatures.rs#L318) | Pick up an object with telekinesis and apply filters and levitation. |
| 1 | `fe.unit.UnitAnt.jump` L195 | Сгенерировано | [logic::UnitAnt_jump](../crates/remains-logic/src/generated/block_13.rs#L246) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitAnt.jump` L195 | Перенесено | [logic::unit_ant_jump](../crates/remains-logic/src/native/creatures.rs#L385) | Jump from ground, climb, or swim using shared creature jump logic. |
| 1 | `fe.unit.UnitAnt.setVisPos` L98 | Сгенерировано | [logic::UnitAnt_setVisPos](../crates/remains-logic/src/generated/block_13.rs#L190) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitAnt.setVisPos` L98 | Перенесено | [logic::unit_ant_set_vis_pos](../crates/remains-logic/src/native/creatures.rs#L356) | Position and orient ant sprite for floor or wall climbing. |
| 1 | `fe.unit.UnitBat.animate` L72 | Сгенерировано | [logic::UnitBat_animate](../crates/remains-logic/src/generated/block_13.rs#L312) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBat.animate` L72 | Перенесено | [logic::unit_bat_animate](../crates/remains-logic/src/native/creatures.rs#L391) | Switch bat animation state from lifecycle and AI state. |
| 1 | `fe.unit.UnitBloat.animate` L197 | Сгенерировано | [logic::UnitBloat_animate](../crates/remains-logic/src/generated/block_13.rs#L365) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBloat.animate` L197 | Перенесено | [logic::unit_bloat_animate](../crates/remains-logic/src/native/creatures.rs#L409) | No-op animation hook for bloat units. |
| 1 | `fe.unit.UnitBloatEmitter.setNull` L42 | Сгенерировано | [logic::UnitBloatEmitter_setNull](../crates/remains-logic/src/generated/block_13.rs#L377) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBloatEmitter.setNull` L42 | Перенесено | [logic::unit_bloat_emitter_set_null](../crates/remains-logic/src/native/creatures.rs#L422) | Clear emitter effects, randomize respawn cooldown, and re-enable. |
| 1 | `fe.unit.UnitBloatEmitter.setVisPos` L36 | Сгенерировано | [logic::UnitBloatEmitter_setVisPos](../crates/remains-logic/src/generated/block_13.rs#L370) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBloatEmitter.setVisPos` L36 | Перенесено | [logic::unit_bloat_emitter_set_vis_pos](../crates/remains-logic/src/native/creatures.rs#L414) | Sync bloat emitter sprite position to world coordinates. |
| 1 | `fe.unit.UnitBossAlicorn.command` L741 | Сгенерировано | [logic::UnitBossAlicorn_command](../crates/remains-logic/src/generated/block_15.rs#L118) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossAlicorn.command` L741 | Перенесено | [logic::unit_boss_alicorn_command](../crates/remains-logic/src/native/bosses.rs#L308) | Handle scripted on/off control commands. |
| 1 | `fe.unit.UnitBossAlicorn.dropTeleObj` L646 | Сгенерировано | [logic::UnitBossAlicorn_dropTeleObj](../crates/remains-logic/src/generated/block_15.rs#L95) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossAlicorn.dropTeleObj` L646 | Перенесено | [logic::unit_boss_alicorn_drop_tele_obj](../crates/remains-logic/src/native/bosses.rs#L295) | Release the currently levitated telekinesis target. |
| 1 | `fe.unit.UnitBossAlicorn.setVisPos` L276 | Сгенерировано | [logic::UnitBossAlicorn_setVisPos](../crates/remains-logic/src/generated/block_15.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossAlicorn.setVisPos` L276 | Перенесено | [logic::unit_boss_alicorn_set_vis_pos](../crates/remains-logic/src/native/bosses.rs#L265) | Position boss visual with death shake and facing scale. |
| 1 | `fe.unit.UnitBossAlicorn.upTeleObj` L624 | Сгенерировано | [logic::UnitBossAlicorn_upTeleObj](../crates/remains-logic/src/generated/block_15.rs#L56) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossAlicorn.upTeleObj` L624 | Перенесено | [logic::unit_boss_alicorn_up_tele_obj](../crates/remains-logic/src/native/bosses.rs#L271) | Pick up a target object with telekinesis and apply filter. |
| 1 | `fe.unit.UnitBossDron.castShit` L272 | Сгенерировано | [logic::UnitBossDron_castShit](../crates/remains-logic/src/generated/block_15.rs#L181) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossDron.castShit` L272 | Перенесено | [logic::unit_boss_dron_cast_shit](../crates/remains-logic/src/native/bosses.rs#L325) | Activate drone shield when off cooldown on hard difficulties. |
| 1 | `fe.unit.UnitBossDron.command` L315 | Сгенерировано | [logic::UnitBossDron_command](../crates/remains-logic/src/generated/block_15.rs#L230) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossDron.command` L315 | Перенесено | [logic::unit_boss_dron_command](../crates/remains-logic/src/native/bosses.rs#L331) | Handle scripted on/off control commands. |
| 1 | `fe.unit.UnitBossDron.setVisPos` L146 | Сгенерировано | [logic::UnitBossDron_setVisPos](../crates/remains-logic/src/generated/block_15.rs#L135) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossDron.setVisPos` L146 | Перенесено | [logic::unit_boss_dron_set_vis_pos](../crates/remains-logic/src/native/bosses.rs#L319) | Position drone boss visual with death shake. |
| 1 | `fe.unit.UnitBossEncl.command` L315 | Сгенерировано | [logic::UnitBossEncl_command](../crates/remains-logic/src/generated/block_15.rs#L264) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossEncl.command` L315 | Перенесено | [logic::unit_boss_encl_command](../crates/remains-logic/src/native/bosses.rs#L348) | Handle scripted on/off control commands. |
| 1 | `fe.unit.UnitBossEncl.setWeaponPos` L166 | Сгенерировано | [logic::UnitBossEncl_setWeaponPos](../crates/remains-logic/src/generated/block_15.rs#L247) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossEncl.setWeaponPos` L166 | Перенесено | [logic::unit_boss_encl_set_weapon_pos](../crates/remains-logic/src/native/bosses.rs#L342) | Position Enclave boss weapon anchor relative to body. |
| 1 | `fe.unit.UnitBossNecr.command` L752 | Сгенерировано | [logic::UnitBossNecr_command](../crates/remains-logic/src/generated/block_15.rs#L373) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossNecr.command` L752 | Перенесено | [logic::unit_boss_necr_command](../crates/remains-logic/src/native/bosses.rs#L392) | Handle scripted on/off control commands. |
| 1 | `fe.unit.UnitBossNecr.jump` L263 | Сгенерировано | [logic::UnitBossNecr_jump](../crates/remains-logic/src/generated/block_15.rs#L298) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossNecr.jump` L263 | Перенесено | [logic::unit_boss_necr_jump](../crates/remains-logic/src/native/bosses.rs#L365) | Apply vertical and horizontal jump velocity when grounded. |
| 1 | `fe.unit.UnitBossNecr.setVis` L727 | Сгенерировано | [logic::UnitBossNecr_setVis](../crates/remains-logic/src/generated/block_15.rs#L349) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossNecr.setVis` L727 | Перенесено | [logic::unit_boss_necr_set_vis](../crates/remains-logic/src/native/bosses.rs#L376) | Update Necr blend mode and filters for shadow or phase 2. |
| 1 | `fe.unit.UnitBossNecr.setWeaponPos` L214 | Сгенерировано | [logic::UnitBossNecr_setWeaponPos](../crates/remains-logic/src/generated/block_15.rs#L281) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossNecr.setWeaponPos` L214 | Перенесено | [logic::unit_boss_necr_set_weapon_pos](../crates/remains-logic/src/native/bosses.rs#L359) | Position Necr boss weapon anchor relative to body. |
| 1 | `fe.unit.UnitBossRaider.animate` L133 | Сгенерировано | [logic::UnitBossRaider_animate](../crates/remains-logic/src/generated/block_15.rs#L390) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossRaider.animate` L133 | Перенесено | [logic::unit_boss_raider_animate](../crates/remains-logic/src/native/bosses.rs#L403) | Transition Raider boss animation label and jump body frame. |
| 1 | `fe.unit.UnitBossRaider.command` L571 | Сгенерировано | [logic::UnitBossRaider_command](../crates/remains-logic/src/generated/block_15.rs#L594) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossRaider.command` L571 | Перенесено | [logic::unit_boss_raider_command](../crates/remains-logic/src/native/bosses.rs#L454) | Handle scripted on/off control commands. |
| 1 | `fe.unit.UnitBossRaider.jump` L264 | Сгенерировано | [logic::UnitBossRaider_jump](../crates/remains-logic/src/generated/block_15.rs#L522) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossRaider.jump` L264 | Перенесено | [logic::unit_boss_raider_jump](../crates/remains-logic/src/native/bosses.rs#L438) | Roll next aiJump delay and apply jump velocity if grounded or climbing. |
| 1 | `fe.unit.UnitBossRaider.setWeaponPos` L193 | Сгенерировано | [logic::UnitBossRaider_setWeaponPos](../crates/remains-logic/src/generated/block_15.rs#L505) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossRaider.setWeaponPos` L193 | Перенесено | [logic::unit_boss_raider_set_weapon_pos](../crates/remains-logic/src/native/bosses.rs#L432) | Position Raider boss weapon anchor relative to body. |
| 1 | `fe.unit.UnitBossUltra.castShit` L451 | Сгенерировано | [logic::UnitBossUltra_castShit](../crates/remains-logic/src/generated/block_15.rs#L679) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossUltra.castShit` L451 | Перенесено | [logic::unit_boss_ultra_cast_shit](../crates/remains-logic/src/native/bosses.rs#L481) | Activate Ultra boss shield when off cooldown on hard difficulties. |
| 1 | `fe.unit.UnitBossUltra.command` L503 | Сгенерировано | [logic::UnitBossUltra_command](../crates/remains-logic/src/generated/block_15.rs#L728) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossUltra.command` L503 | Перенесено | [logic::unit_boss_ultra_command](../crates/remains-logic/src/native/bosses.rs#L487) | Handle scripted on/off control commands. |
| 1 | `fe.unit.UnitBossUltra.setVisPos` L222 | Сгенерировано | [logic::UnitBossUltra_setVisPos](../crates/remains-logic/src/generated/block_15.rs#L611) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossUltra.setVisPos` L222 | Перенесено | [logic::unit_boss_ultra_set_vis_pos](../crates/remains-logic/src/native/bosses.rs#L465) | Position Ultra boss visual with death shake and facing scale. |
| 1 | `fe.unit.UnitBossUltra.setWeaponPos` L240 | Сгенерировано | [logic::UnitBossUltra_setWeaponPos](../crates/remains-logic/src/generated/block_15.rs#L662) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossUltra.setWeaponPos` L240 | Перенесено | [logic::unit_boss_ultra_set_weapon_pos](../crates/remains-logic/src/native/bosses.rs#L471) | Position Ultra boss weapon anchor relative to visual. |
| 1 | `fe.unit.UnitCaptive.animate` L99 | Сгенерировано | [logic::UnitCaptive_animate](../crates/remains-logic/src/generated/block_13.rs#L418) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitCaptive.animate` L99 | Перенесено | [logic::unit_captive_animate](../crates/remains-logic/src/native/creatures.rs#L446) | No-op animation hook for captive units. |
| 1 | `fe.unit.UnitDamager.setCel` L382 | Сгенерировано | [logic::UnitDamager_setCel](../crates/remains-logic/src/generated/block_14.rs#L145) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitDamager.setCel` L382 | Перенесено | [logic::unit_damager_set_cel](../crates/remains-logic/src/native/robots.rs#L276) | No-op target setter override for UnitDamager. |
| 1 | `fe.unit.UnitDamager.setLevel` L216 | Сгенерировано | [logic::UnitDamager_setLevel](../crates/remains-logic/src/generated/block_14.rs#L23) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitDamager.setLevel` L216 | Перенесено | [logic::unit_damager_set_level](../crates/remains-logic/src/native/robots.rs#L250) | Increment damager level, pick skill requirement, and scale weapon damage. |
| 1 | `fe.unit.UnitDamager.setVis` L279 | Сгенерировано | [logic::UnitDamager_setVis](../crates/remains-logic/src/generated/block_14.rs#L111) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitDamager.setVis` L279 | Перенесено | [logic::unit_damager_set_vis](../crates/remains-logic/src/native/robots.rs#L262) | Update damager and current weapon visibility and alpha. |
| 1 | `fe.unit.UnitDestr.setLevel` L59 | Сгенерировано | [logic::UnitDestr_setLevel](../crates/remains-logic/src/generated/block_14.rs#L162) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitDestr.setLevel` L59 | Перенесено | [logic::unit_destr_set_level](../crates/remains-logic/src/native/robots.rs#L281) | No-op level setter override for destructible units. |
| 1 | `fe.unit.UnitDron.animate` L152 | Сгенерировано | [logic::UnitDron_animate](../crates/remains-logic/src/generated/block_14.rs#L169) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitDron.animate` L152 | Перенесено | [logic::unit_dron_animate](../crates/remains-logic/src/native/robots.rs#L286) | Smooth drone body tilt and animate periodic electric discharge effect. |
| 1 | `fe.unit.UnitDron.setWeaponPos` L173 | Сгенерировано | [logic::UnitDron_setWeaponPos](../crates/remains-logic/src/generated/block_14.rs#L252) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitDron.setWeaponPos` L173 | Перенесено | [logic::unit_dron_set_weapon_pos](../crates/remains-logic/src/native/robots.rs#L307) | Position drone weapon anchor at center with lowered offset when tr >= 100. |
| 1 | `fe.unit.UnitEqd.setWeaponPos` L116 | Сгенерировано | [logic::UnitEqd_setWeaponPos](../crates/remains-logic/src/generated/block_14.rs#L277) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitEqd.setWeaponPos` L116 | Перенесено | [logic::unit_eqd_set_weapon_pos](../crates/remains-logic/src/native/robots.rs#L317) | Position UnitEqd weapon anchor 40px above unit Y. |
| 1 | `fe.unit.UnitFish.animate` L68 | Сгенерировано | [logic::UnitFish_animate](../crates/remains-logic/src/generated/block_13.rs#L423) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitFish.animate` L68 | Перенесено | [logic::unit_fish_animate](../crates/remains-logic/src/native/creatures.rs#L451) | Update fish animation label and pitch rotation. |
| 1 | `fe.unit.UnitFish.jump` L126 | Сгенерировано | [logic::UnitFish_jump](../crates/remains-logic/src/generated/block_13.rs#L498) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitFish.jump` L126 | Перенесено | [logic::unit_fish_jump](../crates/remains-logic/src/native/creatures.rs#L480) | Apply randomized fish jump impulse when grounded. |
| 1 | `fe.unit.UnitGutsy.jump` L113 | Сгенерировано | [logic::UnitGutsy_jump](../crates/remains-logic/src/generated/block_14.rs#L362) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitGutsy.jump` L113 | Перенесено | [logic::unit_gutsy_jump](../crates/remains-logic/src/native/robots.rs#L349) | Apply continuous hover thrust up to -jumpdy. |
| 1 | `fe.unit.UnitGutsy.setWeaponPos` L104 | Сгенерировано | [logic::UnitGutsy_setWeaponPos](../crates/remains-logic/src/generated/block_14.rs#L290) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitGutsy.setWeaponPos` L104 | Перенесено | [logic::unit_gutsy_set_weapon_pos](../crates/remains-logic/src/native/robots.rs#L322) | Resolve frame-specific weapon offset and rotation from wPos lookup table. |
| 1 | `fe.unit.UnitHellhound.jump` L86 | Сгенерировано | [logic::UnitHellhound_jump](../crates/remains-logic/src/generated/block_13.rs#L527) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitHellhound.jump` L86 | Перенесено | [logic::unit_hellhound_jump](../crates/remains-logic/src/native/creatures.rs#L492) | Jump from ground or wall, or swim upward if submerged. |
| 1 | `fe.unit.UnitMWall.addVisual` L42 | Сгенерировано | [logic::UnitMWall_addVisual](../crates/remains-logic/src/generated/block_14.rs#L393) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitMWall.addVisual` L42 | Перенесено | [logic::unit_mwall_add_visual](../crates/remains-logic/src/native/robots.rs#L360) | Attach movable wall visual to its World layer when enabled and location is active. |
| 1 | `fe.unit.UnitMWall.visDetails` L54 | Сгенерировано | [logic::UnitMWall_visDetails](../crates/remains-logic/src/generated/block_14.rs#L425) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitMWall.visDetails` L54 | Перенесено | [logic::unit_mwall_vis_details](../crates/remains-logic/src/native/robots.rs#L380) | No-op visual details override for UnitMWall. |
| 1 | `fe.unit.UnitMerc.setVisPos` L77 | Сгенерировано | [logic::UnitMerc_setVisPos](../crates/remains-logic/src/generated/block_13.rs#L579) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitMerc.setVisPos` L77 | Перенесено | [logic::unit_merc_set_vis_pos](../crates/remains-logic/src/native/creatures.rs#L506) | Position mercenary sprite and align arm rotation to weapon angle. |
| 1 | `fe.unit.UnitMonstrik.jump` L156 | Сгенерировано | [logic::UnitMonstrik_jump](../crates/remains-logic/src/generated/block_13.rs#L623) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitMonstrik.jump` L156 | Перенесено | [logic::unit_monstrik_jump](../crates/remains-logic/src/native/creatures.rs#L527) | Jump from ground, climb, or swim using shared creature jump logic. |
| 1 | `fe.unit.UnitMsp.animate` L107 | Сгенерировано | [logic::UnitMsp_animate](../crates/remains-logic/src/generated/block_13.rs#L740) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitMsp.animate` L107 | Перенесено | [logic::unit_msp_animate](../crates/remains-logic/src/native/creatures.rs#L563) | Drive spider-bot frame and animation label from AI and movement state. |
| 1 | `fe.unit.UnitMsp.jump` L141 | Сгенерировано | [logic::UnitMsp_jump](../crates/remains-logic/src/generated/block_13.rs#L812) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitMsp.jump` L141 | Перенесено | [logic::unit_msp_jump](../crates/remains-logic/src/native/creatures.rs#L581) | Apply vertical jump velocity when spider-bot is grounded. |
| 1 | `fe.unit.UnitMsp.setLevel` L154 | Сгенерировано | [logic::UnitMsp_setLevel](../crates/remains-logic/src/generated/block_13.rs#L830) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitMsp.setLevel` L154 | Перенесено | [logic::unit_msp_set_level](../crates/remains-logic/src/native/creatures.rs#L591) | Scale spider-bot level, HP, damage, and observation. |
| 1 | `fe.unit.UnitMsp.setVisPos` L75 | Сгенерировано | [logic::UnitMsp_setVisPos](../crates/remains-logic/src/generated/block_13.rs#L689) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitMsp.setVisPos` L75 | Перенесено | [logic::unit_msp_set_vis_pos](../crates/remains-logic/src/native/creatures.rs#L533) | Position and rotate spider-bot sprite for floor, ceiling, or walls. |
| 1 | `fe.unit.UnitNPC.animate` L243 | Сгенерировано | [logic::UnitNPC_animate](../crates/remains-logic/src/generated/block_13.rs#L903) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitNPC.animate` L243 | Перенесено | [logic::unit_npc_animate](../crates/remains-logic/src/native/creatures.rs#L611) | Trigger periodic idle moves and fly/stay state transitions. |
| 1 | `fe.unit.UnitNPC.hide` L283 | Сгенерировано | [logic::UnitNPC_hide](../crates/remains-logic/src/generated/block_13.rs#L1002) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitNPC.hide` L283 | Перенесено | [logic::unit_npc_hide](../crates/remains-logic/src/native/creatures.rs#L642) | Deactivate NPC interaction and hide unit and weapon visuals. |
| 1 | `fe.unit.UnitPet.setLevel` L199 | Сгенерировано | [logic::UnitPet_setLevel](../crates/remains-logic/src/generated/block_13.rs#L1019) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPet.setLevel` L199 | Перенесено | [logic::unit_pet_set_level](../crates/remains-logic/src/native/creatures.rs#L659) | Scale pet stats and preserve HP ratio for phoenix, owl, or moon. |
| 1 | `fe.unit.UnitPet.setWeaponPos` L227 | Сгенерировано | [logic::UnitPet_setWeaponPos](../crates/remains-logic/src/generated/block_13.rs#L1156) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPet.setWeaponPos` L227 | Перенесено | [logic::unit_pet_set_weapon_pos](../crates/remains-logic/src/native/creatures.rs#L701) | Position pet weapon and magic anchors from species offset. |
| 1 | `fe.unit.UnitPlayer.castSpell` L1722 | Сгенерировано | [logic::UnitPlayer_castSpell](../crates/remains-logic/src/generated/block_10.rs#L345) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.castSpell` L1722 | Перенесено | [logic::unit_player_cast_spell](../crates/remains-logic/src/native/player.rs#L441) | No-op spell cast hook on UnitPlayer. |
| 1 | `fe.unit.UnitPlayer.clearAddictions` L3093 | Сгенерировано | [logic::UnitPlayer_clearAddictions](../crates/remains-logic/src/generated/block_10.rs#L449) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.clearAddictions` L3093 | Перенесено | [logic::unit_player_clear_addictions](../crates/remains-logic/src/native/player.rs#L510) | Reset every addiction entry on the player character to zero. |
| 1 | `fe.unit.UnitPlayer.controlOn` L2054 | Сгенерировано | [logic::UnitPlayer_controlOn](../crates/remains-logic/src/generated/block_10.rs#L393) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.controlOn` L2054 | Перенесено | [logic::unit_player_control_on](../crates/remains-logic/src/native/player.rs#L472) | Restore player control, weapon visibility, and PipBuck input. |
| 1 | `fe.unit.UnitPlayer.endAllEffect` L3080 | Сгенерировано | [logic::UnitPlayer_endAllEffect](../crates/remains-logic/src/generated/block_10.rs#L432) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.endAllEffect` L3080 | Перенесено | [logic::unit_player_end_all_effect](../crates/remains-logic/src/native/player.rs#L498) | Unset all active effects on the player and clear the list. |
| 1 | `fe.unit.UnitPlayer.getInvAmmo` L3712 | Сгенерировано | [logic::UnitPlayer_getInvAmmo](../crates/remains-logic/src/generated/block_10.rs#L690) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.getInvAmmo` L3712 | Перенесено | [logic::unit_player_get_inv_ammo](../crates/remains-logic/src/native/player.rs#L582) | Query and optionally consume ammo from player inventory. |
| 1 | `fe.unit.UnitPlayer.getStayFrame` L4718 | Частично | [client::advance](../crates/remains-client/src/animation.rs#L43) | Locomotion and stance changes. No combat, aim or idle variants. |
| 1 | `fe.unit.UnitPlayer.getStayFrame` L4718 | Сгенерировано | [logic::UnitPlayer_getStayFrame](../crates/remains-logic/src/generated/block_10.rs#L958) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.getStayFrame` L4718 | Перенесено | [logic::unit_player_get_stay_frame](../crates/remains-logic/src/native/player.rs#L686) | Select the standing or crouching idle/lean frame index. |
| 1 | `fe.unit.UnitPlayer.observation` L3102 | Сгенерировано | [logic::UnitPlayer_observation](../crates/remains-logic/src/generated/block_10.rs#L467) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.observation` L3102 | Перенесено | [logic::unit_player_observation](../crates/remains-logic/src/native/player.rs#L519) | Advance the stealth observation meter and return whether spotted. |
| 1 | `fe.unit.UnitPlayer.otbrosTele` L1621 | Сгенерировано | [logic::UnitPlayer_otbrosTele](../crates/remains-logic/src/generated/block_10.rs#L316) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.otbrosTele` L1621 | Перенесено | [logic::unit_player_otbros_tele](../crates/remains-logic/src/native/player.rs#L427) | Deduct mana cost for telekinetic knockback. |
| 1 | `fe.unit.UnitPlayer.raddamage` L3223 | Сгенерировано | [logic::UnitPlayer_raddamage](../crates/remains-logic/src/generated/block_10.rs#L622) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.raddamage` L3223 | Перенесено | [logic::unit_player_raddamage](../crates/remains-logic/src/native/player.rs#L558) | Apply radiation or slot-specific gas damage unless shielded. |
| 1 | `fe.unit.UnitPlayer.refreshVis` L4937 | Сгенерировано | [logic::UnitPlayer_refreshVis](../crates/remains-logic/src/generated/block_10.rs#L1125) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.refreshVis` L4937 | Перенесено | [logic::unit_player_refresh_vis](../crates/remains-logic/src/native/player.rs#L704) | Replay current player frame label and refresh magic filter colors. |
| 1 | `fe.unit.UnitPlayer.setFilters` L4089 | Сгенерировано | [logic::UnitPlayer_setFilters](../crates/remains-logic/src/generated/block_10.rs#L821) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.setFilters` L4089 | Перенесено | [logic::unit_player_set_filters](../crates/remains-logic/src/native/player.rs#L625) | Rebuild player display filters and stealth alpha. |
| 1 | `fe.unit.UnitPlayer.setPunchWeaponPos` L3862 | Сгенерировано | [logic::UnitPlayer_setPunchWeaponPos](../crates/remains-logic/src/generated/block_10.rs#L779) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.setPunchWeaponPos` L3862 | Перенесено | [logic::unit_player_set_punch_weapon_pos](../crates/remains-logic/src/native/player.rs#L609) | Position and orient a punch weapon relative to the player. |
| 1 | `fe.unit.UnitPlayer.setSpeeds` L523 | Сгенерировано | [logic::UnitPlayer_setSpeeds](../crates/remains-logic/src/generated/block_10.rs#L256) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.setSpeeds` L523 | Перенесено | [logic::unit_player_set_speeds](../crates/remains-logic/src/native/player.rs#L410) | Compute clamped player movement speeds from character multipliers. |
| 1 | `fe.unit.UnitPlayer.setSpeeds` L523 | Частично | [sim::walk](../crates/remains-sim/src/pers.rs#L65) | Walking and running caps, before equipment effects. |
| 1 | `fe.unit.UnitPlayer.spellDisact` L1726 | Сгенерировано | [logic::UnitPlayer_spellDisact](../crates/remains-logic/src/generated/block_10.rs#L352) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.spellDisact` L1726 | Перенесено | [logic::unit_player_spell_disact](../crates/remains-logic/src/native/player.rs#L446) | Clear controller defense key when spell deactivates. |
| 1 | `fe.unit.UnitPlayer.stopAnim` L4713 | Сгенерировано | [logic::UnitPlayer_stopAnim](../crates/remains-logic/src/generated/block_10.rs#L948) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.stopAnim` L4713 | Перенесено | [logic::unit_player_stop_anim](../crates/remains-logic/src/native/player.rs#L679) | Stop the player's body movieclip animation. |
| 1 | `fe.unit.UnitPlayer.testFunction` L388 | Сгенерировано | [logic::UnitPlayer_testFunction](../crates/remains-logic/src/generated/block_10.rs#L239) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.testFunction` L388 | Перенесено | [logic::unit_player_test_function](../crates/remains-logic/src/native/player.rs#L395) | Enable debug/cheat flags when chitOn is active. |
| 1 | `fe.unit.UnitPlayer.throwForceRelat` L1890 | Сгенерировано | [logic::UnitPlayer_throwForceRelat](../crates/remains-logic/src/generated/block_10.rs#L358) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.throwForceRelat` L1890 | Перенесено | [logic::unit_player_throw_force_relat](../crates/remains-logic/src/native/player.rs#L453) | Return affordable throw force ratio for current telekinesis object. |
| 1 | `fe.unit.UnitPlayer.unlurk` L3044 | Сгенерировано | [logic::UnitPlayer_unlurk](../crates/remains-logic/src/generated/block_10.rs#L415) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.unlurk` L3044 | Перенесено | [logic::unit_player_unlurk](../crates/remains-logic/src/native/player.rs#L488) | Exit lurk state and queue unlurk animation if standing. |
| 1 | `fe.unit.UnitPon.weaponLevit` L63 | Сгенерировано | [logic::UnitPon_weaponLevit](../crates/remains-logic/src/generated/block_10.rs#L1170) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPon.weaponLevit` L63 | Перенесено | [logic::unit_pon_weapon_levit](../crates/remains-logic/src/native/player.rs#L722) | Apply telekinesis glow filter to held weapon when unmounted. |
| 1 | `fe.unit.UnitPonPon.animate` L127 | Сгенерировано | [logic::UnitPonPon_animate](../crates/remains-logic/src/generated/block_10.rs#L1211) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPonPon.animate` L127 | Перенесено | [logic::unit_pon_pon_animate](../crates/remains-logic/src/native/player.rs#L742) | Empty animation hook on UnitPonPon. |
| 1 | `fe.unit.UnitProtect.jump` L130 | Сгенерировано | [logic::UnitProtect_jump](../crates/remains-logic/src/generated/block_14.rs#L443) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitProtect.jump` L130 | Перенесено | [logic::unit_protect_jump](../crates/remains-logic/src/native/robots.rs#L390) | Apply fuel-limited jump thrust resetting jump_n to jump_m on ground. |
| 1 | `fe.unit.UnitProtect.setWeaponPos` L124 | Сгенерировано | [logic::UnitProtect_setWeaponPos](../crates/remains-logic/src/generated/block_14.rs#L430) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitProtect.setWeaponPos` L124 | Перенесено | [logic::unit_protect_set_weapon_pos](../crates/remains-logic/src/native/robots.rs#L385) | Position UnitProtect weapon anchor 40px above unit Y. |
| 1 | `fe.unit.UnitRaider.jump` L573 | Сгенерировано | [logic::UnitRaider_jump](../crates/remains-logic/src/generated/block_13.rs#L1196) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitRaider.jump` L573 | Перенесено | [logic::unit_raider_jump](../crates/remains-logic/src/native/creatures.rs#L713) | Schedule next jump and apply ground, wall, or swim impulse. |
| 1 | `fe.unit.UnitRobobrain.animate` L26 | Сгенерировано | [logic::UnitRobobrain_animate](../crates/remains-logic/src/generated/block_14.rs#L491) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitRobobrain.animate` L26 | Перенесено | [logic::unit_robobrain_animate](../crates/remains-logic/src/native/robots.rs#L395) | Switch robobrain animation between die, stay, and walk states. |
| 1 | `fe.unit.UnitRobobrain.setWeaponPos` L51 | Сгенерировано | [logic::UnitRobobrain_setWeaponPos](../crates/remains-logic/src/generated/block_14.rs#L533) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitRobobrain.setWeaponPos` L51 | Перенесено | [logic::unit_robobrain_set_weapon_pos](../crates/remains-logic/src/native/robots.rs#L411) | Position UnitRobobrain weapon anchor 40px above unit Y. |
| 1 | `fe.unit.UnitRoller.animate` L88 | Сгенерировано | [logic::UnitRoller_animate](../crates/remains-logic/src/generated/block_14.rs#L561) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitRoller.animate` L88 | Перенесено | [logic::unit_roller_animate](../crates/remains-logic/src/native/robots.rs#L426) | Toggle roller form by distance, update spin speed, and rotate body. |
| 1 | `fe.unit.UnitRoller.jump` L125 | Сгенерировано | [logic::UnitRoller_jump](../crates/remains-logic/src/generated/block_14.rs#L649) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitRoller.jump` L125 | Перенесено | [logic::unit_roller_jump](../crates/remains-logic/src/native/robots.rs#L458) | Apply grounded vertical jump velocity scaled by argument. |
| 1 | `fe.unit.UnitRoller.setVisPos` L73 | Сгенерировано | [logic::UnitRoller_setVisPos](../crates/remains-logic/src/generated/block_14.rs#L546) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitRoller.setVisPos` L73 | Перенесено | [logic::unit_roller_set_vis_pos](../crates/remains-logic/src/native/robots.rs#L416) | Center roller visual vertically at Y - scY / 2. |
| 1 | `fe.unit.UnitScythe.animate` L64 | Сгенерировано | [logic::UnitScythe_animate](../crates/remains-logic/src/generated/block_14.rs#L672) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitScythe.animate` L64 | Перенесено | [logic::unit_scythe_animate](../crates/remains-logic/src/native/robots.rs#L468) | Spin scythe blade and fade in blade and glow alphas. |
| 1 | `fe.unit.UnitScythe.forces` L53 | Сгенерировано | [logic::UnitScythe_forces](../crates/remains-logic/src/generated/block_14.rs#L667) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitScythe.forces` L53 | Перенесено | [logic::unit_scythe_forces](../crates/remains-logic/src/native/robots.rs#L463) | No-op physics force override for UnitScythe. |
| 1 | `fe.unit.UnitScythe.getNapr` L82 | Сгенерировано | [logic::UnitScythe_getNapr](../crates/remains-logic/src/generated/block_14.rs#L724) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitScythe.getNapr` L82 | Перенесено | [logic::unit_scythe_get_napr](../crates/remains-logic/src/native/robots.rs#L486) | Compute initial atan2 direction to target when napr is unset (-1). |
| 1 | `fe.unit.UnitSentinel.animate` L72 | Сгенерировано | [logic::UnitSentinel_animate](../crates/remains-logic/src/generated/block_14.rs#L758) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitSentinel.animate` L72 | Перенесено | [logic::unit_sentinel_animate](../crates/remains-logic/src/native/robots.rs#L501) | Switch sentinel animation between die, stay, and jump states. |
| 1 | `fe.unit.UnitSentinel.jump` L103 | Сгенерировано | [logic::UnitSentinel_jump](../crates/remains-logic/src/generated/block_14.rs#L813) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitSentinel.jump` L103 | Перенесено | [logic::unit_sentinel_jump](../crates/remains-logic/src/native/robots.rs#L519) | Apply fuel-limited jump thrust resetting jump_n to 90 on ground. |
| 1 | `fe.unit.UnitSentinel.setWeaponPos` L97 | Сгенерировано | [logic::UnitSentinel_setWeaponPos](../crates/remains-logic/src/generated/block_14.rs#L800) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitSentinel.setWeaponPos` L97 | Перенесено | [logic::unit_sentinel_set_weapon_pos](../crates/remains-logic/src/native/robots.rs#L514) | Position UnitSentinel weapon anchor 90px above unit Y. |
| 1 | `fe.unit.UnitSlime.setVis` L124 | Сгенерировано | [logic::UnitSlime_setVis](../crates/remains-logic/src/generated/block_13.rs#L1319) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitSlime.setVis` L124 | Перенесено | [logic::unit_slime_set_vis](../crates/remains-logic/src/native/creatures.rs#L758) | Toggle slime visibility and visual alpha. |
| 1 | `fe.unit.UnitSlime.setVisPos` L104 | Сгенерировано | [logic::UnitSlime_setVisPos](../crates/remains-logic/src/generated/block_13.rs#L1294) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitSlime.setVisPos` L104 | Перенесено | [logic::unit_slime_set_vis_pos](../crates/remains-logic/src/native/creatures.rs#L738) | Position slime sprite upright or inverted when clinging. |
| 1 | `fe.unit.UnitSpectre.animate` L74 | Сгенерировано | [logic::UnitSpectre_animate](../crates/remains-logic/src/generated/block_13.rs#L1347) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitSpectre.animate` L74 | Перенесено | [logic::unit_spectre_animate](../crates/remains-logic/src/native/creatures.rs#L773) | Smooth spectre lean angle toward horizontal velocity. |
| 1 | `fe.unit.UnitSpectre.udarBullet` L60 | Сгенерировано | [logic::UnitSpectre_udarBullet](../crates/remains-logic/src/generated/block_13.rs#L1337) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitSpectre.udarBullet` L60 | Перенесено | [logic::unit_spectre_udar_bullet](../crates/remains-logic/src/native/creatures.rs#L768) | Ignore bullet hits by returning -1. |
| 1 | `fe.unit.UnitSpriteBot.animate` L82 | Сгенерировано | [logic::UnitSpriteBot_animate](../crates/remains-logic/src/generated/block_14.rs#L874) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitSpriteBot.animate` L82 | Перенесено | [logic::unit_sprite_bot_animate](../crates/remains-logic/src/native/robots.rs#L529) | No-op animation override for UnitSpriteBot. |
| 1 | `fe.unit.UnitSpriteBot.setWeaponPos` L66 | Сгенерировано | [logic::UnitSpriteBot_setWeaponPos](../crates/remains-logic/src/generated/block_14.rs#L861) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitSpriteBot.setWeaponPos` L66 | Перенесено | [logic::unit_sprite_bot_set_weapon_pos](../crates/remains-logic/src/native/robots.rs#L524) | Position UnitSpriteBot weapon anchor 1px above unit Y. |
| 1 | `fe.unit.UnitSpriteBot.zlo` L86 | Сгенерировано | [logic::UnitSpriteBot_zlo](../crates/remains-logic/src/generated/block_14.rs#L879) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitSpriteBot.zlo` L86 | Перенесено | [logic::unit_sprite_bot_zlo](../crates/remains-logic/src/native/robots.rs#L534) | Aggro spritebot and switch visual body to frame 2. |
| 1 | `fe.unit.UnitThunderHead.command` L443 | Сгенерировано | [logic::UnitThunderHead_command](../crates/remains-logic/src/generated/block_15.rs#L891) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderHead.command` L443 | Перенесено | [logic::unit_thunder_head_command](../crates/remains-logic/src/native/bosses.rs#L566) | Handle scripted on, off, and vsos commands. |
| 1 | `fe.unit.UnitThunderHead.dieTurret` L219 | Сгенерировано | [logic::UnitThunderHead_dieTurret](../crates/remains-logic/src/generated/block_15.rs#L745) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderHead.dieTurret` L219 | Перенесено | [logic::unit_thunder_head_die_turret](../crates/remains-logic/src/native/bosses.rs#L498) | Increase reloadDiv by 0.1 when a turret dies. |
| 1 | `fe.unit.UnitThunderHead.dopTest` L273 | Сгенерировано | [logic::UnitThunderHead_dopTest](../crates/remains-logic/src/generated/block_15.rs#L849) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderHead.dopTest` L273 | Перенесено | [logic::unit_thunder_head_dop_test](../crates/remains-logic/src/native/bosses.rs#L541) | Accept bullet if targeted or when doptest cooldown expires. |
| 1 | `fe.unit.UnitThunderHead.makeNoise` L439 | Сгенерировано | [logic::UnitThunderHead_makeNoise](../crates/remains-logic/src/generated/block_15.rs#L882) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderHead.makeNoise` L439 | Перенесено | [logic::unit_thunder_head_make_noise](../crates/remains-logic/src/native/bosses.rs#L561) | No-op noise hook for ThunderHead. |
| 1 | `fe.unit.UnitThunderHead.run` L233 | Сгенерировано | [logic::UnitThunderHead_run](../crates/remains-logic/src/generated/block_15.rs#L765) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderHead.run` L233 | Перенесено | [logic::unit_thunder_head_run](../crates/remains-logic/src/native/bosses.rs#L517) | Compute arena bounds X1, X2, Y1, Y2 from position and size. |
| 1 | `fe.unit.UnitThunderHead.setLevel` L257 | Сгенерировано | [logic::UnitThunderHead_setLevel](../crates/remains-logic/src/generated/block_15.rs#L808) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderHead.setLevel` L257 | Перенесено | [logic::unit_thunder_head_set_level](../crates/remains-logic/src/native/bosses.rs#L531) | Adjust emitter limits and HP for difficulties 3 and 4. |
| 1 | `fe.unit.UnitThunderHead.setVisPos` L224 | Сгенерировано | [logic::UnitThunderHead_setVisPos](../crates/remains-logic/src/generated/block_15.rs#L756) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderHead.setVisPos` L224 | Перенесено | [logic::unit_thunder_head_set_vis_pos](../crates/remains-logic/src/native/bosses.rs#L505) | Copy ThunderHead world coordinates to visual if present. |
| 1 | `fe.unit.UnitThunderHead.vzdrzhne` L489 | Сгенерировано | [logic::UnitThunderHead_vzdrzhne](../crates/remains-logic/src/generated/block_15.rs#L911) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderHead.vzdrzhne` L489 | Перенесено | [logic::unit_thunder_head_vzdrzhne](../crates/remains-logic/src/native/bosses.rs#L576) | Update dieTransform color flash and apply to visual. |
| 1 | `fe.unit.UnitThunderTurret.animate` L109 | Сгенерировано | [logic::UnitThunderTurret_animate](../crates/remains-logic/src/generated/block_15.rs#L1004) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderTurret.animate` L109 | Перенесено | [logic::unit_thunder_turret_animate](../crates/remains-logic/src/native/bosses.rs#L612) | No-op animation hook (reads sost for parity). |
| 1 | `fe.unit.UnitThunderTurret.makeNoise` L134 | Сгенерировано | [logic::UnitThunderTurret_makeNoise](../crates/remains-logic/src/generated/block_15.rs#L1043) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderTurret.makeNoise` L134 | Перенесено | [logic::unit_thunder_turret_make_noise](../crates/remains-logic/src/native/bosses.rs#L634) | No-op noise hook for ThunderTurret. |
| 1 | `fe.unit.UnitThunderTurret.mega` L40 | Сгенерировано | [logic::UnitThunderTurret_mega](../crates/remains-logic/src/generated/block_15.rs#L947) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderTurret.mega` L40 | Перенесено | [logic::unit_thunder_turret_mega](../crates/remains-logic/src/native/bosses.rs#L593) | Enable turret shield pole, invulnerability, and 10x HP. |
| 1 | `fe.unit.UnitThunderTurret.setHpbarPos` L138 | Сгенерировано | [logic::UnitThunderTurret_setHpbarPos](../crates/remains-logic/src/generated/block_15.rs#L1052) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderTurret.setHpbarPos` L138 | Перенесено | [logic::unit_thunder_turret_set_hpbar_pos](../crates/remains-logic/src/native/bosses.rs#L639) | Position turret HP bar and sync zoom scale. |
| 1 | `fe.unit.UnitThunderTurret.setLevel` L90 | Сгенерировано | [logic::UnitThunderTurret_setLevel](../crates/remains-logic/src/generated/block_15.rs#L967) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderTurret.setLevel` L90 | Перенесено | [logic::unit_thunder_turret_set_level](../crates/remains-logic/src/native/bosses.rs#L604) | Scale turret HP for difficulties 3 and 4. |
| 1 | `fe.unit.UnitThunderTurret.setVisPos` L123 | Сгенерировано | [logic::UnitThunderTurret_setVisPos](../crates/remains-logic/src/generated/block_15.rs#L1020) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitThunderTurret.setVisPos` L123 | Перенесено | [logic::unit_thunder_turret_set_vis_pos](../crates/remains-logic/src/native/bosses.rs#L618) | Position turret visual and current weapon visual. |
| 1 | `fe.unit.UnitTrain.control` L54 | Сгенерировано | [logic::UnitTrain_control](../crates/remains-logic/src/generated/block_15.rs#L1081) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTrain.control` L54 | Перенесено | [logic::unit_train_control](../crates/remains-logic/src/native/bosses.rs#L661) | Keep train HP topped up to maxhp. |
| 1 | `fe.unit.UnitTrain.die` L65 | Сгенерировано | [logic::UnitTrain_die](../crates/remains-logic/src/generated/block_15.rs#L1087) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTrain.die` L65 | Перенесено | [logic::unit_train_die](../crates/remains-logic/src/native/bosses.rs#L667) | Prevent train death by refilling HP to maxhp. |
| 1 | `fe.unit.UnitTrain.setLevel` L78 | Сгенерировано | [logic::UnitTrain_setLevel](../crates/remains-logic/src/generated/block_15.rs#L1103) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTrain.setLevel` L78 | Перенесено | [logic::unit_train_set_level](../crates/remains-logic/src/native/bosses.rs#L682) | No-op level setter for train. |
| 1 | `fe.unit.UnitTrain.visDetails` L70 | Сгенерировано | [logic::UnitTrain_visDetails](../crates/remains-logic/src/generated/block_15.rs#L1095) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTrain.visDetails` L70 | Перенесено | [logic::unit_train_vis_details](../crates/remains-logic/src/native/bosses.rs#L673) | Hide train HP bar if present. |
| 1 | `fe.unit.UnitTransmitter.setVisPos` L74 | Сгенерировано | [logic::UnitTransmitter_setVisPos](../crates/remains-logic/src/generated/block_14.rs#L897) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTransmitter.setVisPos` L74 | Перенесено | [logic::unit_transmitter_set_vis_pos](../crates/remains-logic/src/native/robots.rs#L543) | Sync transmitter visual position to (X, Y) when visual exists. |
| 1 | `fe.unit.UnitTrap.setVis` L53 | Сгенерировано | [logic::UnitTrap_setVis](../crates/remains-logic/src/generated/block_14.rs#L906) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTrap.setVis` L53 | Перенесено | [logic::unit_trap_set_vis](../crates/remains-logic/src/native/robots.rs#L552) | Update trap visibility, levitation flag, and visual alpha. |
| 1 | `fe.unit.UnitTrigger.areaTest` L336 | Сгенерировано | [logic::UnitTrigger_areaTest](../crates/remains-logic/src/generated/block_14.rs#L1046) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTrigger.areaTest` L336 | Перенесено | [logic::unit_trigger_area_test](../crates/remains-logic/src/native/robots.rs#L603) | Test strict AABB overlap between trigger area and object bounds. |
| 1 | `fe.unit.UnitTrigger.setArea` L312 | Сгенерировано | [logic::UnitTrigger_setArea](../crates/remains-logic/src/generated/block_14.rs#L993) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTrigger.setArea` L312 | Перенесено | [logic::unit_trigger_set_area](../crates/remains-logic/src/native/robots.rs#L577) | Compute trigger collision bounding box by trigger id. |
| 1 | `fe.unit.UnitTrigger.setLevel` L153 | Сгенерировано | [logic::UnitTrigger_setLevel](../crates/remains-logic/src/generated/block_14.rs#L925) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTrigger.setLevel` L153 | Перенесено | [logic::unit_trigger_set_level](../crates/remains-logic/src/native/robots.rs#L562) | Increment trigger level and randomize interact skill requirement. |
| 1 | `fe.unit.UnitTrigger.setVis` L300 | Сгенерировано | [logic::UnitTrigger_setVis](../crates/remains-logic/src/generated/block_14.rs#L975) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTrigger.setVis` L300 | Перенесено | [logic::unit_trigger_set_vis](../crates/remains-logic/src/native/robots.rs#L568) | Update trigger visibility flag and visual alpha. |
| 1 | `fe.unit.UnitTurret.animate` L294 | Сгенерировано | [logic::UnitTurret_animate](../crates/remains-logic/src/generated/block_14.rs#L1237) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTurret.animate` L294 | Перенесено | [logic::unit_turret_animate](../crates/remains-logic/src/native/robots.rs#L667) | Update turret barrel, light, recoil, and deploy animations inside try/catch. |
| 1 | `fe.unit.UnitTurret.setLevel` L271 | Сгенерировано | [logic::UnitTurret_setLevel](../crates/remains-logic/src/generated/block_14.rs#L1101) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTurret.setLevel` L271 | Перенесено | [logic::unit_turret_set_level](../crates/remains-logic/src/native/robots.rs#L628) | Scale turret HP, armor, crit, observation, and weapon damage by level. |
| 1 | `fe.unit.UnitTurret.setVisPos` L288 | Сгенерировано | [logic::UnitTurret_setVisPos](../crates/remains-logic/src/generated/block_14.rs#L1230) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTurret.setVisPos` L288 | Перенесено | [logic::unit_turret_set_vis_pos](../crates/remains-logic/src/native/robots.rs#L660) | Sync turret visual position to (X, Y). |
| 1 | `fe.unit.UnitTurret.setWeaponPos` L422 | Сгенерировано | [logic::UnitTurret_setWeaponPos](../crates/remains-logic/src/generated/block_14.rs#L1370) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitTurret.setWeaponPos` L422 | Перенесено | [logic::unit_turret_set_weapon_pos](../crates/remains-logic/src/native/robots.rs#L711) | Position turret weapon anchor according to turrettip variant. |
| 1 | `fe.unit.UnitVortex.animate` L95 | Сгенерировано | [logic::UnitVortex_animate](../crates/remains-logic/src/generated/block_14.rs#L1423) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitVortex.animate` L95 | Перенесено | [logic::unit_vortex_animate](../crates/remains-logic/src/native/robots.rs#L724) | Smooth vortex body tilt proportional to horizontal velocity. |
| 1 | `fe.unit.UnitZombie.command` L357 | Сгенерировано | [logic::UnitZombie_command](../crates/remains-logic/src/generated/block_13.rs#L1404) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitZombie.command` L357 | Перенесено | [logic::unit_zombie_command](../crates/remains-logic/src/native/creatures.rs#L794) | Surface a buried digger zombie into attack state. |
| 1 | `fe.unit.UnitZombie.jump` L388 | Сгенерировано | [logic::UnitZombie_jump](../crates/remains-logic/src/generated/block_13.rs#L1418) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitZombie.jump` L388 | Перенесено | [logic::unit_zombie_jump](../crates/remains-logic/src/native/creatures.rs#L804) | Jump from ground with randomized cooldown or swim upward. |
| 1 | `fe.unit.UnitZombie.setWeaponPos` L175 | Сгенерировано | [logic::UnitZombie_setWeaponPos](../crates/remains-logic/src/generated/block_13.rs#L1379) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitZombie.setWeaponPos` L175 | Перенесено | [logic::unit_zombie_set_weapon_pos](../crates/remains-logic/src/native/creatures.rs#L785) | Position zombie weapon anchor relative to body facing. |
| 1 | `fe.unit.UnitZombie.superSilaVse` L1205 | Сгенерировано | [logic::UnitZombie_superSilaVse](../crates/remains-logic/src/generated/block_13.rs#L1492) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitZombie.superSilaVse` L1205 | Перенесено | [logic::unit_zombie_super_sila_vse](../crates/remains-logic/src/native/creatures.rs#L853) | End zombie superpower and restore modified stats or teleUnit. |
| 1 | `fe.unit.UnitZombie.zakop` L414 | Сгенерировано | [logic::UnitZombie_zakop](../crates/remains-logic/src/generated/block_13.rs#L1462) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitZombie.zakop` L414 | Перенесено | [logic::unit_zombie_zakop](../crates/remains-logic/src/native/creatures.rs#L817) | Bury zombie underground and configure digger senses. |
| 1 | `fe.unit.VirtualUnit.udarBox` L55 | Сгенерировано | [logic::VirtualUnit_udarBox](../crates/remains-logic/src/generated/block_09.rs#L1631) | Native control flow with dynamic properties. |
| 1 | `fe.unit.VirtualUnit.udarBox` L55 | Перенесено | [logic::virtual_unit_udar_box](../crates/remains-logic/src/native/units.rs#L781) | Virtual units never deal direct hits to boxes. |
| 1 | `fe.unit.VirtualUnit.udarUnit` L50 | Сгенерировано | [logic::VirtualUnit_udarUnit](../crates/remains-logic/src/generated/block_09.rs#L1621) | Native control flow with dynamic properties. |
| 1 | `fe.unit.VirtualUnit.udarUnit` L50 | Перенесено | [logic::virtual_unit_udar_unit](../crates/remains-logic/src/native/units.rs#L776) | Virtual units never deal direct hits to other units. |
| 1 | `fe.weapon.Bullet.accuracy` L309 | Сгенерировано | [logic::Bullet_accuracy](../crates/remains-logic/src/generated/block_12.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Bullet.accuracy` L309 | Перенесено | [logic::bullet_accuracy](../crates/remains-logic/src/native/projectiles.rs#L138) | Compute bullet accuracy from precision, antiprec, and distance. |
| 1 | `fe.weapon.Bullet.udar` L390 | Сгенерировано | [logic::Bullet_udar](../crates/remains-logic/src/generated/block_12.rs#L50) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Bullet.udar` L390 | Перенесено | [logic::bullet_udar](../crates/remains-logic/src/native/projectiles.rs#L150) | Record a hit target if not already tracked in parr. |
| 1 | `fe.weapon.SmartBullet.setCel` L26 | Сгенерировано | [logic::SmartBullet_setCel](../crates/remains-logic/src/generated/block_12.rs#L86) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.SmartBullet.setCel` L26 | Перенесено | [logic::smart_bullet_set_cel](../crates/remains-logic/src/native/projectiles.rs#L168) | Assign homing target unit and maneuverability. |
| 1 | `fe.weapon.WClub.animate` L723 | Сгенерировано | [logic::WClub_animate](../crates/remains-logic/src/generated/block_12.rs#L157) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WClub.animate` L723 | Перенесено | [logic::wclub_animate](../crates/remains-logic/src/native/projectiles.rs#L217) | Decay club shake offsets and sync visual and slash transforms. |
| 1 | `fe.weapon.WClub.resultDamage` L646 | Сгенерировано | [logic::WClub_resultDamage](../crates/remains-logic/src/generated/block_12.rs#L97) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WClub.resultDamage` L646 | Перенесено | [logic::wclub_result_damage](../crates/remains-logic/src/native/projectiles.rs#L177) | Compute final melee club damage with bonuses and wear. |
| 1 | `fe.weapon.WClub.resultRapid` L651 | Сгенерировано | [logic::WClub_resultRapid](../crates/remains-logic/src/generated/block_12.rs#L130) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WClub.resultRapid` L651 | Перенесено | [logic::wclub_result_rapid](../crates/remains-logic/src/native/projectiles.rs#L195) | Compute club attack interval adjusted by skill and multipliers. |
| 1 | `fe.weapon.WKick.animate` L118 | Сгенерировано | [logic::WKick_animate](../crates/remains-logic/src/generated/block_12.rs#L319) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WKick.animate` L118 | Перенесено | [logic::wkick_animate](../crates/remains-logic/src/native/projectiles.rs#L264) | No-op animation hook for kick weapon. |
| 1 | `fe.weapon.WKick.attack` L109 | Сгенерировано | [logic::WKick_attack](../crates/remains-logic/src/generated/block_12.rs#L308) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WKick.attack` L109 | Перенесено | [logic::wkick_attack](../crates/remains-logic/src/native/projectiles.rs#L259) | Start kick attack cooldown when ready. |
| 1 | `fe.weapon.WMagic.animate` L124 | Сгенерировано | [logic::WMagic_animate](../crates/remains-logic/src/generated/block_12.rs#L366) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WMagic.animate` L124 | Перенесено | [logic::wmagic_animate](../crates/remains-logic/src/native/projectiles.rs#L291) | Sync magic weapon visual position and preparation frame. |
| 1 | `fe.weapon.WMagic.resultDamage` L100 | Сгенерировано | [logic::WMagic_resultDamage](../crates/remains-logic/src/generated/block_12.rs#L324) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WMagic.resultDamage` L100 | Перенесено | [logic::wmagic_result_damage](../crates/remains-logic/src/native/projectiles.rs#L269) | Compute final magic damage with flat bonus and multipliers. |
| 1 | `fe.weapon.WMagic.resultPrec` L105 | Сгенерировано | [logic::WMagic_resultPrec](../crates/remains-logic/src/generated/block_12.rs#L345) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WMagic.resultPrec` L105 | Перенесено | [logic::wmagic_result_prec](../crates/remains-logic/src/native/projectiles.rs#L283) | Compute final magic precision with weapon and caller multipliers. |
| 1 | `fe.weapon.WPaint.animate` L102 | Сгенерировано | [logic::WPaint_animate](../crates/remains-logic/src/generated/block_12.rs#L387) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WPaint.animate` L102 | Перенесено | [logic::wpaint_animate](../crates/remains-logic/src/native/projectiles.rs#L313) | Sync paint weapon visual position and facing scale. |
| 1 | `fe.weapon.WPunch.animate` L77 | Сгенерировано | [logic::WPunch_animate](../crates/remains-logic/src/generated/block_12.rs#L412) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WPunch.animate` L77 | Перенесено | [logic::wpunch_animate](../crates/remains-logic/src/native/projectiles.rs#L332) | No-op animation hook for punch weapon. |
| 1 | `fe.weapon.WPunch.attack` L68 | Сгенерировано | [logic::WPunch_attack](../crates/remains-logic/src/generated/block_12.rs#L401) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WPunch.attack` L68 | Перенесено | [logic::wpunch_attack](../crates/remains-logic/src/native/projectiles.rs#L327) | Start punch attack cooldown when ready. |
| 1 | `fe.weapon.WThrow.detonator` L297 | Сгенерировано | [logic::WThrow_detonator](../crates/remains-logic/src/generated/block_12.rs#L520) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WThrow.detonator` L297 | Перенесено | [logic::wthrow_detonator](../crates/remains-logic/src/native/projectiles.rs#L375) | Activate all radio-linked mines in the current location matching id. |
| 1 | `fe.weapon.WThrow.getAmmo` L268 | Сгенерировано | [logic::WThrow_getAmmo](../crates/remains-logic/src/generated/block_12.rs#L491) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WThrow.getAmmo` L268 | Перенесено | [logic::wthrow_get_ammo](../crates/remains-logic/src/native/projectiles.rs#L358) | Consume thrown weapon ammo from player inventory or local count. |
| 1 | `fe.weapon.WThrow.getRot` L122 | Сгенерировано | [logic::WThrow_getRot](../crates/remains-logic/src/generated/block_12.rs#L463) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WThrow.getRot` L122 | Перенесено | [logic::wthrow_get_rot](../crates/remains-logic/src/native/projectiles.rs#L346) | Compute throw angular velocity from horizontal offset and velocity. |
| 1 | `fe.weapon.WThrow.getVel` L117 | Сгенерировано | [logic::WThrow_getVel](../crates/remains-logic/src/generated/block_12.rs#L417) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WThrow.getVel` L117 | Перенесено | [logic::wthrow_get_vel](../crates/remains-logic/src/native/projectiles.rs#L337) | Compute throw launch velocity capped by weapon speed. |
| 1 | `fe.weapon.WThrow.reloadWeapon` L264 | Сгенерировано | [logic::WThrow_reloadWeapon](../crates/remains-logic/src/generated/block_12.rs#L486) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WThrow.reloadWeapon` L264 | Перенесено | [logic::wthrow_reload_weapon](../crates/remains-logic/src/native/projectiles.rs#L353) | No-op reload hook for thrown weapons. |
| 1 | `fe.weapon.Weapon.addVisual2` L944 | Сгенерировано | [logic::Weapon_addVisual2](../crates/remains-logic/src/generated/block_11.rs#L468) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.addVisual2` L944 | Перенесено | [logic::weapon_add_visual2](../crates/remains-logic/src/native/weapons.rs#L373) | Attach the weapon visual to its world layer for type 5 weapons. |
| 1 | `fe.weapon.Weapon.animate` L1964 | Сгенерировано | [logic::Weapon_animate](../crates/remains-logic/src/generated/block_11.rs#L1034) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.animate` L1964 | Перенесено | [logic::weapon_animate](../crates/remains-logic/src/native/weapons.rs#L660) | Update weapon visual position, prep animation frame, facing, and rotation. |
| 1 | `fe.weapon.Weapon.attackPos` L1389 | Сгенерировано | [logic::Weapon_attackPos](../crates/remains-logic/src/generated/block_11.rs#L490) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.attackPos` L1389 | Перенесено | [logic::weapon_attack_pos](../crates/remains-logic/src/native/weapons.rs#L387) | Return whether the weapon's attack and reload cooldowns have elapsed. |
| 1 | `fe.weapon.Weapon.avail` L1857 | Сгенерировано | [logic::Weapon_avail](../crates/remains-logic/src/generated/block_11.rs#L899) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.avail` L1857 | Перенесено | [logic::weapon_avail](../crates/remains-logic/src/native/weapons.rs#L597) | Return the availability code based on HP, player level, skill level, and ammo. |
| 1 | `fe.weapon.Weapon.crash` L1888 | Сгенерировано | [logic::Weapon_crash](../crates/remains-logic/src/generated/block_11.rs#L1021) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.crash` L1888 | Перенесено | [logic::weapon_crash](../crates/remains-logic/src/native/weapons.rs#L650) | No-op weapon wear hook in the base Weapon class. |
| 1 | `fe.weapon.Weapon.detonator` L1959 | Сгенерировано | [logic::Weapon_detonator](../crates/remains-logic/src/generated/block_11.rs#L1028) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.detonator` L1959 | Перенесено | [logic::weapon_detonator](../crates/remains-logic/src/native/weapons.rs#L655) | Return false because base Weapon has no detonator. |
| 1 | `fe.weapon.Weapon.err` L396 | Сгенерировано | [logic::Weapon_err](../crates/remains-logic/src/generated/block_11.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.err` L396 | Перенесено | [logic::weapon_err](../crates/remains-logic/src/native/weapons.rs#L138) | Format an error string identifying the weapon and its owner. |
| 1 | `fe.weapon.Weapon.getAmmoParam` L863 | Сгенерировано | [logic::Weapon_getAmmoParam](../crates/remains-logic/src/generated/block_11.rs#L416) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.getAmmoParam` L863 | Перенесено | [logic::weapon_get_ammo_param](../crates/remains-logic/src/native/weapons.rs#L345) | Read magazine, reload, mana, and magic cost attributes from XML. |
| 1 | `fe.weapon.Weapon.getBulXY` L1394 | Сгенерировано | [logic::Weapon_getBulXY](../crates/remains-logic/src/generated/block_11.rs#L506) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.getBulXY` L1394 | Перенесено | [logic::weapon_get_bul_xy](../crates/remains-logic/src/native/weapons.rs#L397) | Compute bullet spawn coordinates from the emitter clip or fall back to weapon X/Y. |
| 1 | `fe.weapon.Weapon.getCharParam` L777 | Сгенерировано | [logic::Weapon_getCharParam](../crates/remains-logic/src/generated/block_11.rs#L291) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.getCharParam` L777 | Перенесено | [logic::weapon_get_char_param](../crates/remains-logic/src/native/weapons.rs#L283) | Read combat characteristic attributes from XML onto the weapon. |
| 1 | `fe.weapon.Weapon.getDopParam` L681 | Сгенерировано | [logic::Weapon_getDopParam](../crates/remains-logic/src/generated/block_11.rs#L136) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.getDopParam` L681 | Перенесено | [logic::weapon_get_dop_param](../crates/remains-logic/src/native/weapons.rs#L213) | Read secondary effect attributes from XML onto the weapon. |
| 1 | `fe.weapon.Weapon.getPhisParam` L709 | Сгенерировано | [logic::Weapon_getPhisParam](../crates/remains-logic/src/generated/block_11.rs#L177) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.getPhisParam` L709 | Перенесено | [logic::weapon_get_phis_param](../crates/remains-logic/src/native/weapons.rs#L234) | Read physics and ballistics attributes from XML onto the weapon. |
| 1 | `fe.weapon.Weapon.getSndParam` L641 | Сгенерировано | [logic::Weapon_getSndParam](../crates/remains-logic/src/generated/block_11.rs#L82) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.getSndParam` L641 | Перенесено | [logic::weapon_get_snd_param](../crates/remains-logic/src/native/weapons.rs#L189) | Read sound configuration attributes from XML onto the weapon. |
| 1 | `fe.weapon.Weapon.getVisParam` L593 | Сгенерировано | [logic::Weapon_getVisParam](../crates/remains-logic/src/generated/block_11.rs#L26) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.getVisParam` L593 | Перенесено | [logic::weapon_get_vis_param](../crates/remains-logic/src/native/weapons.rs#L150) | Read visual configuration attributes from XML onto the weapon. |
| 1 | `fe.weapon.Weapon.repair` L1879 | Сгенерировано | [logic::Weapon_repair](../crates/remains-logic/src/generated/block_11.rs#L1005) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.repair` L1879 | Перенесено | [logic::weapon_repair](../crates/remains-logic/src/native/weapons.rs#L638) | Restore weapon HP by an integer amount capped at maxhp. |
| 1 | `fe.weapon.Weapon.resultDamage` L1624 | Сгенерировано | [logic::Weapon_resultDamage](../crates/remains-logic/src/generated/block_11.rs#L589) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.resultDamage` L1624 | Перенесено | [logic::weapon_result_damage](../crates/remains-logic/src/native/weapons.rs#L436) | Compute final weapon damage from base damage, multipliers, skill, and wear. |
| 1 | `fe.weapon.Weapon.resultPrec` L1629 | Сгенерировано | [logic::Weapon_resultPrec](../crates/remains-logic/src/generated/block_11.rs#L622) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.resultPrec` L1629 | Перенесено | [logic::weapon_result_prec](../crates/remains-logic/src/native/weapons.rs#L454) | Compute effective weapon precision including stance and owner modifiers. |
| 1 | `fe.weapon.Weapon.resultRapid` L1634 | Сгенерировано | [logic::Weapon_resultRapid](../crates/remains-logic/src/generated/block_11.rs#L655) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.resultRapid` L1634 | Перенесено | [logic::weapon_result_rapid](../crates/remains-logic/src/native/weapons.rs#L471) | Return the base rapid interval coerced to Number. |
| 1 | `fe.weapon.Weapon.setBullet` L1664 | Сгенерировано | [logic::Weapon_setBullet](../crates/remains-logic/src/generated/block_11.rs#L665) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.setBullet` L1664 | Перенесено | [logic::weapon_set_bullet](../crates/remains-logic/src/native/weapons.rs#L476) | Copy weapon, ammo modifier, and owner crit properties onto a spawned bullet. |
| 1 | `fe.weapon.Weapon.status` L1824 | Сгенерировано | [logic::Weapon_status](../crates/remains-logic/src/generated/block_11.rs#L822) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.status` L1824 | Перенесено | [logic::weapon_status](../crates/remains-logic/src/native/weapons.rs#L560) | Return the numeric status code for the weapon's current readiness state. |
| 2 | `fe.graph.BackObj.BackObj` L41 | Частично | [import::decoration](../crates/remains-import/src/materials.rs#L147) | XML positions, layer, scale, opacity and fixed frame. No randomized mirroring or light switches. |
| 2 | `fe.graph.Grafon.drawBackWall` L706 | Частично | [import::backdrop](../crates/remains-import/src/textures.rs#L251) | Repeat the room wall or default concrete, excluding sky and cutout variants. |
| 2 | `fe.graph.Grafon.drawWater` L921 | Частично | [import::water](../crates/remains-import/src/player/scenery.rs#L281) | Surface and submerged frames for each room type. Destruction updates pending. |
| 2 | `fe.inter.Appear.colorToTransform` L290 | Частично | [import::palette](../crates/remains-import/src/player/mod.rs#L102) | Default RGB multipliers without the appearance editor. |
| 2 | `fe.loc.Location.lighting` L3071 | Перенесено | [logic::location_lighting](../crates/remains-logic/src/native/location.rs#L1193) | Raycast tile visibility from an origin point and update `lightBmp`. |
| 2 | `fe.loc.Location.lighting` L3071 | Перенесено | [sim::cast](../crates/remains-sim/src/lighting.rs#L69) | Grid-based raycast fog-of-war using tile opacity and water attenuation. |
| 2 | `fe.loc.Tile.dec` L204 | Частично | [import::decode](../crates/remains-import/src/materials.rs#L195) | Tile codes and mirror variants. |
| 2 | `fe.unit.Unit.checkStairs` L2579 | Частично | [sim::climb](../crates/remains-sim/src/terrain.rs#L89) | Ladder alignment, ascent, descent and release. |
| 2 | `fe.unit.Unit.collisionAll` L2539 | Частично | [sim::blocked](../crates/remains-sim/src/lib.rs#L348) | Solid geometry only, no interactive objects. |
| 2 | `fe.unit.Unit.forces` L1913 | Частично | [sim::forces](../crates/remains-sim/src/lib.rs#L356) | Gravity, flight drag and water. Perks pending. |
| 2 | `fe.unit.UnitPlayer.forces` L710 | Частично | [sim::forces](../crates/remains-sim/src/lib.rs#L356) | Gravity, flight drag and water. Perks pending. |
| 2 | `fe.unit.UnitPlayer.otherVisual` L4774 | Частично | [import::scene](../crates/remains-import/src/player/mod.rs#L203) | Colored layers and PipBuck attachment. Equipment pending. |
| 2 | `fe.unit.UnitPlayer.sit` L2069 | Частично | [sim::control](../crates/remains-sim/src/lib.rs#L431) | Movement, dash and flight. Special abilities and equipment effects pending. |
| 2 | `fe.unit.UnitPon.setWeaponPos` L22 | Частично | [sim::weapon_anchor](../crates/remains-sim/src/pony.rs#L40) | Body and telekinetic anchors. No equipment rendering. |
| 2 | `fe.unit.UnitPon.sndStep` L82 | Частично | [sim::step](../crates/remains-sim/src/pony.rs#L15) | Deterministic gait cues, before material and random variant selection. |
| 3 | `fe.inter.Appear.setTransforms` L229 | Частично | [import::palette](../crates/remains-import/src/player/mod.rs#L102) | Default RGB multipliers without the appearance editor. |
| 3 | `fe.loc.Location.buildLoc` L347 | Частично | [import::visit_rooms](../crates/remains-import/src/lib.rs#L132) | Room coordinates, tiles, backdrops, water and decoration placement. |
| 3 | `fe.loc.Location.lightAll` L3057 | Перенесено | [sim::light_sources](../crates/remains-sim/src/lighting.rs#L207) | Illuminate around each light-emitting room object. |
| 3 | `fe.unit.Unit.unsit` L2530 | Частично | [sim::control](../crates/remains-sim/src/lib.rs#L431) | Movement, dash and flight. Special abilities and equipment effects pending. |
| 4 | `fe.unit.Unit.outLoc` L1880 | Частично | [sim::tick_land](../crates/remains-sim/src/travel.rs#L76) | Open XY exits only. Doors and scripted restrictions pending. |
| 5 | `fe.inter.Camera.setZoom` L104 | Частично | [client::cycle](../crates/remains-client/src/camera.rs#L28) | Native view, cover and fit using the logical stage. No menu persistence. |
| 6 | `fe.graph.Grafon.drawLoc` L355 | Частично | [import::lights](../crates/remains-import/src/player/scenery.rs#L229) | Static light overlays from the corresponding back_*_l clips. No dynamic occlusion. |
| 6 | `fe.graph.Grafon.drawLoc` L355 | Частично | [import::compose](../crates/remains-import/src/textures.rs#L295) | Material fills, back objects, layered stair and ladder clips. Border masks pending. |
| 6 | `fe.inter.Camera.calc` L162 | Частично | [client::tick](../crates/remains-client/src/camera.rs#L18) | Player tracking, small upward motion damping and vertical offset. Aim and shake pending. |
| 6 | `fe.inter.Camera.setLoc` L70 | Частично | [client::enter](../crates/remains-client/src/camera.rs#L12) | Recenter at spawn and room transitions. The opening land uses fixed dimensions. |
| 6 | `fe.loc.Box.checkWater` L1136 | Частично | [sim::tick](../crates/remains-sim/src/objects.rs#L43) | Physical motion, excluding levitation, damage and effects. |
| 6 | `fe.loc.Box.run` L961 | Частично | [sim::run](../crates/remains-sim/src/objects.rs#L75) | Solid cells, one-way tops and resting boxes. |
| 7 | `fe.unit.Pers.invMassParam` L2071 | Частично | [sim::burden](../crates/remains-sim/src/pers.rs#L29) | Movement thresholds outside base and training rooms. |
| 7 | `fe.unit.UnitPlayer.animate` L4142 | Частично | [client::advance](../crates/remains-client/src/animation.rs#L43) | Locomotion and stance changes. No combat, aim or idle variants. |
| 10 | `fe.unit.Unit.checkWater` L2621 | Частично | [sim::check_water](../crates/remains-sim/src/terrain.rs#L17) | Two immersion probes. Oxygen and hazards pending. |
| 15 | `fe.loc.Land.gotoLoc` L1263 | Частично | [sim::tick_land](../crates/remains-sim/src/travel.rs#L76) | Open XY exits only. Doors and scripted restrictions pending. |
| 15 | `fe.unit.Unit.run` L2027 | Частично | [sim::run](../crates/remains-sim/src/lib.rs#L640) | Substeps and axis resolution for the player. |
| 15 | `fe.unit.Unit.step` L1759 | Частично | [sim::tick](../crates/remains-sim/src/lib.rs#L239) | Fixed player tick only, no entity scheduling or effects. |
| 15 | `fe.unit.UnitPlayer.outLoc` L540 | Частично | [sim::tick_land](../crates/remains-sim/src/travel.rs#L76) | Open XY exits only. Doors and scripted restrictions pending. |
| 17 | `fe.unit.UnitPlayer.UnitPlayer` L329 | Частично | [import::load](../crates/remains-import/src/player/mod.rs#L275) | Base visual only, loaded from the local SWF. |
| 18 | `fe.loc.Box.Box` L118 | Частично | [import::definition](../crates/remains-import/src/objects.rs#L33) | Physical definitions. Container contents and scripts pending. |
| 18 | `fe.loc.Box.step` L534 | Частично | [sim::tick](../crates/remains-sim/src/objects.rs#L43) | Physical motion, excluding levitation, damage and effects. |
| 18 | `fe.unit.UnitPlayer.control` L2078 | Частично | [sim::control](../crates/remains-sim/src/lib.rs#L431) | Movement, dash and flight. Special abilities and equipment effects pending. |
| 18 | `fe.unit.UnitPlayer.control` L2078 | Частично | [sim::climb](../crates/remains-sim/src/terrain.rs#L89) | Ladder alignment, ascent, descent and release. |
| 19 | `fe.loc.Location.createObj` L1966 | Частично | [import::placement](../crates/remains-import/src/objects.rs#L75) | Fixed XML placements of Box objects. |
| 19 | `fe.loc.Location.preStep` L2187 | Частично | [sim::spawn](../crates/remains-sim/src/objects.rs#L190) | Settle the room before the first visible frame. |
| 19 | `fe.loc.Location.step` L3301 | Частично | [sim::step_objects](../crates/remains-sim/src/lib.rs#L271) | Resolve the player's weight before stepping boxes. |
| 19 | `fe.unit.UnitPlayer.actions` L891 | Частично | [sim::actions](../crates/remains-sim/src/lib.rs#L394) | Dash cooldown and movement stamina. |
| 22 | `fe.loc.Land.buildSpecifLand` L662 | Частично | [import::placed_rooms](../crates/remains-import/src/lib.rs#L141) | Fixed opening rooms. No procedural generation. |
| 26 | `fe.World.step` L1225 | Частично | [sim::tick](../crates/remains-sim/src/lib.rs#L239) | Fixed player tick only, no entity scheduling or effects. |

## В плане

- Уровень 2 · `fe.loc.Location.setDoor` L798 — Размещение дверей
- Уровень 3 · `fe.unit.UnitPlayer.setWeaponPos` L3510 — Точка крепления оружия
- Уровень 4 · `fe.unit.Unit.getXmlParam` L962 — Параметры тела и скорости из данных персонажа
- Уровень 9 · `fe.unit.UnitPlayer.changeArmor` L3742 — Выбор слоёв экипировки
- Уровень 22 · `fe.loc.Location.setObjects` L1006 — Объекты и триггеры комнаты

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

- **Перенесено** — `mainMenuOn`, `funOver`, `funOut`, `setLangButtons`, `setMainButton`, `setScrollInfo`, `mainLoadOff`, `selectHandler`, `mainNewOff`, `updNewMode`, `infoMode`, `showButtons`, `funAboutOk`, `log`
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

- **Перенесено** — `Res`, `istxt`, `advText`, `repText`, `namesArr`, `lpName`, `getDate`, `numb`, `formatText`, `gameTime`, `rainbow`, `getVis`, `getClass`
- **Без отметки** — `txt`, `guiText`, `pipText`, `messText`, `addKeys`

</details>

<details><summary>fe.Snd (13/18)</summary>

- **Перенесено** — `Snd`, `save`, `pan`, `initSnd`, `loadMusic`, `onIOError`, `musicLoaded`, `resLoaded`, `playMusic`, `stopMusic`, `ps`, `pshum`, `resetShum`
- **Без отметки** — `load`, `mmLoaded`, `combatMusic`, `updateMusicVol`, `step`

</details>

<details><summary>fe.TextLoader (2/4)</summary>

- **Перенесено** — `TextLoader`, `funProgress`
- **Без отметки** — `onCompleteLoadText`, `onErrorLoadText`

</details>

<details><summary>fe.World (14/40)</summary>

- **Частично** — `step`
- **Перенесено** — `initLangs`, `textsLoadOk`, `roomsLoadOk`, `consolOnOff`, `cur`, `quake`, `possiblyOut`, `time___metr`, `gc`, `getLoadScreen`, `waitLoadClick`, `offLoadScreen`, `getSave`
- **Без отметки** — `World`, `onCompleteLoadLang`, `onErrorLoadLang`, `defuxLang`, `init2`, `onDeactivate`, `resizeScreen`, `newGame`, `newGame1`, `newGame2`, `loadGame`, `ativateLand`, `ativateLoc`, `redrawLoc`, `exitLand`, `exitStep`, `ggDieStep`, `showError`, `setLoadScreen`, `showScene`, `unshowScene`, `endgame`, `saveToObj`, `saveGame`, `saveConfig`, `weaponWrite`

</details>

<details><summary>fe.graph.BackObj (2/2)</summary>

- **Частично** — `BackObj`
- **Перенесено** — `onoff`

</details>

<details><summary>fe.graph.Displ (2/2)</summary>

- **Перенесено** — `Displ`, `anim`

</details>

<details><summary>fe.graph.Emitter (0/4)</summary>

- **Без отметки** — `Emitter`, `init`, `emit`, `cast`

</details>

<details><summary>fe.graph.GrLoader (1/3)</summary>

- **Перенесено** — `GrLoader`
- **Без отметки** — `funLoaded`, `funProgress`

</details>

<details><summary>fe.graph.Grafon (16/25)</summary>

- **Частично** — `drawLoc`, `drawBackWall`, `drawWater`
- **Перенесено** — `allProgress`, `createCursor`, `getObj`, `setFonSize`, `warShadow`, `setLight`, `setMCT`, `drawSats`, `onSats`, `decal`, `gwall`, `paint`, `specEffect`
- **Без отметки** — `Grafon`, `checkLoaded`, `createCursors`, `drawFon`, `drawAllObjs`, `drawKusok`, `getSpriteList`, `tileDie`, `dyrka`

</details>

<details><summary>fe.graph.Material (0/1)</summary>

- **Без отметки** — `Material`

</details>

<details><summary>fe.graph.Part (3/6)</summary>

- **Перенесено** — `Part`, `blit`, `initVis`
- **Без отметки** — `setNull`, `initBlit`, `step`

</details>

<details><summary>fe.inter.Appear (8/22)</summary>

- **Частично** — `setTransforms`, `colorToTransform`
- **Перенесено** — `funcOn`, `funcOff`, `setColors`, `setRGB`, `changeHair1`, `chBut`
- **Без отметки** — `Appear`, `setLang`, `attach`, `detach`, `buttonOk`, `buttonCancel`, `buttonDef`, `save`, `saveOst`, `load`, `chColor`, `changeHandler`, `openHandler`, `setColor`

</details>

<details><summary>fe.inter.Camera (5/5)</summary>

- **Частично** — `setLoc`, `setZoom`, `calc`
- **Перенесено** — `Camera`, `setKoord`

</details>

<details><summary>fe.inter.Consol (2/6)</summary>

- **Перенесено** — `Consol`, `off`
- **Без отметки** — `onKeyboardDownEvent`, `onButEnter`, `onButClose`, `analis`

</details>

<details><summary>fe.inter.Ctr (17/24)</summary>

- **Перенесено** — `clearAll`, `setKeyboard`, `step`, `updateKeys`, `gotoDef`, `save`, `checkKey`, `retKey`, `permissKey`, `requestKey`, `requestOk`, `onMouseMove1`, `onMouseUp1`, `onRightMouse`, `onRightMouseUp1`, `onMiddleMouseUp1`, `onKeyboardUpEvent`
- **Без отметки** — `Ctr`, `load`, `onMouseDown1`, `onRightMouseDown1`, `onMiddleMouseDown1`, `onMouseWheel1`, `onKeyboardDownEvent`

</details>

<details><summary>fe.inter.GUI (15/44)</summary>

- **Перенесено** — `resizeScreen`, `setStatus`, `hpBarOnOff`, `allOff`, `setHolder`, `setOd`, `setHp`, `setXp`, `setOtstup`, `setEffects`, `diflock`, `remStr`, `hpBarBoss`, `scrollClick`, `setSats`
- **Без отметки** — `GUI`, `showSelector`, `setFavs`, `setSelector`, `unshowSelector`, `allOn`, `setWeapon`, `setItems`, `setVisibility`, `setMana`, `setPet`, `offCelObj`, `setTopText`, `setCelObj`, `dif`, `setAll`, `showPortCel`, `infoText`, `infoEffText`, `bulb`, `floatText`, `messText`, `informText`, `dialog`, `showHelp`, `dialText`, `impMess`, `critHP`, `step`

</details>

<details><summary>fe.inter.PipBuck (10/24)</summary>

- **Перенесено** — `setButtons`, `resizeScreen`, `assignKey`, `helpShow`, `helpUnshow`, `massShow`, `massUnshow`, `ritem3`, `med`, `setArmor`
- **Без отметки** — `PipBuck`, `updateLang`, `toNormalMode`, `pageClick`, `pipClose`, `snd`, `onoff`, `supply`, `setPage`, `allItems`, `setRPanel`, `ritem1`, `ritem2`, `step`

</details>

<details><summary>fe.inter.PipPage (19/37)</summary>

- **Перенесено** — `setStyle`, `yel`, `red`, `pink`, `mass`, `blue`, `addVar`, `setButtons`, `setSubPages`, `setSigns`, `setStatItem`, `statInfo`, `itemClick`, `itemRightClick`, `checkQuest`, `selCat`, `checkCat`, `scroll`, `step`
- **Без отметки** — `PipPage`, `effStr`, `infoStr`, `updateLang`, `page2Click`, `setStatus`, `setStatItems`, `setIco`, `infoItem`, `craftInfo`, `infoQuest`, `factor`, `setTopText`, `initCats`, `setCats`, `selCatEvent`, `statScroll`, `onMouseWheel1`

</details>

<details><summary>fe.inter.PipPageApp (0/4)</summary>

- **Без отметки** — `PipPageApp`, `funVidOk`, `funVidCancel`, `setSubPages`

</details>

<details><summary>fe.inter.PipPageInfo (7/19)</summary>

- **Перенесено** — `isKol`, `getParam`, `onMouseDown`, `funCenter`, `setMapSize`, `funWMapClick`, `funWMapOver`
- **Без отметки** — `PipPageInfo`, `setSubPages`, `setStatItem`, `statInfo`, `infoUnit`, `vulner`, `itemClick`, `transOk`, `onMouseUp`, `funZoomP`, `funZoomM`, `scroll`

</details>

<details><summary>fe.inter.PipPageInv (1/11)</summary>

- **Перенесено** — `step`
- **Без отметки** — `PipPageInv`, `setSubPages`, `showBottext`, `setStatItem`, `statInfo`, `itemClick`, `itemRightClick`, `assignKey`, `showH`, `buttonOk`

</details>

<details><summary>fe.inter.PipPageMed (1/7)</summary>

- **Перенесено** — `setStatItem`
- **Без отметки** — `PipPageMed`, `setSubPages`, `statInfo`, `page2Click`, `showBottext`, `itemClick`

</details>

<details><summary>fe.inter.PipPageOpt (2/18)</summary>

- **Перенесено** — `setVisKey`, `selectHandler`
- **Без отметки** — `PipPageOpt`, `saveObj`, `showSaveInfo`, `setSubPages`, `setStatItem`, `showSetKey`, `unshowSetKey`, `setStatus`, `updateLang`, `optScroll`, `optCheck`, `itemClick`, `transOk`, `completeHandler`, `gotoDef`, `statInfo`

</details>

<details><summary>fe.inter.PipPageStat (1/12)</summary>

- **Перенесено** — `unselSkill`
- **Без отметки** — `PipPageStat`, `setSubPages`, `setSigns`, `setStatItem`, `statInfo`, `selSkill`, `showBottext`, `itemClick`, `itemRightClick`, `transOk`, `gotoDef`

</details>

<details><summary>fe.inter.PipPageVault (2/13)</summary>

- **Перенесено** — `nsClick`, `checkAmmo`
- **Без отметки** — `PipPageVault`, `setSubPages`, `showBottext`, `setStatItem`, `statInfo`, `chKol`, `nsCh`, `itemClick`, `itemRightClick`, `sbrosHlam`, `transOk`

</details>

<details><summary>fe.inter.PipPageVend (2/17)</summary>

- **Перенесено** — `unselBuy`, `nsClick`
- **Без отметки** — `PipPageVend`, `setSubPages`, `setSigns`, `page2Click`, `showBottext`, `setStatItem`, `statInfo`, `selBuy`, `nsCh`, `itemClick`, `itemRightClick`, `transOk`, `trade`, `sell`, `sellAll`

</details>

<details><summary>fe.inter.PipPageWork (1/8)</summary>

- **Перенесено** — `setStatItem`
- **Без отметки** — `PipPageWork`, `setSubPages`, `statInfo`, `showBottext`, `checkScheme`, `minusCraftComp`, `itemClick`

</details>

<details><summary>fe.inter.Sats (6/17)</summary>

- **Перенесено** — `Sats`, `getReady`, `drawUnit`, `mOver`, `mOut`, `offUnits`
- **Без отметки** — `onoff`, `step`, `step2`, `clearAll`, `setCel`, `unsetCel`, `act`, `getPrec`, `getUnits`, `mMove`, `trass`

</details>

<details><summary>fe.inter.SatsCel (1/3)</summary>

- **Перенесено** — `run`
- **Без отметки** — `SatsCel`, `remove`

</details>

<details><summary>fe.inter.Stand (4/16)</summary>

- **Перенесено** — `showWeapon`, `setButtons`, `itemOut`, `resizeScreen`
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

- **Частично** — `Box`, `step`, `run`, `checkWater`
- **Перенесено** — `addVisual`, `remVisual`, `attDoor`, `attMoln`, `forces`, `checkShelf`, `runVis`, `collisionTile`
- **Без отметки** — `save`, `command`, `setNull`, `setVisState`, `initDoor`, `setDoor`, `udarBullet`, `damage`, `die`, `attDrop`, `checkStay`, `collisionAll`, `bindUnit`, `bindMove`, `sound`, `initFun`, `funGenerator`

</details>

<details><summary>fe.loc.CheckPoint (1/10)</summary>

- **Перенесено** — `addVisual`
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

<details><summary>fe.loc.Location (33/74)</summary>

- **Частично** — `buildLoc`, `createObj`, `preStep`, `step`
- **Перенесено** — `addPlayer`, `colorFilter`, `addSignPost`, `addEnSpawn`, `setNoObj`, `mainFrame`, `setKolEn`, `randomUnit`, `randomCid`, `resetUnits`, `isAct`, `getTile`, `getAbsTile`, `collisionUnit`, `insKontur`, `uslKontur`, `uslPontur`, `uslBontur`, `testTile`, `drawMapObj`, `budilo`, `electroCheck`, `robocellActivate`, `lightAll`, `lighting`, `lighting2`, `showSign`, `newGrenade`, `remGrenade`
- **В плане** — `setDoor`, `setObjects`
- **Без отметки** — `Location`, `setRandomUnits`, `putRandomLoot`, `createUnit`, `createPhoenix`, `createTransmitter`, `createSur`, `createHidden`, `createClouds`, `createCheck`, `createExit`, `createDoorProb`, `createXpBonuses`, `reactivate`, `out`, `addObj`, `remObj`, `isLine`, `tileKontur`, `hitTile`, `dieTile`, `rebuild`, `recalcWater`, `drawMap`, `allAct`, `signal`, `allon`, `alloff`, `enemySpawn`, `waveSpawn`, `earthQuake`, `createHealBonus`, `gwalls`, `takeXP`, `stepInvis`, `getAll`, `openAllPrize`, `getDist`, `saveObjs`

</details>

<details><summary>fe.loc.Loot (2/10)</summary>

- **Перенесено** — `shine`, `checkShelf`
- **Без отметки** — `Loot`, `addVisual`, `toTake`, `take`, `step`, `run`, `checkStay`, `checkWater`

</details>

<details><summary>fe.loc.Probation (2/16)</summary>

- **Перенесено** — `checkAllCon`, `resetWave`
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

- **Перенесено** — `addVisual`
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

- **Перенесено** — `save`, `getChance`, `off`, `moveTo`, `receipt`
- **Без отметки** — `Interact`, `step`, `update`, `setAct`, `act`, `actOsn`, `dieCont`, `load`, `setDoor`, `explosion`, `discharge`, `alarm`, `alarm2`, `robocellFail`, `genRobot`, `needRuna`, `useRuna`, `allAct`, `beginAct`, `shine`, `signal`, `command`, `move`, `sound`, `replic`, `loot`

</details>

<details><summary>fe.serv.Item (5/7)</summary>

- **Перенесено** — `itemTip`, `getPrice`, `getMultPrice`, `save`, `trade`
- **Без отметки** — `Item`, `checkAuto`

</details>

<details><summary>fe.serv.LootGen (4/9)</summary>

- **Перенесено** — `LootGen`, `init`, `getRandom`, `isrnd`
- **Без отметки** — `newLoot`, `lootId`, `lootCont`, `lootDrop`, `replic`

</details>

<details><summary>fe.serv.NPC (5/14)</summary>

- **Перенесено** — `save`, `setInter`, `trig`, `landing`, `setIco`
- **Без отметки** — `NPC`, `init`, `refresh`, `activate`, `pip`, `check`, `setStatus`, `repair`, `patient`

</details>

<details><summary>fe.serv.Script (1/5)</summary>

- **Перенесено** — `analiz`
- **Без отметки** — `Script`, `start`, `step`, `com`

</details>

<details><summary>fe.serv.Vendor (1/5)</summary>

- **Перенесено** — `reset`
- **Без отметки** — `Vendor`, `setRndBuys`, `refill`, `save`

</details>

<details><summary>fe.unit.Armor (2/7)</summary>

- **Перенесено** — `setArmor`, `needComp`
- **Без отметки** — `Armor`, `getXmlParam`, `damage`, `repair`, `upgrade`

</details>

<details><summary>fe.unit.Coord (1/3)</summary>

- **Перенесено** — `rndOpened`
- **Без отметки** — `Coord`, `step`

</details>

<details><summary>fe.unit.Effect (2/9)</summary>

- **Перенесено** — `getXmlParam`, `visEff`
- **Без отметки** — `Effect`, `setEff`, `checkT`, `unsetEff`, `secEffect`, `stepEffect`, `step`

</details>

<details><summary>fe.unit.Invent (7/38)</summary>

- **Перенесено** — `getMed`, `plusItem`, `checkKol`, `takeScript`, `getKolAmmos`, `addAllAmmo`, `save`
- **Без отметки** — `Invent`, `nextItem`, `usePotion`, `useItem`, `useFav`, `addWeapon`, `remWeapon`, `updWeapon`, `respectWeapon`, `repWeapon`, `repairWeapon`, `favItem`, `addArmor`, `addSpell`, `addAllSpells`, `take`, `plus`, `minusItem`, `calcMass`, `calcWeaponMass`, `damageItems`, `retMass`, `drop`, `useRollup`, `addMin`, `addBegin`, `addAllWeapon`, `addAllItem`, `addAllArmor`, `addAll`, `addLoad`

</details>

<details><summary>fe.unit.Mine (1/11)</summary>

- **Перенесено** — `setVis`
- **Без отметки** — `Mine`, `putLoc`, `setLevel`, `setNull`, `save`, `dropLoot`, `remine`, `activate`, `die`, `control`

</details>

<details><summary>fe.unit.Pers (19/47)</summary>

- **Частично** — `invMassParam`
- **Перенесено** — `setGlobalDif`, `defaultParams`, `getSkLevel`, `getSkBonus`, `skillIsPost`, `getPostSkLevel`, `xpProgress`, `xpProgress06`, `setBegFactor`, `setFactor`, `setAllSt`, `setPonpon`, `healAll`, `checkHP`, `getLockTip`, `dopusk`, `getLockMaster`, `setRoboowl`
- **Без отметки** — `Pers`, `save`, `expa`, `getWeapLevel`, `getSkillLevel`, `setForcLevel`, `upLevel`, `recalcXP`, `addSkillPoint`, `addSkill`, `upSkill`, `setSkill`, `addPerk`, `autoPump`, `perkPoss`, `setSkillParam`, `trauma`, `damage`, `die`, `bloodDamage`, `manaDamage`, `heal`, `traumaParameters`, `armorParameters`, `setParameters`, `setInvParameters`, `getLockPickTime`, `repTex`

</details>

<details><summary>fe.unit.Spell (3/13)</summary>

- **Перенесено** — `step`, `cast_mshit`, `cast_cryst`
- **Без отметки** — `Spell`, `cast`, `cast_mwall`, `cast_kdash`, `cast_blast`, `cast_slow`, `cast_moon`, `gwall`, `cast_gwall`, `cast_invulner`

</details>

<details><summary>fe.unit.Unit (36/87)</summary>

- **Частично** — `step`, `outLoc`, `forces`, `run`, `unsit`, `collisionAll`, `checkStairs`, `checkWater`
- **Перенесено** — `checkTrig`, `setLevel`, `setHeroVulners`, `isNoResBoss`, `err`, `control`, `emergence`, `run2`, `sit`, `collisionTile`, `checkShelf`, `otryv`, `blit`, `animate`, `sndFall`, `setVisPos`, `setHpbarPos`, `setWeaponPos`, `setPunchWeaponPos`, `remEffect`, `setSkillParam`, `dopTest`, `otbros`, `hack`, `incStat`, `isMeet`, `listen`, `isrnd`
- **В плане** — `getXmlParam`
- **Без отметки** — `Unit`, `create`, `initIcos`, `initIco`, `save`, `getXmlWeapon`, `getName`, `putLoc`, `setHero`, `setNull`, `setPos`, `checkDiagon`, `teleport`, `initBlit`, `addVisual`, `remVisual`, `sndRunPlay`, `newPart`, `visDetails`, `sound`, `actions`, `makeNoise`, `attKorp`, `crash`, `destroyWall`, `explosion`, `addEffect`, `setEffParams`, `damage`, `damageWall`, `heal`, `udarBullet`, `udarUnit`, `udarBox`, `alarma`, `budilo`, `die`, `exterminate`, `expl`, `dropLoot`, `initBurn`, `runScript`, `getTileVisi`, `look`, `findCel`, `setCel`, `findGrenades`, `findLevit`, `command`, `replic`

</details>

<details><summary>fe.unit.UnitAIRobot (1/12)</summary>

- **Перенесено** — `jump`
- **Без отметки** — `UnitAIRobot`, `setHero`, `getWeapon`, `save`, `expl`, `damage`, `budilo`, `alarma`, `control`, `actPort`, `attack`

</details>

<details><summary>fe.unit.UnitAlicorn (6/25)</summary>

- **Перенесено** — `setWeaponPos`, `jump`, `castNomater`, `superSilaVse`, `upTeleObj`, `dropTeleObj`
- **Без отметки** — `UnitAlicorn`, `getXmlParam`, `setLevel`, `putLoc`, `save`, `animate`, `budilo`, `telepat`, `damage`, `alarma`, `die`, `setNull`, `control`, `castShit`, `superSila`, `findBox`, `throwTele`, `actPort`, `visDetails`

</details>

<details><summary>fe.unit.UnitAnt (2/11)</summary>

- **Перенесено** — `setVisPos`, `jump`
- **Без отметки** — `UnitAnt`, `setHero`, `getXmlParam`, `alarma`, `expl`, `animate`, `control`, `checkStairs`, `attack`

</details>

<details><summary>fe.unit.UnitBat (1/6)</summary>

- **Перенесено** — `animate`
- **Без отметки** — `UnitBat`, `setHero`, `setNull`, `alarma`, `control`

</details>

<details><summary>fe.unit.UnitBloat (1/12)</summary>

- **Перенесено** — `animate`
- **Без отметки** — `UnitBloat`, `getXmlParam`, `setHero`, `setNull`, `save`, `otbros`, `emit`, `expl`, `dropLoot`, `incStat`, `control`

</details>

<details><summary>fe.unit.UnitBloatEmitter (2/7)</summary>

- **Перенесено** — `setVisPos`, `setNull`
- **Без отметки** — `UnitBloatEmitter`, `emit`, `expl`, `dropLoot`, `control`

</details>

<details><summary>fe.unit.UnitBossAlicorn (4/20)</summary>

- **Перенесено** — `setVisPos`, `upTeleObj`, `dropTeleObj`, `command`
- **Без отметки** — `UnitBossAlicorn`, `setLevel`, `dropLoot`, `setWeaponPos`, `expl`, `putLoc`, `setNull`, `animate`, `emit`, `teleport`, `udarBullet`, `control`, `attack`, `findBox`, `throwTele`, `die`

</details>

<details><summary>fe.unit.UnitBossDron (3/12)</summary>

- **Перенесено** — `setVisPos`, `castShit`, `command`
- **Без отметки** — `UnitBossDron`, `dropLoot`, `setLevel`, `expl`, `setNull`, `animate`, `emit`, `control`, `attack`

</details>

<details><summary>fe.unit.UnitBossEncl (2/12)</summary>

- **Перенесено** — `setWeaponPos`, `command`
- **Без отметки** — `UnitBossEncl`, `die`, `putLoc`, `setLevel`, `animate`, `dropLoot`, `emit`, `setNull`, `control`, `attack`

</details>

<details><summary>fe.unit.UnitBossNecr (4/16)</summary>

- **Перенесено** — `setWeaponPos`, `jump`, `setVis`, `command`
- **Без отметки** — `UnitBossNecr`, `setLevel`, `animate`, `damage`, `setNull`, `control`, `die`, `castProtect`, `spawn`, `castCurse`, `resetProtect`, `dropLoot`

</details>

<details><summary>fe.unit.UnitBossRaider (4/14)</summary>

- **Перенесено** — `animate`, `setWeaponPos`, `jump`, `command`
- **Без отметки** — `UnitBossRaider`, `save`, `setLevel`, `dropLoot`, `damage`, `emit`, `setNull`, `control`, `attack`, `quake`

</details>

<details><summary>fe.unit.UnitBossUltra (4/15)</summary>

- **Перенесено** — `setVisPos`, `setWeaponPos`, `castShit`, `command`
- **Без отметки** — `UnitBossUltra`, `dropLoot`, `setLevel`, `expl`, `putLoc`, `setNull`, `save`, `animate`, `emit`, `control`, `attack`

</details>

<details><summary>fe.unit.UnitCaptive (1/6)</summary>

- **Перенесено** — `animate`
- **Без отметки** — `UnitCaptive`, `save`, `command`, `free`, `control`

</details>

<details><summary>fe.unit.UnitDamager (3/16)</summary>

- **Перенесено** — `setLevel`, `setVis`, `setCel`
- **Без отметки** — `UnitDamager`, `setWeapon`, `save`, `getXmlParam`, `putLoc`, `setStatus`, `expl`, `disarm`, `dropLoot`, `iExpl`, `activate`, `command`, `control`

</details>

<details><summary>fe.unit.UnitDestr (1/3)</summary>

- **Перенесено** — `setLevel`
- **Без отметки** — `UnitDestr`, `control`

</details>

<details><summary>fe.unit.UnitDron (2/9)</summary>

- **Перенесено** — `animate`, `setWeaponPos`
- **Без отметки** — `UnitDron`, `save`, `expl`, `forces`, `alarma`, `control`, `udarBullet`

</details>

<details><summary>fe.unit.UnitEncl (0/5)</summary>

- **Без отметки** — `UnitEncl`, `addVisual`, `setLevel`, `attack`, `animate`

</details>

<details><summary>fe.unit.UnitEqd (1/4)</summary>

- **Перенесено** — `setWeaponPos`
- **Без отметки** — `UnitEqd`, `dropLoot`, `animate`

</details>

<details><summary>fe.unit.UnitFish (2/7)</summary>

- **Перенесено** — `animate`, `jump`
- **Без отметки** — `UnitFish`, `setHero`, `setNull`, `alarma`, `control`

</details>

<details><summary>fe.unit.UnitGutsy (2/8)</summary>

- **Перенесено** — `setWeaponPos`, `jump`
- **Без отметки** — `UnitGutsy`, `forces`, `setLevel`, `setNull`, `animate`, `attack`

</details>

<details><summary>fe.unit.UnitHellhound (1/9)</summary>

- **Перенесено** — `jump`
- **Без отметки** — `UnitHellhound`, `getXmlParam`, `putLoc`, `checkJump`, `control`, `checkStairs`, `look`, `animate`

</details>

<details><summary>fe.unit.UnitMWall (2/7)</summary>

- **Перенесено** — `addVisual`, `visDetails`
- **Без отметки** — `UnitMWall`, `expl`, `control`, `setNull`, `die`

</details>

<details><summary>fe.unit.UnitMerc (1/8)</summary>

- **Перенесено** — `setVisPos`
- **Без отметки** — `UnitMerc`, `addVisual`, `remVisual`, `setWeaponPos`, `dropLoot`, `attack`, `animate`

</details>

<details><summary>fe.unit.UnitMonstrik (1/8)</summary>

- **Перенесено** — `jump`
- **Без отметки** — `UnitMonstrik`, `setHero`, `alarma`, `expl`, `animate`, `control`, `attack`

</details>

<details><summary>fe.unit.UnitMsp (4/9)</summary>

- **Перенесено** — `setVisPos`, `animate`, `jump`, `setLevel`
- **Без отметки** — `UnitMsp`, `putLoc`, `expl`, `dropLoot`, `control`

</details>

<details><summary>fe.unit.UnitNPC (2/10)</summary>

- **Перенесено** — `animate`, `hide`
- **Без отметки** — `UnitNPC`, `addVisual`, `setInter`, `npcFun`, `command`, `analiz`, `findCel`, `control`

</details>

<details><summary>fe.unit.UnitNecros (0/5)</summary>

- **Без отметки** — `UnitNecros`, `forces`, `expl`, `animate`, `control`

</details>

<details><summary>fe.unit.UnitPet (2/21)</summary>

- **Перенесено** — `setLevel`, `setWeaponPos`
- **Без отметки** — `UnitPet`, `expl`, `step`, `forces`, `heal`, `setNull`, `animate`, `visDetails`, `getFlyPoint`, `visCelUnit`, `findCel`, `goto`, `atk`, `call`, `recall`, `die`, `resurrect`, `repair`, `control`

</details>

<details><summary>fe.unit.UnitPhoenix (0/9)</summary>

- **Без отметки** — `UnitPhoenix`, `damage`, `die`, `expl`, `animate`, `command`, `setNull`, `tame`, `control`

</details>

<details><summary>fe.unit.UnitPlayer (26/74)</summary>

- **Частично** — `UnitPlayer`, `outLoc`, `forces`, `actions`, `sit`, `control`, `animate`, `otherVisual`
- **Перенесено** — `testFunction`, `setSpeeds`, `otbrosTele`, `castSpell`, `spellDisact`, `throwForceRelat`, `controlOn`, `unlurk`, `endAllEffect`, `clearAddictions`, `observation`, `raddamage`, `getInvAmmo`, `setPunchWeaponPos`, `setFilters`, `stopAnim`, `getStayFrame`, `refreshVis`
- **В плане** — `setWeaponPos`, `changeArmor`
- **Без отметки** — `attach`, `setNull`, `inLoc`, `addVisual`, `setLocPos`, `actPort`, `alicornPort`, `checkPort`, `manaSpell`, `bindChain`, `actTele`, `throwTele`, `dropTeleObj`, `actAction`, `crackAction`, `chit`, `controlOff`, `lookInvis`, `lineCel`, `lurk`, `setAddictions`, `heal`, `udarUnit`, `damage`, `electroDamage`, `udarBox`, `die`, `resurect`, `changeWeapon`, `changePaintWeapon`, `changeWeaponNow`, `changeSpell`, `armorAbil`, `callPet`, `uncallPet`, `alicornOn`, `alicornOff`, `ratOn`, `ratOff`, `anim`, `chSloy`, `visDetails`, `showElectroBlock`, `replic`, `sndStep`, `sndFall`

</details>

<details><summary>fe.unit.UnitPon (3/6)</summary>

- **Частично** — `setWeaponPos`, `sndStep`
- **Перенесено** — `weaponLevit`
- **Без отметки** — `UnitPon`, `sndFall`, `command`

</details>

<details><summary>fe.unit.UnitPonPon (1/6)</summary>

- **Перенесено** — `animate`
- **Без отметки** — `UnitPonPon`, `setNull`, `save`, `command`, `control`

</details>

<details><summary>fe.unit.UnitProtect (2/6)</summary>

- **Перенесено** — `setWeaponPos`, `jump`
- **Без отметки** — `UnitProtect`, `dropLoot`, `setHero`, `animate`

</details>

<details><summary>fe.unit.UnitRaider (1/18)</summary>

- **Перенесено** — `jump`
- **Без отметки** — `UnitRaider`, `getXmlParam`, `setHero`, `save`, `setWeaponPos`, `animate`, `alarma`, `dropLoot`, `emit`, `actions`, `setNull`, `checkJump`, `control`, `damage`, `replic`, `attack`, `command`

</details>

<details><summary>fe.unit.UnitRanger (0/3)</summary>

- **Без отметки** — `UnitRanger`, `attack`, `animate`

</details>

<details><summary>fe.unit.UnitRobobrain (2/3)</summary>

- **Перенесено** — `animate`, `setWeaponPos`
- **Без отметки** — `UnitRobobrain`

</details>

<details><summary>fe.unit.UnitRoller (3/9)</summary>

- **Перенесено** — `setVisPos`, `animate`, `jump`
- **Без отметки** — `UnitRoller`, `expl`, `dropLoot`, `setNull`, `control`, `attack`

</details>

<details><summary>fe.unit.UnitScythe (3/8)</summary>

- **Перенесено** — `forces`, `animate`, `getNapr`
- **Без отметки** — `UnitScythe`, `setNull`, `putLoc`, `run`, `control`

</details>

<details><summary>fe.unit.UnitSentinel (3/9)</summary>

- **Перенесено** — `animate`, `setWeaponPos`, `jump`
- **Без отметки** — `UnitSentinel`, `dropLoot`, `setLevel`, `expl`, `setNull`, `attack`

</details>

<details><summary>fe.unit.UnitSlaver (0/1)</summary>

- **Без отметки** — `UnitSlaver`

</details>

<details><summary>fe.unit.UnitSlime (2/8)</summary>

- **Перенесено** — `setVisPos`, `setVis`
- **Без отметки** — `UnitSlime`, `setNull`, `putLoc`, `setCel`, `activate`, `control`

</details>

<details><summary>fe.unit.UnitSpectre (2/6)</summary>

- **Перенесено** — `udarBullet`, `animate`
- **Без отметки** — `UnitSpectre`, `forces`, `command`, `control`

</details>

<details><summary>fe.unit.UnitSpriteBot (3/9)</summary>

- **Перенесено** — `setWeaponPos`, `animate`, `zlo`
- **Без отметки** — `UnitSpriteBot`, `expl`, `forces`, `setNull`, `alarma`, `control`

</details>

<details><summary>fe.unit.UnitThunderHead (8/17)</summary>

- **Перенесено** — `dieTurret`, `setVisPos`, `run`, `setLevel`, `dopTest`, `makeNoise`, `command`, `vzdrzhne`
- **Без отметки** — `UnitThunderHead`, `putLoc`, `setNull`, `createTurret`, `setUgolPos`, `control`, `animate`, `emit`, `vsos`

</details>

<details><summary>fe.unit.UnitThunderTurret (6/10)</summary>

- **Перенесено** — `mega`, `setLevel`, `animate`, `setVisPos`, `makeNoise`, `setHpbarPos`
- **Без отметки** — `UnitThunderTurret`, `run`, `control`, `expl`

</details>

<details><summary>fe.unit.UnitTrain (4/6)</summary>

- **Перенесено** — `control`, `die`, `visDetails`, `setLevel`
- **Без отметки** — `UnitTrain`, `setNull`

</details>

<details><summary>fe.unit.UnitTransmitter (1/6)</summary>

- **Перенесено** — `setVisPos`
- **Без отметки** — `UnitTransmitter`, `putLoc`, `expl`, `locout`, `control`

</details>

<details><summary>fe.unit.UnitTrap (1/7)</summary>

- **Перенесено** — `setVis`
- **Без отметки** — `UnitTrap`, `expl`, `disarm`, `save`, `klac`, `control`

</details>

<details><summary>fe.unit.UnitTrigger (4/16)</summary>

- **Перенесено** — `setLevel`, `setVis`, `setArea`, `areaTest`
- **Без отметки** — `UnitTrigger`, `save`, `getXmlParam`, `putLoc`, `setDamager`, `setStatus`, `die`, `expl`, `disarm`, `rearm`, `activate`, `control`

</details>

<details><summary>fe.unit.UnitTurret (4/17)</summary>

- **Перенесено** — `setLevel`, `setVisPos`, `animate`, `setWeaponPos`
- **Без отметки** — `UnitTurret`, `save`, `putLoc`, `setPos`, `alarma`, `setNull`, `hack`, `expl`, `otryv`, `command`, `damage`, `findCel`, `control`

</details>

<details><summary>fe.unit.UnitVortex (1/8)</summary>

- **Перенесено** — `animate`
- **Без отметки** — `UnitVortex`, `expl`, `forces`, `destroyWall`, `setNull`, `alarma`, `control`

</details>

<details><summary>fe.unit.UnitZebra (0/5)</summary>

- **Без отметки** — `UnitZebra`, `animate`, `control`, `damage`, `showThis`

</details>

<details><summary>fe.unit.UnitZombie (5/28)</summary>

- **Перенесено** — `setWeaponPos`, `command`, `jump`, `zakop`, `superSilaVse`
- **Без отметки** — `UnitZombie`, `setHero`, `getXmlParam`, `setLevel`, `save`, `setPos`, `animate`, `alarma`, `die`, `actions`, `setNull`, `initBurn`, `vykop`, `checkJump`, `destroyWall`, `resurrect`, `quake`, `control`, `setSuper`, `findSuper`, `superSila`, `superSila2`, `dropLoot`

</details>

<details><summary>fe.unit.VirtualUnit (2/6)</summary>

- **Перенесено** — `udarUnit`, `udarBox`
- **Без отметки** — `VirtualUnit`, `damage`, `udarBullet`, `die`

</details>

<details><summary>fe.weapon.Bullet (2/19)</summary>

- **Перенесено** — `accuracy`, `udar`
- **Без отметки** — `Bullet`, `step`, `setNull`, `err`, `bindMove`, `popadalo`, `run`, `sound`, `explosion`, `iExpl`, `explRun`, `explDestroy`, `explGas`, `explBlast`, `explBullet`, `explVis`, `explLiquid`

</details>

<details><summary>fe.weapon.MagSymbol (0/5)</summary>

- **Без отметки** — `MagSymbol`, `step`, `setNull`, `spellCast`, `err`

</details>

<details><summary>fe.weapon.PhisBullet (0/6)</summary>

- **Без отметки** — `PhisBullet`, `step`, `sensor`, `checkWater`, `popadalo`, `run`

</details>

<details><summary>fe.weapon.SmartBullet (1/3)</summary>

- **Перенесено** — `setCel`
- **Без отметки** — `SmartBullet`, `step`

</details>

<details><summary>fe.weapon.Trasser (1/3)</summary>

- **Перенесено** — `Trasser`
- **Без отметки** — `trass`, `run`

</details>

<details><summary>fe.weapon.WClub (3/12)</summary>

- **Перенесено** — `resultDamage`, `resultRapid`, `animate`
- **Без отметки** — `WClub`, `addVisual`, `remVisual`, `setPers`, `lineCel`, `actions`, `shoot`, `weaponAttack`, `crash`

</details>

<details><summary>fe.weapon.WKick (2/4)</summary>

- **Перенесено** — `attack`, `animate`
- **Без отметки** — `WKick`, `actions`

</details>

<details><summary>fe.weapon.WMagic (3/7)</summary>

- **Перенесено** — `resultDamage`, `resultPrec`, `animate`
- **Без отметки** — `WMagic`, `attack`, `setPers`, `shoot`

</details>

<details><summary>fe.weapon.WPaint (1/6)</summary>

- **Перенесено** — `animate`
- **Без отметки** — `WPaint`, `lineCel`, `actions`, `attack`, `setPaint`

</details>

<details><summary>fe.weapon.WPunch (2/4)</summary>

- **Перенесено** — `attack`, `animate`
- **Без отметки** — `WPunch`, `actions`

</details>

<details><summary>fe.weapon.WThrow (5/11)</summary>

- **Перенесено** — `getVel`, `getRot`, `reloadWeapon`, `getAmmo`, `detonator`
- **Без отметки** — `WThrow`, `attack`, `shoot`, `setTrass`, `animate`, `setNull`

</details>

<details><summary>fe.weapon.Weapon (20/40)</summary>

- **Перенесено** — `err`, `getVisParam`, `getSndParam`, `getDopParam`, `getPhisParam`, `getCharParam`, `getAmmoParam`, `addVisual2`, `attackPos`, `getBulXY`, `resultDamage`, `resultPrec`, `resultRapid`, `setBullet`, `status`, `avail`, `repair`, `crash`, `detonator`, `animate`
- **Без отметки** — `Weapon`, `create`, `getXmlParam`, `updVariant`, `step`, `addVisual`, `setNull`, `setPers`, `actions`, `attack`, `weaponAttack`, `checkAvail`, `shoot`, `setTrass`, `isLine`, `reloadWeapon`, `setAmmo`, `unloadWeapon`, `initReload`, `write`

</details>

<details><summary>visualPlayer (1/1)</summary>

- **Перенесено** — `visualPlayer`

</details>
