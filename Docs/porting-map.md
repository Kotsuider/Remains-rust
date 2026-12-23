# Карта переноса AS3 → Rust

[Метрики переноса и интеграции](metrics.md) · [Порядок переноса по уровням и прямые вызовы](porting-levels.md)

Включены классы пакета `fe` и `visualPlayer` из базового `pfe.swf`. Сгенерированные клипы `pfe_fla`, Flash UI, DLC и вариант pfe60 вне реестра. Номер строки относится к локальной выгрузке `extracted/pfe/scripts`. Точки в имени класса соответствуют каталогам.

Всего классов **147**, методов и конструкторов **1769**. Счётчики отражают разметку, а объём работы у методов разный.

| Состояние | Методов | Критерий |
|---|---:|---|
| Сверено | 6 | Есть проверка поведения против AIR |
| Перенесено | 1022 | Все известные ветки реализованы |
| Сгенерировано | 0 | Есть перевод тела на Rust. Подключение зависимостей и сверка учитываются отдельно |
| Частично | 22 | Перенесена часть поведения |
| В плане | 2 | Ближайшие задачи |
| Без отметки | 717 | Соответствие пока не указано |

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
| 1 | `fe.MainMenu.funAboutOk` L729 | Сгенерировано | [logic::MainMenu_funAboutOk](../crates/remains-logic/src/generated/block_22.rs#L705) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.funAboutOk` L729 | Перенесено | [logic::main_menu_fun_about_ok](../crates/remains-logic/src/native/world.rs#L398) | Close the about dialog and remove its cancel click listener. |
| 1 | `fe.MainMenu.funOut` L235 | Сгенерировано | [logic::MainMenu_funOut](../crates/remains-logic/src/generated/block_22.rs#L205) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.funOut` L235 | Перенесено | [logic::main_menu_fun_out](../crates/remains-logic/src/native/world.rs#L164) | Restore a main menu button background after hover. |
| 1 | `fe.MainMenu.funOver` L229 | Сгенерировано | [logic::MainMenu_funOver](../crates/remains-logic/src/generated/block_22.rs#L174) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.funOver` L229 | Перенесено | [logic::main_menu_fun_over](../crates/remains-logic/src/native/world.rs#L159) | Highlight a main menu button background on hover. |
| 1 | `fe.MainMenu.infoMode` L669 | Сгенерировано | [logic::MainMenu_infoMode](../crates/remains-logic/src/generated/block_22.rs#L658) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.infoMode` L669 | Перенесено | [logic::main_menu_info_mode](../crates/remains-logic/src/native/world.rs#L378) | Copy the hovered difficulty button description into the dialog readout. |
| 1 | `fe.MainMenu.log` L799 | Сгенерировано | [logic::MainMenu_log](../crates/remains-logic/src/generated/block_22.rs#L725) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.log` L799 | Перенесено | [logic::main_menu_log](../crates/remains-logic/src/native/world.rs#L408) | Append a semicolon-delimited message to the loading log text field. |
| 1 | `fe.MainMenu.mainLoadOff` L412 | Сгенерировано | [logic::MainMenu_mainLoadOff](../crates/remains-logic/src/generated/block_22.rs#L376) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.mainLoadOff` L412 | Перенесено | [logic::main_menu_main_load_off](../crates/remains-logic/src/native/world.rs#L234) | Hide the load dialog, detach button/slot listeners, and re-enable animation. |
| 1 | `fe.MainMenu.mainMenuOn` L118 | Сгенерировано | [logic::MainMenu_mainMenuOn](../crates/remains-logic/src/generated/block_22.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.mainMenuOn` L118 | Перенесено | [logic::main_menu_on](../crates/remains-logic/src/native/world.rs#L105) | Attach main menu button/file listeners and mount the menu if needed. |
| 1 | `fe.MainMenu.mainNewOff` L530 | Сгенерировано | [logic::MainMenu_mainNewOff](../crates/remains-logic/src/generated/block_22.rs#L471) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.mainNewOff` L530 | Перенесено | [logic::main_menu_main_new_off](../crates/remains-logic/src/native/world.rs#L306) | Hide the new-game dialog, detach listeners, and re-enable animation. |
| 1 | `fe.MainMenu.selectHandler` L475 | Сгенерировано | [logic::MainMenu_selectHandler](../crates/remains-logic/src/generated/block_22.rs#L463) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.selectHandler` L475 | Перенесено | [logic::main_menu_select_handler](../crates/remains-logic/src/native/world.rs#L299) | Trigger loading the selected save file. |
| 1 | `fe.MainMenu.setLangButtons` L241 | Сгенерировано | [logic::MainMenu_setLangButtons](../crates/remains-logic/src/generated/block_22.rs#L236) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.setLangButtons` L241 | Перенесено | [logic::main_menu_set_lang_buttons](../crates/remains-logic/src/native/world.rs#L169) | Build language selection buttons when multiple languages exist. |
| 1 | `fe.MainMenu.setMainButton` L310 | Сгенерировано | [logic::MainMenu_setMainButton](../crates/remains-logic/src/generated/block_22.rs#L312) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.setMainButton` L310 | Перенесено | [logic::main_menu_set_main_button](../crates/remains-logic/src/native/world.rs#L205) | Set main button label and toggle fallback text based on glow width. |
| 1 | `fe.MainMenu.setScrollInfo` L335 | Сгенерировано | [logic::MainMenu_setScrollInfo](../crates/remains-logic/src/generated/block_22.rs#L340) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.setScrollInfo` L335 | Перенесено | [logic::main_menu_set_scroll_info](../crates/remains-logic/src/native/world.rs#L219) | Show and configure the info scrollbar when text overflows vertically. |
| 1 | `fe.MainMenu.showButtons` L708 | Сгенерировано | [logic::MainMenu_showButtons](../crates/remains-logic/src/generated/block_22.rs#L673) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.showButtons` L708 | Перенесено | [logic::main_menu_show_buttons](../crates/remains-logic/src/native/world.rs#L387) | Toggle visibility of all primary main menu buttons and language bar. |
| 1 | `fe.MainMenu.updNewMode` L640 | Сгенерировано | [logic::MainMenu_updNewMode](../crates/remains-logic/src/generated/block_22.rs#L563) | Native control flow with dynamic properties. |
| 1 | `fe.MainMenu.updNewMode` L640 | Перенесено | [logic::main_menu_upd_new_mode](../crates/remains-logic/src/native/world.rs#L356) | Highlight the currently selected new-game difficulty button. |
| 1 | `fe.Obj.Obj` L62 | Перенесено | [data::new](../crates/remains-data/src/classes/objects.rs#L33) | Initialize the inherited point and object defaults. |
| 1 | `fe.Obj.areaTest` L287 | Перенесено | [data::overlaps](../crates/remains-data/src/classes/objects.rs#L38) | Exact edge contact does not intersect. |
| 1 | `fe.Obj.bindMove` L259 | Перенесено | [data::bind_move](../crates/remains-data/src/classes/objects.rs#L45) | Recompute bounds from the bottom center. |
| 1 | `fe.Obj.bindMove` L259 | Сгенерировано | [logic::Obj_bindMove](../crates/remains-logic/src/level_two/block_00.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.Obj.bindMove` L259 | Перенесено | [logic::obj_bind_move](../crates/remains-logic/src/native/stage_two/support.rs#L4) | Rust implementation with shared game objects. |
| 1 | `fe.Obj.checkStay` L192 | Перенесено | [data::check_stay](../crates/remains-data/src/classes/objects.rs#L104) | Empty base hook. |
| 1 | `fe.Obj.command` L221 | Перенесено | [data::command](../crates/remains-data/src/classes/objects.rs#L55) | Focus the camera on this point for the show command. |
| 1 | `fe.Obj.copy` L269 | Перенесено | [data::copy_placement](../crates/remains-data/src/classes/objects.rs#L64) | Copy placement and direction without transferring identity or graphics. |
| 1 | `fe.Obj.die` L188 | Перенесено | [data::die](../crates/remains-data/src/classes/objects.rs#L106) | Empty base hook. |
| 1 | `fe.Obj.getRasst2` L196 | Перенесено | [data::distance_squared](../crates/remains-data/src/classes/objects.rs#L77) | Player target uses three quarters of its height. |
| 1 | `fe.Obj.locout` L296 | Перенесено | [data::leave_location](../crates/remains-data/src/classes/objects.rs#L108) | Empty base hook. |
| 1 | `fe.Obj.locout` L296 | Сгенерировано | [logic::Obj_locout](../crates/remains-logic/src/level_two/block_00.rs#L44) | Native control flow with dynamic properties. |
| 1 | `fe.Obj.locout` L296 | Перенесено | [logic::obj_locout](../crates/remains-logic/src/native/stage_two/support.rs#L33) | Rust implementation with shared game objects. |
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
| 1 | `fe.Pt.addVisual` L36 | Сгенерировано | [logic::Pt_addVisual](../crates/remains-logic/src/level_two/block_00.rs#L49) | Native control flow with dynamic properties. |
| 1 | `fe.Pt.addVisual` L36 | Перенесено | [logic::pt_add_visual](../crates/remains-logic/src/native/stage_two/support.rs#L38) | Rust implementation with shared game objects. |
| 1 | `fe.Pt.remVisual` L44 | Перенесено | [data::remove_visual](../crates/remains-data/src/classes/objects.rs#L17) | Detach only the current visual. |
| 1 | `fe.Pt.remVisual` L44 | Сгенерировано | [logic::Pt_remVisual](../crates/remains-logic/src/level_two/block_00.rs#L78) | Native control flow with dynamic properties. |
| 1 | `fe.Pt.remVisual` L44 | Перенесено | [logic::pt_rem_visual](../crates/remains-logic/src/native/stage_two/support.rs#L55) | Rust implementation with shared game objects. |
| 1 | `fe.Pt.setNull` L52 | Перенесено | [data::set_null](../crates/remains-data/src/classes/objects.rs#L28) | Empty base hook. |
| 1 | `fe.Pt.setNull` L52 | Сгенерировано | [logic::Pt_setNull](../crates/remains-logic/src/level_two/block_00.rs#L97) | Native control flow with dynamic properties. |
| 1 | `fe.Pt.setNull` L52 | Перенесено | [logic::pt_set_null](../crates/remains-logic/src/native/stage_two/support.rs#L67) | Rust implementation with shared game objects. |
| 1 | `fe.Pt.step` L65 | Перенесено | [data::step](../crates/remains-data/src/classes/objects.rs#L26) | Empty base hook. |
| 1 | `fe.Res.advText` L266 | Сгенерировано | [logic::Res_advText](../crates/remains-logic/src/generated/block_16.rs#L71) | Native control flow with dynamic properties. |
| 1 | `fe.Res.advText` L266 | Перенесено | [logic::res_adv_text](../crates/remains-logic/src/native/resources.rs#L243) | Return the advice string at the requested index, or `""` if missing. |
| 1 | `fe.Res.formatText` L380 | Сгенерировано | [logic::Res_formatText](../crates/remains-logic/src/generated/block_16.rs#L534) | Native control flow with dynamic properties. |
| 1 | `fe.Res.formatText` L380 | Перенесено | [logic::res_format_text](../crates/remains-logic/src/native/resources.rs#L335) | Replace CRLF sequences with HTML `<br>` tags. |
| 1 | `fe.Res.gameTime` L385 | Сгенерировано | [logic::Res_gameTime](../crates/remains-logic/src/generated/block_16.rs#L545) | Native control flow with dynamic properties. |
| 1 | `fe.Res.gameTime` L385 | Перенесено | [logic::res_game_time](../crates/remains-logic/src/native/resources.rs#L344) | Format elapsed milliseconds as `H:MM:SS`. |
| 1 | `fe.Res.getClass` L432 | Сгенерировано | [logic::Res_getClass](../crates/remains-logic/src/generated/block_16.rs#L766) | Native control flow with dynamic properties. |
| 1 | `fe.Res.getClass` L432 | Перенесено | [logic::res_get_class](../crates/remains-logic/src/native/resources.rs#L386) | Resolve a class by primary name, optional secondary name, or fallback class. |
| 1 | `fe.Res.getDate` L342 | Сгенерировано | [logic::Res_getDate](../crates/remains-logic/src/generated/block_16.rs#L391) | Native control flow with dynamic properties. |
| 1 | `fe.Res.getDate` L342 | Перенесено | [logic::res_get_date](../crates/remains-logic/src/native/resources.rs#L321) | Format a millisecond Unix timestamp as `YYYY.MM.DD  H:MM`. |
| 1 | `fe.Res.getVis` L412 | Сгенерировано | [logic::Res_getVis](../crates/remains-logic/src/generated/block_16.rs#L710) | Native control flow with dynamic properties. |
| 1 | `fe.Res.getVis` L412 | Перенесено | [logic::res_get_vis](../crates/remains-logic/src/native/resources.rs#L370) | Resolve a visual class by name (with fallback) and instantiate it. |
| 1 | `fe.Res.istxt` L38 | Сгенерировано | [logic::Res_istxt](../crates/remains-logic/src/generated/block_16.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.Res.istxt` L38 | Перенесено | [logic::res_istxt](../crates/remains-logic/src/native/resources.rs#L229) | Check whether a text entry with the given type and id exists in `Res.d` or `Res.e`. |
| 1 | `fe.Res.lpName` L337 | Сгенерировано | [logic::Res_lpName](../crates/remains-logic/src/generated/block_16.rs#L373) | Native control flow with dynamic properties. |
| 1 | `fe.Res.lpName` L337 | Перенесено | [logic::res_lp_name](../crates/remains-logic/src/native/resources.rs#L311) | Replace all `@lp` tokens with the current player character name. |
| 1 | `fe.Res.namesArr` L313 | Сгенерировано | [logic::Res_namesArr](../crates/remains-logic/src/generated/block_16.rs#L312) | Native control flow with dynamic properties. |
| 1 | `fe.Res.namesArr` L313 | Перенесено | [logic::res_names_arr](../crates/remains-logic/src/native/resources.rs#L289) | Return an array of name strings for the given `<name id="...">` entry, or `null`. |
| 1 | `fe.Res.numb` L348 | Сгенерировано | [logic::Res_numb](../crates/remains-logic/src/generated/block_16.rs#L471) | Native control flow with dynamic properties. |
| 1 | `fe.Res.numb` L348 | Перенесено | [logic::res_numb](../crates/remains-logic/src/native/resources.rs#L329) | Format a number rounded to one decimal place (omitting `.0`). |
| 1 | `fe.Res.rainbow` L394 | Сгенерировано | [logic::Res_rainbow](../crates/remains-logic/src/generated/block_16.rs#L633) | Native control flow with dynamic properties. |
| 1 | `fe.Res.rainbow` L394 | Перенесено | [logic::res_rainbow](../crates/remains-logic/src/native/resources.rs#L350) | Wrap each character of a string in cycling rainbow `<span>` tags. |
| 1 | `fe.Res.repText` L273 | Сгенерировано | [logic::Res_repText](../crates/remains-logic/src/generated/block_16.rs#L108) | Native control flow with dynamic properties. |
| 1 | `fe.Res.repText` L273 | Перенесено | [logic::res_rep_text](../crates/remains-logic/src/native/resources.rs#L251) | Pick a random dialogue replica line, apply profanity/gender filters, and substitute `@lp`. |
| 1 | `fe.Snd.initSnd` L447 | Сгенерировано | [logic::Snd_initSnd](../crates/remains-logic/src/generated/block_16.rs#L887) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.initSnd` L447 | Перенесено | [logic::snd_init_snd](../crates/remains-logic/src/native/resources.rs#L429) | Load menu music and external sound resource packs into `Snd`. |
| 1 | `fe.Snd.loadMusic` L478 | Сгенерировано | [logic::Snd_loadMusic](../crates/remains-logic/src/generated/block_16.rs#L1008) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.loadMusic` L478 | Перенесено | [logic::snd_load_music](../crates/remains-logic/src/native/resources.rs#L483) | Start loading all music tracks listed in `Snd.d.music.s`. |
| 1 | `fe.Snd.musicLoaded` L515 | Сгенерировано | [logic::Snd_musicLoaded](../crates/remains-logic/src/generated/block_16.rs#L1113) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.musicLoaded` L515 | Перенесено | [logic::snd_music_loaded](../crates/remains-logic/src/native/resources.rs#L540) | Increment loaded music counter and detach load event listeners. |
| 1 | `fe.Snd.onIOError` L503 | Сгенерировано | [logic::Snd_onIOError](../crates/remains-logic/src/generated/block_16.rs#L1106) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.onIOError` L503 | Перенесено | [logic::snd_on_io_error](../crates/remains-logic/src/native/resources.rs#L535) | Ignore sound IO error events. |
| 1 | `fe.Snd.pan` L442 | Сгенерировано | [logic::Snd_pan](../crates/remains-logic/src/generated/block_16.rs#L876) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.pan` L442 | Перенесено | [logic::snd_pan](../crates/remains-logic/src/native/resources.rs#L423) | Map an X coordinate to stereo pan around center 250 with span 500. |
| 1 | `fe.Snd.playMusic` L582 | Сгенерировано | [logic::Snd_playMusic](../crates/remains-logic/src/generated/block_16.rs#L1294) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.playMusic` L582 | Перенесено | [logic::snd_play_music](../crates/remains-logic/src/native/resources.rs#L624) | Crossfade to and start playing the named music track if loaded. |
| 1 | `fe.Snd.ps` L637 | Сгенерировано | [logic::Snd_ps](../crates/remains-logic/src/generated/block_16.rs#L1443) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.ps` L637 | Перенесено | [logic::snd_ps](../crates/remains-logic/src/native/resources.rs#L691) | Play a sound effect (picking a random variant for arrays) with spatial pan and volume jitter. |
| 1 | `fe.Snd.pshum` L670 | Сгенерировано | [logic::Snd_pshum](../crates/remains-logic/src/generated/block_16.rs#L1604) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.pshum` L670 | Перенесено | [logic::snd_pshum](../crates/remains-logic/src/native/resources.rs#L729) | Register or raise the target volume of a looping ambient noise entry in `Snd.shumArr`. |
| 1 | `fe.Snd.resLoaded` L522 | Сгенерировано | [logic::Snd_resLoaded](../crates/remains-logic/src/generated/block_16.rs#L1142) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.resLoaded` L522 | Перенесено | [logic::snd_res_loaded](../crates/remains-logic/src/native/resources.rs#L568) | Register loaded SWF sound effects (single or variant arrays) into `Snd.snd`. |
| 1 | `fe.Snd.resetShum` L696 | Сгенерировано | [logic::Snd_resetShum](../crates/remains-logic/src/generated/block_16.rs#L1673) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.resetShum` L696 | Перенесено | [logic::snd_reset_shum](../crates/remains-logic/src/native/resources.rs#L755) | No-op ambient noise reset hook. |
| 1 | `fe.Snd.save` L413 | Сгенерировано | [logic::Snd_save](../crates/remains-logic/src/generated/block_16.rs#L850) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.save` L413 | Перенесено | [logic::snd_save](../crates/remains-logic/src/native/resources.rs#L412) | Snapshot sound volume settings into a plain object. |
| 1 | `fe.Snd.stopMusic` L614 | Сгенерировано | [logic::Snd_stopMusic](../crates/remains-logic/src/generated/block_16.rs#L1427) | Native control flow with dynamic properties. |
| 1 | `fe.Snd.stopMusic` L614 | Перенесено | [logic::snd_stop_music](../crates/remains-logic/src/native/resources.rs#L677) | Stop the currently playing music channel, if any. |
| 1 | `fe.TextLoader.funProgress` L83 | Перенесено | [data::progress](../crates/remains-data/src/classes/playback.rs#L43) | Publish the same fraction to the loader and the world. |
| 1 | `fe.World.consolOnOff` L813 | Сгенерировано | [logic::World_consolOnOff](../crates/remains-logic/src/generated/block_22.rs#L929) | Native control flow with dynamic properties. |
| 1 | `fe.World.consolOnOff` L813 | Перенесено | [logic::world_consol_on_off](../crates/remains-logic/src/native/world.rs#L520) | Toggle the debug console overlay and focus its input box when opened. |
| 1 | `fe.World.cur` L1397 | Сгенерировано | [logic::World_cur](../crates/remains-logic/src/generated/block_22.rs#L951) | Native control flow with dynamic properties. |
| 1 | `fe.World.cur` L1397 | Перенесено | [logic::world_cur](../crates/remains-logic/src/native/world.rs#L535) | Update the active mouse cursor accounting for UI overlays and combat state. |
| 1 | `fe.World.gc` L1500 | Сгенерировано | [logic::World_gc](../crates/remains-logic/src/generated/block_22.rs#L1079) | Native control flow with dynamic properties. |
| 1 | `fe.World.gc` L1500 | Перенесено | [logic::world_gc](../crates/remains-logic/src/native/world.rs#L612) | Hint the runtime to pause garbage collection if imminent. |
| 1 | `fe.World.getLoadScreen` L1542 | Сгенерировано | [logic::World_getLoadScreen](../crates/remains-logic/src/generated/block_22.rs#L1089) | Native control flow with dynamic properties. |
| 1 | `fe.World.getLoadScreen` L1542 | Перенесено | [logic::world_get_load_screen](../crates/remains-logic/src/native/world.rs#L622) | Return the default loading screen index (-1). |
| 1 | `fe.World.getSave` L1687 | Сгенерировано | [logic::World_getSave](../crates/remains-logic/src/generated/block_22.rs#L1146) | Native control flow with dynamic properties. |
| 1 | `fe.World.getSave` L1687 | Перенесено | [logic::world_get_save](../crates/remains-logic/src/native/world.rs#L656) | Return the save slot data object if the slot holds a `SharedObject`. |
| 1 | `fe.World.initLangs` L493 | Сгенерировано | [logic::World_initLangs](../crates/remains-logic/src/generated/block_22.rs#L742) | Native control flow with dynamic properties. |
| 1 | `fe.World.initLangs` L493 | Перенесено | [logic::world_init_langs](../crates/remains-logic/src/native/world.rs#L418) | Populate available languages from XML and instantiate text loaders. |
| 1 | `fe.World.offLoadScreen` L1554 | Сгенерировано | [logic::World_offLoadScreen](../crates/remains-logic/src/generated/block_22.rs#L1115) | Native control flow with dynamic properties. |
| 1 | `fe.World.offLoadScreen` L1554 | Перенесено | [logic::world_off_load_screen](../crates/remains-logic/src/native/world.rs#L635) | Hide the loading overlay, reset its sub-widgets, and clear click request. |
| 1 | `fe.World.possiblyOut` L1448 | Сгенерировано | [logic::World_possiblyOut](../crates/remains-logic/src/generated/block_22.rs#L1039) | Native control flow with dynamic properties. |
| 1 | `fe.World.possiblyOut` L1448 | Перенесено | [logic::world_possibly_out](../crates/remains-logic/src/native/world.rs#L581) | Return exit-readiness status (2: blocked, 1: delayed, 0: clear). |
| 1 | `fe.World.quake` L1419 | Сгенерировано | [logic::World_quake](../crates/remains-logic/src/generated/block_22.rs#L993) | Native control flow with dynamic properties. |
| 1 | `fe.World.quake` L1419 | Перенесено | [logic::world_quake](../crates/remains-logic/src/native/world.rs#L562) | Add camera shake offsets clamped to `[-20, 20]` when shaking is enabled. |
| 1 | `fe.World.roomsLoadOk` L754 | Сгенерировано | [logic::World_roomsLoadOk](../crates/remains-logic/src/generated/block_22.rs#L907) | Native control flow with dynamic properties. |
| 1 | `fe.World.roomsLoadOk` L754 | Перенесено | [logic::world_rooms_load_ok](../crates/remains-logic/src/native/world.rs#L505) | Track loaded room batches and mark all lands ready when complete. |
| 1 | `fe.World.textsLoadOk` L541 | Сгенерировано | [logic::World_textsLoadOk](../crates/remains-logic/src/generated/block_22.rs#L890) | Native control flow with dynamic properties. |
| 1 | `fe.World.textsLoadOk` L541 | Перенесено | [logic::world_texts_load_ok](../crates/remains-logic/src/native/world.rs#L482) | Apply loaded localization dictionary or fall back to the default language. |
| 1 | `fe.World.time___metr` L1490 | Сгенерировано | [logic::World_time___metr](../crates/remains-logic/src/generated/block_22.rs#L1061) | Native control flow with dynamic properties. |
| 1 | `fe.World.time___metr` L1490 | Перенесено | [logic::world_time_metr](../crates/remains-logic/src/native/world.rs#L596) | Record elapsed timer deltas and optionally trace labeled intervals. |
| 1 | `fe.World.waitLoadClick` L1548 | Сгенерировано | [logic::World_waitLoadClick](../crates/remains-logic/src/generated/block_22.rs#L1100) | Native control flow with dynamic properties. |
| 1 | `fe.World.waitLoadClick` L1548 | Перенесено | [logic::world_wait_load_click](../crates/remains-logic/src/native/world.rs#L627) | Start animating and show the continue-click prompt on the load screen. |
| 1 | `fe.graph.BackObj.onoff` L177 | Сгенерировано | [logic::BackObj_onoff](../crates/remains-logic/src/generated/block_17.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.graph.BackObj.onoff` L177 | Перенесено | [logic::back_obj_onoff](../crates/remains-logic/src/native/graphics.rs#L174) | Switch background object frame across visual, erase, and light layers. |
| 1 | `fe.graph.Displ.anim` L92 | Сгенерировано | [logic::Displ_anim](../crates/remains-logic/src/generated/block_17.rs#L55) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Displ.anim` L92 | Перенесено | [logic::displ_anim](../crates/remains-logic/src/native/graphics.rs#L201) | Advance menu displacement waves, blink timer, weapon bob, rings, and lightning. |
| 1 | `fe.graph.Grafon.allProgress` L260 | Сгенерировано | [logic::Grafon_allProgress](../crates/remains-logic/src/generated/block_17.rs#L401) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.allProgress` L260 | Перенесено | [logic::grafon_all_progress](../crates/remains-logic/src/native/graphics.rs#L308) | Average progressLoad across all registered graphics loaders. |
| 1 | `fe.graph.Grafon.createCursor` L279 | Сгенерировано | [logic::Grafon_createCursor](../crates/remains-logic/src/generated/block_17.rs#L442) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.createCursor` L279 | Перенесено | [logic::grafon_create_cursor](../crates/remains-logic/src/native/graphics.rs#L323) | Instantiate a cursor bitmap class and register it with Mouse. |
| 1 | `fe.graph.Grafon.decal` L1247 | Сгенерировано | [logic::Grafon_decal](../crates/remains-logic/src/generated/block_17.rs#L780) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.decal` L1247 | Перенесено | [logic::grafon_decal](../crates/remains-logic/src/native/graphics.rs#L526) | Stamp an erase and/or color decal onto frontBmp while preserving alpha. |
| 1 | `fe.graph.Grafon.drawSats` L921 | Сгенерировано | [logic::Grafon_drawSats](../crates/remains-logic/src/generated/block_17.rs#L748) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.drawSats` L921 | Перенесено | [logic::grafon_draw_sats](../crates/remains-logic/src/native/graphics.rs#L506) | Clear satsBmp and snapshot the current visual container into it. |
| 1 | `fe.graph.Grafon.getObj` L291 | Сгенерировано | [logic::Grafon_getObj](../crates/remains-logic/src/generated/block_17.rs#L489) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.getObj` L291 | Перенесено | [logic::grafon_get_obj](../crates/remains-logic/src/native/graphics.rs#L347) | Look up a resource object by name from the specified graphics loader. |
| 1 | `fe.graph.Grafon.gwall` L1310 | Сгенерировано | [logic::Grafon_gwall](../crates/remains-logic/src/generated/block_17.rs#L1161) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.gwall` L1310 | Перенесено | [logic::grafon_gwall](../crates/remains-logic/src/native/graphics.rs#L635) | Draw a ground-wall tile clip onto frontBmp at the given tile grid position. |
| 1 | `fe.graph.Grafon.onSats` L927 | Сгенерировано | [logic::Grafon_onSats](../crates/remains-logic/src/generated/block_17.rs#L763) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.onSats` L927 | Перенесено | [logic::grafon_on_sats](../crates/remains-logic/src/native/graphics.rs#L517) | Toggle visibility between cached sats bitmap and live object layer 2. |
| 1 | `fe.graph.Grafon.paint` L1319 | Сгенерировано | [logic::Grafon_paint](../crates/remains-logic/src/generated/block_17.rs#L1195) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.paint` L1319 | Перенесено | [logic::grafon_paint](../crates/remains-logic/src/native/graphics.rs#L651) | Stamp a brush stroke onto backBmp while preserving the region's alpha channel. |
| 1 | `fe.graph.Grafon.setFonSize` L313 | Сгенерировано | [logic::Grafon_setFonSize](../crates/remains-logic/src/generated/block_17.rs#L512) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.setFonSize` L313 | Перенесено | [logic::grafon_set_fon_size](../crates/remains-logic/src/native/graphics.rs#L357) | Position and scale the background display object to cover the viewport. |
| 1 | `fe.graph.Grafon.setLight` L671 | Сгенерировано | [logic::Grafon_setLight](../crates/remains-logic/src/generated/block_17.rs#L613) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.setLight` L671 | Перенесено | [logic::grafon_set_light](../crates/remains-logic/src/native/graphics.rs#L425) | Rasterize per-tile visibility alpha into the light BitmapData. |
| 1 | `fe.graph.Grafon.setMCT` L748 | Сгенерировано | [logic::Grafon_setMCT](../crates/remains-logic/src/generated/block_17.rs#L692) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.setMCT` L748 | Перенесено | [logic::grafon_set_mct](../crates/remains-logic/src/native/graphics.rs#L476) | Set the four corner sub-clip frames from tile kont or pont indices. |
| 1 | `fe.graph.Grafon.specEffect` L1382 | Сгенерировано | [logic::Grafon_specEffect](../crates/remains-logic/src/generated/block_17.rs#L1429) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.specEffect` L1382 | Перенесено | [logic::grafon_spec_effect](../crates/remains-logic/src/native/graphics.rs#L726) | Apply or clear screen-space color-matrix and blur filters. |
| 1 | `fe.graph.Grafon.warShadow` L343 | Сгенерировано | [logic::Grafon_warShadow](../crates/remains-logic/src/generated/block_17.rs#L593) | Native control flow with dynamic properties. |
| 1 | `fe.graph.Grafon.warShadow` L343 | Перенесено | [logic::grafon_war_shadow](../crates/remains-logic/src/native/graphics.rs#L401) | Toggle light layer color transform and blend mode for infravision. |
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
| 1 | `fe.inter.Ctr.checkKey` L451 | Сгенерировано | [logic::Ctr_checkKey](../crates/remains-logic/src/generated/block_18.rs#L361) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.checkKey` L451 | Перенесено | [logic::ctr_check_key](../crates/remains-logic/src/native/input.rs#L239) | Clear any existing a1/a2 binding matching the given key string. |
| 1 | `fe.inter.Ctr.clearAll` L325 | Сгенерировано | [logic::Ctr_clearAll](../crates/remains-logic/src/generated/block_18.rs#L11) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.clearAll` L325 | Перенесено | [logic::ctr_clear_all](../crates/remains-logic/src/native/input.rs#L131) | Clear all held action key flags to false. |
| 1 | `fe.inter.Ctr.gotoDef` L397 | Сгенерировано | [logic::Ctr_gotoDef](../crates/remains-logic/src/generated/block_18.rs#L216) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.gotoDef` L397 | Перенесено | [logic::ctr_goto_def](../crates/remains-logic/src/native/input.rs#L196) | Populate keyObj and keyIds from default bindings in keyXML. |
| 1 | `fe.inter.Ctr.onKeyboardUpEvent` L789 | Сгенерировано | [logic::Ctr_onKeyboardUpEvent](../crates/remains-logic/src/generated/block_18.rs#L714) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.onKeyboardUpEvent` L789 | Перенесено | [logic::ctr_on_keyboard_up_event](../crates/remains-logic/src/native/input.rs#L380) | Clear keyDowns, release bound action, and reset double-tap timer. |
| 1 | `fe.inter.Ctr.onMiddleMouseUp1` L624 | Сгенерировано | [logic::Ctr_onMiddleMouseUp1](../crates/remains-logic/src/generated/block_18.rs#L700) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.onMiddleMouseUp1` L624 | Перенесено | [logic::ctr_on_middle_mouse_up1](../crates/remains-logic/src/native/input.rs#L374) | Release the action bound to the middle mouse button. |
| 1 | `fe.inter.Ctr.onMouseMove1` L522 | Сгенерировано | [logic::Ctr_onMouseMove1](../crates/remains-logic/src/generated/block_18.rs#L596) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.onMouseMove1` L522 | Перенесено | [logic::ctr_on_mouse_move1](../crates/remains-logic/src/native/input.rs#L315) | Update camera target coordinates and GUI hover fades from mouse position. |
| 1 | `fe.inter.Ctr.onMouseUp1` L568 | Сгенерировано | [logic::Ctr_onMouseUp1](../crates/remains-logic/src/generated/block_18.rs#L665) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.onMouseUp1` L568 | Перенесено | [logic::ctr_on_mouse_up1](../crates/remains-logic/src/native/input.rs#L357) | Release the action bound to the left mouse button. |
| 1 | `fe.inter.Ctr.onRightMouse` L576 | Сгенерировано | [logic::Ctr_onRightMouse](../crates/remains-logic/src/generated/block_18.rs#L679) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.onRightMouse` L576 | Перенесено | [logic::ctr_on_right_mouse](../crates/remains-logic/src/native/input.rs#L363) | No-op right mouse button handler. |
| 1 | `fe.inter.Ctr.onRightMouseUp1` L599 | Сгенерировано | [logic::Ctr_onRightMouseUp1](../crates/remains-logic/src/generated/block_18.rs#L686) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.onRightMouseUp1` L599 | Перенесено | [logic::ctr_on_right_mouse_up1](../crates/remains-logic/src/native/input.rs#L368) | Release the action bound to the right mouse button. |
| 1 | `fe.inter.Ctr.permissKey` L496 | Сгенерировано | [logic::Ctr_permissKey](../crates/remains-logic/src/generated/block_18.rs#L482) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.permissKey` L496 | Перенесено | [logic::ctr_permiss_key](../crates/remains-logic/src/native/input.rs#L289) | Return whether a key code is allowed to be bound by the user. |
| 1 | `fe.inter.Ctr.requestKey` L505 | Сгенерировано | [logic::Ctr_requestKey](../crates/remains-logic/src/generated/block_18.rs#L574) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.requestKey` L505 | Перенесено | [logic::ctr_request_key](../crates/remains-logic/src/native/input.rs#L295) | Begin waiting for a key press and store the callback function. |
| 1 | `fe.inter.Ctr.requestOk` L512 | Сгенерировано | [logic::Ctr_requestOk](../crates/remains-logic/src/generated/block_18.rs#L584) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.requestOk` L512 | Перенесено | [logic::ctr_request_ok](../crates/remains-logic/src/native/input.rs#L304) | Record the captured key binding and invoke setkeyFun if set. |
| 1 | `fe.inter.Ctr.retKey` L474 | Сгенерировано | [logic::Ctr_retKey](../crates/remains-logic/src/generated/block_18.rs#L409) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.retKey` L474 | Перенесено | [logic::ctr_ret_key](../crates/remains-logic/src/native/input.rs#L262) | Format the display label for a bound action id. |
| 1 | `fe.inter.Ctr.save` L419 | Сгенерировано | [logic::Ctr_save](../crates/remains-logic/src/generated/block_18.rs#L322) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.save` L419 | Перенесено | [logic::ctr_save](../crates/remains-logic/src/native/input.rs#L224) | Snapshot keyIds into a new Array of {a1, a2} binding objects. |
| 1 | `fe.inter.Ctr.setKeyboard` L331 | Сгенерировано | [logic::Ctr_setKeyboard](../crates/remains-logic/src/generated/block_18.rs#L118) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.setKeyboard` L331 | Перенесено | [logic::ctr_set_keyboard](../crates/remains-logic/src/native/input.rs#L137) | Map QWERTY/AZERTY key fields based on keyboardMode. |
| 1 | `fe.inter.Ctr.step` L349 | Сгенерировано | [logic::Ctr_step](../crates/remains-logic/src/generated/block_18.rs#L135) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.step` L349 | Перенесено | [logic::ctr_step](../crates/remains-logic/src/native/input.rs#L157) | Advance double-tap timers and expire scroll-wheel bindings. |
| 1 | `fe.inter.Ctr.updateKeys` L380 | Сгенерировано | [logic::Ctr_updateKeys](../crates/remains-logic/src/generated/block_18.rs#L188) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Ctr.updateKeys` L380 | Перенесено | [logic::ctr_update_keys](../crates/remains-logic/src/native/input.rs#L179) | Rebuild the keys lookup table from keyObj bindings (a1 and a2). |
| 1 | `fe.inter.GUI.allOff` L764 | Сгенерировано | [logic::GUI_allOff](../crates/remains-logic/src/generated/block_19.rs#L645) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.allOff` L764 | Перенесено | [logic::gui_all_off](../crates/remains-logic/src/native/ui.rs#L588) | Deactivate the HUD and hide all bar, text, effect, and boss widgets. |
| 1 | `fe.inter.GUI.diflock` L1499 | Сгенерировано | [logic::GUI_diflock](../crates/remains-logic/src/generated/block_19.rs#L1515) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.diflock` L1499 | Перенесено | [logic::gui_diflock](../crates/remains-logic/src/native/ui.rs#L873) | Format a lockpick chance percentage with difficulty color span. |
| 1 | `fe.inter.GUI.hpBarBoss` L1696 | Сгенерировано | [logic::GUI_hpBarBoss](../crates/remains-logic/src/generated/block_19.rs#L1613) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.hpBarBoss` L1696 | Перенесено | [logic::gui_hp_bar_boss](../crates/remains-logic/src/native/ui.rs#L903) | Show or hide the boss HP bar and update its fill scale. |
| 1 | `fe.inter.GUI.hpBarOnOff` L759 | Сгенерировано | [logic::GUI_hpBarOnOff](../crates/remains-logic/src/generated/block_19.rs#L618) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.hpBarOnOff` L759 | Перенесено | [logic::gui_hp_bar_on_off](../crates/remains-logic/src/native/ui.rs#L575) | Toggle visibility of HP, mana, and XP bars respecting active flag. |
| 1 | `fe.inter.GUI.remStr` L1643 | Сгенерировано | [logic::GUI_remStr](../crates/remains-logic/src/generated/block_19.rs#L1579) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.remStr` L1643 | Перенесено | [logic::gui_rem_str](../crates/remains-logic/src/native/ui.rs#L880) | Remove the oldest line from the info log and decrement line count. |
| 1 | `fe.inter.GUI.resizeScreen` L310 | Сгенерировано | [logic::GUI_resizeScreen](../crates/remains-logic/src/generated/block_19.rs#L441) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.resizeScreen` L310 | Перенесено | [logic::gui_resize_screen](../crates/remains-logic/src/native/ui.rs#L509) | Reposition and scale HUD, message box, dialogue, and overlays. |
| 1 | `fe.inter.GUI.scrollClick` L1737 | Сгенерировано | [logic::GUI_scrollClick](../crates/remains-logic/src/generated/block_19.rs#L1638) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.scrollClick` L1737 | Перенесено | [logic::gui_scroll_click](../crates/remains-logic/src/native/ui.rs#L916) | Clear controller input flags and stop mouse event propagation. |
| 1 | `fe.inter.GUI.setEffects` L1143 | Сгенерировано | [logic::GUI_setEffects](../crates/remains-logic/src/generated/block_19.rs#L1139) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setEffects` L1143 | Перенесено | [logic::gui_set_effects](../crates/remains-logic/src/native/ui.rs#L758) | Populate HUD status effect slots for cut, poison, shit, and active effects. |
| 1 | `fe.inter.GUI.setHolder` L780 | Сгенерировано | [logic::GUI_setHolder](../crates/remains-logic/src/generated/block_19.rs#L723) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setHolder` L780 | Перенесено | [logic::gui_set_holder](../crates/remains-logic/src/native/ui.rs#L603) | Format the current weapon magazine and reserve ammo HTML readout. |
| 1 | `fe.inter.GUI.setHp` L938 | Сгенерировано | [logic::GUI_setHp](../crates/remains-logic/src/generated/block_19.rs#L917) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setHp` L938 | Перенесено | [logic::gui_set_hp](../crates/remains-logic/src/native/ui.rs#L676) | Update HP, heal preview, radiation, low-HP pulse, and drad alpha. |
| 1 | `fe.inter.GUI.setOd` L888 | Сгенерировано | [logic::GUI_setOd](../crates/remains-logic/src/generated/block_19.rs#L869) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setOd` L888 | Перенесено | [logic::gui_set_od](../crates/remains-logic/src/native/ui.rs#L647) | Update action-point bar visibility, timer, and current/preview scales. |
| 1 | `fe.inter.GUI.setOtstup` L1066 | Сгенерировано | [logic::GUI_setOtstup](../crates/remains-logic/src/generated/block_19.rs#L1102) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setOtstup` L1066 | Перенесено | [logic::gui_set_otstup](../crates/remains-logic/src/native/ui.rs#L737) | Adjust vertical offsets for item and mana indicators. |
| 1 | `fe.inter.GUI.setSats` L2113 | Сгенерировано | [logic::GUI_setSats](../crates/remains-logic/src/generated/block_19.rs#L1656) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setSats` L2113 | Перенесено | [logic::gui_set_sats](../crates/remains-logic/src/native/ui.rs#L925) | Toggle SATS overlay visibility respecting GUI active flag. |
| 1 | `fe.inter.GUI.setStatus` L657 | Сгенерировано | [logic::GUI_setStatus](../crates/remains-logic/src/generated/block_19.rs#L592) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setStatus` L657 | Перенесено | [logic::gui_set_status](../crates/remains-logic/src/native/ui.rs#L564) | Update status indicator visibility unless disabled by nomed trigger. |
| 1 | `fe.inter.GUI.setXp` L1060 | Сгенерировано | [logic::GUI_setXp](../crates/remains-logic/src/generated/block_19.rs#L1072) | Native control flow with dynamic properties. |
| 1 | `fe.inter.GUI.setXp` L1060 | Перенесено | [logic::gui_set_xp](../crates/remains-logic/src/native/ui.rs#L725) | Update the XP bar horizontal scale from current level progress. |
| 1 | `fe.inter.PipBuck.assignKey` L439 | Сгенерировано | [logic::PipBuck_assignKey](../crates/remains-logic/src/generated/block_20.rs#L163) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.assignKey` L439 | Перенесено | [logic::pipbuck_assign_key](../crates/remains-logic/src/native/pipbuck.rs#L199) | Forward hotkey assignment to the inventory page while PipBuck is active. |
| 1 | `fe.inter.PipBuck.helpShow` L451 | Сгенерировано | [logic::PipBuck_helpShow](../crates/remains-logic/src/generated/block_20.rs#L180) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.helpShow` L451 | Перенесено | [logic::pipbuck_help_show](../crates/remains-logic/src/native/pipbuck.rs#L212) | Show the PipBuck help tooltip with `helpText`. |
| 1 | `fe.inter.PipBuck.helpUnshow` L457 | Сгенерировано | [logic::PipBuck_helpUnshow](../crates/remains-logic/src/generated/block_20.rs#L193) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.helpUnshow` L457 | Перенесено | [logic::pipbuck_help_unshow](../crates/remains-logic/src/native/pipbuck.rs#L217) | Hide the PipBuck help tooltip. |
| 1 | `fe.inter.PipBuck.massShow` L462 | Сгенерировано | [logic::PipBuck_massShow](../crates/remains-logic/src/generated/block_20.rs#L201) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.massShow` L462 | Перенесено | [logic::pipbuck_mass_show](../crates/remains-logic/src/native/pipbuck.rs#L224) | Show the PipBuck help tooltip with `massText`. |
| 1 | `fe.inter.PipBuck.massUnshow` L468 | Сгенерировано | [logic::PipBuck_massUnshow](../crates/remains-logic/src/generated/block_20.rs#L214) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.massUnshow` L468 | Перенесено | [logic::pipbuck_mass_unshow](../crates/remains-logic/src/native/pipbuck.rs#L229) | Hide the PipBuck mass tooltip. |
| 1 | `fe.inter.PipBuck.med` L585 | Сгенерировано | [logic::PipBuck_med](../crates/remains-logic/src/generated/block_20.rs#L295) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.med` L585 | Перенесено | [logic::pipbuck_med](../crates/remains-logic/src/native/pipbuck.rs#L255) | Return the CSS color class for a medical ratio (<25% red, <50% orange). |
| 1 | `fe.inter.PipBuck.resizeScreen` L356 | Сгенерировано | [logic::PipBuck_resizeScreen](../crates/remains-logic/src/generated/block_20.rs#L79) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.resizeScreen` L356 | Перенесено | [logic::pipbuck_resize_screen](../crates/remains-logic/src/native/pipbuck.rs#L167) | Center or scale the PipBuck visual container for the screen size. |
| 1 | `fe.inter.PipBuck.ritem3` L572 | Сгенерировано | [logic::PipBuck_ritem3](../crates/remains-logic/src/generated/block_20.rs#L222) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.ritem3` L572 | Перенесено | [logic::pipbuck_ritem3](../crates/remains-logic/src/native/pipbuck.rs#L236) | Update a right-hand PipBuck item slot with rounded current/max mass HTML. |
| 1 | `fe.inter.PipBuck.setArmor` L598 | Сгенерировано | [logic::PipBuck_setArmor](../crates/remains-logic/src/generated/block_20.rs#L319) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.setArmor` L598 | Перенесено | [logic::pipbuck_set_armor](../crates/remains-logic/src/native/pipbuck.rs#L262) | Record the equipped armor ID and look up its `hideMane` XML flag. |
| 1 | `fe.inter.PipBuck.setButtons` L206 | Сгенерировано | [logic::PipBuck_setButtons](../crates/remains-logic/src/generated/block_20.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipBuck.setButtons` L206 | Перенесено | [logic::pipbuck_set_buttons](../crates/remains-logic/src/native/pipbuck.rs#L142) | Highlight the active PipBuck tab button and group pages 6..=9 under tab 4. |
| 1 | `fe.inter.PipPage.addVar` L212 | Сгенерировано | [logic::PipPage_addVar](../crates/remains-logic/src/generated/block_20.rs#L519) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.addVar` L212 | Перенесено | [logic::pippage_add_var](../crates/remains-logic/src/native/pipbuck.rs#L321) | Substitute `#1`..`#5` placeholders with XML `s1`..`s5` attributes in yellow spans. |
| 1 | `fe.inter.PipPage.blue` L207 | Сгенерировано | [logic::PipPage_blue](../crates/remains-logic/src/generated/block_20.rs#L504) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.blue` L207 | Перенесено | [logic::pippage_blue](../crates/remains-logic/src/native/pipbuck.rs#L316) | Wrap text in a blue PipBuck span. |
| 1 | `fe.inter.PipPage.checkCat` L1619 | Сгенерировано | [logic::PipPage_checkCat](../crates/remains-logic/src/generated/block_20.rs#L840) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.checkCat` L1619 | Перенесено | [logic::pippage_check_cat](../crates/remains-logic/src/native/pipbuck.rs#L489) | Check whether a category matches `curTip` (wildcard empty/null, string, or array). |
| 1 | `fe.inter.PipPage.checkQuest` L1508 | Сгенерировано | [logic::PipPage_checkQuest](../crates/remains-logic/src/generated/block_20.rs#L682) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.checkQuest` L1508 | Перенесено | [logic::pippage_check_quest](../crates/remains-logic/src/native/pipbuck.rs#L407) | Verify quest XML prerequisites for land access, trigger state, and skill level. |
| 1 | `fe.inter.PipPage.itemClick` L970 | Сгенерировано | [logic::PipPage_itemClick](../crates/remains-logic/src/generated/block_20.rs#L668) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.itemClick` L970 | Перенесено | [logic::pippage_item_click](../crates/remains-logic/src/native/pipbuck.rs#L397) | No-op base hook for PipPage subclasses. |
| 1 | `fe.inter.PipPage.itemRightClick` L974 | Сгенерировано | [logic::PipPage_itemRightClick](../crates/remains-logic/src/generated/block_20.rs#L675) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.itemRightClick` L974 | Перенесено | [logic::pippage_item_right_click](../crates/remains-logic/src/native/pipbuck.rs#L402) | No-op base hook for PipPage subclasses. |
| 1 | `fe.inter.PipPage.mass` L202 | Сгенерировано | [logic::PipPage_mass](../crates/remains-logic/src/generated/block_20.rs#L489) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.mass` L202 | Перенесено | [logic::pippage_mass](../crates/remains-logic/src/native/pipbuck.rs#L311) | Wrap text in a mass-colored PipBuck span. |
| 1 | `fe.inter.PipPage.pink` L197 | Сгенерировано | [logic::PipPage_pink](../crates/remains-logic/src/generated/block_20.rs#L474) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.pink` L197 | Перенесено | [logic::pippage_pink](../crates/remains-logic/src/native/pipbuck.rs#L306) | Wrap text in a pink PipBuck span. |
| 1 | `fe.inter.PipPage.red` L192 | Сгенерировано | [logic::PipPage_red](../crates/remains-logic/src/generated/block_20.rs#L459) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.red` L192 | Перенесено | [logic::pippage_red](../crates/remains-logic/src/native/pipbuck.rs#L301) | Wrap text in a red PipBuck span. |
| 1 | `fe.inter.PipPage.scroll` L1676 | Сгенерировано | [logic::PipPage_scroll](../crates/remains-logic/src/generated/block_20.rs#L878) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.scroll` L1676 | Перенесено | [logic::pippage_scroll](../crates/remains-logic/src/native/pipbuck.rs#L509) | No-op base hook for PipPage subclasses. |
| 1 | `fe.inter.PipPage.selCat` L1595 | Сгенерировано | [logic::PipPage_selCat](../crates/remains-logic/src/generated/block_20.rs#L768) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.selCat` L1595 | Перенесено | [logic::pippage_sel_cat](../crates/remains-logic/src/native/pipbuck.rs#L454) | Highlight the selected category button and resolve `curTip` from `tips[page2][n]`. |
| 1 | `fe.inter.PipPage.setButtons` L889 | Сгенерировано | [logic::PipPage_setButtons](../crates/remains-logic/src/generated/block_20.rs#L578) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.setButtons` L889 | Перенесено | [logic::pippage_set_buttons](../crates/remains-logic/src/native/pipbuck.rs#L346) | Update frames for the five sub-page tab buttons using `page2` and `signs`. |
| 1 | `fe.inter.PipPage.setSigns` L957 | Сгенерировано | [logic::PipPage_setSigns](../crates/remains-logic/src/generated/block_20.rs#L642) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.setSigns` L957 | Перенесено | [logic::pippage_set_signs](../crates/remains-logic/src/native/pipbuck.rs#L381) | Reset the six sub-page notification flags to zero. |
| 1 | `fe.inter.PipPage.setStatItem` L962 | Сгенерировано | [logic::PipPage_setStatItem](../crates/remains-logic/src/generated/block_20.rs#L652) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.setStatItem` L962 | Перенесено | [logic::pippage_set_stat_item](../crates/remains-logic/src/native/pipbuck.rs#L387) | No-op base hook for PipPage subclasses. |
| 1 | `fe.inter.PipPage.setStyle` L158 | Сгенерировано | [logic::PipPage_setStyle](../crates/remains-logic/src/generated/block_20.rs#L360) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.setStyle` L158 | Перенесено | [logic::pippage_set_style](../crates/remains-logic/src/native/pipbuck.rs#L283) | Build and attach the standard PipBuck CSS StyleSheet to a TextField. |
| 1 | `fe.inter.PipPage.setSubPages` L953 | Сгенерировано | [logic::PipPage_setSubPages](../crates/remains-logic/src/generated/block_20.rs#L637) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.setSubPages` L953 | Перенесено | [logic::pippage_set_sub_pages](../crates/remains-logic/src/native/pipbuck.rs#L376) | No-op base hook for PipPage subclasses. |
| 1 | `fe.inter.PipPage.statInfo` L966 | Сгенерировано | [logic::PipPage_statInfo](../crates/remains-logic/src/generated/block_20.rs#L661) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.statInfo` L966 | Перенесено | [logic::pippage_stat_info](../crates/remains-logic/src/native/pipbuck.rs#L392) | No-op base hook for PipPage subclasses. |
| 1 | `fe.inter.PipPage.step` L1680 | Сгенерировано | [logic::PipPage_step](../crates/remains-logic/src/generated/block_20.rs#L885) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.step` L1680 | Перенесено | [logic::pippage_step](../crates/remains-logic/src/native/pipbuck.rs#L514) | No-op base hook for PipPage subclasses. |
| 1 | `fe.inter.PipPage.yel` L187 | Сгенерировано | [logic::PipPage_yel](../crates/remains-logic/src/generated/block_20.rs#L444) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPage.yel` L187 | Перенесено | [logic::pippage_yel](../crates/remains-logic/src/native/pipbuck.rs#L296) | Wrap text in a yellow PipBuck span. |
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
| 1 | `fe.inter.PipPageOpt.selectHandler` L731 | Сгенерировано | [logic::PipPageOpt_selectHandler](../crates/remains-logic/src/generated/block_21.rs#L448) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageOpt.selectHandler` L731 | Перенесено | [logic::opt_select_handler](../crates/remains-logic/src/native/pipbuck_pages.rs#L268) | Trigger loading of the selected options file. |
| 1 | `fe.inter.PipPageOpt.setVisKey` L436 | Сгенерировано | [logic::PipPageOpt_setVisKey](../crates/remains-logic/src/generated/block_21.rs#L405) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageOpt.setVisKey` L436 | Перенесено | [logic::opt_set_vis_key](../crates/remains-logic/src/native/pipbuck_pages.rs#L239) | Display a key binding label or fall back to a key frame. |
| 1 | `fe.inter.PipPageStat.unselSkill` L761 | Сгенерировано | [logic::PipPageStat_unselSkill](../crates/remains-logic/src/generated/block_21.rs#L456) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageStat.unselSkill` L761 | Перенесено | [logic::stat_unsel_skill](../crates/remains-logic/src/native/pipbuck_pages.rs#L275) | Decrement a skill's allocated level and refund one skill point. |
| 1 | `fe.inter.PipPageVault.checkAmmo` L246 | Сгенерировано | [logic::PipPageVault_checkAmmo](../crates/remains-logic/src/generated/block_21.rs#L495) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageVault.checkAmmo` L246 | Перенесено | [logic::vault_check_ammo](../crates/remains-logic/src/native/pipbuck_pages.rs#L296) | Check whether an ammo item matches any compatible weapon in inventory. |
| 1 | `fe.inter.PipPageVault.nsClick` L211 | Сгенерировано | [logic::PipPageVault_nsClick](../crates/remains-logic/src/generated/block_21.rs#L487) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageVault.nsClick` L211 | Перенесено | [logic::vault_ns_click](../crates/remains-logic/src/native/pipbuck_pages.rs#L290) | Stop propagation of a vault mouse click event. |
| 1 | `fe.inter.PipPageVend.nsClick` L748 | Сгенерировано | [logic::PipPageVend_nsClick](../crates/remains-logic/src/generated/block_21.rs#L656) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageVend.nsClick` L748 | Перенесено | [logic::vend_ns_click](../crates/remains-logic/src/native/pipbuck_pages.rs#L361) | Stop propagation of a vendor mouse click event. |
| 1 | `fe.inter.PipPageVend.unselBuy` L727 | Сгенерировано | [logic::PipPageVend_unselBuy](../crates/remains-logic/src/generated/block_21.rs#L577) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageVend.unselBuy` L727 | Перенесено | [logic::vend_unsel_buy](../crates/remains-logic/src/native/pipbuck_pages.rs#L331) | Remove selected quantity from a vendor row and adjust total buy/sell price. |
| 1 | `fe.inter.PipPageWork.setStatItem` L285 | Сгенерировано | [logic::PipPageWork_setStatItem](../crates/remains-logic/src/generated/block_21.rs#L664) | Native control flow with dynamic properties. |
| 1 | `fe.inter.PipPageWork.setStatItem` L285 | Перенесено | [logic::work_set_stat_item](../crates/remains-logic/src/native/pipbuck_pages.rs#L367) | Populate a workbench list row MovieClip according to the active sub-page. |
| 1 | `fe.inter.Sats.drawUnit` L360 | Сгенерировано | [logic::Sats_drawUnit](../crates/remains-logic/src/generated/block_19.rs#L1727) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Sats.drawUnit` L360 | Перенесено | [logic::sats_draw_unit](../crates/remains-logic/src/native/ui.rs#L957) | Snapshot a unit visual into a tinted clickable bitmap MovieClip. |
| 1 | `fe.inter.Sats.getReady` L297 | Сгенерировано | [logic::Sats_getReady](../crates/remains-logic/src/generated/block_19.rs#L1671) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Sats.getReady` L297 | Перенесено | [logic::sats_get_ready](../crates/remains-logic/src/native/ui.rs#L941) | Return whether the head of the SATS queue is ready to fire. |
| 1 | `fe.inter.Sats.mOut` L411 | Сгенерировано | [logic::Sats_mOut](../crates/remains-logic/src/generated/block_19.rs#L1914) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Sats.mOut` L411 | Перенесено | [logic::sats_m_out](../crates/remains-logic/src/native/ui.rs#L1017) | Clear SATS target highlight and hide its info tooltip on pointer exit. |
| 1 | `fe.inter.Sats.mOver` L394 | Сгенерировано | [logic::Sats_mOver](../crates/remains-logic/src/generated/block_19.rs#L1855) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Sats.mOver` L394 | Перенесено | [logic::sats_m_over](../crates/remains-logic/src/native/ui.rs#L1012) | Highlight a SATS target clip and reveal its info tooltip on hover. |
| 1 | `fe.inter.Sats.offUnits` L428 | Сгенерировано | [logic::Sats_offUnits](../crates/remains-logic/src/generated/block_19.rs#L1973) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Sats.offUnits` L428 | Перенесено | [logic::sats_off_units](../crates/remains-logic/src/native/ui.rs#L1022) | Remove SATS unit overlays, detach listeners, and hide queue reticles. |
| 1 | `fe.inter.SatsCel.run` L50 | Сгенерировано | [logic::SatsCel_run](../crates/remains-logic/src/generated/block_19.rs#L2031) | Native control flow with dynamic properties. |
| 1 | `fe.inter.SatsCel.run` L50 | Перенесено | [logic::sats_cel_run](../crates/remains-logic/src/native/ui.rs#L1059) | Sync a SATS target reticle to the center of its linked unit. |
| 1 | `fe.inter.Stand.itemOut` L576 | Сгенерировано | [logic::Stand_itemOut](../crates/remains-logic/src/generated/block_19.rs#L2214) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Stand.itemOut` L576 | Перенесено | [logic::stand_item_out](../crates/remains-logic/src/native/ui.rs#L1168) | Hide the stand item info tooltip on pointer exit. |
| 1 | `fe.inter.Stand.resizeScreen` L648 | Сгенерировано | [logic::Stand_resizeScreen](../crates/remains-logic/src/generated/block_19.rs#L2222) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Stand.resizeScreen` L648 | Перенесено | [logic::stand_resize_screen](../crates/remains-logic/src/native/ui.rs#L1174) | Center or uniformly scale the weapon stand viewport. |
| 1 | `fe.inter.Stand.setButtons` L483 | Сгенерировано | [logic::Stand_setButtons](../crates/remains-logic/src/generated/block_19.rs#L2179) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Stand.setButtons` L483 | Перенесено | [logic::stand_set_buttons](../crates/remains-logic/src/native/ui.rs#L1141) | Highlight the active stand page tab button. |
| 1 | `fe.inter.Stand.showWeapon` L426 | Сгенерировано | [logic::Stand_showWeapon](../crates/remains-logic/src/generated/block_19.rs#L2058) | Native control flow with dynamic properties. |
| 1 | `fe.inter.Stand.showWeapon` L426 | Перенесено | [logic::stand_show_weapon](../crates/remains-logic/src/native/ui.rs#L1079) | Configure weapon slot visuals, stars, filters, and dim state. |
| 1 | `fe.loc.Area.save` L250 | Перенесено | [data::save](../crates/remains-data/src/classes/objects.rs#L209) | Persist only the enabled flag. |
| 1 | `fe.loc.Area.setSize` L376 | Перенесено | [data::set_size](../crates/remains-data/src/classes/objects.rs#L197) | Areas are anchored at the lower left corner. |
| 1 | `fe.loc.Bonus.save` L58 | Перенесено | [data::save](../crates/remains-data/src/classes/objects.rs#L226) | Persist the pickup state. |
| 1 | `fe.loc.Bonus.setSize` L49 | Перенесено | [data::set_size](../crates/remains-data/src/classes/objects.rs#L216) | Pickup bounds are centered around the point. |
| 1 | `fe.loc.Bonus.setSize` L49 | Сгенерировано | [logic::Bonus_setSize](../crates/remains-logic/src/level_two/block_00.rs#L104) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Bonus.setSize` L49 | Перенесено | [logic::bonus_set_size](../crates/remains-logic/src/native/stage_two/support.rs#L72) | Rust implementation with shared game objects. |
| 1 | `fe.loc.Box.addVisual` L460 | Сгенерировано | [logic::Box_addVisual](../crates/remains-logic/src/generated/block_06.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.addVisual` L460 | Перенесено | [logic::box_add_visual](../crates/remains-logic/src/native/box_obj.rs#L194) | Attach box shadow and visual display objects to active room layers. |
| 1 | `fe.loc.Box.attDoor` L695 | Сгенерировано | [logic::Box_attDoor](../crates/remains-logic/src/generated/block_06.rs#L87) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.attDoor` L695 | Перенесено | [logic::box_att_door](../crates/remains-logic/src/native/box_obj.rs#L225) | Check whether units or floor objects block a closing door, activating overlapping mines. |
| 1 | `fe.loc.Box.attMoln` L730 | Сгенерировано | [logic::Box_attMoln](../crates/remains-logic/src/generated/block_06.rs#L274) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.attMoln` L730 | Перенесено | [logic::box_att_moln](../crates/remains-logic/src/native/box_obj.rs#L263) | Strike every active unit overlapping this electrified box. |
| 1 | `fe.loc.Box.checkShelf` L1191 | Сгенерировано | [logic::Box_checkShelf](../crates/remains-logic/src/generated/block_06.rs#L426) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.checkShelf` L1191 | Перенесено | [logic::box_check_shelf](../crates/remains-logic/src/native/box_obj.rs#L320) | Find the first supporting shelf box crossed by a downward step from Y2. |
| 1 | `fe.loc.Box.checkShelf` L1191 | Частично | [sim::run](../crates/remains-sim/src/objects.rs#L75) | Solid cells, one-way tops and resting boxes. |
| 1 | `fe.loc.Box.collisionTile` L1260 | Сгенерировано | [logic::Box_collisionTile](../crates/remains-logic/src/generated/block_06.rs#L549) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.collisionTile` L1260 | Перенесено | [logic::box_collision_tile](../crates/remains-logic/src/native/box_obj.rs#L339) | Test whether a shifted box collides with a solid or shelf tile. |
| 1 | `fe.loc.Box.collisionTile` L1260 | Частично | [sim::run](../crates/remains-sim/src/objects.rs#L75) | Solid cells, one-way tops and resting boxes. |
| 1 | `fe.loc.Box.forces` L889 | Сгенерировано | [logic::Box_forces](../crates/remains-logic/src/generated/block_06.rs#L340) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.forces` L889 | Перенесено | [logic::box_forces](../crates/remains-logic/src/native/box_obj.rs#L279) | Apply gravity and water/levitation damping to a box. |
| 1 | `fe.loc.Box.forces` L889 | Частично | [sim::tick](../crates/remains-sim/src/objects.rs#L43) | Physical motion, excluding levitation, damage and effects. |
| 1 | `fe.loc.Box.remVisual` L496 | Сгенерировано | [logic::Box_remVisual](../crates/remains-logic/src/generated/block_06.rs#L54) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.remVisual` L496 | Перенесено | [logic::box_rem_visual](../crates/remains-logic/src/native/box_obj.rs#L218) | Detach box visual and shadow display objects from their parents. |
| 1 | `fe.loc.Box.runVis` L1248 | Сгенерировано | [logic::Box_runVis](../crates/remains-logic/src/generated/block_06.rs#L525) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Box.runVis` L1248 | Перенесено | [logic::box_run_vis](../crates/remains-logic/src/native/box_obj.rs#L325) | Synchronize visual and shadow sprite positions with box coordinates. |
| 1 | `fe.loc.CheckPoint.addVisual` L146 | Сгенерировано | [logic::CheckPoint_addVisual](../crates/remains-logic/src/generated/block_06.rs#L670) | Native control flow with dynamic properties. |
| 1 | `fe.loc.CheckPoint.addVisual` L146 | Перенесено | [logic::check_point_add_visual](../crates/remains-logic/src/native/box_obj.rs#L381) | Attach checkpoint visual display object when not hidden. |
| 1 | `fe.loc.Form.setForms` L110 | Перенесено | [import::from_xml](../crates/remains-import/src/materials.rs#L86) | Index full material definitions by layer and id. |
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
| 1 | `fe.loc.Land.saveObjs` L1189 | Сгенерировано | [logic::Land_saveObjs](../crates/remains-logic/src/level_two/block_00.rs#L146) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Land.saveObjs` L1189 | Перенесено | [logic::land_save_objs](../crates/remains-logic/src/native/stage_two/support.rs#L106) | Rust implementation with shared game objects. |
| 1 | `fe.loc.LandAct.calcProbs` L252 | Перенесено | [data::count_trials](../crates/remains-data/src/classes/campaign.rs#L39) | A defined trigger counts even when its value is zero. |
| 1 | `fe.loc.LandAct.load` L278 | Перенесено | [data::load](../crates/remains-data/src/classes/campaign.rs#L27) | Restore present fields without revoking access granted by the map. |
| 1 | `fe.loc.LandAct.save` L267 | Перенесено | [data::save](../crates/remains-data/src/classes/campaign.rs#L16) | Checkpoint, land stage and progress flags. |
| 1 | `fe.loc.LandLoader.ioErrorHandler` L81 | Перенесено | [data::io_error](../crates/remains-data/src/classes/playback.rs#L51) | Append a single line without discarding earlier messages. |
| 1 | `fe.loc.Location.addEnSpawn` L914 | Сгенерировано | [logic::Location_addEnSpawn](../crates/remains-logic/src/generated/block_05.rs#L59) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.addEnSpawn` L914 | Перенесено | [logic::location_add_en_spawn](../crates/remains-logic/src/native/location.rs#L238) | Register an enemy spawn point in world or tile coordinates. |
| 1 | `fe.loc.Location.addPlayer` L342 | Сгенерировано | [logic::Location_addPlayer](../crates/remains-logic/src/generated/block_05.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.addPlayer` L342 | Перенесено | [logic::location_add_player](../crates/remains-logic/src/native/location.rs#L211) | Register player and default pet on location. |
| 1 | `fe.loc.Location.addSignPost` L904 | Сгенерировано | [logic::Location_addSignPost](../crates/remains-logic/src/generated/block_05.rs#L23) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.addSignPost` L904 | Перенесено | [logic::location_add_sign_post](../crates/remains-logic/src/native/location.rs#L222) | Create and place a signpost MovieClip at tile coords. |
| 1 | `fe.loc.Location.budilo` L2858 | Сгенерировано | [logic::Location_budilo](../crates/remains-logic/src/generated/block_05.rs#L3161) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.budilo` L2858 | Перенесено | [logic::location_budilo](../crates/remains-logic/src/native/location.rs#L1029) | Alert nearby idle units within hearing range of a noise point. |
| 1 | `fe.loc.Location.collisionUnit` L2339 | Сгенерировано | [logic::Location_collisionUnit](../crates/remains-logic/src/generated/block_05.rs#L2466) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.collisionUnit` L2339 | Перенесено | [logic::collision_unit_grid](../crates/remains-logic/src/native/location.rs#L18) | Typed collision grid used by room transitions. |
| 1 | `fe.loc.Location.collisionUnit` L2339 | Перенесено | [logic::location_collision_unit](../crates/remains-logic/src/native/location.rs#L827) | Check whether a unit bounding box intersects any solid tile. |
| 1 | `fe.loc.Location.colorFilter` L713 | Перенесено | [logic::color_filter](../crates/remains-logic/src/native/base.rs#L131) | RGB multipliers for all named presets and the identity fallback. |
| 1 | `fe.loc.Location.drawMapObj` L2816 | Сгенерировано | [logic::Location_drawMapObj](../crates/remains-logic/src/generated/block_05.rs#L3005) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.drawMapObj` L2816 | Перенесено | [logic::location_draw_map_obj](../crates/remains-logic/src/native/location.rs#L988) | Rasterize an object's footprint onto a minimap bitmap. |
| 1 | `fe.loc.Location.electroCheck` L2884 | Сгенерировано | [logic::Location_electroCheck](../crates/remains-logic/src/generated/block_05.rs#L3304) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.electroCheck` L2884 | Перенесено | [logic::location_electro_check](../crates/remains-logic/src/native/location.rs#L1060) | Recompute maximum active electro damage from closed boxes. |
| 1 | `fe.loc.Location.getAbsTile` L2330 | Сгенерировано | [logic::Location_getAbsTile](../crates/remains-logic/src/generated/block_05.rs#L2395) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.getAbsTile` L2330 | Перенесено | [logic::location_get_abs_tile](../crates/remains-logic/src/native/location.rs#L804) | Return the tile at world pixel coordinates or fallback tile. |
| 1 | `fe.loc.Location.getTile` L2321 | Сгенерировано | [logic::Location_getTile](../crates/remains-logic/src/generated/block_05.rs#L2351) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.getTile` L2321 | Перенесено | [logic::location_get_tile](../crates/remains-logic/src/native/location.rs#L793) | Return the tile at grid indices or fallback sentinel tile. |
| 1 | `fe.loc.Location.insKontur` L2456 | Сгенерировано | [logic::Location_insKontur](../crates/remains-logic/src/generated/block_05.rs#L2605) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.insKontur` L2456 | Перенесено | [logic::location_ins_kontur](../crates/remains-logic/src/native/location.rs#L887) | Classify contour corner orientation code from neighbor flags. |
| 1 | `fe.loc.Location.isAct` L2243 | Сгенерировано | [logic::Location_isAct](../crates/remains-logic/src/generated/block_05.rs#L2330) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.isAct` L2243 | Перенесено | [logic::location_is_act](../crates/remains-logic/src/native/location.rs#L781) | Return whether a unit is active (pets always active, else sost < 4). |
| 1 | `fe.loc.Location.lighting2` L3256 | Сгенерировано | [logic::Location_lighting2](../crates/remains-logic/src/generated/block_05.rs#L3370) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.lighting2` L3256 | Перенесено | [logic::location_lighting2](../crates/remains-logic/src/native/location.rs#L1092) | Step interior tile visibility and write updated alpha pixels. |
| 1 | `fe.loc.Location.mainFrame` L977 | Сгенерировано | [logic::Location_mainFrame](../crates/remains-logic/src/generated/block_05.rs#L249) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.mainFrame` L977 | Перенесено | [logic::location_main_frame](../crates/remains-logic/src/native/location.rs#L303) | Update border tiles along all four room edges. |
| 1 | `fe.loc.Location.newGrenade` L3509 | Сгенерировано | [logic::Location_newGrenade](../crates/remains-logic/src/generated/block_05.rs#L3484) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.newGrenade` L3509 | Перенесено | [logic::location_new_grenade](../crates/remains-logic/src/native/location.rs#L1160) | Store grenade in slot 0 or all empty slots 1..10. |
| 1 | `fe.loc.Location.randomCid` L1726 | Сгенерировано | [logic::Location_randomCid](../crates/remains-logic/src/generated/block_05.rs#L1493) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.randomCid` L1726 | Перенесено | [logic::location_random_cid](../crates/remains-logic/src/native/location.rs#L592) | Pick a random subtype/variant ID for a unit or mine archetype. |
| 1 | `fe.loc.Location.randomUnit` L1425 | Сгенерировано | [logic::Location_randomUnit](../crates/remains-logic/src/generated/block_05.rs#L459) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.randomUnit` L1425 | Перенесено | [logic::location_random_unit](../crates/remains-logic/src/native/location.rs#L375) | Pick a random enemy or trap archetype for this location. |
| 1 | `fe.loc.Location.remGrenade` L3530 | Сгенерировано | [logic::Location_remGrenade](../crates/remains-logic/src/generated/block_05.rs#L3531) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.remGrenade` L3530 | Перенесено | [logic::location_rem_grenade](../crates/remains-logic/src/native/location.rs#L1177) | Clear grenade from slot 0 or all matching slots 1..10. |
| 1 | `fe.loc.Location.resetUnits` L2238 | Сгенерировано | [logic::Location_resetUnits](../crates/remains-logic/src/generated/block_05.rs#L2316) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.resetUnits` L2238 | Перенесено | [logic::location_reset_units](../crates/remains-logic/src/native/location.rs#L772) | Filter location units list to keep only active units. |
| 1 | `fe.loc.Location.robocellActivate` L2897 | Сгенерировано | [logic::Location_robocellActivate](../crates/remains-logic/src/generated/block_05.rs#L3343) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.robocellActivate` L2897 | Перенесено | [logic::location_robocell_activate](../crates/remains-logic/src/native/location.rs#L1081) | Trigger robot generation on all robocell interactables. |
| 1 | `fe.loc.Location.setKolEn` L1037 | Сгенерировано | [logic::Location_setKolEn](../crates/remains-logic/src/generated/block_05.rs#L386) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.setKolEn` L1037 | Сгенерировано | [logic::Location_setKolEn](../crates/remains-logic/src/level_two/block_00.rs#L226) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.setKolEn` L1037 | Перенесено | [logic::location_set_kol_en](../crates/remains-logic/src/native/location.rs#L353) | Roll enemy spawn counts for a slot or global spawner. |
| 1 | `fe.loc.Location.setKolEn` L1037 | Перенесено | [logic::location_set_kol_en](../crates/remains-logic/src/native/stage_two/support.rs#L151) | Rust implementation with shared game objects. |
| 1 | `fe.loc.Location.setNoObj` L936 | Сгенерировано | [logic::Location_setNoObj](../crates/remains-logic/src/generated/block_05.rs#L129) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.setNoObj` L936 | Перенесено | [logic::location_set_no_obj](../crates/remains-logic/src/native/location.rs#L260) | Mark horizontal and vertical tile spans as unplaceable. |
| 1 | `fe.loc.Location.showSign` L3499 | Сгенерировано | [logic::Location_showSign](../crates/remains-logic/src/generated/block_05.rs#L3467) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.showSign` L3499 | Перенесено | [logic::location_show_sign](../crates/remains-logic/src/native/location.rs#L1150) | Toggle visibility on all signposts and store sign_vis state. |
| 1 | `fe.loc.Location.testTile` L2685 | Сгенерировано | [logic::Location_testTile](../crates/remains-logic/src/generated/block_05.rs#L2894) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.testTile` L2685 | Перенесено | [logic::location_test_tile](../crates/remains-logic/src/native/location.rs#L938) | Test whether a tile is clear of obstacles and living solid units. |
| 1 | `fe.loc.Location.uslBontur` L2491 | Сгенерировано | [logic::Location_uslBontur](../crates/remains-logic/src/generated/block_05.rs#L2782) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.uslBontur` L2491 | Перенесено | [logic::location_usl_bontur](../crates/remains-logic/src/native/location.rs#L921) | Test whether a cell matches back wall filter, is solid, or has a shelf. |
| 1 | `fe.loc.Location.uslKontur` L2473 | Сгенерировано | [logic::Location_uslKontur](../crates/remains-logic/src/generated/block_05.rs#L2654) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.uslKontur` L2473 | Перенесено | [logic::location_usl_kontur](../crates/remains-logic/src/native/location.rs#L895) | Test whether a cell is out of bounds, solid wall, or has a door. |
| 1 | `fe.loc.Location.uslPontur` L2482 | Сгенерировано | [logic::Location_uslPontur](../crates/remains-logic/src/generated/block_05.rs#L2718) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Location.uslPontur` L2482 | Перенесено | [logic::location_usl_pontur](../crates/remains-logic/src/native/location.rs#L908) | Test whether a cell is out of bounds, has a back wall, or has a shelf. |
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
| 1 | `fe.loc.Quest.showSub` L594 | Перенесено | [data::show_child](../crates/remains-data/src/classes/campaign.rs#L97) | Ignore absent or empty child identifiers. |
| 1 | `fe.loc.Tile.getMaxY` L311 | Перенесено | [data::surface_y](../crates/remains-data/src/classes/terrain.rs#L85) | Flat and sloped tiles with clamped edges. |
| 1 | `fe.loc.Tile.hole` L260 | Перенесено | [data::hole](../crates/remains-data/src/classes/terrain.rs#L99) | Report whether clearing the cell removed solid geometry. |
| 1 | `fe.loc.Tile.inForm` L115 | Перенесено | [data::apply_form](../crates/remains-data/src/classes/terrain.rs#L53) | Apply the foreground, background, both sprites, geometry and durability. |
| 1 | `fe.loc.Tile.mainFrame` L299 | Перенесено | [data::main_frame](../crates/remains-data/src/classes/terrain.rs#L122) | Border cell using the selected base material. |
| 1 | `fe.loc.Tile.setZForm` L281 | Перенесено | [data::set_quarter](../crates/remains-data/src/classes/terrain.rs#L113) | Quarter-height cut with the original opacity change. |
| 1 | `fe.loc.Tile.setZForm` L281 | Сгенерировано | [logic::Tile_setZForm](../crates/remains-logic/src/level_two/block_00.rs#L299) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Tile.setZForm` L281 | Перенесено | [logic::tile_set_z_form](../crates/remains-logic/src/native/stage_two/support.rs#L195) | Rust implementation with shared game objects. |
| 1 | `fe.loc.Tile.udar` L340 | Перенесено | [data::damage](../crates/remains-data/src/classes/terrain.rs#L104) | Threshold equality permits damage. Destruction is handled by the caller. |
| 1 | `fe.loc.Tile.updVisi` L271 | Перенесено | [data::update_visibility](../crates/remains-data/src/classes/terrain.rs#L137) | Visibility increases by a tenth and drops immediately to lower targets. |
| 1 | `fe.loc.Trap.addVisual` L118 | Сгенерировано | [logic::Trap_addVisual](../crates/remains-logic/src/generated/block_06.rs#L1013) | Native control flow with dynamic properties. |
| 1 | `fe.loc.Trap.addVisual` L118 | Перенесено | [logic::trap_add_visual](../crates/remains-logic/src/native/box_obj.rs#L484) | Attach primary and secondary trap visual display objects to room layers. |
| 1 | `fe.rooms.Rooms.Rooms` L2778 | Перенесено | [data::new](../crates/remains-data/src/classes/terrain.rs#L6) | Register the 29 named banks using local resource keys. |
| 1 | `fe.serv.BlitAnim.restart` L3735 | Перенесено | [data::restart](../crates/remains-data/src/classes/playback.rs#L5) | Clear stop and restore the first frame. |
| 1 | `fe.serv.BlitAnim.restart` L3735 | Сгенерировано | [logic::BlitAnim_restart](../crates/remains-logic/src/level_two/block_00.rs#L373) | Native control flow with dynamic properties. |
| 1 | `fe.serv.BlitAnim.restart` L3735 | Перенесено | [logic::blit_anim_restart](../crates/remains-logic/src/native/stage_two/support.rs#L250) | Rust implementation with shared game objects. |
| 1 | `fe.serv.BlitAnim.setStab` L3741 | Перенесено | [data::set_stab](../crates/remains-data/src/classes/playback.rs#L11) | Manual frame selection uses an absolute fraction. |
| 1 | `fe.serv.BlitAnim.setStab` L3741 | Сгенерировано | [logic::BlitAnim_setStab](../crates/remains-logic/src/level_two/block_00.rs#L380) | Native control flow with dynamic properties. |
| 1 | `fe.serv.BlitAnim.setStab` L3741 | Перенесено | [logic::blit_anim_set_stab](../crates/remains-logic/src/native/stage_two/support.rs#L257) | Rust implementation with shared game objects. |
| 1 | `fe.serv.BlitAnim.step` L3715 | Перенесено | [data::step](../crates/remains-data/src/classes/playback.rs#L16) | Preserve fractional overshoot until the next tick. |
| 1 | `fe.serv.BlitAnim.step` L3715 | Сгенерировано | [logic::BlitAnim_step](../crates/remains-logic/src/level_two/block_00.rs#L335) | Native control flow with dynamic properties. |
| 1 | `fe.serv.BlitAnim.step` L3715 | Перенесено | [logic::blit_anim_step](../crates/remains-logic/src/native/stage_two/support.rs#L220) | Rust implementation with shared game objects. |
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
| 1 | `fe.serv.LootGen.isrnd` L1080 | Сгенерировано | [logic::LootGen_isrnd](../crates/remains-logic/src/generated/block_07.rs#L1027) | Native control flow with dynamic properties. |
| 1 | `fe.serv.LootGen.isrnd` L1080 | Перенесено | [logic::loot_gen_isrnd](../crates/remains-logic/src/native/items.rs#L629) | Return true with the specified probability (default 0.5). |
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
| 1 | `fe.serv.Vendor.reset` L260 | Сгенерировано | [logic::Vendor_reset](../crates/remains-logic/src/generated/block_07.rs#L1264) | Native control flow with dynamic properties. |
| 1 | `fe.serv.Vendor.reset` L260 | Перенесено | [logic::vendor_reset](../crates/remains-logic/src/native/items.rs#L733) | Clear total bought amount and reset `bou` on all vendor buy entries. |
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
| 1 | `fe.unit.Invent.addAllAmmo` L1640 | Сгенерировано | [logic::Invent_addAllAmmo](../crates/remains-logic/src/generated/block_08.rs#L464) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Invent.addAllAmmo` L1640 | Перенесено | [logic::invent_add_all_ammo](../crates/remains-logic/src/native/stats.rs#L577) | Grant 10000 of every ammo and explosive item from `LootGen`. |
| 1 | `fe.unit.Invent.checkKol` L1412 | Сгенерировано | [logic::Invent_checkKol](../crates/remains-logic/src/generated/block_08.rs#L359) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Invent.checkKol` L1412 | Перенесено | [logic::invent_check_kol](../crates/remains-logic/src/native/stats.rs#L530) | Check whether inventory (plus vault at base) has enough stock. |
| 1 | `fe.unit.Invent.getKolAmmos` L1561 | Сгенерировано | [logic::Invent_getKolAmmos](../crates/remains-logic/src/generated/block_08.rs#L426) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Invent.getKolAmmos` L1561 | Перенесено | [logic::invent_get_kol_ammos](../crates/remains-logic/src/native/stats.rs#L558) | Reset and recount total ammo counts grouped by base type. |
| 1 | `fe.unit.Invent.getMed` L151 | Сгенерировано | [logic::Invent_getMed](../crates/remains-logic/src/generated/block_08.rs#L133) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Invent.getMed` L151 | Перенесено | [logic::invent_get_med](../crates/remains-logic/src/native/stats.rs#L448) | Find owned organ-healing item whose heal matches organ deficit. |
| 1 | `fe.unit.Invent.plusItem` L1350 | Сгенерировано | [logic::Invent_plusItem](../crates/remains-logic/src/generated/block_08.rs#L297) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Invent.plusItem` L1350 | Перенесено | [logic::invent_plus_item](../crates/remains-logic/src/native/stats.rs#L506) | Increment item count and update new-item badge and timestamp. |
| 1 | `fe.unit.Invent.save` L1786 | Сгенерировано | [logic::Invent_save](../crates/remains-logic/src/generated/block_08.rs#L502) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Invent.save` L1786 | Перенесено | [logic::invent_save](../crates/remains-logic/src/native/stats.rs#L586) | Serialize weapons, armors, favorites, items, vault, and equipment. |
| 1 | `fe.unit.Invent.takeScript` L1553 | Сгенерировано | [logic::Invent_takeScript](../crates/remains-logic/src/generated/block_08.rs#L406) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Invent.takeScript` L1553 | Перенесено | [logic::invent_take_script](../crates/remains-logic/src/native/stats.rs#L547) | Start the current land's item script for `id` if present. |
| 1 | `fe.unit.Mine.setVis` L248 | Сгенерировано | [logic::Mine_setVis](../crates/remains-logic/src/generated/block_10.rs#L167) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Mine.setVis` L248 | Перенесено | [logic::mine_set_vis](../crates/remains-logic/src/native/player.rs#L345) | Update mine visibility flags, sprite visibility, and alpha. |
| 1 | `fe.unit.Pers.checkHP` L1954 | Сгенерировано | [logic::Pers_checkHP](../crates/remains-logic/src/generated/block_08.rs#L1450) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.checkHP` L1954 | Перенесено | [logic::pers_check_hp](../crates/remains-logic/src/native/stats.rs#L883) | Clamp organ HP pools and mana down to their maximums. |
| 1 | `fe.unit.Pers.defaultParams` L842 | Сгенерировано | [logic::Pers_defaultParams](../crates/remains-logic/src/generated/block_08.rs#L820) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.defaultParams` L842 | Перенесено | [logic::pers_default_params](../crates/remains-logic/src/native/stats.rs#L695) | Reset baseline character stats, multipliers, and tables. |
| 1 | `fe.unit.Pers.dopusk` L2347 | Сгенерировано | [logic::Pers_dopusk](../crates/remains-logic/src/generated/block_08.rs#L1521) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.dopusk` L2347 | Перенесено | [logic::pers_dopusk](../crates/remains-logic/src/native/stats.rs#L914) | Return false if any vital organ HP is at or below `1.0`. |
| 1 | `fe.unit.Pers.getLockMaster` L2356 | Сгенерировано | [logic::Pers_getLockMaster](../crates/remains-logic/src/generated/block_08.rs#L1551) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.getLockMaster` L2356 | Перенесено | [logic::pers_get_lock_master](../crates/remains-logic/src/native/stats.rs#L924) | Return master threshold for lockpick (`1`) or hack (`2`). |
| 1 | `fe.unit.Pers.getLockTip` L2314 | Сгенерировано | [logic::Pers_getLockTip](../crates/remains-logic/src/generated/block_08.rs#L1490) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.getLockTip` L2314 | Перенесено | [logic::pers_get_lock_tip](../crates/remains-logic/src/native/stats.rs#L894) | Return effective skill rating for lock/interact type `1..=6`. |
| 1 | `fe.unit.Pers.getPostSkLevel` L1054 | Сгенерировано | [logic::Pers_getPostSkLevel](../crates/remains-logic/src/generated/block_08.rs#L1043) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.getPostSkLevel` L1054 | Перенесено | [logic::pers_get_post_sk_level](../crates/remains-logic/src/native/stats.rs#L756) | Compute post-skill level from `postSkTab` thresholds. |
| 1 | `fe.unit.Pers.getSkBonus` L1020 | Сгенерировано | [logic::Pers_getSkBonus](../crates/remains-logic/src/generated/block_08.rs#L995) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.getSkBonus` L1020 | Перенесено | [logic::pers_get_sk_bonus](../crates/remains-logic/src/native/stats.rs#L744) | Return bonus tier only on exact skill threshold values. |
| 1 | `fe.unit.Pers.getSkLevel` L995 | Сгенерировано | [logic::Pers_getSkLevel](../crates/remains-logic/src/generated/block_08.rs#L972) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.getSkLevel` L995 | Перенесено | [logic::pers_get_sk_level](../crates/remains-logic/src/native/stats.rs#L738) | Map skill points to tier `0..=5`. |
| 1 | `fe.unit.Pers.healAll` L1945 | Сгенерировано | [logic::Pers_healAll](../crates/remains-logic/src/generated/block_08.rs#L1440) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.healAll` L1945 | Перенесено | [logic::pers_heal_all](../crates/remains-logic/src/native/stats.rs#L872) | Restore all organ HP pools and mana to their maximums. |
| 1 | `fe.unit.Pers.setAllSt` L1604 | Сгенерировано | [logic::Pers_setAllSt](../crates/remains-logic/src/generated/block_08.rs#L1258) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.setAllSt` L1604 | Перенесено | [logic::pers_set_all_st](../crates/remains-logic/src/native/stats.rs#L830) | Recompute limb, blood, and mana injury stages `0..=4`. |
| 1 | `fe.unit.Pers.setBegFactor` L1575 | Сгенерировано | [logic::Pers_setBegFactor](../crates/remains-logic/src/generated/block_08.rs#L1166) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.setBegFactor` L1575 | Перенесено | [logic::pers_set_beg_factor](../crates/remains-logic/src/native/stats.rs#L789) | Record initial factor entry when its array is empty. |
| 1 | `fe.unit.Pers.setFactor` L1586 | Сгенерировано | [logic::Pers_setFactor](../crates/remains-logic/src/generated/block_08.rs#L1200) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.setFactor` L1586 | Перенесено | [logic::pers_set_factor](../crates/remains-logic/src/native/stats.rs#L801) | Append a non-identity stat modifier entry to `factor[name]`. |
| 1 | `fe.unit.Pers.setGlobalDif` L759 | Сгенерировано | [logic::Pers_setGlobalDif](../crates/remains-logic/src/generated/block_08.rs#L695) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.setGlobalDif` L759 | Перенесено | [logic::pers_set_global_dif](../crates/remains-logic/src/native/stats.rs#L668) | Apply global difficulty balance preset `0..=4`. |
| 1 | `fe.unit.Pers.setPonpon` L1613 | Сгенерировано | [logic::Pers_setPonpon](../crates/remains-logic/src/generated/block_08.rs#L1368) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.setPonpon` L1613 | Перенесено | [logic::pers_set_ponpon](../crates/remains-logic/src/native/stats.rs#L848) | Update paper-doll movie clip frames from injury stages. |
| 1 | `fe.unit.Pers.setRoboowl` L2369 | Сгенерировано | [logic::Pers_setRoboowl](../crates/remains-logic/src/generated/block_08.rs#L1569) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.setRoboowl` L2369 | Перенесено | [logic::pers_set_roboowl](../crates/remains-logic/src/native/stats.rs#L935) | Sync owl pet level, max HP, and HP ratio onto `Pers`. |
| 1 | `fe.unit.Pers.skillIsPost` L1045 | Сгенерировано | [logic::Pers_skillIsPost](../crates/remains-logic/src/generated/block_08.rs#L1018) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.skillIsPost` L1045 | Перенесено | [logic::pers_skill_is_post](../crates/remains-logic/src/native/stats.rs#L750) | Return whether the skill id is attack, defense, or knowl. |
| 1 | `fe.unit.Pers.xpProgress` L1144 | Сгенерировано | [logic::Pers_xpProgress](../crates/remains-logic/src/generated/block_08.rs#L1090) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.xpProgress` L1144 | Перенесено | [logic::pers_xp_progress](../crates/remains-logic/src/native/stats.rs#L775) | Compute cumulative XP required for `level`. |
| 1 | `fe.unit.Pers.xpProgress06` L1154 | Сгенерировано | [logic::Pers_xpProgress06](../crates/remains-logic/src/generated/block_08.rs#L1147) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Pers.xpProgress06` L1154 | Перенесено | [logic::pers_xp_progress06](../crates/remains-logic/src/native/stats.rs#L782) | Compute legacy v0.6 cumulative XP required for `level`. |
| 1 | `fe.unit.Spell.cast_cryst` L322 | Сгенерировано | [logic::Spell_cast_cryst](../crates/remains-logic/src/generated/block_10.rs#L227) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Spell.cast_cryst` L322 | Перенесено | [logic::spell_cast_cryst](../crates/remains-logic/src/native/player.rs#L382) | Set crystal spell state and player cooldown timer. |
| 1 | `fe.unit.Spell.cast_mshit` L310 | Сгенерировано | [logic::Spell_cast_mshit](../crates/remains-logic/src/generated/block_10.rs#L199) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Spell.cast_mshit` L310 | Перенесено | [logic::spell_cast_mshit](../crates/remains-logic/src/native/player.rs#L365) | Assign magic shield HP on spell owner. |
| 1 | `fe.unit.Spell.step` L171 | Сгенерировано | [logic::Spell_step](../crates/remains-logic/src/generated/block_10.rs#L186) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Spell.step` L171 | Перенесено | [logic::spell_step](../crates/remains-logic/src/native/player.rs#L356) | Decrement active spell cooldown timer by one frame. |
| 1 | `fe.unit.Unit.animate` L2936 | Сгенерировано | [logic::Unit_animate](../crates/remains-logic/src/generated/block_09.rs#L1006) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.animate` L2936 | Перенесено | [logic::unit_animate](../crates/remains-logic/src/native/units.rs#L541) | Default no-op unit animation hook. |
| 1 | `fe.unit.Unit.blit` L2863 | Сгенерировано | [logic::Unit_blit](../crates/remains-logic/src/generated/block_09.rs#L978) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.blit` L2863 | Перенесено | [logic::unit_blit](../crates/remains-logic/src/native/units.rs#L527) | Copy the requested sprite-sheet frame cell into the unit's visual buffer. |
| 1 | `fe.unit.Unit.checkShelf` L2713 | Сгенерировано | [logic::Unit_checkShelf](../crates/remains-logic/src/generated/block_09.rs#L785) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.checkShelf` L2713 | Перенесено | [logic::unit_check_shelf](../crates/remains-logic/src/native/units.rs#L458) | Find the first supporting box shelf crossed by a vertical step. |
| 1 | `fe.unit.Unit.checkShelf` L2713 | Частично | [sim::move_y](../crates/remains-sim/src/lib.rs#L766) | One-way object tops in AIR order, including moving supports. |
| 1 | `fe.unit.Unit.checkTrig` L1499 | Сгенерировано | [logic::Unit_checkTrig](../crates/remains-logic/src/generated/block_09.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.checkTrig` L1499 | Перенесено | [logic::unit_check_trig](../crates/remains-logic/src/native/units.rs#L199) | Check whether a unit's spawn trigger and eco flag permit activation. |
| 1 | `fe.unit.Unit.collisionTile` L2568 | Сгенерировано | [logic::Unit_collisionTile](../crates/remains-logic/src/generated/block_09.rs#L621) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.collisionTile` L2568 | Перенесено | [logic::unit_collision_tile](../crates/remains-logic/src/native/units.rs#L410) | Test whether a unit collides with a tile given an offset. |
| 1 | `fe.unit.Unit.collisionTile` L2568 | Частично | [sim::blocked](../crates/remains-sim/src/lib.rs#L348) | Solid geometry only, no interactive objects. |
| 1 | `fe.unit.Unit.control` L1867 | Сгенерировано | [logic::Unit_control](../crates/remains-logic/src/generated/block_09.rs#L424) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.control` L1867 | Перенесено | [logic::unit_control](../crates/remains-logic/src/native/units.rs#L315) | Default no-op unit control hook. |
| 1 | `fe.unit.Unit.dopTest` L4062 | Сгенерировано | [logic::Unit_dopTest](../crates/remains-logic/src/generated/block_09.rs#L1300) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.dopTest` L4062 | Перенесено | [logic::unit_dop_test](../crates/remains-logic/src/native/units.rs#L677) | Default bullet hit acceptance hook. |
| 1 | `fe.unit.Unit.emergence` L1910 | Сгенерировано | [logic::Unit_emergence](../crates/remains-logic/src/generated/block_09.rs#L429) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.emergence` L1910 | Перенесено | [logic::unit_emergence](../crates/remains-logic/src/native/units.rs#L320) | Initialize emergence timer and duration in frames. |
| 1 | `fe.unit.Unit.err` L1756 | Сгенерировано | [logic::Unit_err](../crates/remains-logic/src/generated/block_09.rs#L415) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.err` L1756 | Перенесено | [logic::unit_err](../crates/remains-logic/src/native/units.rs#L309) | Format an error description string with the unit's name. |
| 1 | `fe.unit.Unit.hack` L4298 | Сгенерировано | [logic::Unit_hack](../crates/remains-logic/src/generated/block_09.rs#L1401) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.hack` L4298 | Перенесено | [logic::unit_hack](../crates/remains-logic/src/native/units.rs#L708) | Default no-op unit hack hook. |
| 1 | `fe.unit.Unit.incStat` L4507 | Сгенерировано | [logic::Unit_incStat](../crates/remains-logic/src/generated/block_09.rs#L1408) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.incStat` L4507 | Перенесено | [logic::unit_inc_stat](../crates/remains-logic/src/native/units.rs#L713) | Increment the frag counter trigger for this unit's identifier. |
| 1 | `fe.unit.Unit.isMeet` L4522 | Сгенерировано | [logic::Unit_isMeet](../crates/remains-logic/src/generated/block_09.rs#L1440) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.isMeet` L4522 | Перенесено | [logic::unit_is_meet](../crates/remains-logic/src/native/units.rs#L728) | Check whether another unit is active and present in the same location. |
| 1 | `fe.unit.Unit.isNoResBoss` L1743 | Сгенерировано | [logic::Unit_isNoResBoss](../crates/remains-logic/src/generated/block_09.rs#L362) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.isNoResBoss` L1743 | Перенесено | [logic::unit_is_no_res_boss](../crates/remains-logic/src/native/units.rs#L284) | Return whether boss resurrection is disabled for the current location and difficulty. |
| 1 | `fe.unit.Unit.isrnd` L4855 | Сгенерировано | [logic::Unit_isrnd](../crates/remains-logic/src/generated/block_09.rs#L1606) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.isrnd` L4855 | Перенесено | [logic::unit_isrnd](../crates/remains-logic/src/native/units.rs#L770) | Return true with probability equal to the given threshold. |
| 1 | `fe.unit.Unit.listen` L4532 | Сгенерировано | [logic::Unit_listen](../crates/remains-logic/src/generated/block_09.rs#L1490) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.listen` L4532 | Перенесено | [logic::unit_listen](../crates/remains-logic/src/native/units.rs#L746) | Compute how strongly this unit hears noise from another unit. |
| 1 | `fe.unit.Unit.otbros` L4242 | Сгенерировано | [logic::Unit_otbros](../crates/remains-logic/src/generated/block_09.rs#L1308) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.otbros` L4242 | Перенесено | [logic::unit_otbros](../crates/remains-logic/src/native/units.rs#L682) | Apply randomized knockback velocity from a bullet impulse. |
| 1 | `fe.unit.Unit.otryv` L2828 | Сгенерировано | [logic::Unit_otryv](../crates/remains-logic/src/generated/block_09.rs#L972) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.otryv` L2828 | Перенесено | [logic::unit_otryv](../crates/remains-logic/src/native/units.rs#L521) | Detach a fixed unit from its anchor. |
| 1 | `fe.unit.Unit.remEffect` L3401 | Сгенерировано | [logic::Unit_remEffect](../crates/remains-logic/src/generated/block_09.rs#L1144) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.remEffect` L3401 | Перенесено | [logic::unit_rem_effect](../crates/remains-logic/src/native/units.rs#L613) | Remove all active effects matching the given effect identifier. |
| 1 | `fe.unit.Unit.run2` L2476 | Сгенерировано | [logic::Unit_run2](../crates/remains-logic/src/generated/block_09.rs#L441) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.run2` L2476 | Перенесено | [logic::unit_run2](../crates/remains-logic/src/native/units.rs#L328) | Advance unit position, bounce off room boundaries, and refresh AABB bounds. |
| 1 | `fe.unit.Unit.setHeroVulners` L1674 | Сгенерировано | [logic::Unit_setHeroVulners](../crates/remains-logic/src/generated/block_09.rs#L275) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.setHeroVulners` L1674 | Перенесено | [logic::unit_set_hero_vulners](../crates/remains-logic/src/native/units.rs#L269) | Apply base and hero-class-specific damage vulnerability multipliers. |
| 1 | `fe.unit.Unit.setHpbarPos` L3021 | Сгенерировано | [logic::Unit_setHpbarPos](../crates/remains-logic/src/generated/block_09.rs#L1030) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.setHpbarPos` L3021 | Перенесено | [logic::unit_set_hpbar_pos](../crates/remains-logic/src/native/units.rs#L562) | Position and optionally scale the unit's health bar. |
| 1 | `fe.unit.Unit.setLevel` L1598 | Сгенерировано | [logic::Unit_setLevel](../crates/remains-logic/src/generated/block_09.rs#L44) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.setLevel` L1598 | Перенесено | [logic::unit_set_level](../crates/remains-logic/src/native/units.rs#L218) | Adjust unit level and rescale combat stats, armor, and observation. |
| 1 | `fe.unit.Unit.setPunchWeaponPos` L3296 | Сгенерировано | [logic::Unit_setPunchWeaponPos](../crates/remains-logic/src/generated/block_09.rs#L1106) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.setPunchWeaponPos` L3296 | Перенесено | [logic::unit_set_punch_weapon_pos](../crates/remains-logic/src/native/units.rs#L598) | Position and orient a punch weapon relative to the unit. |
| 1 | `fe.unit.Unit.setSkillParam` L3413 | Сгенерировано | [logic::Unit_setSkillParam](../crates/remains-logic/src/generated/block_09.rs#L1169) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.setSkillParam` L3413 | Перенесено | [logic::unit_set_skill_param](../crates/remains-logic/src/native/units.rs#L624) | Apply XML skill stat and resistance modifiers to the unit. |
| 1 | `fe.unit.Unit.setVisPos` L2969 | Частично | [client::set_pose](../crates/remains-client/src/graphics.rs#L233) | Foot anchor and facing, without camera effects. |
| 1 | `fe.unit.Unit.setVisPos` L2969 | Сгенерировано | [logic::Unit_setVisPos](../crates/remains-logic/src/generated/block_09.rs#L1016) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.setVisPos` L2969 | Перенесено | [logic::unit_set_vis_pos](../crates/remains-logic/src/native/units.rs#L551) | Sync the visual display object's position and facing scale with the unit. |
| 1 | `fe.unit.Unit.setWeaponPos` L3288 | Сгенерировано | [logic::Unit_setWeaponPos](../crates/remains-logic/src/generated/block_09.rs#L1079) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.setWeaponPos` L3288 | Перенесено | [logic::unit_set_weapon_pos](../crates/remains-logic/src/native/units.rs#L587) | Place default weapon and magic anchor points at the unit's center. |
| 1 | `fe.unit.Unit.sit` L2510 | Сгенерировано | [logic::Unit_sit](../crates/remains-logic/src/generated/block_09.rs#L580) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.sit` L2510 | Перенесено | [logic::unit_sit](../crates/remains-logic/src/native/units.rs#L385) | Toggle crouching state, swap hitbox dimensions, and update X1/X2/Y1 bounds. |
| 1 | `fe.unit.Unit.sit` L2510 | Частично | [sim::control](../crates/remains-sim/src/lib.rs#L431) | Movement, dash and flight. Special abilities and equipment effects pending. |
| 1 | `fe.unit.Unit.sndFall` L2940 | Сгенерировано | [logic::Unit_sndFall](../crates/remains-logic/src/generated/block_09.rs#L1011) | Native control flow with dynamic properties. |
| 1 | `fe.unit.Unit.sndFall` L2940 | Перенесено | [logic::unit_snd_fall](../crates/remains-logic/src/native/units.rs#L546) | Default no-op landing sound hook. |
| 1 | `fe.unit.UnitAIRobot.jump` L579 | Сгенерировано | [logic::UnitAIRobot_jump](../crates/remains-logic/src/generated/block_14.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitAIRobot.jump` L579 | Перенесено | [logic::unit_ai_robot_jump](../crates/remains-logic/src/native/robots.rs#L245) | Apply grounded vertical jump velocity scaled by argument. |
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
| 1 | `fe.unit.UnitBossAlicorn.command` L743 | Сгенерировано | [logic::UnitBossAlicorn_command](../crates/remains-logic/src/generated/block_15.rs#L118) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossAlicorn.command` L743 | Перенесено | [logic::unit_boss_alicorn_command](../crates/remains-logic/src/native/bosses.rs#L308) | Handle scripted on/off control commands. |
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
| 1 | `fe.unit.UnitBossNecr.command` L754 | Сгенерировано | [logic::UnitBossNecr_command](../crates/remains-logic/src/generated/block_15.rs#L373) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossNecr.command` L754 | Перенесено | [logic::unit_boss_necr_command](../crates/remains-logic/src/native/bosses.rs#L392) | Handle scripted on/off control commands. |
| 1 | `fe.unit.UnitBossNecr.jump` L263 | Сгенерировано | [logic::UnitBossNecr_jump](../crates/remains-logic/src/generated/block_15.rs#L298) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossNecr.jump` L263 | Перенесено | [logic::unit_boss_necr_jump](../crates/remains-logic/src/native/bosses.rs#L365) | Apply vertical and horizontal jump velocity when grounded. |
| 1 | `fe.unit.UnitBossNecr.setVis` L729 | Сгенерировано | [logic::UnitBossNecr_setVis](../crates/remains-logic/src/generated/block_15.rs#L349) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossNecr.setVis` L729 | Перенесено | [logic::unit_boss_necr_set_vis](../crates/remains-logic/src/native/bosses.rs#L376) | Update Necr blend mode and filters for shadow or phase 2. |
| 1 | `fe.unit.UnitBossNecr.setWeaponPos` L214 | Сгенерировано | [logic::UnitBossNecr_setWeaponPos](../crates/remains-logic/src/generated/block_15.rs#L281) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossNecr.setWeaponPos` L214 | Перенесено | [logic::unit_boss_necr_set_weapon_pos](../crates/remains-logic/src/native/bosses.rs#L359) | Position Necr boss weapon anchor relative to body. |
| 1 | `fe.unit.UnitBossRaider.animate` L133 | Сгенерировано | [logic::UnitBossRaider_animate](../crates/remains-logic/src/generated/block_15.rs#L390) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossRaider.animate` L133 | Перенесено | [logic::unit_boss_raider_animate](../crates/remains-logic/src/native/bosses.rs#L403) | Transition Raider boss animation label and jump body frame. |
| 1 | `fe.unit.UnitBossRaider.command` L573 | Сгенерировано | [logic::UnitBossRaider_command](../crates/remains-logic/src/generated/block_15.rs#L594) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossRaider.command` L573 | Перенесено | [logic::unit_boss_raider_command](../crates/remains-logic/src/native/bosses.rs#L454) | Handle scripted on/off control commands. |
| 1 | `fe.unit.UnitBossRaider.jump` L266 | Сгенерировано | [logic::UnitBossRaider_jump](../crates/remains-logic/src/generated/block_15.rs#L522) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitBossRaider.jump` L266 | Перенесено | [logic::unit_boss_raider_jump](../crates/remains-logic/src/native/bosses.rs#L438) | Roll next aiJump delay and apply jump velocity if grounded or climbing. |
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
| 1 | `fe.unit.UnitPlayer.clearAddictions` L3099 | Сгенерировано | [logic::UnitPlayer_clearAddictions](../crates/remains-logic/src/generated/block_10.rs#L449) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.clearAddictions` L3099 | Перенесено | [logic::unit_player_clear_addictions](../crates/remains-logic/src/native/player.rs#L510) | Reset every addiction entry on the player character to zero. |
| 1 | `fe.unit.UnitPlayer.controlOn` L2054 | Сгенерировано | [logic::UnitPlayer_controlOn](../crates/remains-logic/src/generated/block_10.rs#L393) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.controlOn` L2054 | Перенесено | [logic::unit_player_control_on](../crates/remains-logic/src/native/player.rs#L472) | Restore player control, weapon visibility, and PipBuck input. |
| 1 | `fe.unit.UnitPlayer.endAllEffect` L3086 | Сгенерировано | [logic::UnitPlayer_endAllEffect](../crates/remains-logic/src/generated/block_10.rs#L432) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.endAllEffect` L3086 | Перенесено | [logic::unit_player_end_all_effect](../crates/remains-logic/src/native/player.rs#L498) | Unset all active effects on the player and clear the list. |
| 1 | `fe.unit.UnitPlayer.getInvAmmo` L3718 | Сгенерировано | [logic::UnitPlayer_getInvAmmo](../crates/remains-logic/src/generated/block_10.rs#L690) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.getInvAmmo` L3718 | Перенесено | [logic::unit_player_get_inv_ammo](../crates/remains-logic/src/native/player.rs#L582) | Query and optionally consume ammo from player inventory. |
| 1 | `fe.unit.UnitPlayer.getStayFrame` L4724 | Частично | [client::advance](../crates/remains-client/src/animation.rs#L43) | Locomotion and stance changes. No combat, aim or idle variants. |
| 1 | `fe.unit.UnitPlayer.getStayFrame` L4724 | Сгенерировано | [logic::UnitPlayer_getStayFrame](../crates/remains-logic/src/generated/block_10.rs#L958) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.getStayFrame` L4724 | Перенесено | [logic::unit_player_get_stay_frame](../crates/remains-logic/src/native/player.rs#L686) | Select the standing or crouching idle/lean frame index. |
| 1 | `fe.unit.UnitPlayer.observation` L3108 | Сгенерировано | [logic::UnitPlayer_observation](../crates/remains-logic/src/generated/block_10.rs#L467) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.observation` L3108 | Перенесено | [logic::unit_player_observation](../crates/remains-logic/src/native/player.rs#L519) | Advance the stealth observation meter and return whether spotted. |
| 1 | `fe.unit.UnitPlayer.otbrosTele` L1621 | Сгенерировано | [logic::UnitPlayer_otbrosTele](../crates/remains-logic/src/generated/block_10.rs#L316) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.otbrosTele` L1621 | Перенесено | [logic::unit_player_otbros_tele](../crates/remains-logic/src/native/player.rs#L427) | Deduct mana cost for telekinetic knockback. |
| 1 | `fe.unit.UnitPlayer.raddamage` L3229 | Сгенерировано | [logic::UnitPlayer_raddamage](../crates/remains-logic/src/generated/block_10.rs#L622) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.raddamage` L3229 | Перенесено | [logic::unit_player_raddamage](../crates/remains-logic/src/native/player.rs#L558) | Apply radiation or slot-specific gas damage unless shielded. |
| 1 | `fe.unit.UnitPlayer.refreshVis` L4943 | Сгенерировано | [logic::UnitPlayer_refreshVis](../crates/remains-logic/src/generated/block_10.rs#L1125) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.refreshVis` L4943 | Перенесено | [logic::unit_player_refresh_vis](../crates/remains-logic/src/native/player.rs#L704) | Replay current player frame label and refresh magic filter colors. |
| 1 | `fe.unit.UnitPlayer.setFilters` L4095 | Сгенерировано | [logic::UnitPlayer_setFilters](../crates/remains-logic/src/generated/block_10.rs#L821) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.setFilters` L4095 | Перенесено | [logic::unit_player_set_filters](../crates/remains-logic/src/native/player.rs#L625) | Rebuild player display filters and stealth alpha. |
| 1 | `fe.unit.UnitPlayer.setPunchWeaponPos` L3868 | Сгенерировано | [logic::UnitPlayer_setPunchWeaponPos](../crates/remains-logic/src/generated/block_10.rs#L779) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.setPunchWeaponPos` L3868 | Перенесено | [logic::unit_player_set_punch_weapon_pos](../crates/remains-logic/src/native/player.rs#L609) | Position and orient a punch weapon relative to the player. |
| 1 | `fe.unit.UnitPlayer.setSpeeds` L523 | Сгенерировано | [logic::UnitPlayer_setSpeeds](../crates/remains-logic/src/generated/block_10.rs#L256) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.setSpeeds` L523 | Перенесено | [logic::unit_player_set_speeds](../crates/remains-logic/src/native/player.rs#L410) | Compute clamped player movement speeds from character multipliers. |
| 1 | `fe.unit.UnitPlayer.setSpeeds` L523 | Частично | [sim::walk](../crates/remains-sim/src/pers.rs#L65) | Walking and running caps, before equipment effects. |
| 1 | `fe.unit.UnitPlayer.spellDisact` L1726 | Сгенерировано | [logic::UnitPlayer_spellDisact](../crates/remains-logic/src/generated/block_10.rs#L352) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.spellDisact` L1726 | Перенесено | [logic::unit_player_spell_disact](../crates/remains-logic/src/native/player.rs#L446) | Clear controller defense key when spell deactivates. |
| 1 | `fe.unit.UnitPlayer.stopAnim` L4719 | Сгенерировано | [logic::UnitPlayer_stopAnim](../crates/remains-logic/src/generated/block_10.rs#L948) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.stopAnim` L4719 | Перенесено | [logic::unit_player_stop_anim](../crates/remains-logic/src/native/player.rs#L679) | Stop the player's body movieclip animation. |
| 1 | `fe.unit.UnitPlayer.testFunction` L388 | Сгенерировано | [logic::UnitPlayer_testFunction](../crates/remains-logic/src/generated/block_10.rs#L239) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.testFunction` L388 | Перенесено | [logic::unit_player_test_function](../crates/remains-logic/src/native/player.rs#L395) | Enable debug/cheat flags when chitOn is active. |
| 1 | `fe.unit.UnitPlayer.throwForceRelat` L1890 | Сгенерировано | [logic::UnitPlayer_throwForceRelat](../crates/remains-logic/src/generated/block_10.rs#L358) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.throwForceRelat` L1890 | Перенесено | [logic::unit_player_throw_force_relat](../crates/remains-logic/src/native/player.rs#L453) | Return affordable throw force ratio for current telekinesis object. |
| 1 | `fe.unit.UnitPlayer.unlurk` L3050 | Сгенерировано | [logic::UnitPlayer_unlurk](../crates/remains-logic/src/generated/block_10.rs#L415) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPlayer.unlurk` L3050 | Перенесено | [logic::unit_player_unlurk](../crates/remains-logic/src/native/player.rs#L488) | Exit lurk state and queue unlurk animation if standing. |
| 1 | `fe.unit.UnitPon.weaponLevit` L63 | Сгенерировано | [logic::UnitPon_weaponLevit](../crates/remains-logic/src/generated/block_10.rs#L1170) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPon.weaponLevit` L63 | Перенесено | [logic::unit_pon_weapon_levit](../crates/remains-logic/src/native/player.rs#L722) | Apply telekinesis glow filter to held weapon when unmounted. |
| 1 | `fe.unit.UnitPonPon.animate` L127 | Сгенерировано | [logic::UnitPonPon_animate](../crates/remains-logic/src/generated/block_10.rs#L1211) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitPonPon.animate` L127 | Перенесено | [logic::unit_pon_pon_animate](../crates/remains-logic/src/native/player.rs#L742) | Empty animation hook on UnitPonPon. |
| 1 | `fe.unit.UnitProtect.jump` L130 | Сгенерировано | [logic::UnitProtect_jump](../crates/remains-logic/src/generated/block_14.rs#L443) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitProtect.jump` L130 | Перенесено | [logic::unit_protect_jump](../crates/remains-logic/src/native/robots.rs#L390) | Apply fuel-limited jump thrust resetting jump_n to jump_m on ground. |
| 1 | `fe.unit.UnitProtect.setWeaponPos` L124 | Сгенерировано | [logic::UnitProtect_setWeaponPos](../crates/remains-logic/src/generated/block_14.rs#L430) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitProtect.setWeaponPos` L124 | Перенесено | [logic::unit_protect_set_weapon_pos](../crates/remains-logic/src/native/robots.rs#L385) | Position UnitProtect weapon anchor 40px above unit Y. |
| 1 | `fe.unit.UnitRaider.jump` L575 | Сгенерировано | [logic::UnitRaider_jump](../crates/remains-logic/src/generated/block_13.rs#L1196) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitRaider.jump` L575 | Перенесено | [logic::unit_raider_jump](../crates/remains-logic/src/native/creatures.rs#L713) | Schedule next jump and apply ground, wall, or swim impulse. |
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
| 1 | `fe.unit.UnitZombie.superSilaVse` L1209 | Сгенерировано | [logic::UnitZombie_superSilaVse](../crates/remains-logic/src/generated/block_13.rs#L1492) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitZombie.superSilaVse` L1209 | Перенесено | [logic::unit_zombie_super_sila_vse](../crates/remains-logic/src/native/creatures.rs#L853) | End zombie superpower and restore modified stats or teleUnit. |
| 1 | `fe.unit.UnitZombie.zakop` L414 | Сгенерировано | [logic::UnitZombie_zakop](../crates/remains-logic/src/generated/block_13.rs#L1462) | Native control flow with dynamic properties. |
| 1 | `fe.unit.UnitZombie.zakop` L414 | Перенесено | [logic::unit_zombie_zakop](../crates/remains-logic/src/native/creatures.rs#L817) | Bury zombie underground and configure digger senses. |
| 1 | `fe.unit.VirtualUnit.udarBox` L55 | Сгенерировано | [logic::VirtualUnit_udarBox](../crates/remains-logic/src/generated/block_09.rs#L1631) | Native control flow with dynamic properties. |
| 1 | `fe.unit.VirtualUnit.udarBox` L55 | Перенесено | [logic::virtual_unit_udar_box](../crates/remains-logic/src/native/units.rs#L781) | Virtual units never deal direct hits to boxes. |
| 1 | `fe.unit.VirtualUnit.udarUnit` L50 | Сгенерировано | [logic::VirtualUnit_udarUnit](../crates/remains-logic/src/generated/block_09.rs#L1621) | Native control flow with dynamic properties. |
| 1 | `fe.unit.VirtualUnit.udarUnit` L50 | Перенесено | [logic::virtual_unit_udar_unit](../crates/remains-logic/src/native/units.rs#L776) | Virtual units never deal direct hits to other units. |
| 1 | `fe.weapon.Bullet.accuracy` L311 | Сгенерировано | [logic::Bullet_accuracy](../crates/remains-logic/src/generated/block_12.rs#L5) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Bullet.accuracy` L311 | Перенесено | [logic::bullet_accuracy](../crates/remains-logic/src/native/projectiles.rs#L138) | Compute bullet accuracy from precision, antiprec, and distance. |
| 1 | `fe.weapon.Bullet.udar` L392 | Сгенерировано | [logic::Bullet_udar](../crates/remains-logic/src/generated/block_12.rs#L50) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Bullet.udar` L392 | Перенесено | [logic::bullet_udar](../crates/remains-logic/src/native/projectiles.rs#L150) | Record a hit target if not already tracked in parr. |
| 1 | `fe.weapon.SmartBullet.setCel` L26 | Сгенерировано | [logic::SmartBullet_setCel](../crates/remains-logic/src/generated/block_12.rs#L86) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.SmartBullet.setCel` L26 | Перенесено | [logic::smart_bullet_set_cel](../crates/remains-logic/src/native/projectiles.rs#L168) | Assign homing target unit and maneuverability. |
| 1 | `fe.weapon.WClub.animate` L729 | Сгенерировано | [logic::WClub_animate](../crates/remains-logic/src/generated/block_12.rs#L157) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WClub.animate` L729 | Перенесено | [logic::wclub_animate](../crates/remains-logic/src/native/projectiles.rs#L217) | Decay club shake offsets and sync visual and slash transforms. |
| 1 | `fe.weapon.WClub.resultDamage` L652 | Сгенерировано | [logic::WClub_resultDamage](../crates/remains-logic/src/generated/block_12.rs#L97) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WClub.resultDamage` L652 | Перенесено | [logic::wclub_result_damage](../crates/remains-logic/src/native/projectiles.rs#L177) | Compute final melee club damage with bonuses and wear. |
| 1 | `fe.weapon.WClub.resultRapid` L657 | Сгенерировано | [logic::WClub_resultRapid](../crates/remains-logic/src/generated/block_12.rs#L130) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WClub.resultRapid` L657 | Перенесено | [logic::wclub_result_rapid](../crates/remains-logic/src/native/projectiles.rs#L195) | Compute club attack interval adjusted by skill and multipliers. |
| 1 | `fe.weapon.WKick.animate` L120 | Сгенерировано | [logic::WKick_animate](../crates/remains-logic/src/generated/block_12.rs#L319) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WKick.animate` L120 | Перенесено | [logic::wkick_animate](../crates/remains-logic/src/native/projectiles.rs#L264) | No-op animation hook for kick weapon. |
| 1 | `fe.weapon.WKick.attack` L111 | Сгенерировано | [logic::WKick_attack](../crates/remains-logic/src/generated/block_12.rs#L308) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WKick.attack` L111 | Перенесено | [logic::wkick_attack](../crates/remains-logic/src/native/projectiles.rs#L259) | Start kick attack cooldown when ready. |
| 1 | `fe.weapon.WMagic.animate` L124 | Сгенерировано | [logic::WMagic_animate](../crates/remains-logic/src/generated/block_12.rs#L366) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WMagic.animate` L124 | Перенесено | [logic::wmagic_animate](../crates/remains-logic/src/native/projectiles.rs#L291) | Sync magic weapon visual position and preparation frame. |
| 1 | `fe.weapon.WMagic.resultDamage` L100 | Сгенерировано | [logic::WMagic_resultDamage](../crates/remains-logic/src/generated/block_12.rs#L324) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WMagic.resultDamage` L100 | Перенесено | [logic::wmagic_result_damage](../crates/remains-logic/src/native/projectiles.rs#L269) | Compute final magic damage with flat bonus and multipliers. |
| 1 | `fe.weapon.WMagic.resultPrec` L105 | Сгенерировано | [logic::WMagic_resultPrec](../crates/remains-logic/src/generated/block_12.rs#L345) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WMagic.resultPrec` L105 | Перенесено | [logic::wmagic_result_prec](../crates/remains-logic/src/native/projectiles.rs#L283) | Compute final magic precision with weapon and caller multipliers. |
| 1 | `fe.weapon.WPaint.animate` L104 | Сгенерировано | [logic::WPaint_animate](../crates/remains-logic/src/generated/block_12.rs#L387) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.WPaint.animate` L104 | Перенесено | [logic::wpaint_animate](../crates/remains-logic/src/native/projectiles.rs#L313) | Sync paint weapon visual position and facing scale. |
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
| 1 | `fe.weapon.Weapon.animate` L1966 | Сгенерировано | [logic::Weapon_animate](../crates/remains-logic/src/generated/block_11.rs#L1034) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.animate` L1966 | Перенесено | [logic::weapon_animate](../crates/remains-logic/src/native/weapons.rs#L660) | Update weapon visual position, prep animation frame, facing, and rotation. |
| 1 | `fe.weapon.Weapon.attackPos` L1389 | Сгенерировано | [logic::Weapon_attackPos](../crates/remains-logic/src/generated/block_11.rs#L490) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.attackPos` L1389 | Перенесено | [logic::weapon_attack_pos](../crates/remains-logic/src/native/weapons.rs#L387) | Return whether the weapon's attack and reload cooldowns have elapsed. |
| 1 | `fe.weapon.Weapon.avail` L1859 | Сгенерировано | [logic::Weapon_avail](../crates/remains-logic/src/generated/block_11.rs#L899) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.avail` L1859 | Перенесено | [logic::weapon_avail](../crates/remains-logic/src/native/weapons.rs#L597) | Return the availability code based on HP, player level, skill level, and ammo. |
| 1 | `fe.weapon.Weapon.crash` L1890 | Сгенерировано | [logic::Weapon_crash](../crates/remains-logic/src/generated/block_11.rs#L1021) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.crash` L1890 | Перенесено | [logic::weapon_crash](../crates/remains-logic/src/native/weapons.rs#L650) | No-op weapon wear hook in the base Weapon class. |
| 1 | `fe.weapon.Weapon.detonator` L1961 | Сгенерировано | [logic::Weapon_detonator](../crates/remains-logic/src/generated/block_11.rs#L1028) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.detonator` L1961 | Перенесено | [logic::weapon_detonator](../crates/remains-logic/src/native/weapons.rs#L655) | Return false because base Weapon has no detonator. |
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
| 1 | `fe.weapon.Weapon.repair` L1881 | Сгенерировано | [logic::Weapon_repair](../crates/remains-logic/src/generated/block_11.rs#L1005) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.repair` L1881 | Перенесено | [logic::weapon_repair](../crates/remains-logic/src/native/weapons.rs#L638) | Restore weapon HP by an integer amount capped at maxhp. |
| 1 | `fe.weapon.Weapon.resultDamage` L1626 | Сгенерировано | [logic::Weapon_resultDamage](../crates/remains-logic/src/generated/block_11.rs#L589) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.resultDamage` L1626 | Перенесено | [logic::weapon_result_damage](../crates/remains-logic/src/native/weapons.rs#L436) | Compute final weapon damage from base damage, multipliers, skill, and wear. |
| 1 | `fe.weapon.Weapon.resultPrec` L1631 | Сгенерировано | [logic::Weapon_resultPrec](../crates/remains-logic/src/generated/block_11.rs#L622) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.resultPrec` L1631 | Перенесено | [logic::weapon_result_prec](../crates/remains-logic/src/native/weapons.rs#L454) | Compute effective weapon precision including stance and owner modifiers. |
| 1 | `fe.weapon.Weapon.resultRapid` L1636 | Сгенерировано | [logic::Weapon_resultRapid](../crates/remains-logic/src/generated/block_11.rs#L655) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.resultRapid` L1636 | Перенесено | [logic::weapon_result_rapid](../crates/remains-logic/src/native/weapons.rs#L471) | Return the base rapid interval coerced to Number. |
| 1 | `fe.weapon.Weapon.setBullet` L1666 | Сгенерировано | [logic::Weapon_setBullet](../crates/remains-logic/src/generated/block_11.rs#L665) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.setBullet` L1666 | Перенесено | [logic::weapon_set_bullet](../crates/remains-logic/src/native/weapons.rs#L476) | Copy weapon, ammo modifier, and owner crit properties onto a spawned bullet. |
| 1 | `fe.weapon.Weapon.status` L1826 | Сгенерировано | [logic::Weapon_status](../crates/remains-logic/src/generated/block_11.rs#L822) | Native control flow with dynamic properties. |
| 1 | `fe.weapon.Weapon.status` L1826 | Перенесено | [logic::weapon_status](../crates/remains-logic/src/native/weapons.rs#L560) | Return the numeric status code for the weapon's current readiness state. |
| 2 | `fe.MainMenu.funAdv` L556 | Сгенерировано | [logic::MainMenu_funAdv](../crates/remains-logic/src/level_two/block_03.rs#L252) | Native control flow with dynamic properties. |
| 2 | `fe.MainMenu.funAdv` L556 | Перенесено | [logic::main_menu_fun_adv](../crates/remains-logic/src/native/stage_two/menu.rs#L213) | Rust implementation with shared game objects. |
| 2 | `fe.MainMenu.funAdvR` L567 | Сгенерировано | [logic::MainMenu_funAdvR](../crates/remains-logic/src/level_two/block_03.rs#L294) | Native control flow with dynamic properties. |
| 2 | `fe.MainMenu.funAdvR` L567 | Перенесено | [logic::main_menu_fun_adv_r](../crates/remains-logic/src/native/stage_two/menu.rs#L250) | Rust implementation with shared game objects. |
| 2 | `fe.MainMenu.funLoadCancel` L435 | Сгенерировано | [logic::MainMenu_funLoadCancel](../crates/remains-logic/src/level_two/block_03.rs#L125) | Native control flow with dynamic properties. |
| 2 | `fe.MainMenu.funLoadCancel` L435 | Перенесено | [logic::main_menu_fun_load_cancel](../crates/remains-logic/src/native/stage_two/menu.rs#L107) | Rust implementation with shared game objects. |
| 2 | `fe.MainMenu.funNewCancel` L578 | Сгенерировано | [logic::MainMenu_funNewCancel](../crates/remains-logic/src/level_two/block_03.rs#L336) | Native control flow with dynamic properties. |
| 2 | `fe.MainMenu.funNewCancel` L578 | Перенесено | [logic::main_menu_fun_new_cancel](../crates/remains-logic/src/native/stage_two/menu.rs#L287) | Rust implementation with shared game objects. |
| 2 | `fe.MainMenu.funNewDif` L615 | Сгенерировано | [logic::MainMenu_funNewDif](../crates/remains-logic/src/level_two/block_03.rs#L344) | Native control flow with dynamic properties. |
| 2 | `fe.MainMenu.funNewDif` L615 | Перенесено | [logic::main_menu_fun_new_dif](../crates/remains-logic/src/native/stage_two/menu.rs#L293) | Rust implementation with shared game objects. |
| 2 | `fe.MainMenu.mainNewOn` L503 | Сгенерировано | [logic::MainMenu_mainNewOn](../crates/remains-logic/src/level_two/block_03.rs#L133) | Native control flow with dynamic properties. |
| 2 | `fe.MainMenu.mainNewOn` L503 | Перенесено | [logic::main_menu_main_new_on](../crates/remains-logic/src/native/stage_two/menu.rs#L113) | Rust implementation with shared game objects. |
| 2 | `fe.MainMenu.setMenuSize` L317 | Сгенерировано | [logic::MainMenu_setMenuSize](../crates/remains-logic/src/level_two/block_03.rs#L5) | Native control flow with dynamic properties. |
| 2 | `fe.MainMenu.setMenuSize` L317 | Перенесено | [logic::main_menu_set_menu_size](../crates/remains-logic/src/native/stage_two/menu.rs#L4) | Rust implementation with shared game objects. |
| 2 | `fe.Obj.ggModum` L231 | Сгенерировано | [logic::Obj_ggModum](../crates/remains-logic/src/level_two/block_10.rs#L12) | Native control flow with dynamic properties. |
| 2 | `fe.Obj.ggModum` L231 | Перенесено | [logic::obj_gg_modum](../crates/remains-logic/src/native/stage_two/objects.rs#L11) | Rust implementation with shared game objects. |
| 2 | `fe.Obj.remVisual` L178 | Сгенерировано | [logic::Obj_remVisual](../crates/remains-logic/src/level_two/block_10.rs#L5) | Native control flow with dynamic properties. |
| 2 | `fe.Obj.remVisual` L178 | Перенесено | [logic::obj_rem_visual](../crates/remains-logic/src/native/stage_two/objects.rs#L4) | Rust implementation with shared game objects. |
| 2 | `fe.Res.addKeys` L362 | Сгенерировано | [logic::Res_addKeys](../crates/remains-logic/src/level_two/block_02.rs#L435) | Native control flow with dynamic properties. |
| 2 | `fe.Res.addKeys` L362 | Перенесено | [logic::res_add_keys](../crates/remains-logic/src/native/stage_two/resources.rs#L282) | Rust implementation with shared game objects. |
| 2 | `fe.Res.messText` L149 | Сгенерировано | [logic::Res_messText](../crates/remains-logic/src/level_two/block_02.rs#L5) | Native control flow with dynamic properties. |
| 2 | `fe.Res.messText` L149 | Перенесено | [logic::res_mess_text](../crates/remains-logic/src/native/stage_two/resources.rs#L4) | Rust implementation with shared game objects. |
| 2 | `fe.Snd.combatMusic` L572 | Перенесено | [logic::combat_music](../crates/remains-logic/src/native/audio.rs#L6) | Refresh the combat timer even when the current track wins priority. |
| 2 | `fe.Snd.mmLoaded` L507 | Перенесено | [logic::menu_loaded](../crates/remains-logic/src/native/audio.rs#L18) | Start the menu track when loading finishes with positive volume. |
| 2 | `fe.Snd.step` L700 | Перенесено | [logic::step](../crates/remains-logic/src/native/audio.rs#L94) | Tick music, combat and hit timers and mix ambient channels every five ticks. |
| 2 | `fe.Snd.updateMusicVol` L623 | Перенесено | [logic::update_volume](../crates/remains-logic/src/native/audio.rs#L30) | Update the active channel or resume the selected track. |
| 2 | `fe.TextLoader.onCompleteLoadText` L49 | Сгенерировано | [logic::TextLoader_onCompleteLoadText](../crates/remains-logic/src/level_two/block_02.rs#L501) | Native control flow with dynamic properties. |
| 2 | `fe.TextLoader.onCompleteLoadText` L49 | Перенесено | [logic::text_loader_on_complete_load_text](../crates/remains-logic/src/native/stage_two/resources.rs#L334) | Rust implementation with shared game objects. |
| 2 | `fe.TextLoader.onErrorLoadText` L73 | Сгенерировано | [logic::TextLoader_onErrorLoadText](../crates/remains-logic/src/level_two/block_02.rs#L590) | Native control flow with dynamic properties. |
| 2 | `fe.TextLoader.onErrorLoadText` L73 | Перенесено | [logic::text_loader_on_error_load_text](../crates/remains-logic/src/native/stage_two/resources.rs#L416) | Rust implementation with shared game objects. |
| 2 | `fe.World.onCompleteLoadLang` L465 | Сгенерировано | [logic::World_onCompleteLoadLang](../crates/remains-logic/src/level_two/block_02.rs#L641) | Native control flow with dynamic properties. |
| 2 | `fe.World.onCompleteLoadLang` L465 | Перенесено | [logic::world_on_complete_load_lang](../crates/remains-logic/src/native/stage_two/resources.rs#L465) | Rust implementation with shared game objects. |
| 2 | `fe.World.onErrorLoadLang` L484 | Сгенерировано | [logic::World_onErrorLoadLang](../crates/remains-logic/src/level_two/block_02.rs#L726) | Native control flow with dynamic properties. |
| 2 | `fe.World.onErrorLoadLang` L484 | Перенесено | [logic::world_on_error_load_lang](../crates/remains-logic/src/native/stage_two/resources.rs#L543) | Rust implementation with shared game objects. |
| 2 | `fe.graph.BackObj.BackObj` L41 | Частично | [import::decoration](../crates/remains-import/src/materials.rs#L218) | XML positions, layer, scale, opacity and fixed frame. No randomized mirroring or light switches. |
| 2 | `fe.graph.BackObj.BackObj` L41 | Сгенерировано | [logic::BackObj_BackObj](../crates/remains-logic/src/level_two/block_07.rs#L5) | Native control flow with dynamic properties. |
| 2 | `fe.graph.BackObj.BackObj` L41 | Перенесено | [logic::back_obj_back_obj](../crates/remains-logic/src/native/stage_two/graphics.rs#L4) | Rust implementation with shared game objects. |
| 2 | `fe.graph.Emitter.Emitter` L103 | Сгенерировано | [logic::Emitter_Emitter](../crates/remains-logic/src/level_two/block_07.rs#L421) | Native control flow with dynamic properties. |
| 2 | `fe.graph.Emitter.Emitter` L103 | Перенесено | [logic::emitter_emitter](../crates/remains-logic/src/native/stage_two/graphics.rs#L247) | Rust implementation with shared game objects. |
| 2 | `fe.graph.GrLoader.funProgress` L53 | Сгенерировано | [logic::GrLoader_funProgress](../crates/remains-logic/src/level_two/block_02.rs#L769) | Native control flow with dynamic properties. |
| 2 | `fe.graph.GrLoader.funProgress` L53 | Перенесено | [logic::gr_loader_fun_progress](../crates/remains-logic/src/native/stage_two/resources.rs#L584) | Rust implementation with shared game objects. |
| 2 | `fe.graph.Grafon.createCursors` L271 | Сгенерировано | [logic::Grafon_createCursors](../crates/remains-logic/src/level_two/block_07.rs#L481) | Native control flow with dynamic properties. |
| 2 | `fe.graph.Grafon.createCursors` L271 | Перенесено | [logic::grafon_create_cursors](../crates/remains-logic/src/native/stage_two/graphics.rs#L294) | Rust implementation with shared game objects. |
| 2 | `fe.graph.Grafon.drawBackWall` L714 | Частично | [import::backdrop](../crates/remains-import/src/textures.rs#L241) | Repeat the room wall or default concrete, excluding sky and cutout variants. |
| 2 | `fe.graph.Grafon.drawBackWall` L714 | Сгенерировано | [logic::Grafon_drawBackWall](../crates/remains-logic/src/level_two/block_07.rs#L558) | Native control flow with dynamic properties. |
| 2 | `fe.graph.Grafon.drawBackWall` L714 | Перенесено | [logic::grafon_draw_back_wall](../crates/remains-logic/src/native/stage_two/graphics.rs#L354) | Rust implementation with shared game objects. |
| 2 | `fe.graph.Grafon.drawFon` L296 | Сгенерировано | [logic::Grafon_drawFon](../crates/remains-logic/src/level_two/block_07.rs#L506) | Native control flow with dynamic properties. |
| 2 | `fe.graph.Grafon.drawFon` L296 | Перенесено | [logic::grafon_draw_fon](../crates/remains-logic/src/native/stage_two/graphics.rs#L319) | Rust implementation with shared game objects. |
| 2 | `fe.graph.Grafon.drawKusok` L769 | Сгенерировано | [logic::Grafon_drawKusok](../crates/remains-logic/src/level_two/block_07.rs#L723) | Native control flow with dynamic properties. |
| 2 | `fe.graph.Grafon.drawKusok` L769 | Перенесено | [logic::grafon_draw_kusok](../crates/remains-logic/src/native/stage_two/graphics.rs#L462) | Rust implementation with shared game objects. |
| 2 | `fe.graph.Grafon.drawWater` L933 | Частично | [import::water](../crates/remains-import/src/player/scenery.rs#L365) | Surface and submerged frames for each room type. Destruction updates pending. |
| 2 | `fe.graph.Grafon.drawWater` L933 | Сгенерировано | [logic::Grafon_drawWater](../crates/remains-logic/src/level_two/block_07.rs#L1339) | Native control flow with dynamic properties. |
| 2 | `fe.graph.Grafon.drawWater` L933 | Перенесено | [logic::grafon_draw_water](../crates/remains-logic/src/native/stage_two/graphics.rs#L841) | Rust implementation with shared game objects. |
| 2 | `fe.graph.Grafon.getSpriteList` L897 | Сгенерировано | [logic::Grafon_getSpriteList](../crates/remains-logic/src/level_two/block_07.rs#L1252) | Native control flow with dynamic properties. |
| 2 | `fe.graph.Grafon.getSpriteList` L897 | Перенесено | [logic::grafon_get_sprite_list](../crates/remains-logic/src/native/stage_two/graphics.rs#L777) | Rust implementation with shared game objects. |
| 2 | `fe.graph.Material.Material` L48 | Сгенерировано | [logic::Material_Material](../crates/remains-logic/src/level_two/block_07.rs#L1453) | Native control flow with dynamic properties. |
| 2 | `fe.graph.Material.Material` L48 | Перенесено | [logic::material_material](../crates/remains-logic/src/native/stage_two/graphics.rs#L936) | Rust implementation with shared game objects. |
| 2 | `fe.inter.Appear.colorToTransform` L290 | Частично | [import::palette](../crates/remains-import/src/player/mod.rs#L102) | Default RGB multipliers without the appearance editor. |
| 2 | `fe.inter.Appear.colorToTransform` L290 | Сгенерировано | [logic::Appear_colorToTransform](../crates/remains-logic/src/level_two/block_07.rs#L1619) | Native control flow with dynamic properties. |
| 2 | `fe.inter.Appear.colorToTransform` L290 | Перенесено | [logic::appear_color_to_transform](../crates/remains-logic/src/native/stage_two/graphics.rs#L1085) | Rust implementation with shared game objects. |
| 2 | `fe.inter.Consol.onButClose` L145 | Сгенерировано | [logic::Consol_onButClose](../crates/remains-logic/src/level_two/block_03.rs#L387) | Native control flow with dynamic properties. |
| 2 | `fe.inter.Consol.onButClose` L145 | Перенесено | [logic::consol_on_but_close](../crates/remains-logic/src/native/stage_two/menu.rs#L330) | Rust implementation with shared game objects. |
| 2 | `fe.inter.Ctr.load` L433 | Сгенерировано | [logic::Ctr_load](../crates/remains-logic/src/level_two/block_03.rs#L396) | Native control flow with dynamic properties. |
| 2 | `fe.inter.Ctr.load` L433 | Перенесено | [logic::ctr_load](../crates/remains-logic/src/native/stage_two/menu.rs#L338) | Rust implementation with shared game objects. |
| 2 | `fe.inter.Ctr.onMiddleMouseDown1` L607 | Сгенерировано | [logic::Ctr_onMiddleMouseDown1](../crates/remains-logic/src/level_two/block_03.rs#L512) | Native control flow with dynamic properties. |
| 2 | `fe.inter.Ctr.onMiddleMouseDown1` L607 | Перенесено | [logic::ctr_on_middle_mouse_down1](../crates/remains-logic/src/native/stage_two/menu.rs#L429) | Rust implementation with shared game objects. |
| 2 | `fe.inter.Ctr.onMouseDown1` L540 | Сгенерировано | [logic::Ctr_onMouseDown1](../crates/remains-logic/src/level_two/block_03.rs#L454) | Native control flow with dynamic properties. |
| 2 | `fe.inter.Ctr.onMouseDown1` L540 | Перенесено | [logic::ctr_on_mouse_down1](../crates/remains-logic/src/native/stage_two/menu.rs#L378) | Rust implementation with shared game objects. |
| 2 | `fe.inter.Ctr.onMouseWheel1` L632 | Сгенерировано | [logic::Ctr_onMouseWheel1](../crates/remains-logic/src/level_two/block_03.rs#L533) | Native control flow with dynamic properties. |
| 2 | `fe.inter.Ctr.onMouseWheel1` L632 | Перенесено | [logic::ctr_on_mouse_wheel1](../crates/remains-logic/src/native/stage_two/menu.rs#L448) | Rust implementation with shared game objects. |
| 2 | `fe.inter.Ctr.onRightMouseDown1` L580 | Сгенерировано | [logic::Ctr_onRightMouseDown1](../crates/remains-logic/src/level_two/block_03.rs#L489) | Native control flow with dynamic properties. |
| 2 | `fe.inter.Ctr.onRightMouseDown1` L580 | Перенесено | [logic::ctr_on_right_mouse_down1](../crates/remains-logic/src/native/stage_two/menu.rs#L408) | Rust implementation with shared game objects. |
| 2 | `fe.inter.GUI.critHP` L1937 | Сгенерировано | [logic::GUI_critHP](../crates/remains-logic/src/level_two/block_04.rs#L1752) | Native control flow with dynamic properties. |
| 2 | `fe.inter.GUI.critHP` L1937 | Перенесено | [logic::gui_crit_hp](../crates/remains-logic/src/native/stage_two/hud.rs#L1268) | Rust implementation with shared game objects. |
| 2 | `fe.inter.GUI.dialText` L1744 | Сгенерировано | [logic::GUI_dialText](../crates/remains-logic/src/level_two/block_04.rs#L1234) | Native control flow with dynamic properties. |
| 2 | `fe.inter.GUI.dialText` L1744 | Перенесено | [logic::gui_dial_text](../crates/remains-logic/src/native/stage_two/hud.rs#L901) | Rust implementation with shared game objects. |
| 2 | `fe.inter.GUI.dif` L1472 | Сгенерировано | [logic::GUI_dif](../crates/remains-logic/src/level_two/block_04.rs#L1137) | Native control flow with dynamic properties. |
| 2 | `fe.inter.GUI.dif` L1472 | Перенесено | [logic::gui_dif](../crates/remains-logic/src/native/stage_two/hud.rs#L838) | Rust implementation with shared game objects. |
| 2 | `fe.inter.GUI.impMess` L1908 | Сгенерировано | [logic::GUI_impMess](../crates/remains-logic/src/level_two/block_04.rs#L1661) | Native control flow with dynamic properties. |
| 2 | `fe.inter.GUI.impMess` L1908 | Перенесено | [logic::gui_imp_mess](../crates/remains-logic/src/native/stage_two/hud.rs#L1194) | Rust implementation with shared game objects. |
| 2 | `fe.inter.GUI.setFavs` L593 | Сгенерировано | [logic::GUI_setFavs](../crates/remains-logic/src/level_two/block_04.rs#L5) | Native control flow with dynamic properties. |
| 2 | `fe.inter.GUI.setFavs` L593 | Перенесено | [logic::gui_set_favs](../crates/remains-logic/src/native/stage_two/hud.rs#L4) | Rust implementation with shared game objects. |
| 2 | `fe.inter.GUI.setMana` L988 | Сгенерировано | [logic::GUI_setMana](../crates/remains-logic/src/level_two/block_04.rs#L754) | Native control flow with dynamic properties. |
| 2 | `fe.inter.GUI.setMana` L988 | Перенесено | [logic::gui_set_mana](../crates/remains-logic/src/native/stage_two/hud.rs#L542) | Rust implementation with shared game objects. |
| 2 | `fe.inter.GUI.setPet` L1088 | Сгенерировано | [logic::GUI_setPet](../crates/remains-logic/src/level_two/block_04.rs#L1086) | Native control flow with dynamic properties. |
| 2 | `fe.inter.GUI.setPet` L1088 | Перенесено | [logic::gui_set_pet](../crates/remains-logic/src/native/stage_two/hud.rs#L800) | Rust implementation with shared game objects. |
| 2 | `fe.inter.GUI.setSelector` L666 | Сгенерировано | [logic::GUI_setSelector](../crates/remains-logic/src/level_two/block_04.rs#L257) | Native control flow with dynamic properties. |
| 2 | `fe.inter.GUI.setSelector` L666 | Перенесено | [logic::gui_set_selector](../crates/remains-logic/src/native/stage_two/hud.rs#L223) | Rust implementation with shared game objects. |
| 2 | `fe.inter.GUI.setVisibility` L974 | Сгенерировано | [logic::GUI_setVisibility](../crates/remains-logic/src/level_two/block_04.rs#L692) | Native control flow with dynamic properties. |
| 2 | `fe.inter.GUI.setVisibility` L974 | Перенесено | [logic::gui_set_visibility](../crates/remains-logic/src/native/stage_two/hud.rs#L500) | Rust implementation with shared game objects. |
| 2 | `fe.inter.GUI.setWeapon` L831 | Сгенерировано | [logic::GUI_setWeapon](../crates/remains-logic/src/level_two/block_04.rs#L519) | Native control flow with dynamic properties. |
| 2 | `fe.inter.GUI.setWeapon` L831 | Перенесено | [logic::gui_set_weapon](../crates/remains-logic/src/native/stage_two/hud.rs#L401) | Rust implementation with shared game objects. |
| 2 | `fe.inter.PipBuck.ritem1` L546 | Сгенерировано | [logic::PipBuck_ritem1](../crates/remains-logic/src/level_two/block_05.rs#L23) | Native control flow with dynamic properties. |
| 2 | `fe.inter.PipBuck.ritem1` L546 | Перенесено | [logic::pip_buck_ritem1](../crates/remains-logic/src/native/stage_two/pipbuck.rs#L21) | Rust implementation with shared game objects. |
| 2 | `fe.inter.PipBuck.ritem2` L559 | Сгенерировано | [logic::PipBuck_ritem2](../crates/remains-logic/src/level_two/block_05.rs#L88) | Native control flow with dynamic properties. |
| 2 | `fe.inter.PipBuck.ritem2` L559 | Перенесено | [logic::pip_buck_ritem2](../crates/remains-logic/src/native/stage_two/pipbuck.rs#L78) | Rust implementation with shared game objects. |
| 2 | `fe.inter.PipBuck.snd` L229 | Сгенерировано | [logic::PipBuck_snd](../crates/remains-logic/src/level_two/block_05.rs#L5) | Native control flow with dynamic properties. |
| 2 | `fe.inter.PipBuck.snd` L229 | Перенесено | [logic::pip_buck_snd](../crates/remains-logic/src/native/stage_two/pipbuck.rs#L4) | Rust implementation with shared game objects. |
| 2 | `fe.inter.PipBuck.step` L612 | Сгенерировано | [logic::PipBuck_step](../crates/remains-logic/src/level_two/block_05.rs#L153) | Native control flow with dynamic properties. |
| 2 | `fe.inter.PipBuck.step` L612 | Перенесено | [logic::pip_buck_step](../crates/remains-logic/src/native/stage_two/pipbuck.rs#L131) | Rust implementation with shared game objects. |
| 2 | `fe.inter.PipPage.initCats` L1540 | Сгенерировано | [logic::PipPage_initCats](../crates/remains-logic/src/level_two/block_05.rs#L660) | Native control flow with dynamic properties. |
| 2 | `fe.inter.PipPage.initCats` L1540 | Перенесено | [logic::pip_page_init_cats](../crates/remains-logic/src/native/stage_two/pipbuck.rs#L518) | Rust implementation with shared game objects. |
| 2 | `fe.inter.PipPage.onMouseWheel1` L1644 | Сгенерировано | [logic::PipPage_onMouseWheel1](../crates/remains-logic/src/level_two/block_05.rs#L817) | Native control flow with dynamic properties. |
| 2 | `fe.inter.PipPage.onMouseWheel1` L1644 | Перенесено | [logic::pip_page_on_mouse_wheel1](../crates/remains-logic/src/native/stage_two/pipbuck.rs#L640) | Rust implementation with shared game objects. |
| 2 | `fe.inter.PipPage.setCats` L1551 | Сгенерировано | [logic::PipPage_setCats](../crates/remains-logic/src/level_two/block_05.rs#L690) | Native control flow with dynamic properties. |
| 2 | `fe.inter.PipPage.setCats` L1551 | Перенесено | [logic::pip_page_set_cats](../crates/remains-logic/src/native/stage_two/pipbuck.rs#L540) | Rust implementation with shared game objects. |
| 2 | `fe.inter.PipPage.setIco` L1000 | Сгенерировано | [logic::PipPage_setIco](../crates/remains-logic/src/level_two/block_05.rs#L216) | Native control flow with dynamic properties. |
| 2 | `fe.inter.PipPage.setIco` L1000 | Перенесено | [logic::pip_page_set_ico](../crates/remains-logic/src/native/stage_two/pipbuck.rs#L187) | Rust implementation with shared game objects. |
| 2 | `fe.inter.PipPage.setStatItems` L978 | Сгенерировано | [logic::PipPage_setStatItems](../crates/remains-logic/src/level_two/block_05.rs#L161) | Native control flow with dynamic properties. |
| 2 | `fe.inter.PipPage.setStatItems` L978 | Перенесено | [logic::pip_page_set_stat_items](../crates/remains-logic/src/native/stage_two/pipbuck.rs#L139) | Rust implementation with shared game objects. |
| 2 | `fe.inter.PipPageInfo.funZoomM` L804 | Сгенерировано | [logic::PipPageInfo_funZoomM](../crates/remains-logic/src/level_two/block_05.rs#L944) | Native control flow with dynamic properties. |
| 2 | `fe.inter.PipPageInfo.funZoomM` L804 | Перенесено | [logic::pip_page_info_fun_zoom_m](../crates/remains-logic/src/native/stage_two/pipbuck.rs#L723) | Rust implementation with shared game objects. |
| 2 | `fe.inter.PipPageInfo.funZoomP` L798 | Сгенерировано | [logic::PipPageInfo_funZoomP](../crates/remains-logic/src/level_two/block_05.rs#L915) | Native control flow with dynamic properties. |
| 2 | `fe.inter.PipPageInfo.funZoomP` L798 | Перенесено | [logic::pip_page_info_fun_zoom_p](../crates/remains-logic/src/native/stage_two/pipbuck.rs#L704) | Rust implementation with shared game objects. |
| 2 | `fe.inter.PipPageInfo.onMouseUp` L792 | Сгенерировано | [logic::PipPageInfo_onMouseUp](../crates/remains-logic/src/level_two/block_05.rs#L902) | Native control flow with dynamic properties. |
| 2 | `fe.inter.PipPageInfo.onMouseUp` L792 | Перенесено | [logic::pip_page_info_on_mouse_up](../crates/remains-logic/src/native/stage_two/pipbuck.rs#L693) | Rust implementation with shared game objects. |
| 2 | `fe.inter.PipPageInfo.scroll` L836 | Сгенерировано | [logic::PipPageInfo_scroll](../crates/remains-logic/src/level_two/block_05.rs#L973) | Native control flow with dynamic properties. |
| 2 | `fe.inter.PipPageInfo.scroll` L836 | Перенесено | [logic::pip_page_info_scroll](../crates/remains-logic/src/native/stage_two/pipbuck.rs#L742) | Rust implementation with shared game objects. |
| 2 | `fe.inter.PipPageStat.setSigns` L453 | Сгенерировано | [logic::PipPageStat_setSigns](../crates/remains-logic/src/level_two/block_05.rs#L1006) | Native control flow with dynamic properties. |
| 2 | `fe.inter.PipPageStat.setSigns` L453 | Перенесено | [logic::pip_page_stat_set_signs](../crates/remains-logic/src/native/stage_two/pipbuck.rs#L776) | Rust implementation with shared game objects. |
| 2 | `fe.inter.PipPageVault.setStatItem` L134 | Сгенерировано | [logic::PipPageVault_setStatItem](../crates/remains-logic/src/level_two/block_05.rs#L1135) | Native control flow with dynamic properties. |
| 2 | `fe.inter.PipPageVault.setStatItem` L134 | Перенесено | [logic::pip_page_vault_set_stat_item](../crates/remains-logic/src/native/stage_two/pipbuck.rs#L819) | Rust implementation with shared game objects. |
| 2 | `fe.inter.Sats.getPrec` L323 | Сгенерировано | [logic::Sats_getPrec](../crates/remains-logic/src/level_two/block_06.rs#L5) | Native control flow with dynamic properties. |
| 2 | `fe.inter.Sats.getPrec` L323 | Перенесено | [logic::sats_get_prec](../crates/remains-logic/src/native/stage_two/sats.rs#L4) | Rust implementation with shared game objects. |
| 2 | `fe.inter.SatsCel.SatsCel` L16 | Сгенерировано | [logic::SatsCel_SatsCel](../crates/remains-logic/src/level_two/block_06.rs#L224) | Native control flow with dynamic properties. |
| 2 | `fe.inter.SatsCel.SatsCel` L16 | Перенесено | [logic::sats_cel_sats_cel](../crates/remains-logic/src/native/stage_two/sats.rs#L44) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Area.setLift` L386 | Сгенерировано | [logic::Area_setLift](../crates/remains-logic/src/level_two/block_09.rs#L5) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Area.setLift` L386 | Перенесено | [logic::area_set_lift](../crates/remains-logic/src/native/stage_two/locations.rs#L4) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Bonus.Bonus` L16 | Сгенерировано | [logic::Bonus_Bonus](../crates/remains-logic/src/level_two/block_10.rs#L72) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Bonus.Bonus` L16 | Перенесено | [logic::bonus_bonus](../crates/remains-logic/src/native/stage_two/objects.rs#L40) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Box.bindMove` L1235 | Сгенерировано | [logic::Box_bindMove](../crates/remains-logic/src/level_two/block_10.rs#L498) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Box.bindMove` L1235 | Перенесено | [logic::box_bind_move](../crates/remains-logic/src/native/stage_two/objects.rs#L280) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Box.collisionAll` L1207 | Сгенерировано | [logic::Box_collisionAll](../crates/remains-logic/src/level_two/block_10.rs#L395) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Box.collisionAll` L1207 | Перенесено | [logic::box_collision_all](../crates/remains-logic/src/native/stage_two/objects.rs#L225) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Box.initDoor` L653 | Сгенерировано | [logic::Box_initDoor](../crates/remains-logic/src/level_two/block_10.rs#L269) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Box.initDoor` L653 | Перенесено | [logic::box_init_door](../crates/remains-logic/src/native/stage_two/objects.rs#L176) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Box.save` L432 | Сгенерировано | [logic::Box_save](../crates/remains-logic/src/level_two/block_10.rs#L116) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Box.save` L432 | Перенесено | [logic::box_save](../crates/remains-logic/src/native/stage_two/objects.rs#L80) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Box.setNull` L480 | Сгенерировано | [logic::Box_setNull](../crates/remains-logic/src/level_two/block_10.rs#L137) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Box.setNull` L480 | Перенесено | [logic::box_set_null](../crates/remains-logic/src/native/stage_two/objects.rs#L92) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Box.setVisState` L508 | Сгенерировано | [logic::Box_setVisState](../crates/remains-logic/src/level_two/block_10.rs#L189) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Box.setVisState` L508 | Перенесено | [logic::box_set_vis_state](../crates/remains-logic/src/native/stage_two/objects.rs#L125) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Box.sound` L1255 | Сгенерировано | [logic::Box_sound](../crates/remains-logic/src/level_two/block_10.rs#L527) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Box.sound` L1255 | Перенесено | [logic::box_sound](../crates/remains-logic/src/native/stage_two/objects.rs#L303) | Rust implementation with shared game objects. |
| 2 | `fe.loc.CheckPoint.save` L163 | Сгенерировано | [logic::CheckPoint_save](../crates/remains-logic/src/level_two/block_08.rs#L5) | Native control flow with dynamic properties. |
| 2 | `fe.loc.CheckPoint.save` L163 | Перенесено | [logic::check_point_save](../crates/remains-logic/src/native/stage_two/campaign.rs#L4) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Game.gameTime` L753 | Сгенерировано | [logic::Game_gameTime](../crates/remains-logic/src/level_two/block_08.rs#L252) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Game.gameTime` L753 | Перенесено | [logic::game_game_time](../crates/remains-logic/src/native/stage_two/campaign.rs#L157) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Game.save` L86 | Сгенерировано | [logic::Game_save](../crates/remains-logic/src/level_two/block_08.rs#L28) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Game.save` L86 | Перенесено | [logic::game_save](../crates/remains-logic/src/native/stage_two/campaign.rs#L18) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Land.artBabah` L1499 | Сгенерировано | [logic::Land_artBabah](../crates/remains-logic/src/level_two/block_08.rs#L678) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Land.artBabah` L1499 | Перенесено | [logic::land_art_babah](../crates/remains-logic/src/native/stage_two/campaign.rs#L461) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Land.setLocDif` L980 | Сгенерировано | [logic::Land_setLocDif](../crates/remains-logic/src/level_two/block_08.rs#L294) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Land.setLocDif` L980 | Перенесено | [logic::land_set_loc_dif](../crates/remains-logic/src/native/stage_two/campaign.rs#L181) | Rust implementation with shared game objects. |
| 2 | `fe.loc.LandLoader.LandLoader` L28 | Сгенерировано | [logic::LandLoader_LandLoader](../crates/remains-logic/src/level_two/block_08.rs#L689) | Native control flow with dynamic properties. |
| 2 | `fe.loc.LandLoader.LandLoader` L28 | Перенесено | [logic::land_loader_land_loader](../crates/remains-logic/src/native/stage_two/campaign.rs#L472) | Rust implementation with shared game objects. |
| 2 | `fe.loc.LandLoader.onCompleteLoadRooms` L70 | Сгенерировано | [logic::LandLoader_onCompleteLoadRooms](../crates/remains-logic/src/level_two/block_08.rs#L880) | Native control flow with dynamic properties. |
| 2 | `fe.loc.LandLoader.onCompleteLoadRooms` L70 | Перенесено | [logic::land_loader_on_complete_load_rooms](../crates/remains-logic/src/native/stage_two/campaign.rs#L626) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Location.addObj` L2270 | Сгенерировано | [logic::Location_addObj](../crates/remains-logic/src/level_two/block_09.rs#L859) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Location.addObj` L2270 | Перенесено | [logic::location_add_obj](../crates/remains-logic/src/native/stage_two/locations.rs#L621) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Location.allAct` L2832 | Сгенерировано | [logic::Location_allAct](../crates/remains-logic/src/level_two/block_09.rs#L2011) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Location.allAct` L2832 | Перенесено | [logic::location_all_act](../crates/remains-logic/src/native/stage_two/locations.rs#L1280) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Location.drawMap` L2708 | Сгенерировано | [logic::Location_drawMap](../crates/remains-logic/src/level_two/block_09.rs#L1606) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Location.drawMap` L2708 | Перенесено | [logic::location_draw_map](../crates/remains-logic/src/native/stage_two/locations.rs#L1065) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Location.earthQuake` L3029 | Сгенерировано | [logic::Location_earthQuake](../crates/remains-logic/src/level_two/block_09.rs#L2144) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Location.earthQuake` L3029 | Перенесено | [logic::location_earth_quake](../crates/remains-logic/src/native/stage_two/locations.rs#L1325) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Location.getDist` L3483 | Сгенерировано | [logic::Location_getDist](../crates/remains-logic/src/level_two/block_09.rs#L2162) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Location.getDist` L3483 | Перенесено | [logic::location_get_dist](../crates/remains-logic/src/native/stage_two/locations.rs#L1339) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Location.isLine` L2365 | Сгенерировано | [logic::Location_isLine](../crates/remains-logic/src/level_two/block_09.rs#L916) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Location.isLine` L2365 | Перенесено | [logic::location_is_line](../crates/remains-logic/src/native/stage_two/locations.rs#L672) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Location.lighting` L3107 | Перенесено | [logic::location_lighting](../crates/remains-logic/src/native/location.rs#L1194) | Raycast tile visibility from an origin point and update `lightBmp`. |
| 2 | `fe.loc.Location.lighting` L3107 | Перенесено | [sim::cast](../crates/remains-sim/src/lighting.rs#L69) | Grid-based raycast fog-of-war using tile opacity and water attenuation. |
| 2 | `fe.loc.Location.remObj` L2294 | Сгенерировано | [logic::Location_remObj](../crates/remains-logic/src/level_two/block_09.rs#L881) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Location.remObj` L2294 | Перенесено | [logic::location_rem_obj](../crates/remains-logic/src/native/stage_two/locations.rs#L642) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Location.saveObjs` L3551 | Сгенерировано | [logic::Location_saveObjs](../crates/remains-logic/src/level_two/block_09.rs#L2237) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Location.saveObjs` L3551 | Перенесено | [logic::location_save_objs](../crates/remains-logic/src/native/stage_two/locations.rs#L1388) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Location.setDoor` L800 | Сгенерировано | [logic::Location_setDoor](../crates/remains-logic/src/level_two/block_09.rs#L64) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Location.setDoor` L800 | Перенесено | [logic::location_set_door](../crates/remains-logic/src/native/stage_two/locations.rs#L41) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Location.tileKontur` L2387 | Сгенерировано | [logic::Location_tileKontur](../crates/remains-logic/src/level_two/block_09.rs#L1117) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Location.tileKontur` L2387 | Перенесено | [logic::location_tile_kontur](../crates/remains-logic/src/native/stage_two/locations.rs#L775) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Loot.addVisual` L250 | Сгенерировано | [logic::Loot_addVisual](../crates/remains-logic/src/level_two/block_10.rs#L552) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Loot.addVisual` L250 | Перенесено | [logic::loot_add_visual](../crates/remains-logic/src/native/stage_two/objects.rs#L321) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Loot.checkStay` L496 | Сгенерировано | [logic::Loot_checkStay](../crates/remains-logic/src/level_two/block_10.rs#L574) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Loot.checkStay` L496 | Перенесено | [logic::loot_check_stay](../crates/remains-logic/src/native/stage_two/objects.rs#L336) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Probation.checkWave` L348 | Сгенерировано | [logic::Probation_checkWave](../crates/remains-logic/src/level_two/block_08.rs#L917) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Probation.checkWave` L348 | Перенесено | [logic::probation_check_wave](../crates/remains-logic/src/native/stage_two/campaign.rs#L661) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Tile.dec` L204 | Частично | [import::decode](../crates/remains-import/src/materials.rs#L266) | Tile codes and mirror variants. |
| 2 | `fe.loc.Tile.dec` L204 | Сгенерировано | [logic::Tile_dec](../crates/remains-logic/src/level_two/block_09.rs#L2259) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Tile.dec` L204 | Перенесено | [logic::tile_dec](../crates/remains-logic/src/native/stage_two/locations.rs#L1405) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Tile.die` L350 | Сгенерировано | [logic::Tile_die](../crates/remains-logic/src/level_two/block_09.rs#L2425) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Tile.die` L350 | Перенесено | [logic::tile_die](../crates/remains-logic/src/native/stage_two/locations.rs#L1528) | Rust implementation with shared game objects. |
| 2 | `fe.loc.Trap.bindTile` L163 | Сгенерировано | [logic::Trap_bindTile](../crates/remains-logic/src/level_two/block_09.rs#L2440) | Native control flow with dynamic properties. |
| 2 | `fe.loc.Trap.bindTile` L163 | Перенесено | [logic::trap_bind_tile](../crates/remains-logic/src/native/stage_two/locations.rs#L1543) | Rust implementation with shared game objects. |
| 2 | `fe.serv.Desintegr.Desintegr` L44 | Сгенерировано | [logic::Desintegr_Desintegr](../crates/remains-logic/src/level_two/block_11.rs#L5) | Native control flow with dynamic properties. |
| 2 | `fe.serv.Desintegr.Desintegr` L44 | Перенесено | [logic::desintegr_desintegr](../crates/remains-logic/src/native/stage_two/interaction.rs#L4) | Rust implementation with shared game objects. |
| 2 | `fe.serv.Interact.beginAct` L1670 | Сгенерировано | [logic::Interact_beginAct](../crates/remains-logic/src/level_two/block_11.rs#L437) | Native control flow with dynamic properties. |
| 2 | `fe.serv.Interact.beginAct` L1670 | Перенесено | [logic::interact_begin_act](../crates/remains-logic/src/native/stage_two/interaction.rs#L327) | Rust implementation with shared game objects. |
| 2 | `fe.serv.Interact.needRuna` L1484 | Сгенерировано | [logic::Interact_needRuna](../crates/remains-logic/src/level_two/block_11.rs#L299) | Native control flow with dynamic properties. |
| 2 | `fe.serv.Interact.needRuna` L1484 | Перенесено | [logic::interact_need_runa](../crates/remains-logic/src/native/stage_two/interaction.rs#L274) | Rust implementation with shared game objects. |
| 2 | `fe.serv.Interact.robocellFail` L1467 | Сгенерировано | [logic::Interact_robocellFail](../crates/remains-logic/src/level_two/block_11.rs#L293) | Native control flow with dynamic properties. |
| 2 | `fe.serv.Interact.robocellFail` L1467 | Перенесено | [logic::interact_robocell_fail](../crates/remains-logic/src/native/stage_two/interaction.rs#L268) | Rust implementation with shared game objects. |
| 2 | `fe.serv.Interact.sound` L1927 | Сгенерировано | [logic::Interact_sound](../crates/remains-logic/src/level_two/block_11.rs#L449) | Native control flow with dynamic properties. |
| 2 | `fe.serv.Interact.sound` L1927 | Перенесено | [logic::interact_sound](../crates/remains-logic/src/native/stage_two/interaction.rs#L339) | Rust implementation with shared game objects. |
| 2 | `fe.serv.NPC.refresh` L134 | Сгенерировано | [logic::NPC_refresh](../crates/remains-logic/src/level_two/block_11.rs#L508) | Native control flow with dynamic properties. |
| 2 | `fe.serv.NPC.refresh` L134 | Перенесено | [logic::npc_refresh](../crates/remains-logic/src/native/stage_two/interaction.rs#L397) | Rust implementation with shared game objects. |
| 2 | `fe.serv.Script.Script` L32 | Сгенерировано | [logic::Script_Script](../crates/remains-logic/src/level_two/block_11.rs#L638) | Native control flow with dynamic properties. |
| 2 | `fe.serv.Script.Script` L32 | Перенесено | [logic::script_script](../crates/remains-logic/src/native/stage_two/interaction.rs#L504) | Rust implementation with shared game objects. |
| 2 | `fe.serv.Vendor.save` L314 | Сгенерировано | [logic::Vendor_save](../crates/remains-logic/src/level_two/block_11.rs#L689) | Native control flow with dynamic properties. |
| 2 | `fe.serv.Vendor.save` L314 | Перенесено | [logic::vendor_save](../crates/remains-logic/src/native/stage_two/interaction.rs#L539) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Armor.repair` L340 | Сгенерировано | [logic::Armor_repair](../crates/remains-logic/src/level_two/block_13.rs#L5) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Armor.repair` L340 | Перенесено | [logic::armor_repair](../crates/remains-logic/src/native/stage_two/inventory.rs#L4) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Coord.Coord` L30 | Сгенерировано | [logic::Coord_Coord](../crates/remains-logic/src/level_two/block_13.rs#L22) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Coord.Coord` L30 | Перенесено | [logic::coord_coord](../crates/remains-logic/src/native/stage_two/inventory.rs#L20) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Effect.Effect` L50 | Сгенерировано | [logic::Effect_Effect](../crates/remains-logic/src/level_two/block_13.rs#L38) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Effect.Effect` L50 | Перенесено | [logic::effect_effect](../crates/remains-logic/src/native/stage_two/inventory.rs#L33) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Invent.plus` L1321 | Сгенерировано | [logic::Invent_plus](../crates/remains-logic/src/level_two/block_13.rs#L67) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Invent.plus` L1321 | Перенесено | [logic::invent_plus](../crates/remains-logic/src/native/stage_two/inventory.rs#L58) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Mine.activate` L277 | Сгенерировано | [logic::Mine_activate](../crates/remains-logic/src/level_two/block_13.rs#L210) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Mine.activate` L277 | Перенесено | [logic::mine_activate](../crates/remains-logic/src/native/stage_two/inventory.rs#L187) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Mine.setLevel` L222 | Сгенерировано | [logic::Mine_setLevel](../crates/remains-logic/src/level_two/block_13.rs#L182) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Mine.setLevel` L222 | Перенесено | [logic::mine_set_level](../crates/remains-logic/src/native/stage_two/inventory.rs#L162) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Pers.armorParameters` L2011 | Сгенерировано | [logic::Pers_armorParameters](../crates/remains-logic/src/level_two/block_12.rs#L856) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Pers.armorParameters` L2011 | Перенесено | [logic::pers_armor_parameters](../crates/remains-logic/src/native/stage_two/stats.rs#L524) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Pers.getLockPickTime` L2381 | Сгенерировано | [logic::Pers_getLockPickTime](../crates/remains-logic/src/level_two/block_12.rs#L1184) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Pers.getLockPickTime` L2381 | Перенесено | [logic::pers_get_lock_pick_time](../crates/remains-logic/src/native/stage_two/stats.rs#L831) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Pers.getSkillLevel` L1106 | Сгенерировано | [logic::Pers_getSkillLevel](../crates/remains-logic/src/level_two/block_12.rs#L243) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Pers.getSkillLevel` L1106 | Перенесено | [logic::pers_get_skill_level](../crates/remains-logic/src/native/stage_two/stats.rs#L125) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Pers.getWeapLevel` L1073 | Сгенерировано | [logic::Pers_getWeapLevel](../crates/remains-logic/src/level_two/block_12.rs#L165) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Pers.getWeapLevel` L1073 | Перенесено | [logic::pers_get_weap_level](../crates/remains-logic/src/native/stage_two/stats.rs#L108) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Pers.perkPoss` L1400 | Сгенерировано | [logic::Pers_perkPoss](../crates/remains-logic/src/level_two/block_12.rs#L336) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Pers.perkPoss` L1400 | Перенесено | [logic::pers_perk_poss](../crates/remains-logic/src/native/stage_two/stats.rs#L191) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Pers.recalcXP` L1159 | Сгенерировано | [logic::Pers_recalcXP](../crates/remains-logic/src/level_two/block_12.rs#L292) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Pers.recalcXP` L1159 | Перенесено | [logic::pers_recalc_xp](../crates/remains-logic/src/native/stage_two/stats.rs#L161) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Pers.save` L711 | Сгенерировано | [logic::Pers_save](../crates/remains-logic/src/level_two/block_12.rs#L5) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Pers.save` L711 | Перенесено | [logic::pers_save](../crates/remains-logic/src/native/stage_two/stats.rs#L4) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Pers.setForcLevel` L1115 | Сгенерировано | [logic::Pers_setForcLevel](../crates/remains-logic/src/level_two/block_12.rs#L265) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Pers.setForcLevel` L1115 | Перенесено | [logic::pers_set_forc_level](../crates/remains-logic/src/native/stage_two/stats.rs#L135) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Pers.setSkillParam` L1468 | Сгенерировано | [logic::Pers_setSkillParam](../crates/remains-logic/src/level_two/block_12.rs#L523) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Pers.setSkillParam` L1468 | Перенесено | [logic::pers_set_skill_param](../crates/remains-logic/src/native/stage_two/stats.rs#L292) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Spell.cast_kdash` L335 | Сгенерировано | [logic::Spell_cast_kdash](../crates/remains-logic/src/level_two/block_13.rs#L219) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Spell.cast_kdash` L335 | Перенесено | [logic::spell_cast_kdash](../crates/remains-logic/src/native/stage_two/inventory.rs#L196) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Unit.checkDiagon` L2745 | Сгенерировано | [logic::Unit_checkDiagon](../crates/remains-logic/src/level_two/block_14.rs#L1096) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Unit.checkDiagon` L2745 | Перенесено | [logic::unit_check_diagon](../crates/remains-logic/src/native/stage_two/units.rs#L678) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Unit.checkStairs` L2585 | Сгенерировано | [logic::Unit_checkStairs](../crates/remains-logic/src/level_two/block_14.rs#L873) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Unit.checkStairs` L2585 | Перенесено | [logic::unit_check_stairs](../crates/remains-logic/src/native/stage_two/units.rs#L516) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Unit.checkStairs` L2585 | Частично | [sim::climb](../crates/remains-sim/src/terrain.rs#L89) | Ladder alignment, ascent, descent and release. |
| 2 | `fe.unit.Unit.collisionAll` L2541 | Сгенерировано | [logic::Unit_collisionAll](../crates/remains-logic/src/level_two/block_14.rs#L736) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Unit.collisionAll` L2541 | Перенесено | [logic::unit_collision_all](../crates/remains-logic/src/native/stage_two/units.rs#L444) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Unit.collisionAll` L2541 | Частично | [sim::blocked](../crates/remains-sim/src/lib.rs#L348) | Solid geometry only, no interactive objects. |
| 2 | `fe.unit.Unit.forces` L1915 | Сгенерировано | [logic::Unit_forces](../crates/remains-logic/src/level_two/block_14.rs#L289) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Unit.forces` L1915 | Перенесено | [logic::unit_forces](../crates/remains-logic/src/native/stage_two/units.rs#L134) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Unit.forces` L1915 | Частично | [sim::forces](../crates/remains-sim/src/lib.rs#L356) | Gravity, flight drag and water. Perks pending. |
| 2 | `fe.unit.Unit.getName` L1477 | Сгенерировано | [logic::Unit_getName](../crates/remains-logic/src/level_two/block_14.rs#L201) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Unit.getName` L1477 | Перенесено | [logic::unit_get_name](../crates/remains-logic/src/native/stage_two/units.rs#L102) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Unit.getTileVisi` L4527 | Сгенерировано | [logic::Unit_getTileVisi](../crates/remains-logic/src/level_two/block_14.rs#L1659) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Unit.getTileVisi` L4527 | Перенесено | [logic::unit_get_tile_visi](../crates/remains-logic/src/native/stage_two/units.rs#L985) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Unit.initIcos` L870 | Сгенерировано | [logic::Unit_initIcos](../crates/remains-logic/src/level_two/block_14.rs#L5) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Unit.initIcos` L870 | Перенесено | [logic::unit_init_icos](../crates/remains-logic/src/native/stage_two/units.rs#L4) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Unit.look` L4560 | Сгенерировано | [logic::Unit_look](../crates/remains-logic/src/level_two/block_14.rs#L1688) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Unit.look` L4560 | Перенесено | [logic::unit_look](../crates/remains-logic/src/native/stage_two/units.rs#L1005) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Unit.save` L950 | Сгенерировано | [logic::Unit_save](../crates/remains-logic/src/level_two/block_14.rs#L173) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Unit.save` L950 | Перенесено | [logic::unit_save](../crates/remains-logic/src/native/stage_two/units.rs#L90) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Unit.setEffParams` L3466 | Сгенерировано | [logic::Unit_setEffParams](../crates/remains-logic/src/level_two/block_14.rs#L1544) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Unit.setEffParams` L3466 | Перенесено | [logic::unit_set_eff_params](../crates/remains-logic/src/native/stage_two/units.rs#L911) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Unit.sndRunPlay` L2944 | Сгенерировано | [logic::Unit_sndRunPlay](../crates/remains-logic/src/level_two/block_14.rs#L1329) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Unit.sndRunPlay` L2944 | Перенесено | [logic::unit_snd_run_play](../crates/remains-logic/src/native/stage_two/units.rs#L773) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Unit.sound` L3043 | Сгенерировано | [logic::Unit_sound](../crates/remains-logic/src/level_two/block_14.rs#L1519) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Unit.sound` L3043 | Перенесено | [logic::unit_sound](../crates/remains-logic/src/native/stage_two/units.rs#L893) | Rust implementation with shared game objects. |
| 2 | `fe.unit.Unit.visDetails` L2979 | Сгенерировано | [logic::Unit_visDetails](../crates/remains-logic/src/level_two/block_14.rs#L1375) | Native control flow with dynamic properties. |
| 2 | `fe.unit.Unit.visDetails` L2979 | Перенесено | [logic::unit_vis_details](../crates/remains-logic/src/native/stage_two/units.rs#L810) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitAlicorn.setLevel` L245 | Сгенерировано | [logic::UnitAlicorn_setLevel](../crates/remains-logic/src/level_two/block_18.rs#L5) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitAlicorn.setLevel` L245 | Перенесено | [logic::unit_alicorn_set_level](../crates/remains-logic/src/native/stage_two/enemies.rs#L4) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitAlicorn.throwTele` L1208 | Сгенерировано | [logic::UnitAlicorn_throwTele](../crates/remains-logic/src/level_two/block_18.rs#L50) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitAlicorn.throwTele` L1208 | Перенесено | [logic::unit_alicorn_throw_tele](../crates/remains-logic/src/native/stage_two/enemies.rs#L41) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitAnt.animate` L127 | Сгенерировано | [logic::UnitAnt_animate](../crates/remains-logic/src/level_two/block_18.rs#L203) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitAnt.animate` L127 | Перенесено | [logic::unit_ant_animate](../crates/remains-logic/src/native/stage_two/enemies.rs#L121) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitAnt.checkStairs` L665 | Сгенерировано | [logic::UnitAnt_checkStairs](../crates/remains-logic/src/level_two/block_18.rs#L357) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitAnt.checkStairs` L665 | Перенесено | [logic::unit_ant_check_stairs](../crates/remains-logic/src/native/stage_two/enemies.rs#L234) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitBloat.incStat` L188 | Сгенерировано | [logic::UnitBloat_incStat](../crates/remains-logic/src/level_two/block_18.rs#L600) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitBloat.incStat` L188 | Перенесено | [logic::unit_bloat_inc_stat](../crates/remains-logic/src/native/stage_two/enemies.rs#L409) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitBloat.otbros` L145 | Сгенерировано | [logic::UnitBloat_otbros](../crates/remains-logic/src/level_two/block_18.rs#L567) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitBloat.otbros` L145 | Перенесено | [logic::unit_bloat_otbros](../crates/remains-logic/src/native/stage_two/enemies.rs#L397) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitBossAlicorn.setLevel` L141 | Сгенерировано | [logic::UnitBossAlicorn_setLevel](../crates/remains-logic/src/level_two/block_17.rs#L5) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitBossAlicorn.setLevel` L141 | Перенесено | [logic::unit_boss_alicorn_set_level](../crates/remains-logic/src/native/stage_two/bosses.rs#L4) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitBossAlicorn.throwTele` L659 | Сгенерировано | [logic::UnitBossAlicorn_throwTele](../crates/remains-logic/src/level_two/block_17.rs#L94) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitBossAlicorn.throwTele` L659 | Перенесено | [logic::unit_boss_alicorn_throw_tele](../crates/remains-logic/src/native/stage_two/bosses.rs#L9) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitBossDron.setLevel` L76 | Сгенерировано | [logic::UnitBossDron_setLevel](../crates/remains-logic/src/level_two/block_17.rs#L265) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitBossDron.setLevel` L76 | Перенесено | [logic::unit_boss_dron_set_level](../crates/remains-logic/src/native/stage_two/bosses.rs#L98) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitBossEncl.animate` L134 | Сгенерировано | [logic::UnitBossEncl_animate](../crates/remains-logic/src/level_two/block_17.rs#L459) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitBossEncl.animate` L134 | Перенесено | [logic::unit_boss_encl_animate](../crates/remains-logic/src/native/stage_two/bosses.rs#L108) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitBossEncl.setLevel` L113 | Сгенерировано | [logic::UnitBossEncl_setLevel](../crates/remains-logic/src/level_two/block_17.rs#L386) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitBossEncl.setLevel` L113 | Перенесено | [logic::unit_boss_encl_set_level](../crates/remains-logic/src/native/stage_two/bosses.rs#L103) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitBossNecr.resetProtect` L721 | Сгенерировано | [logic::UnitBossNecr_resetProtect](../crates/remains-logic/src/level_two/block_17.rs#L653) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitBossNecr.resetProtect` L721 | Перенесено | [logic::unit_boss_necr_reset_protect](../crates/remains-logic/src/native/stage_two/bosses.rs#L208) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitBossNecr.setLevel` L97 | Сгенерировано | [logic::UnitBossNecr_setLevel](../crates/remains-logic/src/level_two/block_17.rs#L571) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitBossNecr.setLevel` L97 | Перенесено | [logic::unit_boss_necr_set_level](../crates/remains-logic/src/native/stage_two/bosses.rs#L203) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitBossRaider.setLevel` L112 | Сгенерировано | [logic::UnitBossRaider_setLevel](../crates/remains-logic/src/level_two/block_17.rs#L674) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitBossRaider.setLevel` L112 | Перенесено | [logic::unit_boss_raider_set_level](../crates/remains-logic/src/native/stage_two/bosses.rs#L229) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitBossUltra.setLevel` L113 | Сгенерировано | [logic::UnitBossUltra_setLevel](../crates/remains-logic/src/level_two/block_17.rs#L747) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitBossUltra.setLevel` L113 | Перенесено | [logic::unit_boss_ultra_set_level](../crates/remains-logic/src/native/stage_two/bosses.rs#L234) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitEncl.setLevel` L68 | Сгенерировано | [logic::UnitEncl_setLevel](../crates/remains-logic/src/level_two/block_18.rs#L623) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitEncl.setLevel` L68 | Перенесено | [logic::unit_encl_set_level](../crates/remains-logic/src/native/stage_two/enemies.rs#L421) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitGutsy.animate` L74 | Сгенерировано | [logic::UnitGutsy_animate](../crates/remains-logic/src/level_two/block_18.rs#L684) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitGutsy.animate` L74 | Перенесено | [logic::unit_gutsy_animate](../crates/remains-logic/src/native/stage_two/enemies.rs#L465) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitGutsy.setLevel` L53 | Сгенерировано | [logic::UnitGutsy_setLevel](../crates/remains-logic/src/level_two/block_18.rs#L644) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitGutsy.setLevel` L53 | Перенесено | [logic::unit_gutsy_set_level](../crates/remains-logic/src/native/stage_two/enemies.rs#L438) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitHellhound.checkJump` L65 | Сгенерировано | [logic::UnitHellhound_checkJump](../crates/remains-logic/src/level_two/block_18.rs#L758) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitHellhound.checkJump` L65 | Перенесено | [logic::unit_hellhound_check_jump](../crates/remains-logic/src/native/stage_two/enemies.rs#L533) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitHellhound.checkStairs` L549 | Сгенерировано | [logic::UnitHellhound_checkStairs](../crates/remains-logic/src/level_two/block_18.rs#L840) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitHellhound.checkStairs` L549 | Перенесено | [logic::unit_hellhound_check_stairs](../crates/remains-logic/src/native/stage_two/enemies.rs#L604) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitMerc.animate` L159 | Сгенерировано | [logic::UnitMerc_animate](../crates/remains-logic/src/level_two/block_18.rs#L1050) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitMerc.animate` L159 | Перенесено | [logic::unit_merc_animate](../crates/remains-logic/src/native/stage_two/enemies.rs#L767) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitMonstrik.animate` L99 | Сгенерировано | [logic::UnitMonstrik_animate](../crates/remains-logic/src/level_two/block_18.rs#L1290) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitMonstrik.animate` L99 | Перенесено | [logic::unit_monstrik_animate](../crates/remains-logic/src/native/stage_two/enemies.rs#L947) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitNecros.animate` L64 | Сгенерировано | [logic::UnitNecros_animate](../crates/remains-logic/src/level_two/block_18.rs#L1429) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitNecros.animate` L64 | Перенесено | [logic::unit_necros_animate](../crates/remains-logic/src/native/stage_two/enemies.rs#L1050) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitPet.animate` L243 | Сгенерировано | [logic::UnitPet_animate](../crates/remains-logic/src/level_two/block_19.rs#L5) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitPet.animate` L243 | Перенесено | [logic::unit_pet_animate](../crates/remains-logic/src/native/stage_two/pets.rs#L4) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitPet.getFlyPoint` L303 | Сгенерировано | [logic::UnitPet_getFlyPoint](../crates/remains-logic/src/level_two/block_19.rs#L136) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitPet.getFlyPoint` L303 | Перенесено | [logic::unit_pet_get_fly_point](../crates/remains-logic/src/native/stage_two/pets.rs#L118) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitPet.goto` L413 | Сгенерировано | [logic::UnitPet_goto](../crates/remains-logic/src/level_two/block_19.rs#L433) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitPet.goto` L413 | Перенесено | [logic::unit_pet_goto](../crates/remains-logic/src/native/stage_two/pets.rs#L327) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitPhoenix.animate` L60 | Сгенерировано | [logic::UnitPhoenix_animate](../crates/remains-logic/src/level_two/block_19.rs#L496) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitPhoenix.animate` L60 | Перенесено | [logic::unit_phoenix_animate](../crates/remains-logic/src/native/stage_two/pets.rs#L368) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitPlayer.checkPort` L1691 | Сгенерировано | [logic::UnitPlayer_checkPort](../crates/remains-logic/src/level_two/block_15.rs#L708) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitPlayer.checkPort` L1691 | Перенесено | [logic::unit_player_check_port](../crates/remains-logic/src/native/stage_two/player.rs#L487) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitPlayer.forces` L710 | Сгенерировано | [logic::UnitPlayer_forces](../crates/remains-logic/src/level_two/block_15.rs#L5) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitPlayer.forces` L710 | Перенесено | [logic::unit_player_forces](../crates/remains-logic/src/native/stage_two/player.rs#L4) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitPlayer.forces` L710 | Частично | [sim::forces](../crates/remains-sim/src/lib.rs#L356) | Gravity, flight drag and water. Perks pending. |
| 2 | `fe.unit.UnitPlayer.lineCel` L2968 | Сгенерировано | [logic::UnitPlayer_lineCel](../crates/remains-logic/src/level_two/block_15.rs#L821) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitPlayer.lineCel` L2968 | Перенесено | [logic::unit_player_line_cel](../crates/remains-logic/src/native/stage_two/player.rs#L552) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitPlayer.otherVisual` L4780 | Частично | [import::scene](../crates/remains-import/src/player/mod.rs#L203) | Colored layers and PipBuck attachment. Equipment pending. |
| 2 | `fe.unit.UnitPlayer.otherVisual` L4780 | Сгенерировано | [logic::UnitPlayer_otherVisual](../crates/remains-logic/src/level_two/block_15.rs#L1016) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitPlayer.otherVisual` L4780 | Перенесено | [logic::unit_player_other_visual](../crates/remains-logic/src/native/stage_two/player.rs#L620) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitPlayer.sit` L2069 | Сгенерировано | [logic::UnitPlayer_sit](../crates/remains-logic/src/level_two/block_15.rs#L810) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitPlayer.sit` L2069 | Перенесено | [logic::unit_player_sit](../crates/remains-logic/src/native/stage_two/player.rs#L542) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitPlayer.sit` L2069 | Частично | [sim::control](../crates/remains-sim/src/lib.rs#L431) | Movement, dash and flight. Special abilities and equipment effects pending. |
| 2 | `fe.unit.UnitPlayer.visDetails` L4954 | Сгенерировано | [logic::UnitPlayer_visDetails](../crates/remains-logic/src/level_two/block_15.rs#L1848) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitPlayer.visDetails` L4954 | Перенесено | [logic::unit_player_vis_details](../crates/remains-logic/src/native/stage_two/player.rs#L1292) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitPon.setWeaponPos` L22 | Сгенерировано | [logic::UnitPon_setWeaponPos](../crates/remains-logic/src/level_two/block_15.rs#L1858) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitPon.setWeaponPos` L22 | Перенесено | [logic::unit_pon_set_weapon_pos](../crates/remains-logic/src/native/stage_two/player.rs#L1302) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitPon.setWeaponPos` L22 | Частично | [sim::weapon_anchor](../crates/remains-sim/src/pony.rs#L40) | Body and telekinetic anchors. No equipment rendering. |
| 2 | `fe.unit.UnitPon.sndFall` L208 | Сгенерировано | [logic::UnitPon_sndFall](../crates/remains-logic/src/level_two/block_15.rs#L2261) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitPon.sndFall` L208 | Перенесено | [logic::unit_pon_snd_fall](../crates/remains-logic/src/native/stage_two/player.rs#L1493) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitPon.sndStep` L82 | Сгенерировано | [logic::UnitPon_sndStep](../crates/remains-logic/src/level_two/block_15.rs#L2004) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitPon.sndStep` L82 | Перенесено | [logic::unit_pon_snd_step](../crates/remains-logic/src/native/stage_two/player.rs#L1347) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitPon.sndStep` L82 | Частично | [sim::step](../crates/remains-sim/src/pony.rs#L15) | Deterministic gait cues, before material and random variant selection. |
| 2 | `fe.unit.UnitRaider.checkJump` L604 | Сгенерировано | [logic::UnitRaider_checkJump](../crates/remains-logic/src/level_two/block_18.rs#L1464) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitRaider.checkJump` L604 | Перенесено | [logic::unit_raider_check_jump](../crates/remains-logic/src/native/stage_two/enemies.rs#L1083) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitSentinel.setLevel` L42 | Сгенерировано | [logic::UnitSentinel_setLevel](../crates/remains-logic/src/level_two/block_18.rs#L1546) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitSentinel.setLevel` L42 | Перенесено | [logic::unit_sentinel_set_level](../crates/remains-logic/src/native/stage_two/enemies.rs#L1154) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitSlime.setCel` L131 | Сгенерировано | [logic::UnitSlime_setCel](../crates/remains-logic/src/level_two/block_18.rs#L1582) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitSlime.setCel` L131 | Перенесено | [logic::unit_slime_set_cel](../crates/remains-logic/src/native/stage_two/enemies.rs#L1181) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitThunderHead.animate` L399 | Сгенерировано | [logic::UnitThunderHead_animate](../crates/remains-logic/src/level_two/block_18.rs#L1655) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitThunderHead.animate` L399 | Перенесено | [logic::unit_thunder_head_animate](../crates/remains-logic/src/native/stage_two/enemies.rs#L1225) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitThunderTurret.run` L47 | Сгенерировано | [logic::UnitThunderTurret_run](../crates/remains-logic/src/level_two/block_18.rs#L1856) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitThunderTurret.run` L47 | Перенесено | [logic::unit_thunder_turret_run](../crates/remains-logic/src/native/stage_two/enemies.rs#L1345) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitTransmitter.locout` L83 | Сгенерировано | [logic::UnitTransmitter_locout](../crates/remains-logic/src/level_two/block_18.rs#L1908) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitTransmitter.locout` L83 | Перенесено | [logic::unit_transmitter_locout](../crates/remains-logic/src/native/stage_two/enemies.rs#L1391) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitZebra.showThis` L123 | Сгенерировано | [logic::UnitZebra_showThis](../crates/remains-logic/src/level_two/block_18.rs#L1915) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitZebra.showThis` L123 | Перенесено | [logic::unit_zebra_show_this](../crates/remains-logic/src/native/stage_two/enemies.rs#L1398) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitZombie.checkJump` L465 | Сгенерировано | [logic::UnitZombie_checkJump](../crates/remains-logic/src/level_two/block_18.rs#L2151) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitZombie.checkJump` L465 | Перенесено | [logic::unit_zombie_check_jump](../crates/remains-logic/src/native/stage_two/enemies.rs#L1513) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitZombie.findSuper` L1042 | Сгенерировано | [logic::UnitZombie_findSuper](../crates/remains-logic/src/level_two/block_18.rs#L2233) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitZombie.findSuper` L1042 | Перенесено | [logic::unit_zombie_find_super](../crates/remains-logic/src/native/stage_two/enemies.rs#L1584) | Rust implementation with shared game objects. |
| 2 | `fe.unit.UnitZombie.setLevel` L168 | Сгенерировано | [logic::UnitZombie_setLevel](../crates/remains-logic/src/level_two/block_18.rs#L2102) | Native control flow with dynamic properties. |
| 2 | `fe.unit.UnitZombie.setLevel` L168 | Перенесено | [logic::unit_zombie_set_level](../crates/remains-logic/src/native/stage_two/enemies.rs#L1476) | Rust implementation with shared game objects. |
| 2 | `fe.unit.VirtualUnit.damage` L30 | Сгенерировано | [logic::VirtualUnit_damage](../crates/remains-logic/src/level_two/block_14.rs#L2208) | Native control flow with dynamic properties. |
| 2 | `fe.unit.VirtualUnit.damage` L30 | Перенесено | [logic::virtual_unit_damage](../crates/remains-logic/src/native/stage_two/units.rs#L1176) | Rust implementation with shared game objects. |
| 2 | `fe.unit.VirtualUnit.udarBullet` L40 | Сгенерировано | [logic::VirtualUnit_udarBullet](../crates/remains-logic/src/level_two/block_14.rs#L2233) | Native control flow with dynamic properties. |
| 2 | `fe.unit.VirtualUnit.udarBullet` L40 | Перенесено | [logic::virtual_unit_udar_bullet](../crates/remains-logic/src/native/stage_two/units.rs#L1188) | Rust implementation with shared game objects. |
| 2 | `fe.weapon.Bullet.sound` L613 | Сгенерировано | [logic::Bullet_sound](../crates/remains-logic/src/level_two/block_16.rs#L5) | Native control flow with dynamic properties. |
| 2 | `fe.weapon.Bullet.sound` L613 | Перенесено | [logic::bullet_sound](../crates/remains-logic/src/native/stage_two/weapons.rs#L4) | Rust implementation with shared game objects. |
| 2 | `fe.weapon.Trasser.run` L116 | Сгенерировано | [logic::Trasser_run](../crates/remains-logic/src/level_two/block_16.rs#L205) | Native control flow with dynamic properties. |
| 2 | `fe.weapon.Trasser.run` L116 | Перенесено | [logic::trasser_run](../crates/remains-logic/src/native/stage_two/weapons.rs#L172) | Rust implementation with shared game objects. |
| 2 | `fe.weapon.WClub.lineCel` L208 | Сгенерировано | [logic::WClub_lineCel](../crates/remains-logic/src/level_two/block_16.rs#L638) | Native control flow with dynamic properties. |
| 2 | `fe.weapon.WClub.lineCel` L208 | Перенесено | [logic::w_club_line_cel](../crates/remains-logic/src/native/stage_two/weapons.rs#L432) | Rust implementation with shared game objects. |
| 2 | `fe.weapon.WClub.shoot` L574 | Сгенерировано | [logic::WClub_shoot](../crates/remains-logic/src/level_two/block_16.rs#L814) | Native control flow with dynamic properties. |
| 2 | `fe.weapon.WClub.shoot` L574 | Перенесено | [logic::w_club_shoot](../crates/remains-logic/src/native/stage_two/weapons.rs#L512) | Rust implementation with shared game objects. |
| 2 | `fe.weapon.WPaint.actions` L61 | Сгенерировано | [logic::WPaint_actions](../crates/remains-logic/src/level_two/block_16.rs#L1313) | Native control flow with dynamic properties. |
| 2 | `fe.weapon.WPaint.actions` L61 | Перенесено | [logic::w_paint_actions](../crates/remains-logic/src/native/stage_two/weapons.rs#L810) | Rust implementation with shared game objects. |
| 2 | `fe.weapon.WPaint.attack` L91 | Сгенерировано | [logic::WPaint_attack](../crates/remains-logic/src/level_two/block_16.rs#L1491) | Native control flow with dynamic properties. |
| 2 | `fe.weapon.WPaint.attack` L91 | Перенесено | [logic::w_paint_attack](../crates/remains-logic/src/native/stage_two/weapons.rs#L927) | Rust implementation with shared game objects. |
| 2 | `fe.weapon.WPaint.lineCel` L37 | Сгенерировано | [logic::WPaint_lineCel](../crates/remains-logic/src/level_two/block_16.rs#L1137) | Native control flow with dynamic properties. |
| 2 | `fe.weapon.WPaint.lineCel` L37 | Перенесено | [logic::w_paint_line_cel](../crates/remains-logic/src/native/stage_two/weapons.rs#L730) | Rust implementation with shared game objects. |
| 2 | `fe.weapon.WThrow.animate` L282 | Сгенерировано | [logic::WThrow_animate](../crates/remains-logic/src/level_two/block_16.rs#L1510) | Native control flow with dynamic properties. |
| 2 | `fe.weapon.WThrow.animate` L282 | Перенесено | [logic::w_throw_animate](../crates/remains-logic/src/native/stage_two/weapons.rs#L943) | Rust implementation with shared game objects. |
| 2 | `fe.weapon.Weapon.addVisual` L927 | Сгенерировано | [logic::Weapon_addVisual](../crates/remains-logic/src/level_two/block_16.rs#L1552) | Native control flow with dynamic properties. |
| 2 | `fe.weapon.Weapon.addVisual` L927 | Перенесено | [logic::weapon_add_visual](../crates/remains-logic/src/native/stage_two/weapons.rs#L963) | Rust implementation with shared game objects. |
| 2 | `fe.weapon.Weapon.setNull` L952 | Сгенерировано | [logic::Weapon_setNull](../crates/remains-logic/src/level_two/block_16.rs#L1592) | Native control flow with dynamic properties. |
| 2 | `fe.weapon.Weapon.setNull` L952 | Перенесено | [logic::weapon_set_null](../crates/remains-logic/src/native/stage_two/weapons.rs#L991) | Rust implementation with shared game objects. |
| 3 | `fe.MainMenu.funNewGame` L184 | Сгенерировано | [logic::MainMenu_funNewGame](../crates/remains-logic/src/level_three/block_01.rs#L5) | Native control flow with dynamic properties. |
| 3 | `fe.MainMenu.funNewGame` L184 | Перенесено | [logic::main_menu_fun_new_game](../crates/remains-logic/src/native/stage_three/resources.rs#L4) | Rust implementation with shared game objects. |
| 3 | `fe.Obj.err` L239 | Сгенерировано | [logic::Obj_err](../crates/remains-logic/src/level_three/block_01.rs#L15) | Native control flow with dynamic properties. |
| 3 | `fe.Obj.err` L239 | Перенесено | [logic::obj_err](../crates/remains-logic/src/native/stage_three/resources.rs#L12) | Rust implementation with shared game objects. |
| 3 | `fe.Pt.err` L56 | Сгенерировано | [logic::Pt_err](../crates/remains-logic/src/level_three/block_01.rs#L27) | Native control flow with dynamic properties. |
| 3 | `fe.Pt.err` L56 | Перенесено | [logic::pt_err](../crates/remains-logic/src/native/stage_three/resources.rs#L23) | Rust implementation with shared game objects. |
| 3 | `fe.Res.txt` L55 | Сгенерировано | [logic::Res_txt](../crates/remains-logic/src/level_three/block_01.rs#L36) | Native control flow with dynamic properties. |
| 3 | `fe.Res.txt` L55 | Перенесено | [logic::res_txt](../crates/remains-logic/src/native/stage_three/resources.rs#L31) | Rust implementation with shared game objects. |
| 3 | `fe.Snd.load` L422 | Сгенерировано | [logic::Snd_load](../crates/remains-logic/src/level_three/block_01.rs#L392) | Native control flow with dynamic properties. |
| 3 | `fe.Snd.load` L422 | Перенесено | [logic::snd_load](../crates/remains-logic/src/native/stage_three/resources.rs#L263) | Rust implementation with shared game objects. |
| 3 | `fe.graph.Emitter.init` L129 | Сгенерировано | [logic::Emitter_init](../crates/remains-logic/src/level_three/block_02.rs#L5) | Native control flow with dynamic properties. |
| 3 | `fe.graph.Emitter.init` L129 | Перенесено | [logic::emitter_init](../crates/remains-logic/src/native/stage_three/graphics.rs#L4) | Rust implementation with shared game objects. |
| 3 | `fe.graph.Grafon.Grafon` L155 | Сгенерировано | [logic::Grafon_Grafon](../crates/remains-logic/src/level_three/block_02.rs#L33) | Native control flow with dynamic properties. |
| 3 | `fe.graph.Grafon.Grafon` L155 | Перенесено | [logic::grafon_grafon](../crates/remains-logic/src/native/stage_three/graphics.rs#L21) | Rust implementation with shared game objects. |
| 3 | `fe.graph.Grafon.checkLoaded` L235 | Сгенерировано | [logic::Grafon_checkLoaded](../crates/remains-logic/src/level_three/block_02.rs#L419) | Native control flow with dynamic properties. |
| 3 | `fe.graph.Grafon.checkLoaded` L235 | Перенесено | [logic::grafon_check_loaded](../crates/remains-logic/src/native/stage_three/graphics.rs#L379) | Rust implementation with shared game objects. |
| 3 | `fe.graph.Part.initBlit` L80 | Сгенерировано | [logic::Part_initBlit](../crates/remains-logic/src/level_three/block_02.rs#L486) | Native control flow with dynamic properties. |
| 3 | `fe.graph.Part.initBlit` L80 | Перенесено | [logic::part_init_blit](../crates/remains-logic/src/native/stage_three/graphics.rs#L438) | Rust implementation with shared game objects. |
| 3 | `fe.graph.Part.setNull` L66 | Сгенерировано | [logic::Part_setNull](../crates/remains-logic/src/level_three/block_02.rs#L466) | Native control flow with dynamic properties. |
| 3 | `fe.graph.Part.setNull` L66 | Перенесено | [logic::part_set_null](../crates/remains-logic/src/native/stage_three/graphics.rs#L420) | Rust implementation with shared game objects. |
| 3 | `fe.inter.Appear.setColor` L388 | Сгенерировано | [logic::Appear_setColor](../crates/remains-logic/src/level_three/block_02.rs#L612) | Native control flow with dynamic properties. |
| 3 | `fe.inter.Appear.setColor` L388 | Перенесено | [logic::appear_set_color](../crates/remains-logic/src/native/stage_three/graphics.rs#L542) | Rust implementation with shared game objects. |
| 3 | `fe.inter.Appear.setTransforms` L229 | Частично | [import::palette](../crates/remains-import/src/player/mod.rs#L102) | Default RGB multipliers without the appearance editor. |
| 3 | `fe.inter.Appear.setTransforms` L229 | Сгенерировано | [logic::Appear_setTransforms](../crates/remains-logic/src/level_three/block_02.rs#L588) | Native control flow with dynamic properties. |
| 3 | `fe.inter.Appear.setTransforms` L229 | Перенесено | [logic::appear_set_transforms](../crates/remains-logic/src/native/stage_three/graphics.rs#L522) | Rust implementation with shared game objects. |
| 3 | `fe.inter.GUI.messText` L1659 | Сгенерировано | [logic::GUI_messText](../crates/remains-logic/src/level_three/block_03.rs#L89) | Native control flow with dynamic properties. |
| 3 | `fe.inter.GUI.messText` L1659 | Перенесено | [logic::gui_mess_text](../crates/remains-logic/src/native/stage_three/hud.rs#L62) | Rust implementation with shared game objects. |
| 3 | `fe.inter.GUI.showPortCel` L1533 | Сгенерировано | [logic::GUI_showPortCel](../crates/remains-logic/src/level_three/block_03.rs#L5) | Native control flow with dynamic properties. |
| 3 | `fe.inter.GUI.showPortCel` L1533 | Перенесено | [logic::gui_show_port_cel](../crates/remains-logic/src/native/stage_three/hud.rs#L4) | Rust implementation with shared game objects. |
| 3 | `fe.inter.PipBuck.setRPanel` L500 | Сгенерировано | [logic::PipBuck_setRPanel](../crates/remains-logic/src/level_three/block_03.rs#L188) | Native control flow with dynamic properties. |
| 3 | `fe.inter.PipBuck.setRPanel` L500 | Перенесено | [logic::pip_buck_set_r_panel](../crates/remains-logic/src/native/stage_three/hud.rs#L129) | Rust implementation with shared game objects. |
| 3 | `fe.inter.PipPage.setStatus` L912 | Сгенерировано | [logic::PipPage_setStatus](../crates/remains-logic/src/level_three/block_03.rs#L400) | Native control flow with dynamic properties. |
| 3 | `fe.inter.PipPage.setStatus` L912 | Перенесено | [logic::pip_page_set_status](../crates/remains-logic/src/native/stage_three/hud.rs#L324) | Rust implementation with shared game objects. |
| 3 | `fe.inter.PipPage.statScroll` L1639 | Сгенерировано | [logic::PipPage_statScroll](../crates/remains-logic/src/level_three/block_03.rs#L491) | Native control flow with dynamic properties. |
| 3 | `fe.inter.PipPage.statScroll` L1639 | Перенесено | [logic::pip_page_stat_scroll](../crates/remains-logic/src/native/stage_three/hud.rs#L407) | Rust implementation with shared game objects. |
| 3 | `fe.inter.PipPageOpt.optScroll` L524 | Сгенерировано | [logic::PipPageOpt_optScroll](../crates/remains-logic/src/level_three/block_03.rs#L593) | Native control flow with dynamic properties. |
| 3 | `fe.inter.PipPageOpt.optScroll` L524 | Перенесено | [logic::pip_page_opt_opt_scroll](../crates/remains-logic/src/native/stage_three/hud.rs#L494) | Rust implementation with shared game objects. |
| 3 | `fe.inter.PipPageOpt.unshowSetKey` L463 | Сгенерировано | [logic::PipPageOpt_unshowSetKey](../crates/remains-logic/src/level_three/block_03.rs#L503) | Native control flow with dynamic properties. |
| 3 | `fe.inter.PipPageOpt.unshowSetKey` L463 | Перенесено | [logic::pip_page_opt_unshow_set_key](../crates/remains-logic/src/native/stage_three/hud.rs#L418) | Rust implementation with shared game objects. |
| 3 | `fe.inter.SatsCel.remove` L45 | Сгенерировано | [logic::SatsCel_remove](../crates/remains-logic/src/level_three/block_03.rs#L672) | Native control flow with dynamic properties. |
| 3 | `fe.inter.SatsCel.remove` L45 | Перенесено | [logic::sats_cel_remove](../crates/remains-logic/src/native/stage_three/hud.rs#L566) | Rust implementation with shared game objects. |
| 3 | `fe.loc.Box.setDoor` L679 | Сгенерировано | [logic::Box_setDoor](../crates/remains-logic/src/level_three/block_04.rs#L5) | Native control flow with dynamic properties. |
| 3 | `fe.loc.Box.setDoor` L679 | Перенесено | [logic::box_set_door](../crates/remains-logic/src/native/stage_three/world.rs#L4) | Rust implementation with shared game objects. |
| 3 | `fe.loc.CheckPoint.remVisual` L158 | Сгенерировано | [logic::CheckPoint_remVisual](../crates/remains-logic/src/level_three/block_04.rs#L59) | Native control flow with dynamic properties. |
| 3 | `fe.loc.CheckPoint.remVisual` L158 | Перенесено | [logic::check_point_rem_visual](../crates/remains-logic/src/native/stage_three/world.rs#L53) | Rust implementation with shared game objects. |
| 3 | `fe.loc.Game.getScript` L739 | Сгенерировано | [logic::Game_getScript](../crates/remains-logic/src/level_three/block_04.rs#L65) | Native control flow with dynamic properties. |
| 3 | `fe.loc.Game.getScript` L739 | Перенесено | [logic::game_get_script](../crates/remains-logic/src/native/stage_three/world.rs#L59) | Rust implementation with shared game objects. |
| 3 | `fe.loc.Land.artStep` L1505 | Сгенерировано | [logic::Land_artStep](../crates/remains-logic/src/level_three/block_04.rs#L123) | Native control flow with dynamic properties. |
| 3 | `fe.loc.Land.artStep` L1505 | Перенесено | [logic::land_art_step](../crates/remains-logic/src/native/stage_three/world.rs#L92) | Rust implementation with shared game objects. |
| 3 | `fe.loc.Location.buildLoc` L349 | Частично | [import::visit_rooms](../crates/remains-import/src/lib.rs#L132) | Room coordinates, tiles, backdrops, water and decoration placement. |
| 3 | `fe.loc.Location.buildLoc` L349 | Сгенерировано | [logic::Location_buildLoc](../crates/remains-logic/src/level_three/block_04.rs#L166) | Native control flow with dynamic properties. |
| 3 | `fe.loc.Location.buildLoc` L349 | Перенесено | [logic::location_build_loc](../crates/remains-logic/src/native/stage_three/world.rs#L121) | Rust implementation with shared game objects. |
| 3 | `fe.loc.Location.createHealBonus` L3038 | Сгенерировано | [logic::Location_createHealBonus](../crates/remains-logic/src/level_three/block_04.rs#L1704) | Native control flow with dynamic properties. |
| 3 | `fe.loc.Location.createHealBonus` L3038 | Перенесено | [logic::location_create_heal_bonus](../crates/remains-logic/src/native/stage_three/world.rs#L1022) | Rust implementation with shared game objects. |
| 3 | `fe.loc.Location.lightAll` L3093 | Сгенерировано | [logic::Location_lightAll](../crates/remains-logic/src/level_three/block_04.rs#L1753) | Native control flow with dynamic properties. |
| 3 | `fe.loc.Location.lightAll` L3093 | Перенесено | [logic::location_light_all](../crates/remains-logic/src/native/stage_three/world.rs#L1060) | Rust implementation with shared game objects. |
| 3 | `fe.loc.Location.lightAll` L3093 | Перенесено | [sim::light_sources](../crates/remains-sim/src/lighting.rs#L207) | Illuminate around each light-emitting room object. |
| 3 | `fe.loc.Location.recalcWater` L2606 | Сгенерировано | [logic::Location_recalcWater](../crates/remains-logic/src/level_three/block_04.rs#L1427) | Native control flow with dynamic properties. |
| 3 | `fe.loc.Location.recalcWater` L2606 | Перенесено | [logic::location_recalc_water](../crates/remains-logic/src/native/stage_three/world.rs#L961) | Rust implementation with shared game objects. |
| 3 | `fe.loc.Trap.die` L175 | Сгенерировано | [logic::Trap_die](../crates/remains-logic/src/level_three/block_04.rs#L1824) | Native control flow with dynamic properties. |
| 3 | `fe.loc.Trap.die` L175 | Перенесено | [logic::trap_die](../crates/remains-logic/src/native/stage_three/world.rs#L1108) | Rust implementation with shared game objects. |
| 3 | `fe.loc.Trap.remVisual` L138 | Сгенерировано | [logic::Trap_remVisual](../crates/remains-logic/src/level_three/block_04.rs#L1804) | Native control flow with dynamic properties. |
| 3 | `fe.loc.Trap.remVisual` L138 | Перенесено | [logic::trap_rem_visual](../crates/remains-logic/src/native/stage_three/world.rs#L1095) | Rust implementation with shared game objects. |
| 3 | `fe.serv.Interact.move` L1818 | Сгенерировано | [logic::Interact_move](../crates/remains-logic/src/level_three/block_05.rs#L5) | Native control flow with dynamic properties. |
| 3 | `fe.serv.Interact.move` L1818 | Перенесено | [logic::interact_move](../crates/remains-logic/src/native/stage_three/interactions.rs#L4) | Rust implementation with shared game objects. |
| 3 | `fe.serv.NPC.init` L110 | Сгенерировано | [logic::NPC_init](../crates/remains-logic/src/level_three/block_05.rs#L298) | Native control flow with dynamic properties. |
| 3 | `fe.serv.NPC.init` L110 | Перенесено | [logic::npc_init](../crates/remains-logic/src/native/stage_three/interactions.rs#L58) | Rust implementation with shared game objects. |
| 3 | `fe.unit.Coord.step` L57 | Сгенерировано | [logic::Coord_step](../crates/remains-logic/src/level_three/block_05.rs#L329) | Native control flow with dynamic properties. |
| 3 | `fe.unit.Coord.step` L57 | Перенесено | [logic::coord_step](../crates/remains-logic/src/native/stage_three/interactions.rs#L80) | Rust implementation with shared game objects. |
| 3 | `fe.unit.Effect.checkT` L222 | Сгенерировано | [logic::Effect_checkT](../crates/remains-logic/src/level_three/block_05.rs#L449) | Native control flow with dynamic properties. |
| 3 | `fe.unit.Effect.checkT` L222 | Перенесено | [logic::effect_check_t](../crates/remains-logic/src/native/stage_three/interactions.rs#L168) | Rust implementation with shared game objects. |
| 3 | `fe.unit.Mine.save` L237 | Сгенерировано | [logic::Mine_save](../crates/remains-logic/src/level_three/block_05.rs#L508) | Native control flow with dynamic properties. |
| 3 | `fe.unit.Mine.save` L237 | Перенесено | [logic::mine_save](../crates/remains-logic/src/native/stage_three/interactions.rs#L213) | Rust implementation with shared game objects. |
| 3 | `fe.unit.Pers.Pers` L501 | Сгенерировано | [logic::Pers_Pers](../crates/remains-logic/src/level_three/block_06.rs#L5) | Native control flow with dynamic properties. |
| 3 | `fe.unit.Pers.Pers` L501 | Перенесено | [logic::pers_pers](../crates/remains-logic/src/native/stage_three/stats.rs#L4) | Rust implementation with shared game objects. |
| 3 | `fe.unit.Pers.setInvParameters` L2285 | Сгенерировано | [logic::Pers_setInvParameters](../crates/remains-logic/src/level_three/block_06.rs#L612) | Native control flow with dynamic properties. |
| 3 | `fe.unit.Pers.setInvParameters` L2285 | Перенесено | [logic::pers_set_inv_parameters](../crates/remains-logic/src/native/stage_three/stats.rs#L503) | Rust implementation with shared game objects. |
| 3 | `fe.unit.Pers.traumaParameters` L1978 | Сгенерировано | [logic::Pers_traumaParameters](../crates/remains-logic/src/level_three/block_06.rs#L537) | Native control flow with dynamic properties. |
| 3 | `fe.unit.Pers.traumaParameters` L1978 | Перенесено | [logic::pers_trauma_parameters](../crates/remains-logic/src/native/stage_three/stats.rs#L428) | Rust implementation with shared game objects. |
| 3 | `fe.unit.Unit.addVisual` L2870 | Сгенерировано | [logic::Unit_addVisual](../crates/remains-logic/src/level_three/block_07.rs#L449) | Native control flow with dynamic properties. |
| 3 | `fe.unit.Unit.addVisual` L2870 | Перенесено | [logic::unit_add_visual](../crates/remains-logic/src/native/stage_three/units.rs#L317) | Rust implementation with shared game objects. |
| 3 | `fe.unit.Unit.exterminate` L4411 | Сгенерировано | [logic::Unit_exterminate](../crates/remains-logic/src/level_three/block_07.rs#L603) | Native control flow with dynamic properties. |
| 3 | `fe.unit.Unit.exterminate` L4411 | Перенесено | [logic::unit_exterminate](../crates/remains-logic/src/native/stage_three/units.rs#L418) | Rust implementation with shared game objects. |
| 3 | `fe.unit.Unit.findGrenades` L4737 | Сгенерировано | [logic::Unit_findGrenades](../crates/remains-logic/src/level_three/block_07.rs#L734) | Native control flow with dynamic properties. |
| 3 | `fe.unit.Unit.findGrenades` L4737 | Перенесено | [logic::unit_find_grenades](../crates/remains-logic/src/native/stage_three/units.rs#L511) | Rust implementation with shared game objects. |
| 3 | `fe.unit.Unit.findLevit` L4764 | Сгенерировано | [logic::Unit_findLevit](../crates/remains-logic/src/level_three/block_07.rs#L874) | Native control flow with dynamic properties. |
| 3 | `fe.unit.Unit.findLevit` L4764 | Перенесено | [logic::unit_find_levit](../crates/remains-logic/src/native/stage_three/units.rs#L605) | Rust implementation with shared game objects. |
| 3 | `fe.unit.Unit.initBlit` L2833 | Сгенерировано | [logic::Unit_initBlit](../crates/remains-logic/src/level_three/block_07.rs#L356) | Native control flow with dynamic properties. |
| 3 | `fe.unit.Unit.initBlit` L2833 | Перенесено | [logic::unit_init_blit](../crates/remains-logic/src/native/stage_three/units.rs#L231) | Rust implementation with shared game objects. |
| 3 | `fe.unit.Unit.initIco` L910 | Сгенерировано | [logic::Unit_initIco](../crates/remains-logic/src/level_three/block_07.rs#L5) | Native control flow with dynamic properties. |
| 3 | `fe.unit.Unit.initIco` L910 | Перенесено | [logic::unit_init_ico](../crates/remains-logic/src/native/stage_three/units.rs#L4) | Rust implementation with shared game objects. |
| 3 | `fe.unit.Unit.remVisual` L2916 | Сгенерировано | [logic::Unit_remVisual](../crates/remains-logic/src/level_three/block_07.rs#L566) | Native control flow with dynamic properties. |
| 3 | `fe.unit.Unit.remVisual` L2916 | Перенесено | [logic::unit_rem_visual](../crates/remains-logic/src/native/stage_three/units.rs#L388) | Rust implementation with shared game objects. |
| 3 | `fe.unit.Unit.setCel` L4703 | Сгенерировано | [logic::Unit_setCel](../crates/remains-logic/src/level_three/block_07.rs#L615) | Native control flow with dynamic properties. |
| 3 | `fe.unit.Unit.setCel` L4703 | Перенесено | [logic::unit_set_cel](../crates/remains-logic/src/native/stage_three/units.rs#L430) | Rust implementation with shared game objects. |
| 3 | `fe.unit.Unit.setHero` L1625 | Сгенерировано | [logic::Unit_setHero](../crates/remains-logic/src/level_three/block_07.rs#L212) | Native control flow with dynamic properties. |
| 3 | `fe.unit.Unit.setHero` L1625 | Перенесено | [logic::unit_set_hero](../crates/remains-logic/src/native/stage_three/units.rs#L117) | Rust implementation with shared game objects. |
| 3 | `fe.unit.Unit.unsit` L2532 | Сгенерировано | [logic::Unit_unsit](../crates/remains-logic/src/level_three/block_07.rs#L347) | Native control flow with dynamic properties. |
| 3 | `fe.unit.Unit.unsit` L2532 | Перенесено | [logic::unit_unsit](../crates/remains-logic/src/native/stage_three/units.rs#L222) | Rust implementation with shared game objects. |
| 3 | `fe.unit.Unit.unsit` L2532 | Частично | [sim::control](../crates/remains-sim/src/lib.rs#L431) | Movement, dash and flight. Special abilities and equipment effects pending. |
| 3 | `fe.unit.UnitAIRobot.save` L98 | Сгенерировано | [logic::UnitAIRobot_save](../crates/remains-logic/src/level_three/block_08.rs#L5) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitAIRobot.save` L98 | Перенесено | [logic::unit_ai_robot_save](../crates/remains-logic/src/native/stage_three/saves.rs#L4) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitAlicorn.findBox` L1143 | Сгенерировано | [logic::UnitAlicorn_findBox](../crates/remains-logic/src/level_three/block_09.rs#L26) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitAlicorn.findBox` L1143 | Перенесено | [logic::unit_alicorn_find_box](../crates/remains-logic/src/native/stage_three/alicorn.rs#L9) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitAlicorn.save` L258 | Сгенерировано | [logic::UnitAlicorn_save](../crates/remains-logic/src/level_three/block_09.rs#L5) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitAlicorn.save` L258 | Перенесено | [logic::unit_alicorn_save](../crates/remains-logic/src/native/stage_three/alicorn.rs#L4) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitAlicorn.visDetails` L1322 | Сгенерировано | [logic::UnitAlicorn_visDetails](../crates/remains-logic/src/level_three/block_09.rs#L124) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitAlicorn.visDetails` L1322 | Перенесено | [logic::unit_alicorn_vis_details](../crates/remains-logic/src/native/stage_three/alicorn.rs#L60) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitBloat.save` L134 | Сгенерировано | [logic::UnitBloat_save](../crates/remains-logic/src/level_three/block_08.rs#L27) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitBloat.save` L134 | Перенесено | [logic::unit_bloat_save](../crates/remains-logic/src/native/stage_three/saves.rs#L9) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitBossAlicorn.findBox` L594 | Сгенерировано | [logic::UnitBossAlicorn_findBox](../crates/remains-logic/src/level_three/block_09.rs#L268) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitBossAlicorn.findBox` L594 | Перенесено | [logic::unit_boss_alicorn_find_box](../crates/remains-logic/src/native/stage_three/alicorn.rs#L170) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitBossAlicorn.setWeaponPos` L174 | Сгенерировано | [logic::UnitBossAlicorn_setWeaponPos](../crates/remains-logic/src/level_three/block_09.rs#L171) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitBossAlicorn.setWeaponPos` L174 | Перенесено | [logic::unit_boss_alicorn_set_weapon_pos](../crates/remains-logic/src/native/stage_three/alicorn.rs#L92) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitBossRaider.save` L100 | Сгенерировано | [logic::UnitBossRaider_save](../crates/remains-logic/src/level_three/block_08.rs#L48) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitBossRaider.save` L100 | Перенесено | [logic::unit_boss_raider_save](../crates/remains-logic/src/native/stage_three/saves.rs#L14) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitBossUltra.save` L181 | Сгенерировано | [logic::UnitBossUltra_save](../crates/remains-logic/src/level_three/block_08.rs#L70) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitBossUltra.save` L181 | Перенесено | [logic::unit_boss_ultra_save](../crates/remains-logic/src/native/stage_three/saves.rs#L19) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitCaptive.save` L86 | Сгенерировано | [logic::UnitCaptive_save](../crates/remains-logic/src/level_three/block_08.rs#L92) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitCaptive.save` L86 | Перенесено | [logic::unit_captive_save](../crates/remains-logic/src/native/stage_three/saves.rs#L24) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitDamager.save` L186 | Сгенерировано | [logic::UnitDamager_save](../crates/remains-logic/src/level_three/block_08.rs#L119) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitDamager.save` L186 | Перенесено | [logic::unit_damager_save](../crates/remains-logic/src/native/stage_three/saves.rs#L29) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitDron.forces` L118 | Сгенерировано | [logic::UnitDron_forces](../crates/remains-logic/src/level_three/block_10.rs#L27) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitDron.forces` L118 | Перенесено | [logic::unit_dron_forces](../crates/remains-logic/src/native/stage_three/movement.rs#L9) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitDron.save` L100 | Сгенерировано | [logic::UnitDron_save](../crates/remains-logic/src/level_three/block_10.rs#L5) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitDron.save` L100 | Перенесено | [logic::unit_dron_save](../crates/remains-logic/src/native/stage_three/movement.rs#L4) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitEncl.animate` L118 | Сгенерировано | [logic::UnitEncl_animate](../crates/remains-logic/src/level_three/block_11.rs#L5) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitEncl.animate` L118 | Перенесено | [logic::unit_encl_animate](../crates/remains-logic/src/native/stage_three/animation.rs#L4) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitEqd.animate` L33 | Сгенерировано | [logic::UnitEqd_animate](../crates/remains-logic/src/level_three/block_11.rs#L216) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitEqd.animate` L33 | Перенесено | [logic::unit_eqd_animate](../crates/remains-logic/src/native/stage_three/animation.rs#L9) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitGutsy.forces` L44 | Сгенерировано | [logic::UnitGutsy_forces](../crates/remains-logic/src/level_three/block_10.rs#L80) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitGutsy.forces` L44 | Перенесено | [logic::unit_gutsy_forces](../crates/remains-logic/src/native/stage_three/movement.rs#L53) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitHellhound.animate` L611 | Сгенерировано | [logic::UnitHellhound_animate](../crates/remains-logic/src/level_three/block_11.rs#L495) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitHellhound.animate` L611 | Перенесено | [logic::unit_hellhound_animate](../crates/remains-logic/src/native/stage_three/animation.rs#L37) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitHellhound.look` L602 | Сгенерировано | [logic::UnitHellhound_look](../crates/remains-logic/src/level_three/block_11.rs#L454) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitHellhound.look` L602 | Перенесено | [logic::unit_hellhound_look](../crates/remains-logic/src/native/stage_three/animation.rs#L14) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitNecros.forces` L37 | Сгенерировано | [logic::UnitNecros_forces](../crates/remains-logic/src/level_three/block_10.rs#L101) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitNecros.forces` L37 | Перенесено | [logic::unit_necros_forces](../crates/remains-logic/src/native/stage_three/movement.rs#L67) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitPet.forces` L137 | Сгенерировано | [logic::UnitPet_forces](../crates/remains-logic/src/level_three/block_10.rs#L161) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitPet.forces` L137 | Перенесено | [logic::unit_pet_forces](../crates/remains-logic/src/native/stage_three/movement.rs#L72) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitPet.visCelUnit` L370 | Сгенерировано | [logic::UnitPet_visCelUnit](../crates/remains-logic/src/level_three/block_10.rs#L241) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitPet.visCelUnit` L370 | Перенесено | [logic::unit_pet_vis_cel_unit](../crates/remains-logic/src/native/stage_three/movement.rs#L88) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitPet.visDetails` L297 | Сгенерировано | [logic::UnitPet_visDetails](../crates/remains-logic/src/level_three/block_10.rs#L230) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitPet.visDetails` L297 | Перенесено | [logic::unit_pet_vis_details](../crates/remains-logic/src/native/stage_three/movement.rs#L77) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitPlayer.anim` L4061 | Сгенерировано | [logic::UnitPlayer_anim](../crates/remains-logic/src/level_three/block_12.rs#L384) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitPlayer.anim` L4061 | Перенесено | [logic::unit_player_anim](../crates/remains-logic/src/native/stage_three/player.rs#L255) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitPlayer.dropTeleObj` L1905 | Сгенерировано | [logic::UnitPlayer_dropTeleObj](../crates/remains-logic/src/level_three/block_12.rs#L5) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitPlayer.dropTeleObj` L1905 | Перенесено | [logic::unit_player_drop_tele_obj](../crates/remains-logic/src/native/stage_three/player.rs#L4) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitPlayer.lookInvis` L2955 | Сгенерировано | [logic::UnitPlayer_lookInvis](../crates/remains-logic/src/level_three/block_12.rs#L33) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitPlayer.lookInvis` L2955 | Перенесено | [logic::unit_player_look_invis](../crates/remains-logic/src/native/stage_three/player.rs#L32) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitPlayer.setWeaponPos` L3516 | Сгенерировано | [logic::UnitPlayer_setWeaponPos](../crates/remains-logic/src/level_three/block_12.rs#L67) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitPlayer.setWeaponPos` L3516 | Перенесено | [logic::unit_player_set_weapon_pos](../crates/remains-logic/src/native/stage_three/player.rs#L49) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitPlayer.sndFall` L5009 | Сгенерировано | [logic::UnitPlayer_sndFall](../crates/remains-logic/src/level_three/block_12.rs#L451) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitPlayer.sndFall` L5009 | Перенесено | [logic::unit_player_snd_fall](../crates/remains-logic/src/native/stage_three/player.rs#L307) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitPlayer.sndStep` L5000 | Сгенерировано | [logic::UnitPlayer_sndStep](../crates/remains-logic/src/level_three/block_12.rs#L433) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitPlayer.sndStep` L5000 | Перенесено | [logic::unit_player_snd_step](../crates/remains-logic/src/native/stage_three/player.rs#L289) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitPonPon.save` L116 | Сгенерировано | [logic::UnitPonPon_save](../crates/remains-logic/src/level_three/block_08.rs#L140) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitPonPon.save` L116 | Перенесено | [logic::unit_pon_pon_save](../crates/remains-logic/src/native/stage_three/saves.rs#L34) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitProtect.animate` L47 | Сгенерировано | [logic::UnitProtect_animate](../crates/remains-logic/src/level_three/block_11.rs#L663) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitProtect.animate` L47 | Перенесено | [logic::unit_protect_animate](../crates/remains-logic/src/native/stage_three/animation.rs#L42) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitRaider.animate` L399 | Сгенерировано | [logic::UnitRaider_animate](../crates/remains-logic/src/level_three/block_11.rs#L977) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitRaider.animate` L399 | Перенесено | [logic::unit_raider_animate](../crates/remains-logic/src/native/stage_three/animation.rs#L116) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitRaider.save` L374 | Сгенерировано | [logic::UnitRaider_save](../crates/remains-logic/src/level_three/block_11.rs#L854) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitRaider.save` L374 | Перенесено | [logic::unit_raider_save](../crates/remains-logic/src/native/stage_three/animation.rs#L47) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitRaider.setWeaponPos` L386 | Сгенерировано | [logic::UnitRaider_setWeaponPos](../crates/remains-logic/src/level_three/block_11.rs#L876) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitRaider.setWeaponPos` L386 | Перенесено | [logic::unit_raider_set_weapon_pos](../crates/remains-logic/src/native/stage_three/animation.rs#L52) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitRanger.animate` L86 | Сгенерировано | [logic::UnitRanger_animate](../crates/remains-logic/src/level_three/block_11.rs#L1213) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitRanger.animate` L86 | Перенесено | [logic::unit_ranger_animate](../crates/remains-logic/src/native/stage_three/animation.rs#L121) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitSpectre.command` L65 | Сгенерировано | [logic::UnitSpectre_command](../crates/remains-logic/src/level_three/block_10.rs#L314) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitSpectre.command` L65 | Перенесено | [logic::unit_spectre_command](../crates/remains-logic/src/native/stage_three/movement.rs#L108) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitSpectre.forces` L39 | Сгенерировано | [logic::UnitSpectre_forces](../crates/remains-logic/src/level_three/block_10.rs#L265) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitSpectre.forces` L39 | Перенесено | [logic::unit_spectre_forces](../crates/remains-logic/src/native/stage_three/movement.rs#L103) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitSpriteBot.forces` L41 | Сгенерировано | [logic::UnitSpriteBot_forces](../crates/remains-logic/src/level_three/block_10.rs#L331) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitSpriteBot.forces` L41 | Перенесено | [logic::unit_sprite_bot_forces](../crates/remains-logic/src/native/stage_three/movement.rs#L122) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitTrap.save` L82 | Сгенерировано | [logic::UnitTrap_save](../crates/remains-logic/src/level_three/block_08.rs#L161) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitTrap.save` L82 | Перенесено | [logic::unit_trap_save](../crates/remains-logic/src/native/stage_three/saves.rs#L39) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitTrigger.save` L94 | Сгенерировано | [logic::UnitTrigger_save](../crates/remains-logic/src/level_three/block_08.rs#L184) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitTrigger.save` L94 | Перенесено | [logic::unit_trigger_save](../crates/remains-logic/src/native/stage_three/saves.rs#L51) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitTurret.save` L166 | Сгенерировано | [logic::UnitTurret_save](../crates/remains-logic/src/level_three/block_08.rs#L205) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitTurret.save` L166 | Перенесено | [logic::unit_turret_save](../crates/remains-logic/src/native/stage_three/saves.rs#L56) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitVortex.forces` L42 | Сгенерировано | [logic::UnitVortex_forces](../crates/remains-logic/src/level_three/block_10.rs#L352) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitVortex.forces` L42 | Перенесено | [logic::unit_vortex_forces](../crates/remains-logic/src/native/stage_three/movement.rs#L127) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitZombie.save` L181 | Сгенерировано | [logic::UnitZombie_save](../crates/remains-logic/src/level_three/block_08.rs#L228) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitZombie.save` L181 | Перенесено | [logic::unit_zombie_save](../crates/remains-logic/src/native/stage_three/saves.rs#L61) | Rust implementation with shared game objects. |
| 3 | `fe.unit.UnitZombie.vykop` L447 | Сгенерировано | [logic::UnitZombie_vykop](../crates/remains-logic/src/level_three/block_08.rs#L249) | Native control flow with dynamic properties. |
| 3 | `fe.unit.UnitZombie.vykop` L447 | Перенесено | [logic::unit_zombie_vykop](../crates/remains-logic/src/native/stage_three/saves.rs#L66) | Rust implementation with shared game objects. |
| 3 | `fe.weapon.Bullet.err` L271 | Сгенерировано | [logic::Bullet_err](../crates/remains-logic/src/level_three/block_13.rs#L13) | Native control flow with dynamic properties. |
| 3 | `fe.weapon.Bullet.err` L271 | Перенесено | [logic::bullet_err](../crates/remains-logic/src/native/stage_three/weapons.rs#L10) | Rust implementation with shared game objects. |
| 3 | `fe.weapon.Bullet.setNull` L266 | Сгенерировано | [logic::Bullet_setNull](../crates/remains-logic/src/level_three/block_13.rs#L5) | Native control flow with dynamic properties. |
| 3 | `fe.weapon.Bullet.setNull` L266 | Перенесено | [logic::bullet_set_null](../crates/remains-logic/src/native/stage_three/weapons.rs#L4) | Rust implementation with shared game objects. |
| 3 | `fe.weapon.MagSymbol.err` L75 | Сгенерировано | [logic::MagSymbol_err](../crates/remains-logic/src/level_three/block_13.rs#L53) | Native control flow with dynamic properties. |
| 3 | `fe.weapon.MagSymbol.err` L75 | Перенесено | [logic::mag_symbol_err](../crates/remains-logic/src/native/stage_three/weapons.rs#L47) | Rust implementation with shared game objects. |
| 3 | `fe.weapon.MagSymbol.setNull` L58 | Сгенерировано | [logic::MagSymbol_setNull](../crates/remains-logic/src/level_three/block_13.rs#L45) | Native control flow with dynamic properties. |
| 3 | `fe.weapon.MagSymbol.setNull` L58 | Перенесено | [logic::mag_symbol_set_null](../crates/remains-logic/src/native/stage_three/weapons.rs#L41) | Rust implementation with shared game objects. |
| 3 | `fe.weapon.Trasser.trass` L56 | Сгенерировано | [logic::Trasser_trass](../crates/remains-logic/src/level_three/block_13.rs#L62) | Native control flow with dynamic properties. |
| 3 | `fe.weapon.Trasser.trass` L56 | Перенесено | [logic::trasser_trass](../crates/remains-logic/src/native/stage_three/weapons.rs#L55) | Rust implementation with shared game objects. |
| 3 | `fe.weapon.WClub.addVisual` L183 | Сгенерировано | [logic::WClub_addVisual](../crates/remains-logic/src/level_three/block_13.rs#L247) | Native control flow with dynamic properties. |
| 3 | `fe.weapon.WClub.addVisual` L183 | Перенесено | [logic::w_club_add_visual](../crates/remains-logic/src/native/stage_three/weapons.rs#L172) | Rust implementation with shared game objects. |
| 3 | `fe.weapon.WClub.crash` L699 | Сгенерировано | [logic::WClub_crash](../crates/remains-logic/src/level_three/block_13.rs#L366) | Native control flow with dynamic properties. |
| 3 | `fe.weapon.WClub.crash` L699 | Перенесено | [logic::w_club_crash](../crates/remains-logic/src/native/stage_three/weapons.rs#L276) | Rust implementation with shared game objects. |
| 3 | `fe.weapon.WClub.remVisual` L192 | Сгенерировано | [logic::WClub_remVisual](../crates/remains-logic/src/level_three/block_13.rs#L263) | Native control flow with dynamic properties. |
| 3 | `fe.weapon.WClub.remVisual` L192 | Перенесено | [logic::w_club_rem_visual](../crates/remains-logic/src/native/stage_three/weapons.rs#L188) | Rust implementation with shared game objects. |
| 3 | `fe.weapon.WClub.weaponAttack` L666 | Сгенерировано | [logic::WClub_weaponAttack](../crates/remains-logic/src/level_three/block_13.rs#L283) | Native control flow with dynamic properties. |
| 3 | `fe.weapon.WClub.weaponAttack` L666 | Перенесено | [logic::w_club_weapon_attack](../crates/remains-logic/src/native/stage_three/weapons.rs#L201) | Rust implementation with shared game objects. |
| 3 | `fe.weapon.WThrow.setNull` L314 | Сгенерировано | [logic::WThrow_setNull](../crates/remains-logic/src/level_three/block_13.rs#L494) | Native control flow with dynamic properties. |
| 3 | `fe.weapon.WThrow.setNull` L314 | Перенесено | [logic::w_throw_set_null](../crates/remains-logic/src/native/stage_three/weapons.rs#L360) | Rust implementation with shared game objects. |
| 3 | `fe.weapon.Weapon.isLine` L1657 | Сгенерировано | [logic::Weapon_isLine](../crates/remains-logic/src/level_three/block_13.rs#L858) | Native control flow with dynamic properties. |
| 3 | `fe.weapon.Weapon.isLine` L1657 | Перенесено | [logic::weapon_is_line](../crates/remains-logic/src/native/stage_three/weapons.rs#L671) | Rust implementation with shared game objects. |
| 3 | `fe.weapon.Weapon.setAmmo` L1745 | Сгенерировано | [logic::Weapon_setAmmo](../crates/remains-logic/src/level_three/block_13.rs#L883) | Native control flow with dynamic properties. |
| 3 | `fe.weapon.Weapon.setAmmo` L1745 | Перенесено | [logic::weapon_set_ammo](../crates/remains-logic/src/native/stage_three/weapons.rs#L690) | Rust implementation with shared game objects. |
| 3 | `fe.weapon.Weapon.setPers` L963 | Сгенерировано | [logic::Weapon_setPers](../crates/remains-logic/src/level_three/block_13.rs#L502) | Native control flow with dynamic properties. |
| 3 | `fe.weapon.Weapon.setPers` L963 | Перенесено | [logic::weapon_set_pers](../crates/remains-logic/src/native/stage_three/weapons.rs#L366) | Rust implementation with shared game objects. |
| 4 | `fe.MainMenu.infoOpt` L674 | Сгенерировано | [logic::MainMenu_infoOpt](../crates/remains-logic/src/level_four/block_01.rs#L5) | Native control flow with dynamic properties. |
| 4 | `fe.MainMenu.infoOpt` L674 | Перенесено | [logic::main_menu_info_opt](../crates/remains-logic/src/native/stage_four/resources.rs#L4) | Rust implementation with shared game objects. |
| 4 | `fe.Res.guiText` L139 | Сгенерировано | [logic::Res_guiText](../crates/remains-logic/src/level_four/block_01.rs#L47) | Native control flow with dynamic properties. |
| 4 | `fe.Res.guiText` L139 | Перенесено | [logic::res_gui_text](../crates/remains-logic/src/native/stage_four/resources.rs#L32) | Rust implementation with shared game objects. |
| 4 | `fe.Res.pipText` L144 | Сгенерировано | [logic::Res_pipText](../crates/remains-logic/src/level_four/block_01.rs#L58) | Native control flow with dynamic properties. |
| 4 | `fe.Res.pipText` L144 | Перенесено | [logic::res_pip_text](../crates/remains-logic/src/native/stage_four/resources.rs#L41) | Rust implementation with shared game objects. |
| 4 | `fe.graph.Emitter.cast` L154 | Сгенерировано | [logic::Emitter_cast](../crates/remains-logic/src/level_four/block_02.rs#L5) | Native control flow with dynamic properties. |
| 4 | `fe.graph.Emitter.cast` L154 | Перенесено | [logic::emitter_cast](../crates/remains-logic/src/native/stage_four/particles.rs#L4) | Rust implementation with shared game objects. |
| 4 | `fe.graph.GrLoader.funLoaded` L41 | Сгенерировано | [logic::GrLoader_funLoaded](../crates/remains-logic/src/level_four/block_02.rs#L939) | Native control flow with dynamic properties. |
| 4 | `fe.graph.GrLoader.funLoaded` L41 | Перенесено | [logic::gr_loader_fun_loaded](../crates/remains-logic/src/native/stage_four/particles.rs#L557) | Rust implementation with shared game objects. |
| 4 | `fe.graph.Part.step` L141 | Сгенерировано | [logic::Part_step](../crates/remains-logic/src/level_four/block_02.rs#L986) | Native control flow with dynamic properties. |
| 4 | `fe.graph.Part.step` L141 | Перенесено | [logic::part_step](../crates/remains-logic/src/native/stage_four/particles.rs#L596) | Rust implementation with shared game objects. |
| 4 | `fe.inter.Appear.chColor` L312 | Сгенерировано | [logic::Appear_chColor](../crates/remains-logic/src/level_four/block_03.rs#L58) | Native control flow with dynamic properties. |
| 4 | `fe.inter.Appear.chColor` L312 | Перенесено | [logic::appear_ch_color](../crates/remains-logic/src/native/stage_four/appearance.rs#L41) | Rust implementation with shared game objects. |
| 4 | `fe.inter.Appear.changeHandler` L321 | Сгенерировано | [logic::Appear_changeHandler](../crates/remains-logic/src/level_four/block_03.rs#L89) | Native control flow with dynamic properties. |
| 4 | `fe.inter.Appear.changeHandler` L321 | Перенесено | [logic::appear_change_handler](../crates/remains-logic/src/native/stage_four/appearance.rs#L70) | Rust implementation with shared game objects. |
| 4 | `fe.inter.Appear.load` L264 | Сгенерировано | [logic::Appear_load](../crates/remains-logic/src/level_four/block_03.rs#L5) | Native control flow with dynamic properties. |
| 4 | `fe.inter.Appear.load` L264 | Перенесено | [logic::appear_load](../crates/remains-logic/src/native/stage_four/appearance.rs#L4) | Rust implementation with shared game objects. |
| 4 | `fe.inter.Appear.openHandler` L330 | Сгенерировано | [logic::Appear_openHandler](../crates/remains-logic/src/level_four/block_03.rs#L130) | Native control flow with dynamic properties. |
| 4 | `fe.inter.Appear.openHandler` L330 | Перенесено | [logic::appear_open_handler](../crates/remains-logic/src/native/stage_four/appearance.rs#L75) | Rust implementation with shared game objects. |
| 4 | `fe.inter.Ctr.Ctr` L235 | Сгенерировано | [logic::Ctr_Ctr](../crates/remains-logic/src/level_four/block_03.rs#L166) | Native control flow with dynamic properties. |
| 4 | `fe.inter.Ctr.Ctr` L235 | Перенесено | [logic::ctr_ctr](../crates/remains-logic/src/native/stage_four/appearance.rs#L80) | Rust implementation with shared game objects. |
| 4 | `fe.inter.GUI.infoEffText` L1582 | Сгенерировано | [logic::GUI_infoEffText](../crates/remains-logic/src/level_four/block_04.rs#L252) | Native control flow with dynamic properties. |
| 4 | `fe.inter.GUI.infoEffText` L1582 | Перенесено | [logic::gui_info_eff_text](../crates/remains-logic/src/native/stage_four/hud.rs#L204) | Rust implementation with shared game objects. |
| 4 | `fe.inter.GUI.infoText` L1556 | Сгенерировано | [logic::GUI_infoText](../crates/remains-logic/src/level_four/block_04.rs#L160) | Native control flow with dynamic properties. |
| 4 | `fe.inter.GUI.infoText` L1556 | Перенесено | [logic::gui_info_text](../crates/remains-logic/src/native/stage_four/hud.rs#L130) | Rust implementation with shared game objects. |
| 4 | `fe.inter.GUI.setItems` L903 | Сгенерировано | [logic::GUI_setItems](../crates/remains-logic/src/level_four/block_04.rs#L5) | Native control flow with dynamic properties. |
| 4 | `fe.inter.GUI.setItems` L903 | Перенесено | [logic::gui_set_items](../crates/remains-logic/src/native/stage_four/hud.rs#L4) | Rust implementation with shared game objects. |
| 4 | `fe.inter.GUI.setTopText` L1126 | Сгенерировано | [logic::GUI_setTopText](../crates/remains-logic/src/level_four/block_04.rs#L106) | Native control flow with dynamic properties. |
| 4 | `fe.inter.GUI.setTopText` L1126 | Перенесено | [logic::gui_set_top_text](../crates/remains-logic/src/native/stage_four/hud.rs#L91) | Rust implementation with shared game objects. |
| 4 | `fe.inter.PipBuck.setPage` L403 | Сгенерировано | [logic::PipBuck_setPage](../crates/remains-logic/src/level_four/block_04.rs#L301) | Native control flow with dynamic properties. |
| 4 | `fe.inter.PipBuck.setPage` L403 | Перенесено | [logic::pip_buck_set_page](../crates/remains-logic/src/native/stage_four/hud.rs#L237) | Rust implementation with shared game objects. |
| 4 | `fe.inter.PipPage.page2Click` L878 | Сгенерировано | [logic::PipPage_page2Click](../crates/remains-logic/src/level_four/block_04.rs#L376) | Native control flow with dynamic properties. |
| 4 | `fe.inter.PipPage.page2Click` L878 | Перенесено | [logic::pip_page_page2_click](../crates/remains-logic/src/native/stage_four/hud.rs#L305) | Rust implementation with shared game objects. |
| 4 | `fe.inter.PipPage.selCatEvent` L1588 | Сгенерировано | [logic::PipPage_selCatEvent](../crates/remains-logic/src/level_four/block_04.rs#L456) | Native control flow with dynamic properties. |
| 4 | `fe.inter.PipPage.selCatEvent` L1588 | Перенесено | [logic::pip_page_sel_cat_event](../crates/remains-logic/src/native/stage_four/hud.rs#L367) | Rust implementation with shared game objects. |
| 4 | `fe.inter.PipPage.setTopText` L1491 | Сгенерировано | [logic::PipPage_setTopText](../crates/remains-logic/src/level_four/block_04.rs#L399) | Native control flow with dynamic properties. |
| 4 | `fe.inter.PipPage.setTopText` L1491 | Перенесено | [logic::pip_page_set_top_text](../crates/remains-logic/src/native/stage_four/hud.rs#L325) | Rust implementation with shared game objects. |
| 4 | `fe.inter.PipPageOpt.setStatus` L500 | Сгенерировано | [logic::PipPageOpt_setStatus](../crates/remains-logic/src/level_four/block_04.rs#L484) | Native control flow with dynamic properties. |
| 4 | `fe.inter.PipPageOpt.setStatus` L500 | Перенесено | [logic::pip_page_opt_set_status](../crates/remains-logic/src/native/stage_four/hud.rs#L386) | Rust implementation with shared game objects. |
| 4 | `fe.inter.PipPageStat.gotoDef` L1027 | Сгенерировано | [logic::PipPageStat_gotoDef](../crates/remains-logic/src/level_four/block_04.rs#L536) | Native control flow with dynamic properties. |
| 4 | `fe.inter.PipPageStat.gotoDef` L1027 | Перенесено | [logic::pip_page_stat_goto_def](../crates/remains-logic/src/native/stage_four/hud.rs#L427) | Rust implementation with shared game objects. |
| 4 | `fe.inter.Sats.act` L306 | Сгенерировано | [logic::Sats_act](../crates/remains-logic/src/level_four/block_05.rs#L47) | Native control flow with dynamic properties. |
| 4 | `fe.inter.Sats.act` L306 | Перенесено | [logic::sats_act](../crates/remains-logic/src/native/stage_four/targeting.rs#L16) | Rust implementation with shared game objects. |
| 4 | `fe.inter.Sats.clearAll` L222 | Сгенерировано | [logic::Sats_clearAll](../crates/remains-logic/src/level_four/block_05.rs#L5) | Native control flow with dynamic properties. |
| 4 | `fe.inter.Sats.clearAll` L222 | Перенесено | [logic::sats_clear_all](../crates/remains-logic/src/native/stage_four/targeting.rs#L4) | Rust implementation with shared game objects. |
| 4 | `fe.inter.Stand.createArmorList` L261 | Сгенерировано | [logic::Stand_createArmorList](../crates/remains-logic/src/level_four/block_05.rs#L722) | Native control flow with dynamic properties. |
| 4 | `fe.inter.Stand.createArmorList` L261 | Перенесено | [logic::stand_create_armor_list](../crates/remains-logic/src/native/stage_four/targeting.rs#L413) | Rust implementation with shared game objects. |
| 4 | `fe.inter.Stand.createArtList` L242 | Сгенерировано | [logic::Stand_createArtList](../crates/remains-logic/src/level_four/block_05.rs#L654) | Native control flow with dynamic properties. |
| 4 | `fe.inter.Stand.createArtList` L242 | Перенесено | [logic::stand_create_art_list](../crates/remains-logic/src/native/stage_four/targeting.rs#L361) | Rust implementation with shared game objects. |
| 4 | `fe.inter.Stand.createWeaponLists` L123 | Сгенерировано | [logic::Stand_createWeaponLists](../crates/remains-logic/src/level_four/block_05.rs#L113) | Native control flow with dynamic properties. |
| 4 | `fe.inter.Stand.createWeaponLists` L123 | Перенесено | [logic::stand_create_weapon_lists](../crates/remains-logic/src/native/stage_four/targeting.rs#L33) | Rust implementation with shared game objects. |
| 4 | `fe.loc.Area.Area` L67 | Сгенерировано | [logic::Area_Area](../crates/remains-logic/src/level_four/block_06.rs#L5) | Native control flow with dynamic properties. |
| 4 | `fe.loc.Area.Area` L67 | Перенесено | [logic::area_area](../crates/remains-logic/src/native/stage_four/locations.rs#L4) | Rust implementation with shared game objects. |
| 4 | `fe.loc.Location.Location` L261 | Сгенерировано | [logic::Location_Location](../crates/remains-logic/src/level_four/block_06.rs#L456) | Native control flow with dynamic properties. |
| 4 | `fe.loc.Location.Location` L261 | Перенесено | [logic::location_location](../crates/remains-logic/src/native/stage_four/locations.rs#L284) | Rust implementation with shared game objects. |
| 4 | `fe.loc.Location.rebuild` L2600 | Сгенерировано | [logic::Location_rebuild](../crates/remains-logic/src/level_four/block_06.rs#L582) | Native control flow with dynamic properties. |
| 4 | `fe.loc.Location.rebuild` L2600 | Перенесено | [logic::location_rebuild](../crates/remains-logic/src/native/stage_four/locations.rs#L374) | Rust implementation with shared game objects. |
| 4 | `fe.loc.Trap.getXmlParam` L74 | Сгенерировано | [logic::Trap_getXmlParam](../crates/remains-logic/src/level_four/block_06.rs#L589) | Native control flow with dynamic properties. |
| 4 | `fe.loc.Trap.getXmlParam` L74 | Перенесено | [logic::trap_get_xml_param](../crates/remains-logic/src/native/stage_four/locations.rs#L381) | Rust implementation with shared game objects. |
| 4 | `fe.unit.Armor.getXmlParam` L195 | Сгенерировано | [logic::Armor_getXmlParam](../crates/remains-logic/src/level_four/block_07.rs#L5) | Native control flow with dynamic properties. |
| 4 | `fe.unit.Armor.getXmlParam` L195 | Перенесено | [logic::armor_get_xml_param](../crates/remains-logic/src/native/stage_four/equipment.rs#L4) | Rust implementation with shared game objects. |
| 4 | `fe.unit.Spell.Spell` L71 | Сгенерировано | [logic::Spell_Spell](../crates/remains-logic/src/level_four/block_07.rs#L191) | Native control flow with dynamic properties. |
| 4 | `fe.unit.Spell.Spell` L71 | Перенесено | [logic::spell_spell](../crates/remains-logic/src/native/stage_four/equipment.rs#L153) | Rust implementation with shared game objects. |
| 4 | `fe.unit.Unit.alarma` L4262 | Сгенерировано | [logic::Unit_alarma](../crates/remains-logic/src/level_four/block_08.rs#L913) | Native control flow with dynamic properties. |
| 4 | `fe.unit.Unit.alarma` L4262 | Перенесено | [logic::unit_alarma](../crates/remains-logic/src/native/stage_four/units.rs#L675) | Rust implementation with shared game objects. |
| 4 | `fe.unit.Unit.findCel` L4643 | Сгенерировано | [logic::Unit_findCel](../crates/remains-logic/src/level_four/block_08.rs#L964) | Native control flow with dynamic properties. |
| 4 | `fe.unit.Unit.findCel` L4643 | Перенесено | [logic::unit_find_cel](../crates/remains-logic/src/native/stage_four/units.rs#L705) | Rust implementation with shared game objects. |
| 4 | `fe.unit.Unit.getXmlParam` L964 | Сгенерировано | [logic::Unit_getXmlParam](../crates/remains-logic/src/level_four/block_08.rs#L5) | Native control flow with dynamic properties. |
| 4 | `fe.unit.Unit.getXmlParam` L964 | Перенесено | [logic::unit_get_xml_param](../crates/remains-logic/src/native/stage_four/units.rs#L4) | Rust implementation with shared game objects. |
| 4 | `fe.unit.Unit.initBurn` L4469 | Сгенерировано | [logic::Unit_initBurn](../crates/remains-logic/src/level_four/block_08.rs#L944) | Native control flow with dynamic properties. |
| 4 | `fe.unit.Unit.initBurn` L4469 | Перенесено | [logic::unit_init_burn](../crates/remains-logic/src/native/stage_four/units.rs#L686) | Rust implementation with shared game objects. |
| 4 | `fe.unit.Unit.outLoc` L1882 | Сгенерировано | [logic::Unit_outLoc](../crates/remains-logic/src/level_four/block_08.rs#L855) | Native control flow with dynamic properties. |
| 4 | `fe.unit.Unit.outLoc` L1882 | Перенесено | [logic::unit_out_loc](../crates/remains-logic/src/native/stage_four/units.rs#L651) | Rust implementation with shared game objects. |
| 4 | `fe.unit.Unit.outLoc` L1882 | Частично | [sim::tick_land](../crates/remains-sim/src/travel.rs#L76) | Open XY exits only. Doors and scripted restrictions pending. |
| 4 | `fe.unit.Unit.setPos` L1871 | Сгенерировано | [logic::Unit_setPos](../crates/remains-logic/src/level_four/block_08.rs#L819) | Native control flow with dynamic properties. |
| 4 | `fe.unit.Unit.setPos` L1871 | Перенесено | [logic::unit_set_pos](../crates/remains-logic/src/native/stage_four/units.rs#L632) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitAIRobot.setHero` L61 | Сгенерировано | [logic::UnitAIRobot_setHero](../crates/remains-logic/src/level_four/block_09.rs#L5) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitAIRobot.setHero` L61 | Перенесено | [logic::unit_ai_robot_set_hero](../crates/remains-logic/src/native/stage_four/enemies.rs#L4) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitAlicorn.castShit` L1090 | Сгенерировано | [logic::UnitAlicorn_castShit](../crates/remains-logic/src/level_four/block_10.rs#L57) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitAlicorn.castShit` L1090 | Перенесено | [logic::unit_alicorn_cast_shit](../crates/remains-logic/src/native/stage_four/abilities.rs#L28) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitAlicorn.telepat` L403 | Сгенерировано | [logic::UnitAlicorn_telepat](../crates/remains-logic/src/level_four/block_10.rs#L5) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitAlicorn.telepat` L403 | Перенесено | [logic::unit_alicorn_telepat](../crates/remains-logic/src/native/stage_four/abilities.rs#L4) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitAnt.setHero` L66 | Сгенерировано | [logic::UnitAnt_setHero](../crates/remains-logic/src/level_four/block_09.rs#L21) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitAnt.setHero` L66 | Перенесено | [logic::unit_ant_set_hero](../crates/remains-logic/src/native/stage_four/enemies.rs#L12) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitBat.setHero` L52 | Сгенерировано | [logic::UnitBat_setHero](../crates/remains-logic/src/level_four/block_09.rs#L37) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitBat.setHero` L52 | Перенесено | [logic::unit_bat_set_hero](../crates/remains-logic/src/native/stage_four/enemies.rs#L20) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitBloat.setHero` L115 | Сгенерировано | [logic::UnitBloat_setHero](../crates/remains-logic/src/level_four/block_09.rs#L65) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitBloat.setHero` L115 | Перенесено | [logic::unit_bloat_set_hero](../crates/remains-logic/src/native/stage_four/enemies.rs#L28) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitEncl.addVisual` L49 | Сгенерировано | [logic::UnitEncl_addVisual](../crates/remains-logic/src/level_four/block_11.rs#L5) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitEncl.addVisual` L49 | Перенесено | [logic::unit_encl_add_visual](../crates/remains-logic/src/native/stage_four/visuals.rs#L4) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitFish.setHero` L48 | Сгенерировано | [logic::UnitFish_setHero](../crates/remains-logic/src/level_four/block_09.rs#L81) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitFish.setHero` L48 | Перенесено | [logic::unit_fish_set_hero](../crates/remains-logic/src/native/stage_four/enemies.rs#L36) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitMWall.control` L58 | Сгенерировано | [logic::UnitMWall_control](../crates/remains-logic/src/level_four/block_10.rs#L66) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitMWall.control` L58 | Перенесено | [logic::unit_m_wall_control](../crates/remains-logic/src/native/stage_four/abilities.rs#L37) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitMWall.setNull` L71 | Сгенерировано | [logic::UnitMWall_setNull](../crates/remains-logic/src/level_four/block_10.rs#L87) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitMWall.setNull` L71 | Перенесено | [logic::unit_m_wall_set_null](../crates/remains-logic/src/native/stage_four/abilities.rs#L58) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitMerc.addVisual` L38 | Сгенерировано | [logic::UnitMerc_addVisual](../crates/remains-logic/src/level_four/block_11.rs#L31) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitMerc.addVisual` L38 | Перенесено | [logic::unit_merc_add_visual](../crates/remains-logic/src/native/stage_four/visuals.rs#L30) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitMerc.remVisual` L65 | Сгенерировано | [logic::UnitMerc_remVisual](../crates/remains-logic/src/level_four/block_11.rs#L74) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitMerc.remVisual` L65 | Перенесено | [logic::unit_merc_rem_visual](../crates/remains-logic/src/native/stage_four/visuals.rs#L73) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitMerc.setWeaponPos` L95 | Сгенерировано | [logic::UnitMerc_setWeaponPos](../crates/remains-logic/src/level_four/block_11.rs#L98) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitMerc.setWeaponPos` L95 | Перенесено | [logic::unit_merc_set_weapon_pos](../crates/remains-logic/src/native/stage_four/visuals.rs#L97) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitMonstrik.setHero` L69 | Сгенерировано | [logic::UnitMonstrik_setHero](../crates/remains-logic/src/level_four/block_09.rs#L114) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitMonstrik.setHero` L69 | Перенесено | [logic::unit_monstrik_set_hero](../crates/remains-logic/src/native/stage_four/enemies.rs#L44) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitNPC.findCel` L444 | Сгенерировано | [logic::UnitNPC_findCel](../crates/remains-logic/src/level_four/block_10.rs#L95) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitNPC.findCel` L444 | Перенесено | [logic::unit_npc_find_cel](../crates/remains-logic/src/native/stage_four/abilities.rs#L64) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitPet.atk` L435 | Сгенерировано | [logic::UnitPet_atk](../crates/remains-logic/src/level_four/block_10.rs#L336) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitPet.atk` L435 | Перенесено | [logic::unit_pet_atk](../crates/remains-logic/src/native/stage_four/abilities.rs#L165) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitPet.findCel` L375 | Сгенерировано | [logic::UnitPet_findCel](../crates/remains-logic/src/level_four/block_10.rs#L150) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitPet.findCel` L375 | Перенесено | [logic::unit_pet_find_cel](../crates/remains-logic/src/native/stage_four/abilities.rs#L87) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitPlayer.addVisual` L679 | Сгенерировано | [logic::UnitPlayer_addVisual](../crates/remains-logic/src/level_four/block_12.rs#L65) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitPlayer.addVisual` L679 | Перенесено | [logic::unit_player_add_visual](../crates/remains-logic/src/native/stage_four/player.rs#L58) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitPlayer.changeWeaponNow` L3672 | Сгенерировано | [logic::UnitPlayer_changeWeaponNow](../crates/remains-logic/src/level_four/block_12.rs#L101) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitPlayer.changeWeaponNow` L3672 | Перенесено | [logic::unit_player_change_weapon_now](../crates/remains-logic/src/native/stage_four/player.rs#L94) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitPlayer.controlOff` L2038 | Сгенерировано | [logic::UnitPlayer_controlOff](../crates/remains-logic/src/level_four/block_12.rs#L77) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitPlayer.controlOff` L2038 | Перенесено | [logic::unit_player_control_off](../crates/remains-logic/src/native/stage_four/player.rs#L70) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitPlayer.setNull` L501 | Сгенерировано | [logic::UnitPlayer_setNull](../crates/remains-logic/src/level_four/block_12.rs#L5) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitPlayer.setNull` L501 | Перенесено | [logic::unit_player_set_null](../crates/remains-logic/src/native/stage_four/player.rs#L4) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitZebra.animate` L35 | Сгенерировано | [logic::UnitZebra_animate](../crates/remains-logic/src/level_four/block_11.rs#L168) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitZebra.animate` L35 | Перенесено | [logic::unit_zebra_animate](../crates/remains-logic/src/native/stage_four/visuals.rs#L132) | Rust implementation with shared game objects. |
| 4 | `fe.unit.UnitZombie.setHero` L135 | Сгенерировано | [logic::UnitZombie_setHero](../crates/remains-logic/src/level_four/block_09.rs#L138) | Native control flow with dynamic properties. |
| 4 | `fe.unit.UnitZombie.setHero` L135 | Перенесено | [logic::unit_zombie_set_hero](../crates/remains-logic/src/native/stage_four/enemies.rs#L54) | Rust implementation with shared game objects. |
| 4 | `fe.unit.VirtualUnit.die` L60 | Сгенерировано | [logic::VirtualUnit_die](../crates/remains-logic/src/level_four/block_10.rs#L349) | Native control flow with dynamic properties. |
| 4 | `fe.unit.VirtualUnit.die` L60 | Перенесено | [logic::virtual_unit_die](../crates/remains-logic/src/native/stage_four/abilities.rs#L177) | Rust implementation with shared game objects. |
| 4 | `fe.weapon.WClub.setPers` L201 | Сгенерировано | [logic::WClub_setPers](../crates/remains-logic/src/level_four/block_13.rs#L5) | Native control flow with dynamic properties. |
| 4 | `fe.weapon.WClub.setPers` L201 | Перенесено | [logic::w_club_set_pers](../crates/remains-logic/src/native/stage_four/weapons.rs#L4) | Rust implementation with shared game objects. |
| 4 | `fe.weapon.WMagic.setPers` L92 | Сгенерировано | [logic::WMagic_setPers](../crates/remains-logic/src/level_four/block_13.rs#L39) | Native control flow with dynamic properties. |
| 4 | `fe.weapon.WMagic.setPers` L92 | Перенесено | [logic::w_magic_set_pers](../crates/remains-logic/src/native/stage_four/weapons.rs#L32) | Rust implementation with shared game objects. |
| 4 | `fe.weapon.WPaint.setPaint` L97 | Сгенерировано | [logic::WPaint_setPaint](../crates/remains-logic/src/level_four/block_13.rs#L94) | Native control flow with dynamic properties. |
| 4 | `fe.weapon.WPaint.setPaint` L97 | Перенесено | [logic::w_paint_set_paint](../crates/remains-logic/src/native/stage_four/weapons.rs#L71) | Rust implementation with shared game objects. |
| 4 | `fe.weapon.WThrow.setTrass` L222 | Сгенерировано | [logic::WThrow_setTrass](../crates/remains-logic/src/level_four/block_13.rs#L120) | Native control flow with dynamic properties. |
| 4 | `fe.weapon.WThrow.setTrass` L222 | Перенесено | [logic::w_throw_set_trass](../crates/remains-logic/src/native/stage_four/weapons.rs#L93) | Rust implementation with shared game objects. |
| 4 | `fe.weapon.Weapon.getXmlParam` L401 | Сгенерировано | [logic::Weapon_getXmlParam](../crates/remains-logic/src/level_four/block_13.rs#L349) | Native control flow with dynamic properties. |
| 4 | `fe.weapon.Weapon.getXmlParam` L401 | Перенесено | [logic::weapon_get_xml_param](../crates/remains-logic/src/native/stage_four/weapons.rs#L227) | Rust implementation with shared game objects. |
| 4 | `fe.weapon.Weapon.reloadWeapon` L1706 | Сгенерировано | [logic::Weapon_reloadWeapon](../crates/remains-logic/src/level_four/block_13.rs#L1032) | Native control flow with dynamic properties. |
| 4 | `fe.weapon.Weapon.reloadWeapon` L1706 | Перенесено | [logic::weapon_reload_weapon](../crates/remains-logic/src/native/stage_four/weapons.rs#L714) | Rust implementation with shared game objects. |
| 4 | `fe.weapon.Weapon.setTrass` L1641 | Сгенерировано | [logic::Weapon_setTrass](../crates/remains-logic/src/level_four/block_13.rs#L923) | Native control flow with dynamic properties. |
| 4 | `fe.weapon.Weapon.setTrass` L1641 | Перенесено | [logic::weapon_set_trass](../crates/remains-logic/src/native/stage_four/weapons.rs#L680) | Rust implementation with shared game objects. |
| 5 | `fe.MainMenu.funAbout` L713 | Сгенерировано | [logic::MainMenu_funAbout](../crates/remains-logic/src/level_five/block_01.rs#L229) | Native control flow with dynamic properties. |
| 5 | `fe.MainMenu.funAbout` L713 | Перенесено | [logic::main_menu_fun_about](../crates/remains-logic/src/native/stage_five/menu.rs#L222) | Rust implementation with shared game objects. |
| 5 | `fe.MainMenu.funLoadFile` L469 | Сгенерировано | [logic::MainMenu_funLoadFile](../crates/remains-logic/src/level_five/block_01.rs#L202) | Native control flow with dynamic properties. |
| 5 | `fe.MainMenu.funLoadFile` L469 | Перенесено | [logic::main_menu_fun_load_file](../crates/remains-logic/src/native/stage_five/menu.rs#L197) | Rust implementation with shared game objects. |
| 5 | `fe.MainMenu.mainMenuOff` L146 | Сгенерировано | [logic::MainMenu_mainMenuOff](../crates/remains-logic/src/level_five/block_01.rs#L5) | Native control flow with dynamic properties. |
| 5 | `fe.MainMenu.mainMenuOff` L146 | Перенесено | [logic::main_menu_main_menu_off](../crates/remains-logic/src/native/stage_five/menu.rs#L4) | Rust implementation with shared game objects. |
| 5 | `fe.World.exitLand` L1116 | Сгенерировано | [logic::World_exitLand](../crates/remains-logic/src/level_five/block_01.rs#L353) | Native control flow with dynamic properties. |
| 5 | `fe.World.exitLand` L1116 | Перенесено | [logic::world_exit_land](../crates/remains-logic/src/native/stage_five/menu.rs#L325) | Rust implementation with shared game objects. |
| 5 | `fe.World.setLoadScreen` L1505 | Сгенерировано | [logic::World_setLoadScreen](../crates/remains-logic/src/level_five/block_01.rs#L459) | Native control flow with dynamic properties. |
| 5 | `fe.World.setLoadScreen` L1505 | Перенесено | [logic::world_set_load_screen](../crates/remains-logic/src/native/stage_five/menu.rs#L418) | Rust implementation with shared game objects. |
| 5 | `fe.World.showError` L1465 | Сгенерировано | [logic::World_showError](../crates/remains-logic/src/level_five/block_01.rs#L370) | Native control flow with dynamic properties. |
| 5 | `fe.World.showError` L1465 | Перенесено | [logic::world_show_error](../crates/remains-logic/src/native/stage_five/menu.rs#L341) | Rust implementation with shared game objects. |
| 5 | `fe.graph.Emitter.emit` L141 | Сгенерировано | [logic::Emitter_emit](../crates/remains-logic/src/level_five/block_02.rs#L5) | Native control flow with dynamic properties. |
| 5 | `fe.graph.Emitter.emit` L141 | Перенесено | [logic::emitter_emit](../crates/remains-logic/src/native/stage_five/graphics.rs#L4) | Rust implementation with shared game objects. |
| 5 | `fe.graph.Grafon.drawAllObjs` L689 | Сгенерировано | [logic::Grafon_drawAllObjs](../crates/remains-logic/src/level_five/block_02.rs#L48) | Native control flow with dynamic properties. |
| 5 | `fe.graph.Grafon.drawAllObjs` L689 | Перенесено | [logic::grafon_draw_all_objs](../crates/remains-logic/src/native/stage_five/graphics.rs#L24) | Rust implementation with shared game objects. |
| 5 | `fe.inter.Appear.buttonCancel` L197 | Сгенерировано | [logic::Appear_buttonCancel](../crates/remains-logic/src/level_five/block_03.rs#L74) | Native control flow with dynamic properties. |
| 5 | `fe.inter.Appear.buttonCancel` L197 | Перенесено | [logic::appear_button_cancel](../crates/remains-logic/src/native/stage_five/appearance.rs#L73) | Rust implementation with shared game objects. |
| 5 | `fe.inter.Appear.buttonDef` L210 | Сгенерировано | [logic::Appear_buttonDef](../crates/remains-logic/src/level_five/block_03.rs#L97) | Native control flow with dynamic properties. |
| 5 | `fe.inter.Appear.buttonDef` L210 | Перенесено | [logic::appear_button_def](../crates/remains-logic/src/native/stage_five/appearance.rs#L94) | Rust implementation with shared game objects. |
| 5 | `fe.inter.Appear.detach` L126 | Сгенерировано | [logic::Appear_detach](../crates/remains-logic/src/level_five/block_03.rs#L55) | Native control flow with dynamic properties. |
| 5 | `fe.inter.Appear.detach` L126 | Перенесено | [logic::appear_detach](../crates/remains-logic/src/native/stage_five/appearance.rs#L54) | Rust implementation with shared game objects. |
| 5 | `fe.inter.Appear.save` L238 | Сгенерировано | [logic::Appear_save](../crates/remains-logic/src/level_five/block_03.rs#L117) | Native control flow with dynamic properties. |
| 5 | `fe.inter.Appear.save` L238 | Перенесено | [logic::appear_save](../crates/remains-logic/src/native/stage_five/appearance.rs#L112) | Rust implementation with shared game objects. |
| 5 | `fe.inter.Appear.setLang` L100 | Сгенерировано | [logic::Appear_setLang](../crates/remains-logic/src/level_five/block_03.rs#L5) | Native control flow with dynamic properties. |
| 5 | `fe.inter.Appear.setLang` L100 | Перенесено | [logic::appear_set_lang](../crates/remains-logic/src/native/stage_five/appearance.rs#L4) | Rust implementation with shared game objects. |
| 5 | `fe.inter.Camera.setZoom` L104 | Сгенерировано | [logic::Camera_setZoom](../crates/remains-logic/src/level_five/block_02.rs#L125) | Native control flow with dynamic properties. |
| 5 | `fe.inter.Camera.setZoom` L104 | Перенесено | [logic::camera_set_zoom](../crates/remains-logic/src/native/stage_five/graphics.rs#L52) | Rust implementation with shared game objects. |
| 5 | `fe.inter.GUI.GUI` L184 | Сгенерировано | [logic::GUI_GUI](../crates/remains-logic/src/level_five/block_04.rs#L5) | Native control flow with dynamic properties. |
| 5 | `fe.inter.GUI.GUI` L184 | Перенесено | [logic::gui_gui](../crates/remains-logic/src/native/stage_five/hud.rs#L4) | Rust implementation with shared game objects. |
| 5 | `fe.inter.GUI.setAll` L1521 | Сгенерировано | [logic::GUI_setAll](../crates/remains-logic/src/level_five/block_04.rs#L3017) | Native control flow with dynamic properties. |
| 5 | `fe.inter.GUI.setAll` L1521 | Перенесено | [logic::gui_set_all](../crates/remains-logic/src/native/stage_five/hud.rs#L2117) | Rust implementation with shared game objects. |
| 5 | `fe.inter.GUI.setCelObj` L1247 | Сгенерировано | [logic::GUI_setCelObj](../crates/remains-logic/src/level_five/block_04.rs#L1454) | Native control flow with dynamic properties. |
| 5 | `fe.inter.GUI.setCelObj` L1247 | Перенесено | [logic::gui_set_cel_obj](../crates/remains-logic/src/native/stage_five/hud.rs#L1059) | Rust implementation with shared game objects. |
| 5 | `fe.inter.GUI.showSelector` L351 | Сгенерировано | [logic::GUI_showSelector](../crates/remains-logic/src/level_five/block_04.rs#L641) | Native control flow with dynamic properties. |
| 5 | `fe.inter.GUI.showSelector` L351 | Перенесено | [logic::gui_show_selector](../crates/remains-logic/src/native/stage_five/hud.rs#L475) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipBuck.pageClick` L181 | Сгенерировано | [logic::PipBuck_pageClick](../crates/remains-logic/src/level_five/block_04.rs#L3052) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipBuck.pageClick` L181 | Перенесено | [logic::pip_buck_page_click](../crates/remains-logic/src/native/stage_five/hud.rs#L2152) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipBuck.supply` L385 | Сгенерировано | [logic::PipBuck_supply](../crates/remains-logic/src/level_five/block_04.rs#L3089) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipBuck.supply` L385 | Перенесено | [logic::pip_buck_supply](../crates/remains-logic/src/native/stage_five/hud.rs#L2178) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipBuck.updateLang` L146 | Сгенерировано | [logic::PipBuck_updateLang](../crates/remains-logic/src/level_five/block_04.rs#L3030) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipBuck.updateLang` L146 | Перенесено | [logic::pip_buck_update_lang](../crates/remains-logic/src/native/stage_five/hud.rs#L2134) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPage.PipPage` L73 | Сгенерировано | [logic::PipPage_PipPage](../crates/remains-logic/src/level_five/block_05.rs#L5) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPage.PipPage` L73 | Перенесено | [logic::pip_page_pip_page](../crates/remains-logic/src/native/stage_five/info.rs#L4) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPage.craftInfo` L1246 | Сгенерировано | [logic::PipPage_craftInfo](../crates/remains-logic/src/level_five/block_05.rs#L942) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPage.craftInfo` L1246 | Перенесено | [logic::pip_page_craft_info](../crates/remains-logic/src/native/stage_five/info.rs#L631) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPage.effStr` L226 | Сгенерировано | [logic::PipPage_effStr](../crates/remains-logic/src/level_five/block_05.rs#L228) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPage.effStr` L226 | Перенесено | [logic::pip_page_eff_str](../crates/remains-logic/src/native/stage_five/info.rs#L186) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPage.factor` L1366 | Сгенерировано | [logic::PipPage_factor](../crates/remains-logic/src/level_five/block_05.rs#L1598) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPage.factor` L1366 | Перенесено | [logic::pip_page_factor](../crates/remains-logic/src/native/stage_five/info.rs#L1059) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPage.infoQuest` L1303 | Сгенерировано | [logic::PipPage_infoQuest](../crates/remains-logic/src/level_five/block_05.rs#L1305) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPage.infoQuest` L1303 | Перенесено | [logic::pip_page_info_quest](../crates/remains-logic/src/native/stage_five/info.rs#L870) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPage.updateLang` L866 | Сгенерировано | [logic::PipPage_updateLang](../crates/remains-logic/src/level_five/block_05.rs#L895) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPage.updateLang` L866 | Перенесено | [logic::pip_page_update_lang](../crates/remains-logic/src/native/stage_five/info.rs#L602) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageInfo.itemClick` L716 | Сгенерировано | [logic::PipPageInfo_itemClick](../crates/remains-logic/src/level_five/block_05.rs#L3377) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageInfo.itemClick` L716 | Перенесено | [logic::pip_page_info_item_click](../crates/remains-logic/src/native/stage_five/info.rs#L2409) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageInfo.setStatItem` L300 | Сгенерировано | [logic::PipPageInfo_setStatItem](../crates/remains-logic/src/level_five/block_05.rs#L3168) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageInfo.setStatItem` L300 | Перенесено | [logic::pip_page_info_set_stat_item](../crates/remains-logic/src/native/stage_five/info.rs#L2218) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageInfo.setSubPages` L65 | Сгенерировано | [logic::PipPageInfo_setSubPages](../crates/remains-logic/src/level_five/block_05.rs#L2490) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageInfo.setSubPages` L65 | Перенесено | [logic::pip_page_info_set_sub_pages](../crates/remains-logic/src/native/stage_five/info.rs#L1762) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageInfo.vulner` L711 | Сгенерировано | [logic::PipPageInfo_vulner](../crates/remains-logic/src/level_five/block_05.rs#L3336) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageInfo.vulner` L711 | Перенесено | [logic::pip_page_info_vulner](../crates/remains-logic/src/native/stage_five/info.rs#L2371) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageInv.buttonOk` L710 | Сгенерировано | [logic::PipPageInv_buttonOk](../crates/remains-logic/src/level_five/block_06.rs#L512) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageInv.buttonOk` L710 | Перенесено | [logic::pip_page_inv_button_ok](../crates/remains-logic/src/native/stage_five/status.rs#L422) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageInv.setStatItem` L345 | Сгенерировано | [logic::PipPageInv_setStatItem](../crates/remains-logic/src/level_five/block_06.rs#L5) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageInv.setStatItem` L345 | Перенесено | [logic::pip_page_inv_set_stat_item](../crates/remains-logic/src/native/stage_five/status.rs#L4) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageMed.showBottext` L262 | Сгенерировано | [logic::PipPageMed_showBottext](../crates/remains-logic/src/level_five/block_06.rs#L592) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageMed.showBottext` L262 | Перенесено | [logic::pip_page_med_show_bottext](../crates/remains-logic/src/native/stage_five/status.rs#L483) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageMed.statInfo` L226 | Сгенерировано | [logic::PipPageMed_statInfo](../crates/remains-logic/src/level_five/block_06.rs#L530) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageMed.statInfo` L226 | Перенесено | [logic::pip_page_med_stat_info](../crates/remains-logic/src/native/stage_five/status.rs#L439) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageOpt.completeHandler` L736 | Сгенерировано | [logic::PipPageOpt_completeHandler](../crates/remains-logic/src/level_five/block_07.rs#L749) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageOpt.completeHandler` L736 | Перенесено | [logic::pip_page_opt_complete_handler](../crates/remains-logic/src/native/stage_five/settings.rs#L642) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageOpt.saveObj` L54 | Сгенерировано | [logic::PipPageOpt_saveObj](../crates/remains-logic/src/level_five/block_07.rs#L5) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageOpt.saveObj` L54 | Перенесено | [logic::pip_page_opt_save_obj](../crates/remains-logic/src/native/stage_five/settings.rs#L4) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageOpt.setStatItem` L350 | Сгенерировано | [logic::PipPageOpt_setStatItem](../crates/remains-logic/src/level_five/block_07.rs#L476) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageOpt.setStatItem` L350 | Перенесено | [logic::pip_page_opt_set_stat_item](../crates/remains-logic/src/native/stage_five/settings.rs#L413) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageOpt.showSaveInfo` L95 | Сгенерировано | [logic::PipPageOpt_showSaveInfo](../crates/remains-logic/src/level_five/block_07.rs#L152) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageOpt.showSaveInfo` L95 | Перенесено | [logic::pip_page_opt_show_save_info](../crates/remains-logic/src/native/stage_five/settings.rs#L117) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageOpt.showSetKey` L456 | Сгенерировано | [logic::PipPageOpt_showSetKey](../crates/remains-logic/src/level_five/block_07.rs#L709) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageOpt.showSetKey` L456 | Перенесено | [logic::pip_page_opt_show_set_key](../crates/remains-logic/src/native/stage_five/settings.rs#L602) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageStat.selSkill` L744 | Сгенерировано | [logic::PipPageStat_selSkill](../crates/remains-logic/src/level_five/block_06.rs#L904) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageStat.selSkill` L744 | Перенесено | [logic::pip_page_stat_sel_skill](../crates/remains-logic/src/native/stage_five/status.rs#L720) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageStat.setStatItem` L474 | Сгенерировано | [logic::PipPageStat_setStatItem](../crates/remains-logic/src/level_five/block_06.rs#L662) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageStat.setStatItem` L474 | Перенесено | [logic::pip_page_stat_set_stat_item](../crates/remains-logic/src/native/stage_five/status.rs#L545) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageStat.showBottext` L770 | Сгенерировано | [logic::PipPageStat_showBottext](../crates/remains-logic/src/level_five/block_06.rs#L970) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageStat.showBottext` L770 | Перенесено | [logic::pip_page_stat_show_bottext](../crates/remains-logic/src/native/stage_five/status.rs#L771) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageVend.selBuy` L670 | Сгенерировано | [logic::PipPageVend_selBuy](../crates/remains-logic/src/level_five/block_08.rs#L598) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageVend.selBuy` L670 | Перенесено | [logic::pip_page_vend_sel_buy](../crates/remains-logic/src/native/stage_five/trade.rs#L479) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageVend.setStatItem` L516 | Сгенерировано | [logic::PipPageVend_setStatItem](../crates/remains-logic/src/level_five/block_08.rs#L207) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageVend.setStatItem` L516 | Перенесено | [logic::pip_page_vend_set_stat_item](../crates/remains-logic/src/native/stage_five/trade.rs#L182) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageVend.showBottext` L491 | Сгенерировано | [logic::PipPageVend_showBottext](../crates/remains-logic/src/level_five/block_08.rs#L5) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageVend.showBottext` L491 | Перенесено | [logic::pip_page_vend_show_bottext](../crates/remains-logic/src/native/stage_five/trade.rs#L4) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageWork.checkScheme` L371 | Сгенерировано | [logic::PipPageWork_checkScheme](../crates/remains-logic/src/level_five/block_08.rs#L2013) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageWork.checkScheme` L371 | Перенесено | [logic::pip_page_work_check_scheme](../crates/remains-logic/src/native/stage_five/trade.rs#L1415) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageWork.setSubPages` L28 | Сгенерировано | [logic::PipPageWork_setSubPages](../crates/remains-logic/src/level_five/block_08.rs#L918) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageWork.setSubPages` L28 | Перенесено | [logic::pip_page_work_set_sub_pages](../crates/remains-logic/src/native/stage_five/trade.rs#L669) | Rust implementation with shared game objects. |
| 5 | `fe.inter.PipPageWork.showBottext` L355 | Сгенерировано | [logic::PipPageWork_showBottext](../crates/remains-logic/src/level_five/block_08.rs#L1913) | Native control flow with dynamic properties. |
| 5 | `fe.inter.PipPageWork.showBottext` L355 | Перенесено | [logic::pip_page_work_show_bottext](../crates/remains-logic/src/native/stage_five/trade.rs#L1323) | Rust implementation with shared game objects. |
| 5 | `fe.inter.Sats.getUnits` L453 | Сгенерировано | [logic::Sats_getUnits](../crates/remains-logic/src/level_five/block_09.rs#L233) | Native control flow with dynamic properties. |
| 5 | `fe.inter.Sats.getUnits` L453 | Перенесено | [logic::sats_get_units](../crates/remains-logic/src/native/stage_five/targeting.rs#L144) | Rust implementation with shared game objects. |
| 5 | `fe.inter.Sats.setCel` L237 | Сгенерировано | [logic::Sats_setCel](../crates/remains-logic/src/level_five/block_09.rs#L88) | Native control flow with dynamic properties. |
| 5 | `fe.inter.Sats.setCel` L237 | Перенесено | [logic::sats_set_cel](../crates/remains-logic/src/native/stage_five/targeting.rs#L57) | Rust implementation with shared game objects. |
| 5 | `fe.inter.Sats.step2` L203 | Сгенерировано | [logic::Sats_step2](../crates/remains-logic/src/level_five/block_09.rs#L5) | Native control flow with dynamic properties. |
| 5 | `fe.inter.Sats.step2` L203 | Перенесено | [logic::sats_step2](../crates/remains-logic/src/native/stage_five/targeting.rs#L4) | Rust implementation with shared game objects. |
| 5 | `fe.inter.Sats.trass` L547 | Сгенерировано | [logic::Sats_trass](../crates/remains-logic/src/level_five/block_09.rs#L737) | Native control flow with dynamic properties. |
| 5 | `fe.inter.Sats.trass` L547 | Перенесено | [logic::sats_trass](../crates/remains-logic/src/native/stage_five/targeting.rs#L511) | Rust implementation with shared game objects. |
| 5 | `fe.loc.Land.newLoc` L945 | Сгенерировано | [logic::Land_newLoc](../crates/remains-logic/src/level_five/block_10.rs#L5) | Native control flow with dynamic properties. |
| 5 | `fe.loc.Land.newLoc` L945 | Перенесено | [logic::land_new_loc](../crates/remains-logic/src/native/stage_five/world.rs#L4) | Rust implementation with shared game objects. |
| 5 | `fe.loc.Probation.Probation` L64 | Сгенерировано | [logic::Probation_Probation](../crates/remains-logic/src/level_five/block_10.rs#L107) | Native control flow with dynamic properties. |
| 5 | `fe.loc.Probation.Probation` L64 | Перенесено | [logic::probation_probation](../crates/remains-logic/src/native/stage_five/world.rs#L79) | Rust implementation with shared game objects. |
| 5 | `fe.loc.Trap.Trap` L26 | Сгенерировано | [logic::Trap_Trap](../crates/remains-logic/src/level_five/block_10.rs#L326) | Native control flow with dynamic properties. |
| 5 | `fe.loc.Trap.Trap` L26 | Перенесено | [logic::trap_trap](../crates/remains-logic/src/native/stage_five/world.rs#L278) | Rust implementation with shared game objects. |
| 5 | `fe.serv.Interact.setDoor` L1399 | Сгенерировано | [logic::Interact_setDoor](../crates/remains-logic/src/level_five/block_10.rs#L797) | Native control flow with dynamic properties. |
| 5 | `fe.serv.Interact.setDoor` L1399 | Перенесено | [logic::interact_set_door](../crates/remains-logic/src/native/stage_five/world.rs#L675) | Rust implementation with shared game objects. |
| 5 | `fe.serv.Interact.update` L662 | Сгенерировано | [logic::Interact_update](../crates/remains-logic/src/level_five/block_10.rs#L512) | Native control flow with dynamic properties. |
| 5 | `fe.serv.Interact.update` L662 | Перенесено | [logic::interact_update](../crates/remains-logic/src/native/stage_five/world.rs#L404) | Rust implementation with shared game objects. |
| 5 | `fe.serv.Item.Item` L121 | Сгенерировано | [logic::Item_Item](../crates/remains-logic/src/level_five/block_10.rs#L836) | Native control flow with dynamic properties. |
| 5 | `fe.serv.Item.Item` L121 | Перенесено | [logic::item_item](../crates/remains-logic/src/native/stage_five/world.rs#L702) | Rust implementation with shared game objects. |
| 5 | `fe.serv.Item.checkAuto` L385 | Сгенерировано | [logic::Item_checkAuto](../crates/remains-logic/src/level_five/block_10.rs#L1518) | Native control flow with dynamic properties. |
| 5 | `fe.serv.Item.checkAuto` L385 | Перенесено | [logic::item_check_auto](../crates/remains-logic/src/native/stage_five/world.rs#L1131) | Rust implementation with shared game objects. |
| 5 | `fe.unit.Armor.Armor` L88 | Сгенерировано | [logic::Armor_Armor](../crates/remains-logic/src/level_five/block_11.rs#L5) | Native control flow with dynamic properties. |
| 5 | `fe.unit.Armor.Armor` L88 | Перенесено | [logic::armor_armor](../crates/remains-logic/src/native/stage_five/equipment.rs#L4) | Rust implementation with shared game objects. |
| 5 | `fe.unit.Armor.upgrade` L359 | Сгенерировано | [logic::Armor_upgrade](../crates/remains-logic/src/level_five/block_11.rs#L219) | Native control flow with dynamic properties. |
| 5 | `fe.unit.Armor.upgrade` L359 | Перенесено | [logic::armor_upgrade](../crates/remains-logic/src/native/stage_five/equipment.rs#L200) | Rust implementation with shared game objects. |
| 5 | `fe.unit.Invent.favItem` L914 | Сгенерировано | [logic::Invent_favItem](../crates/remains-logic/src/level_five/block_11.rs#L637) | Native control flow with dynamic properties. |
| 5 | `fe.unit.Invent.favItem` L914 | Перенесено | [logic::invent_fav_item](../crates/remains-logic/src/native/stage_five/equipment.rs#L436) | Rust implementation with shared game objects. |
| 5 | `fe.unit.Invent.nextItem` L118 | Сгенерировано | [logic::Invent_nextItem](../crates/remains-logic/src/level_five/block_11.rs#L267) | Native control flow with dynamic properties. |
| 5 | `fe.unit.Invent.nextItem` L118 | Перенесено | [logic::invent_next_item](../crates/remains-logic/src/native/stage_five/equipment.rs#L237) | Rust implementation with shared game objects. |
| 5 | `fe.unit.Invent.repWeapon` L856 | Сгенерировано | [logic::Invent_repWeapon](../crates/remains-logic/src/level_five/block_11.rs#L343) | Native control flow with dynamic properties. |
| 5 | `fe.unit.Invent.repWeapon` L856 | Перенесено | [logic::invent_rep_weapon](../crates/remains-logic/src/native/stage_five/equipment.rs#L264) | Rust implementation with shared game objects. |
| 5 | `fe.unit.Invent.repairWeapon` L876 | Сгенерировано | [logic::Invent_repairWeapon](../crates/remains-logic/src/level_five/block_11.rs#L451) | Native control flow with dynamic properties. |
| 5 | `fe.unit.Invent.repairWeapon` L876 | Перенесено | [logic::invent_repair_weapon](../crates/remains-logic/src/native/stage_five/equipment.rs#L320) | Rust implementation with shared game objects. |
| 5 | `fe.unit.Invent.retMass` L1503 | Сгенерировано | [logic::Invent_retMass](../crates/remains-logic/src/level_five/block_11.rs#L918) | Native control flow with dynamic properties. |
| 5 | `fe.unit.Invent.retMass` L1503 | Перенесено | [logic::invent_ret_mass](../crates/remains-logic/src/native/stage_five/equipment.rs#L623) | Rust implementation with shared game objects. |
| 5 | `fe.unit.Pers.addSkill` L1191 | Сгенерировано | [logic::Pers_addSkill](../crates/remains-logic/src/level_five/block_12.rs#L5) | Native control flow with dynamic properties. |
| 5 | `fe.unit.Pers.addSkill` L1191 | Перенесено | [logic::pers_add_skill](../crates/remains-logic/src/native/stage_five/units.rs#L4) | Rust implementation with shared game objects. |
| 5 | `fe.unit.Pers.repTex` L2391 | Сгенерировано | [logic::Pers_repTex](../crates/remains-logic/src/level_five/block_12.rs#L225) | Native control flow with dynamic properties. |
| 5 | `fe.unit.Pers.repTex` L2391 | Перенесено | [logic::pers_rep_tex](../crates/remains-logic/src/native/stage_five/units.rs#L143) | Rust implementation with shared game objects. |
| 5 | `fe.unit.Pers.trauma` L1629 | Сгенерировано | [logic::Pers_trauma](../crates/remains-logic/src/level_five/block_12.rs#L164) | Native control flow with dynamic properties. |
| 5 | `fe.unit.Pers.trauma` L1629 | Перенесено | [logic::pers_trauma](../crates/remains-logic/src/native/stage_five/units.rs#L97) | Rust implementation with shared game objects. |
| 5 | `fe.unit.Unit.expl` L4423 | Сгенерировано | [logic::Unit_expl](../crates/remains-logic/src/level_five/block_12.rs#L445) | Native control flow with dynamic properties. |
| 5 | `fe.unit.Unit.expl` L4423 | Перенесено | [logic::unit_expl](../crates/remains-logic/src/native/stage_five/units.rs#L297) | Rust implementation with shared game objects. |
| 5 | `fe.unit.Unit.heal` L4032 | Сгенерировано | [logic::Unit_heal](../crates/remains-logic/src/level_five/block_12.rs#L354) | Native control flow with dynamic properties. |
| 5 | `fe.unit.Unit.heal` L4032 | Перенесено | [logic::unit_heal](../crates/remains-logic/src/native/stage_five/units.rs#L242) | Rust implementation with shared game objects. |
| 5 | `fe.unit.Unit.setNull` L1697 | Сгенерировано | [logic::Unit_setNull](../crates/remains-logic/src/level_five/block_12.rs#L268) | Native control flow with dynamic properties. |
| 5 | `fe.unit.Unit.setNull` L1697 | Перенесено | [logic::unit_set_null](../crates/remains-logic/src/native/stage_five/units.rs#L185) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitAIRobot.alarma` L134 | Сгенерировано | [logic::UnitAIRobot_alarma](../crates/remains-logic/src/level_five/block_13.rs#L5) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitAIRobot.alarma` L134 | Перенесено | [logic::unit_ai_robot_alarma](../crates/remains-logic/src/native/stage_five/enemies.rs#L4) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitAlicorn.alarma` L431 | Сгенерировано | [logic::UnitAlicorn_alarma](../crates/remains-logic/src/level_five/block_13.rs#L108) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitAlicorn.alarma` L431 | Перенесено | [logic::unit_alicorn_alarma](../crates/remains-logic/src/native/stage_five/enemies.rs#L64) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitAlicorn.budilo` L386 | Сгенерировано | [logic::UnitAlicorn_budilo](../crates/remains-logic/src/level_five/block_13.rs#L57) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitAlicorn.budilo` L386 | Перенесено | [logic::unit_alicorn_budilo](../crates/remains-logic/src/native/stage_five/enemies.rs#L37) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitAlicorn.getXmlParam` L231 | Сгенерировано | [logic::UnitAlicorn_getXmlParam](../crates/remains-logic/src/level_five/block_13.rs#L48) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitAlicorn.getXmlParam` L231 | Перенесено | [logic::unit_alicorn_get_xml_param](../crates/remains-logic/src/native/stage_five/enemies.rs#L30) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitAnt.getXmlParam` L75 | Сгенерировано | [logic::UnitAnt_getXmlParam](../crates/remains-logic/src/level_five/block_13.rs#L158) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitAnt.getXmlParam` L75 | Перенесено | [logic::unit_ant_get_xml_param](../crates/remains-logic/src/native/stage_five/enemies.rs#L97) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitBloat.getXmlParam` L83 | Сгенерировано | [logic::UnitBloat_getXmlParam](../crates/remains-logic/src/level_five/block_13.rs#L167) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitBloat.getXmlParam` L83 | Перенесено | [logic::unit_bloat_get_xml_param](../crates/remains-logic/src/native/stage_five/enemies.rs#L104) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitDamager.getXmlParam` L197 | Сгенерировано | [logic::UnitDamager_getXmlParam](../crates/remains-logic/src/level_five/block_13.rs#L254) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitDamager.getXmlParam` L197 | Перенесено | [logic::unit_damager_get_xml_param](../crates/remains-logic/src/native/stage_five/enemies.rs#L174) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitDron.alarma` L142 | Сгенерировано | [logic::UnitDron_alarma](../crates/remains-logic/src/level_five/block_13.rs#L315) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitDron.alarma` L142 | Перенесено | [logic::unit_dron_alarma](../crates/remains-logic/src/native/stage_five/enemies.rs#L218) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitHellhound.getXmlParam` L53 | Сгенерировано | [logic::UnitHellhound_getXmlParam](../crates/remains-logic/src/level_five/block_13.rs#L334) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitHellhound.getXmlParam` L53 | Перенесено | [logic::unit_hellhound_get_xml_param](../crates/remains-logic/src/native/stage_five/enemies.rs#L235) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitPet.heal` L162 | Сгенерировано | [logic::UnitPet_heal](../crates/remains-logic/src/level_five/block_12.rs#L489) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitPet.heal` L162 | Перенесено | [logic::unit_pet_heal](../crates/remains-logic/src/native/stage_five/units.rs#L341) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitPet.resurrect` L522 | Сгенерировано | [logic::UnitPet_resurrect](../crates/remains-logic/src/level_five/block_12.rs#L578) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitPet.resurrect` L522 | Перенесено | [logic::unit_pet_resurrect](../crates/remains-logic/src/native/stage_five/units.rs#L395) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitPlayer.chSloy` L4084 | Сгенерировано | [logic::UnitPlayer_chSloy](../crates/remains-logic/src/level_five/block_14.rs#L406) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitPlayer.chSloy` L4084 | Перенесено | [logic::unit_player_ch_sloy](../crates/remains-logic/src/native/stage_five/player.rs#L228) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitPlayer.changePaintWeapon` L3660 | Сгенерировано | [logic::UnitPlayer_changePaintWeapon](../crates/remains-logic/src/level_five/block_14.rs#L320) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitPlayer.changePaintWeapon` L3660 | Перенесено | [logic::unit_player_change_paint_weapon](../crates/remains-logic/src/native/stage_five/player.rs#L182) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitPlayer.changeSpell` L3852 | Сгенерировано | [logic::UnitPlayer_changeSpell](../crates/remains-logic/src/level_five/block_14.rs#L361) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitPlayer.changeSpell` L3852 | Перенесено | [logic::unit_player_change_spell](../crates/remains-logic/src/native/stage_five/player.rs#L207) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitPlayer.heal` L3151 | Сгенерировано | [logic::UnitPlayer_heal](../crates/remains-logic/src/level_five/block_14.rs#L145) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitPlayer.heal` L3151 | Перенесено | [logic::unit_player_heal](../crates/remains-logic/src/native/stage_five/player.rs#L116) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitPlayer.inLoc` L615 | Сгенерировано | [logic::UnitPlayer_inLoc](../crates/remains-logic/src/level_five/block_14.rs#L5) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitPlayer.inLoc` L615 | Перенесено | [logic::unit_player_in_loc](../crates/remains-logic/src/native/stage_five/player.rs#L4) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitProtect.setHero` L38 | Сгенерировано | [logic::UnitProtect_setHero](../crates/remains-logic/src/level_five/block_13.rs#L348) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitProtect.setHero` L38 | Перенесено | [logic::unit_protect_set_hero](../crates/remains-logic/src/native/stage_five/enemies.rs#L247) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitRaider.alarma` L486 | Сгенерировано | [logic::UnitRaider_alarma](../crates/remains-logic/src/level_five/block_13.rs#L520) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitRaider.alarma` L486 | Перенесено | [logic::unit_raider_alarma](../crates/remains-logic/src/native/stage_five/enemies.rs#L398) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitRaider.getXmlParam` L298 | Сгенерировано | [logic::UnitRaider_getXmlParam](../crates/remains-logic/src/level_five/block_13.rs#L364) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitRaider.getXmlParam` L298 | Перенесено | [logic::unit_raider_get_xml_param](../crates/remains-logic/src/native/stage_five/enemies.rs#L259) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitSpriteBot.alarma` L72 | Сгенерировано | [logic::UnitSpriteBot_alarma](../crates/remains-logic/src/level_five/block_13.rs#L577) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitSpriteBot.alarma` L72 | Перенесено | [logic::unit_sprite_bot_alarma](../crates/remains-logic/src/native/stage_five/enemies.rs#L438) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitTrigger.getXmlParam` L105 | Сгенерировано | [logic::UnitTrigger_getXmlParam](../crates/remains-logic/src/level_five/block_13.rs#L596) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitTrigger.getXmlParam` L105 | Перенесено | [logic::unit_trigger_get_xml_param](../crates/remains-logic/src/native/stage_five/enemies.rs#L455) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitTurret.findCel` L525 | Сгенерировано | [logic::UnitTurret_findCel](../crates/remains-logic/src/level_five/block_13.rs#L737) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitTurret.findCel` L525 | Перенесено | [logic::unit_turret_find_cel](../crates/remains-logic/src/native/stage_five/enemies.rs#L554) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitTurret.setPos` L334 | Сгенерировано | [logic::UnitTurret_setPos](../crates/remains-logic/src/level_five/block_13.rs#L684) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitTurret.setPos` L334 | Перенесено | [logic::unit_turret_set_pos](../crates/remains-logic/src/native/stage_five/enemies.rs#L526) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitVortex.alarma` L85 | Сгенерировано | [logic::UnitVortex_alarma](../crates/remains-logic/src/level_five/block_13.rs#L882) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitVortex.alarma` L85 | Перенесено | [logic::unit_vortex_alarma](../crates/remains-logic/src/native/stage_five/enemies.rs#L614) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitZombie.alarma` L328 | Сгенерировано | [logic::UnitZombie_alarma](../crates/remains-logic/src/level_five/block_13.rs#L1041) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitZombie.alarma` L328 | Перенесено | [logic::unit_zombie_alarma](../crates/remains-logic/src/native/stage_five/enemies.rs#L735) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitZombie.getXmlParam` L144 | Сгенерировано | [logic::UnitZombie_getXmlParam](../crates/remains-logic/src/level_five/block_13.rs#L901) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitZombie.getXmlParam` L144 | Перенесено | [logic::unit_zombie_get_xml_param](../crates/remains-logic/src/native/stage_five/enemies.rs#L631) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitZombie.initBurn` L401 | Сгенерировано | [logic::UnitZombie_initBurn](../crates/remains-logic/src/level_five/block_13.rs#L1101) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitZombie.initBurn` L401 | Перенесено | [logic::unit_zombie_init_burn](../crates/remains-logic/src/native/stage_five/enemies.rs#L773) | Rust implementation with shared game objects. |
| 5 | `fe.unit.UnitZombie.setPos` L192 | Сгенерировано | [logic::UnitZombie_setPos](../crates/remains-logic/src/level_five/block_13.rs#L970) | Native control flow with dynamic properties. |
| 5 | `fe.unit.UnitZombie.setPos` L192 | Перенесено | [logic::unit_zombie_set_pos](../crates/remains-logic/src/native/stage_five/enemies.rs#L683) | Rust implementation with shared game objects. |
| 5 | `fe.weapon.WThrow.attack` L70 | Сгенерировано | [logic::WThrow_attack](../crates/remains-logic/src/level_five/block_15.rs#L5) | Native control flow with dynamic properties. |
| 5 | `fe.weapon.WThrow.attack` L70 | Перенесено | [logic::w_throw_attack](../crates/remains-logic/src/native/stage_five/weapons.rs#L4) | Rust implementation with shared game objects. |
| 5 | `fe.weapon.Weapon.Weapon` L328 | Сгенерировано | [logic::Weapon_Weapon](../crates/remains-logic/src/level_five/block_15.rs#L114) | Native control flow with dynamic properties. |
| 5 | `fe.weapon.Weapon.Weapon` L328 | Перенесено | [logic::weapon_weapon](../crates/remains-logic/src/native/stage_five/weapons.rs#L75) | Rust implementation with shared game objects. |
| 5 | `fe.weapon.Weapon.checkAvail` L1365 | Сгенерировано | [logic::Weapon_checkAvail](../crates/remains-logic/src/level_five/block_15.rs#L182) | Native control flow with dynamic properties. |
| 5 | `fe.weapon.Weapon.checkAvail` L1365 | Перенесено | [logic::weapon_check_avail](../crates/remains-logic/src/native/stage_five/weapons.rs#L128) | Rust implementation with shared game objects. |
| 5 | `fe.weapon.Weapon.unloadWeapon` L1811 | Сгенерировано | [logic::Weapon_unloadWeapon](../crates/remains-logic/src/level_five/block_15.rs#L248) | Native control flow with dynamic properties. |
| 5 | `fe.weapon.Weapon.unloadWeapon` L1811 | Перенесено | [logic::weapon_unload_weapon](../crates/remains-logic/src/native/stage_five/weapons.rs#L155) | Rust implementation with shared game objects. |
| 5 | `fe.weapon.Weapon.updVariant` L895 | Сгенерировано | [logic::Weapon_updVariant](../crates/remains-logic/src/level_five/block_15.rs#L137) | Native control flow with dynamic properties. |
| 5 | `fe.weapon.Weapon.updVariant` L895 | Перенесено | [logic::weapon_upd_variant](../crates/remains-logic/src/native/stage_five/weapons.rs#L96) | Rust implementation with shared game objects. |
| 5 | `fe.weapon.Weapon.write` L2015 | Сгенерировано | [logic::Weapon_write](../crates/remains-logic/src/level_five/block_15.rs#L368) | Native control flow with dynamic properties. |
| 5 | `fe.weapon.Weapon.write` L2015 | Перенесено | [logic::weapon_write](../crates/remains-logic/src/native/stage_five/weapons.rs#L201) | Rust implementation with shared game objects. |
| 6 | `fe.graph.Grafon.drawLoc` L357 | Частично | [import::lights](../crates/remains-import/src/player/scenery.rs#L229) | Static light overlays from the corresponding back_*_l clips. No dynamic occlusion. |
| 6 | `fe.graph.Grafon.drawLoc` L357 | Частично | [import::compose](../crates/remains-import/src/textures.rs#L301) | Material fills, back objects, layered stair and ladder clips. Border masks pending. |
| 6 | `fe.inter.Camera.calc` L162 | Частично | [client::tick](../crates/remains-client/src/camera.rs#L18) | Player tracking, small upward motion damping and vertical offset. Aim and shake pending. |
| 6 | `fe.inter.Camera.setLoc` L70 | Частично | [client::enter](../crates/remains-client/src/camera.rs#L12) | Recenter at spawn and room transitions. The opening land uses fixed dimensions. |
| 6 | `fe.loc.Box.checkWater` L1144 | Частично | [sim::tick](../crates/remains-sim/src/objects.rs#L43) | Physical motion, excluding levitation, damage and effects. |
| 6 | `fe.loc.Box.run` L969 | Частично | [sim::run](../crates/remains-sim/src/objects.rs#L75) | Solid cells, one-way tops and resting boxes. |
| 7 | `fe.unit.Pers.invMassParam` L2077 | Частично | [sim::burden](../crates/remains-sim/src/pers.rs#L29) | Movement thresholds outside base and training rooms. |
| 7 | `fe.unit.UnitPlayer.animate` L4148 | Частично | [client::advance](../crates/remains-client/src/animation.rs#L43) | Locomotion and stance changes. No combat, aim or idle variants. |
| 10 | `fe.unit.Unit.checkWater` L2627 | Частично | [sim::check_water](../crates/remains-sim/src/terrain.rs#L17) | Two immersion probes. Oxygen and hazards pending. |
| 15 | `fe.loc.Land.gotoLoc` L1303 | Частично | [sim::tick_land](../crates/remains-sim/src/travel.rs#L76) | Open XY exits only. Doors and scripted restrictions pending. |
| 15 | `fe.unit.Unit.run` L2029 | Частично | [sim::run](../crates/remains-sim/src/lib.rs#L640) | Substeps and axis resolution for the player. |
| 15 | `fe.unit.Unit.step` L1761 | Частично | [sim::tick](../crates/remains-sim/src/lib.rs#L239) | Fixed player tick only, no entity scheduling or effects. |
| 15 | `fe.unit.UnitPlayer.outLoc` L540 | Частично | [sim::tick_land](../crates/remains-sim/src/travel.rs#L76) | Open XY exits only. Doors and scripted restrictions pending. |
| 17 | `fe.unit.UnitPlayer.UnitPlayer` L329 | Частично | [import::load](../crates/remains-import/src/player/mod.rs#L275) | Base visual only, loaded from the local SWF. |
| 18 | `fe.loc.Box.Box` L118 | Частично | [import::definition](../crates/remains-import/src/objects.rs#L33) | Physical definitions. Random contents and scripts pending. |
| 18 | `fe.loc.Box.step` L534 | Частично | [sim::tick](../crates/remains-sim/src/objects.rs#L43) | Physical motion, excluding levitation, damage and effects. |
| 18 | `fe.unit.UnitPlayer.control` L2078 | Частично | [sim::control](../crates/remains-sim/src/lib.rs#L431) | Movement, dash and flight. Special abilities and equipment effects pending. |
| 18 | `fe.unit.UnitPlayer.control` L2078 | Частично | [sim::climb](../crates/remains-sim/src/terrain.rs#L89) | Ladder alignment, ascent, descent and release. |
| 19 | `fe.loc.Location.createObj` L1980 | Частично | [import::placement](../crates/remains-import/src/objects.rs#L75) | Fixed XML placements of Box objects. |
| 19 | `fe.loc.Location.preStep` L2203 | Частично | [sim::spawn](../crates/remains-sim/src/objects.rs#L190) | Settle the room before the first visible frame. |
| 19 | `fe.loc.Location.step` L3347 | Частично | [sim::step_objects](../crates/remains-sim/src/lib.rs#L271) | Resolve the player's weight before stepping boxes. |
| 19 | `fe.unit.UnitPlayer.actions` L891 | Частично | [sim::actions](../crates/remains-sim/src/lib.rs#L394) | Dash cooldown and movement stamina. |
| 22 | `fe.loc.Land.buildSpecifLand` L684 | Частично | [import::placed_rooms](../crates/remains-import/src/lib.rs#L141) | Fixed opening rooms. No procedural generation. |
| 26 | `fe.World.step` L1227 | Частично | [sim::tick](../crates/remains-sim/src/lib.rs#L239) | Fixed player tick only, no entity scheduling or effects. |

## В плане

- Уровень 9 · `fe.unit.UnitPlayer.changeArmor` L3748 — Выбор слоёв экипировки
- Уровень 22 · `fe.loc.Location.setObjects` L1012 — Объекты и триггеры комнаты

## Обновление

Над функцией Rust поставьте строку вида `// @as3 partial fe.unit.Unit.run | Player motion only.` Имена методов разделяются пробелами. Допустимы `partial`, `ported`, `verified`. Статус `generated` выставляет генератор уровней 1–5. Для `verified` укажите проверку в комментарии. Перенесённые задачи удалите из NEXT в генераторе.

После `cargo fmt` запустите `python tools/porting_map.py`. Опция `--check` проверяет актуальность без записи. Требуются Python 3.9+ и [локальная выгрузка FFDec](extraction.md). Для сборки клиента они не нужны.

## Указатель классов

В скобках указано число методов с реализацией в Rust и общее число методов. Раскройте класс для поиска оставшихся методов.

<details><summary>fe.AllData (1/1)</summary>

- **Перенесено** — `AllData`

</details>

<details><summary>fe.GameData (1/1)</summary>

- **Перенесено** — `GameData`

</details>

<details><summary>fe.MainMenu (26/42)</summary>

- **Перенесено** — `mainMenuOn`, `mainMenuOff`, `funNewGame`, `funOver`, `funOut`, `setLangButtons`, `setMainButton`, `setMenuSize`, `setScrollInfo`, `mainLoadOff`, `funLoadCancel`, `funLoadFile`, `selectHandler`, `mainNewOn`, `mainNewOff`, `funAdv`, `funAdvR`, `funNewCancel`, `funNewDif`, `updNewMode`, `infoMode`, `infoOpt`, `showButtons`, `funAbout`, `funAboutOk`, `log`
- **Без отметки** — `MainMenu`, `funLoadGame`, `funContGame`, `setMainLang`, `resizeDisplay`, `mainLoadOn`, `funLoadSlot`, `funOverSlot`, `completeHandler`, `funNewOk`, `funNewVid`, `funVidOk`, `funOpt`, `funLang`, `step`, `mainStep`

</details>

<details><summary>fe.Obj (22/22)</summary>

- **Перенесено** — `Obj`, `setArmor`, `setMorda`, `setColor`, `setVisible`, `setEye`, `setHair`, `remVisual`, `setVisState`, `die`, `checkStay`, `getRasst2`, `save`, `command`, `ggModum`, `err`, `norma`, `bindMove`, `copy`, `udarBullet`, `areaTest`, `locout`

</details>

<details><summary>fe.Pt (6/6)</summary>

- **Перенесено** — `Pt`, `addVisual`, `remVisual`, `setNull`, `err`, `step`

</details>

<details><summary>fe.Res (18/18)</summary>

- **Перенесено** — `Res`, `istxt`, `txt`, `guiText`, `pipText`, `messText`, `advText`, `repText`, `namesArr`, `lpName`, `getDate`, `numb`, `addKeys`, `formatText`, `gameTime`, `rainbow`, `getVis`, `getClass`

</details>

<details><summary>fe.Snd (18/18)</summary>

- **Перенесено** — `Snd`, `save`, `load`, `pan`, `initSnd`, `loadMusic`, `onIOError`, `mmLoaded`, `musicLoaded`, `resLoaded`, `combatMusic`, `playMusic`, `stopMusic`, `updateMusicVol`, `ps`, `pshum`, `resetShum`, `step`

</details>

<details><summary>fe.TextLoader (4/4)</summary>

- **Перенесено** — `TextLoader`, `onCompleteLoadText`, `onErrorLoadText`, `funProgress`

</details>

<details><summary>fe.World (19/40)</summary>

- **Частично** — `step`
- **Перенесено** — `onCompleteLoadLang`, `onErrorLoadLang`, `initLangs`, `textsLoadOk`, `roomsLoadOk`, `consolOnOff`, `exitLand`, `cur`, `quake`, `possiblyOut`, `showError`, `time___metr`, `gc`, `setLoadScreen`, `getLoadScreen`, `waitLoadClick`, `offLoadScreen`, `getSave`
- **Без отметки** — `World`, `defuxLang`, `init2`, `onDeactivate`, `resizeScreen`, `newGame`, `newGame1`, `newGame2`, `loadGame`, `ativateLand`, `ativateLoc`, `redrawLoc`, `exitStep`, `ggDieStep`, `showScene`, `unshowScene`, `endgame`, `saveToObj`, `saveGame`, `saveConfig`, `weaponWrite`

</details>

<details><summary>fe.graph.BackObj (2/2)</summary>

- **Перенесено** — `BackObj`, `onoff`

</details>

<details><summary>fe.graph.Displ (2/2)</summary>

- **Перенесено** — `Displ`, `anim`

</details>

<details><summary>fe.graph.Emitter (4/4)</summary>

- **Перенесено** — `Emitter`, `init`, `emit`, `cast`

</details>

<details><summary>fe.graph.GrLoader (3/3)</summary>

- **Перенесено** — `GrLoader`, `funLoaded`, `funProgress`

</details>

<details><summary>fe.graph.Grafon (23/25)</summary>

- **Частично** — `drawLoc`
- **Перенесено** — `Grafon`, `checkLoaded`, `allProgress`, `createCursors`, `createCursor`, `getObj`, `drawFon`, `setFonSize`, `warShadow`, `setLight`, `drawAllObjs`, `drawBackWall`, `setMCT`, `drawKusok`, `getSpriteList`, `drawSats`, `onSats`, `drawWater`, `decal`, `gwall`, `paint`, `specEffect`
- **Без отметки** — `tileDie`, `dyrka`

</details>

<details><summary>fe.graph.Material (1/1)</summary>

- **Перенесено** — `Material`

</details>

<details><summary>fe.graph.Part (6/6)</summary>

- **Перенесено** — `Part`, `setNull`, `initBlit`, `blit`, `initVis`, `step`

</details>

<details><summary>fe.inter.Appear (18/22)</summary>

- **Перенесено** — `setLang`, `detach`, `funcOn`, `funcOff`, `buttonCancel`, `buttonDef`, `setColors`, `setTransforms`, `save`, `load`, `colorToTransform`, `setRGB`, `chColor`, `changeHandler`, `openHandler`, `changeHair1`, `chBut`, `setColor`
- **Без отметки** — `Appear`, `attach`, `buttonOk`, `saveOst`

</details>

<details><summary>fe.inter.Camera (5/5)</summary>

- **Частично** — `setLoc`, `calc`
- **Перенесено** — `Camera`, `setKoord`, `setZoom`

</details>

<details><summary>fe.inter.Consol (3/6)</summary>

- **Перенесено** — `Consol`, `onButClose`, `off`
- **Без отметки** — `onKeyboardDownEvent`, `onButEnter`, `analis`

</details>

<details><summary>fe.inter.Ctr (23/24)</summary>

- **Перенесено** — `Ctr`, `clearAll`, `setKeyboard`, `step`, `updateKeys`, `gotoDef`, `save`, `load`, `checkKey`, `retKey`, `permissKey`, `requestKey`, `requestOk`, `onMouseMove1`, `onMouseDown1`, `onMouseUp1`, `onRightMouse`, `onRightMouseDown1`, `onRightMouseUp1`, `onMiddleMouseDown1`, `onMiddleMouseUp1`, `onMouseWheel1`, `onKeyboardUpEvent`
- **Без отметки** — `onKeyboardDownEvent`

</details>

<details><summary>fe.inter.GUI (35/44)</summary>

- **Перенесено** — `GUI`, `resizeScreen`, `showSelector`, `setFavs`, `setStatus`, `setSelector`, `hpBarOnOff`, `allOff`, `setHolder`, `setWeapon`, `setOd`, `setItems`, `setHp`, `setVisibility`, `setMana`, `setXp`, `setOtstup`, `setPet`, `setTopText`, `setEffects`, `setCelObj`, `dif`, `diflock`, `setAll`, `showPortCel`, `infoText`, `infoEffText`, `remStr`, `messText`, `hpBarBoss`, `scrollClick`, `dialText`, `impMess`, `critHP`, `setSats`
- **Без отметки** — `unshowSelector`, `allOn`, `offCelObj`, `bulb`, `floatText`, `informText`, `dialog`, `showHelp`, `step`

</details>

<details><summary>fe.inter.PipBuck (19/24)</summary>

- **Перенесено** — `updateLang`, `pageClick`, `setButtons`, `snd`, `resizeScreen`, `supply`, `setPage`, `assignKey`, `helpShow`, `helpUnshow`, `massShow`, `massUnshow`, `setRPanel`, `ritem1`, `ritem2`, `ritem3`, `med`, `setArmor`, `step`
- **Без отметки** — `PipBuck`, `toNormalMode`, `pipClose`, `onoff`, `allItems`

</details>

<details><summary>fe.inter.PipPage (35/37)</summary>

- **Перенесено** — `PipPage`, `setStyle`, `yel`, `red`, `pink`, `mass`, `blue`, `addVar`, `effStr`, `updateLang`, `page2Click`, `setButtons`, `setStatus`, `setSubPages`, `setSigns`, `setStatItem`, `statInfo`, `itemClick`, `itemRightClick`, `setStatItems`, `setIco`, `craftInfo`, `infoQuest`, `factor`, `setTopText`, `checkQuest`, `initCats`, `setCats`, `selCatEvent`, `selCat`, `checkCat`, `statScroll`, `onMouseWheel1`, `scroll`, `step`
- **Без отметки** — `infoStr`, `infoItem`

</details>

<details><summary>fe.inter.PipPageApp (0/4)</summary>

- **Без отметки** — `PipPageApp`, `funVidOk`, `funVidCancel`, `setSubPages`

</details>

<details><summary>fe.inter.PipPageInfo (15/19)</summary>

- **Перенесено** — `setSubPages`, `isKol`, `setStatItem`, `getParam`, `vulner`, `itemClick`, `onMouseDown`, `onMouseUp`, `funZoomP`, `funZoomM`, `funCenter`, `setMapSize`, `scroll`, `funWMapClick`, `funWMapOver`
- **Без отметки** — `PipPageInfo`, `statInfo`, `infoUnit`, `transOk`

</details>

<details><summary>fe.inter.PipPageInv (3/11)</summary>

- **Перенесено** — `setStatItem`, `buttonOk`, `step`
- **Без отметки** — `PipPageInv`, `setSubPages`, `showBottext`, `statInfo`, `itemClick`, `itemRightClick`, `assignKey`, `showH`

</details>

<details><summary>fe.inter.PipPageMed (3/7)</summary>

- **Перенесено** — `setStatItem`, `statInfo`, `showBottext`
- **Без отметки** — `PipPageMed`, `setSubPages`, `page2Click`, `itemClick`

</details>

<details><summary>fe.inter.PipPageOpt (10/18)</summary>

- **Перенесено** — `saveObj`, `showSaveInfo`, `setStatItem`, `setVisKey`, `showSetKey`, `unshowSetKey`, `setStatus`, `optScroll`, `selectHandler`, `completeHandler`
- **Без отметки** — `PipPageOpt`, `setSubPages`, `updateLang`, `optCheck`, `itemClick`, `transOk`, `gotoDef`, `statInfo`

</details>

<details><summary>fe.inter.PipPageStat (6/12)</summary>

- **Перенесено** — `setSigns`, `setStatItem`, `selSkill`, `unselSkill`, `showBottext`, `gotoDef`
- **Без отметки** — `PipPageStat`, `setSubPages`, `statInfo`, `itemClick`, `itemRightClick`, `transOk`

</details>

<details><summary>fe.inter.PipPageVault (3/13)</summary>

- **Перенесено** — `setStatItem`, `nsClick`, `checkAmmo`
- **Без отметки** — `PipPageVault`, `setSubPages`, `showBottext`, `statInfo`, `chKol`, `nsCh`, `itemClick`, `itemRightClick`, `sbrosHlam`, `transOk`

</details>

<details><summary>fe.inter.PipPageVend (5/17)</summary>

- **Перенесено** — `showBottext`, `setStatItem`, `selBuy`, `unselBuy`, `nsClick`
- **Без отметки** — `PipPageVend`, `setSubPages`, `setSigns`, `page2Click`, `statInfo`, `nsCh`, `itemClick`, `itemRightClick`, `transOk`, `trade`, `sell`, `sellAll`

</details>

<details><summary>fe.inter.PipPageWork (4/8)</summary>

- **Перенесено** — `setSubPages`, `setStatItem`, `showBottext`, `checkScheme`
- **Без отметки** — `PipPageWork`, `statInfo`, `minusCraftComp`, `itemClick`

</details>

<details><summary>fe.inter.Sats (13/17)</summary>

- **Перенесено** — `Sats`, `step2`, `clearAll`, `setCel`, `getReady`, `act`, `getPrec`, `drawUnit`, `mOver`, `mOut`, `offUnits`, `getUnits`, `trass`
- **Без отметки** — `onoff`, `step`, `unsetCel`, `mMove`

</details>

<details><summary>fe.inter.SatsCel (3/3)</summary>

- **Перенесено** — `SatsCel`, `remove`, `run`

</details>

<details><summary>fe.inter.Stand (7/16)</summary>

- **Перенесено** — `createWeaponLists`, `createArtList`, `createArmorList`, `showWeapon`, `setButtons`, `itemOut`, `resizeScreen`
- **Без отметки** — `Stand`, `standClose`, `standBut`, `showMass`, `showWeaponList`, `itemClick`, `itemOver`, `itemOver2`, `onoff`

</details>

<details><summary>fe.loc.Area (4/8)</summary>

- **Перенесено** — `Area`, `save`, `setSize`, `setLift`
- **Без отметки** — `command`, `step`, `damTiles`, `teleport`

</details>

<details><summary>fe.loc.Bonus (3/5)</summary>

- **Перенесено** — `Bonus`, `setSize`, `save`
- **Без отметки** — `step`, `take`

</details>

<details><summary>fe.loc.Box (20/29)</summary>

- **Частично** — `Box`, `step`, `run`, `checkWater`
- **Перенесено** — `save`, `addVisual`, `setNull`, `remVisual`, `setVisState`, `initDoor`, `setDoor`, `attDoor`, `attMoln`, `forces`, `checkShelf`, `collisionAll`, `bindMove`, `runVis`, `sound`, `collisionTile`
- **Без отметки** — `command`, `udarBullet`, `damage`, `die`, `attDrop`, `checkStay`, `bindUnit`, `initFun`, `funGenerator`

</details>

<details><summary>fe.loc.CheckPoint (3/10)</summary>

- **Перенесено** — `addVisual`, `remVisual`, `save`
- **Без отметки** — `CheckPoint`, `command`, `activate`, `teleport`, `areaActivate`, `deactivate`, `step`

</details>

<details><summary>fe.loc.Form (2/2)</summary>

- **Перенесено** — `setForms`
- **Сверено** — `Form`

</details>

<details><summary>fe.loc.Game (12/25)</summary>

- **Перенесено** — `Game`, `save`, `Encounter`, `beginGame`, `upLandLevel`, `checkTravel`, `addNote`, `setTrigger`, `getLimit`, `addLimit`, `getScript`, `gameTime`
- **Без отметки** — `init`, `changeDif`, `enterToCurLand`, `gotoLand`, `beginMission`, `gotoNextLevel`, `refillVendors`, `addQuest`, `showQuest`, `closeQuest`, `checkQuests`, `incQuests`, `runScript`

</details>

<details><summary>fe.loc.Land (11/26)</summary>

- **Частично** — `buildSpecifLand`, `gotoLoc`
- **Перенесено** — `prepareRooms`, `newLoc`, `setLocDif`, `createMap`, `saveObjs`, `artBabah`, `artStep`, `drawMap`, `getAll`
- **Без отметки** — `Land`, `buildRandomLand`, `buildProbs`, `buildProb`, `newRandomProb`, `newTipLoc`, `newRandomLoc`, `enterLand`, `setGGToSpawnPoint`, `ativateLoc`, `gotoXY`, `gotoProb`, `gotoCheckPoint`, `refill`, `step`

</details>

<details><summary>fe.loc.LandAct (4/4)</summary>

- **Перенесено** — `calcProbs`, `save`, `load`
- **Сверено** — `LandAct`

</details>

<details><summary>fe.loc.LandLoader (3/3)</summary>

- **Перенесено** — `LandLoader`, `onCompleteLoadRooms`, `ioErrorHandler`

</details>

<details><summary>fe.loc.Location (47/74)</summary>

- **Частично** — `createObj`, `preStep`, `step`
- **Перенесено** — `Location`, `addPlayer`, `buildLoc`, `colorFilter`, `setDoor`, `addSignPost`, `addEnSpawn`, `setNoObj`, `mainFrame`, `setKolEn`, `randomUnit`, `randomCid`, `resetUnits`, `isAct`, `addObj`, `remObj`, `getTile`, `getAbsTile`, `collisionUnit`, `isLine`, `tileKontur`, `insKontur`, `uslKontur`, `uslPontur`, `uslBontur`, `rebuild`, `recalcWater`, `testTile`, `drawMap`, `drawMapObj`, `allAct`, `budilo`, `electroCheck`, `robocellActivate`, `earthQuake`, `createHealBonus`, `lightAll`, `lighting`, `lighting2`, `getDist`, `showSign`, `newGrenade`, `remGrenade`, `saveObjs`
- **В плане** — `setObjects`
- **Без отметки** — `setRandomUnits`, `putRandomLoot`, `createUnit`, `createPhoenix`, `createTransmitter`, `createSur`, `createHidden`, `createClouds`, `createCheck`, `createExit`, `createDoorProb`, `createXpBonuses`, `reactivate`, `out`, `hitTile`, `dieTile`, `signal`, `allon`, `alloff`, `enemySpawn`, `waveSpawn`, `gwalls`, `takeXP`, `stepInvis`, `getAll`, `openAllPrize`

</details>

<details><summary>fe.loc.Loot (4/10)</summary>

- **Перенесено** — `addVisual`, `shine`, `checkStay`, `checkShelf`
- **Без отметки** — `Loot`, `toTake`, `take`, `step`, `run`, `checkWater`

</details>

<details><summary>fe.loc.Probation (4/16)</summary>

- **Перенесено** — `Probation`, `checkAllCon`, `checkWave`, `resetWave`
- **Без отметки** — `prepare`, `check`, `closeProb`, `over`, `out`, `showHelp`, `activateProb`, `defaultProb`, `doorsOnOff`, `beginWave`, `createWave`, `step`

</details>

<details><summary>fe.loc.Quest (5/12)</summary>

- **Перенесено** — `save`, `inc`, `isResult`, `showSub`
- **Сверено** — `Quest`
- **Без отметки** — `deposit`, `check`, `chGive`, `chReport`, `isClosed`, `closeSub`, `close`

</details>

<details><summary>fe.loc.Room (1/1)</summary>

- **Сверено** — `Room`

</details>

<details><summary>fe.loc.Tile (10/10)</summary>

- **Перенесено** — `inForm`, `dec`, `hole`, `updVisi`, `setZForm`, `mainFrame`, `getMaxY`, `udar`, `die`
- **Сверено** — `Tile`

</details>

<details><summary>fe.loc.Trap (6/8)</summary>

- **Перенесено** — `Trap`, `getXmlParam`, `addVisual`, `remVisual`, `bindTile`, `die`
- **Без отметки** — `step`, `attKorp`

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

<details><summary>fe.serv.Desintegr (1/2)</summary>

- **Перенесено** — `Desintegr`
- **Без отметки** — `step`

</details>

<details><summary>fe.serv.Interact (12/31)</summary>

- **Перенесено** — `save`, `update`, `getChance`, `setDoor`, `robocellFail`, `needRuna`, `off`, `beginAct`, `move`, `moveTo`, `sound`, `receipt`
- **Без отметки** — `Interact`, `step`, `setAct`, `act`, `actOsn`, `dieCont`, `load`, `explosion`, `discharge`, `alarm`, `alarm2`, `genRobot`, `useRuna`, `allAct`, `shine`, `signal`, `command`, `replic`, `loot`

</details>

<details><summary>fe.serv.Item (7/7)</summary>

- **Перенесено** — `Item`, `itemTip`, `getPrice`, `getMultPrice`, `checkAuto`, `save`, `trade`

</details>

<details><summary>fe.serv.LootGen (4/9)</summary>

- **Перенесено** — `LootGen`, `init`, `getRandom`, `isrnd`
- **Без отметки** — `newLoot`, `lootId`, `lootCont`, `lootDrop`, `replic`

</details>

<details><summary>fe.serv.NPC (7/14)</summary>

- **Перенесено** — `save`, `setInter`, `init`, `trig`, `refresh`, `landing`, `setIco`
- **Без отметки** — `NPC`, `activate`, `pip`, `check`, `setStatus`, `repair`, `patient`

</details>

<details><summary>fe.serv.Script (2/5)</summary>

- **Перенесено** — `Script`, `analiz`
- **Без отметки** — `start`, `step`, `com`

</details>

<details><summary>fe.serv.Vendor (2/5)</summary>

- **Перенесено** — `reset`, `save`
- **Без отметки** — `Vendor`, `setRndBuys`, `refill`

</details>

<details><summary>fe.unit.Armor (6/7)</summary>

- **Перенесено** — `Armor`, `getXmlParam`, `setArmor`, `repair`, `needComp`, `upgrade`
- **Без отметки** — `damage`

</details>

<details><summary>fe.unit.Coord (3/3)</summary>

- **Перенесено** — `Coord`, `rndOpened`, `step`

</details>

<details><summary>fe.unit.Effect (4/9)</summary>

- **Перенесено** — `Effect`, `getXmlParam`, `checkT`, `visEff`
- **Без отметки** — `setEff`, `unsetEff`, `secEffect`, `stepEffect`, `step`

</details>

<details><summary>fe.unit.Invent (13/38)</summary>

- **Перенесено** — `nextItem`, `getMed`, `repWeapon`, `repairWeapon`, `favItem`, `plus`, `plusItem`, `checkKol`, `retMass`, `takeScript`, `getKolAmmos`, `addAllAmmo`, `save`
- **Без отметки** — `Invent`, `usePotion`, `useItem`, `useFav`, `addWeapon`, `remWeapon`, `updWeapon`, `respectWeapon`, `addArmor`, `addSpell`, `addAllSpells`, `take`, `minusItem`, `calcMass`, `calcWeaponMass`, `damageItems`, `drop`, `useRollup`, `addMin`, `addBegin`, `addAllWeapon`, `addAllItem`, `addAllArmor`, `addAll`, `addLoad`

</details>

<details><summary>fe.unit.Mine (4/11)</summary>

- **Перенесено** — `setLevel`, `save`, `setVis`, `activate`
- **Без отметки** — `Mine`, `putLoc`, `setNull`, `dropLoot`, `remine`, `die`, `control`

</details>

<details><summary>fe.unit.Pers (34/47)</summary>

- **Частично** — `invMassParam`
- **Перенесено** — `Pers`, `save`, `setGlobalDif`, `defaultParams`, `getSkLevel`, `getSkBonus`, `skillIsPost`, `getPostSkLevel`, `getWeapLevel`, `getSkillLevel`, `setForcLevel`, `xpProgress`, `xpProgress06`, `recalcXP`, `addSkill`, `perkPoss`, `setSkillParam`, `setBegFactor`, `setFactor`, `setAllSt`, `setPonpon`, `trauma`, `healAll`, `checkHP`, `traumaParameters`, `armorParameters`, `setInvParameters`, `getLockTip`, `dopusk`, `getLockMaster`, `setRoboowl`, `getLockPickTime`, `repTex`
- **Без отметки** — `expa`, `upLevel`, `addSkillPoint`, `upSkill`, `setSkill`, `addPerk`, `autoPump`, `damage`, `die`, `bloodDamage`, `manaDamage`, `heal`, `setParameters`

</details>

<details><summary>fe.unit.Spell (5/13)</summary>

- **Перенесено** — `Spell`, `step`, `cast_mshit`, `cast_cryst`, `cast_kdash`
- **Без отметки** — `cast`, `cast_mwall`, `cast_blast`, `cast_slow`, `cast_moon`, `gwall`, `cast_gwall`, `cast_invulner`

</details>

<details><summary>fe.unit.Unit (63/87)</summary>

- **Частично** — `step`, `run`, `checkWater`
- **Перенесено** — `initIcos`, `initIco`, `save`, `getXmlParam`, `getName`, `checkTrig`, `setLevel`, `setHero`, `setHeroVulners`, `setNull`, `isNoResBoss`, `err`, `control`, `setPos`, `outLoc`, `emergence`, `forces`, `run2`, `sit`, `unsit`, `collisionAll`, `collisionTile`, `checkStairs`, `checkShelf`, `checkDiagon`, `otryv`, `initBlit`, `blit`, `addVisual`, `remVisual`, `animate`, `sndFall`, `sndRunPlay`, `setVisPos`, `visDetails`, `setHpbarPos`, `sound`, `setWeaponPos`, `setPunchWeaponPos`, `remEffect`, `setSkillParam`, `setEffParams`, `heal`, `dopTest`, `otbros`, `alarma`, `hack`, `exterminate`, `expl`, `initBurn`, `incStat`, `isMeet`, `getTileVisi`, `listen`, `look`, `findCel`, `setCel`, `findGrenades`, `findLevit`, `isrnd`
- **Без отметки** — `Unit`, `create`, `getXmlWeapon`, `putLoc`, `teleport`, `newPart`, `actions`, `makeNoise`, `attKorp`, `crash`, `destroyWall`, `explosion`, `addEffect`, `damage`, `damageWall`, `udarBullet`, `udarUnit`, `udarBox`, `budilo`, `die`, `dropLoot`, `runScript`, `command`, `replic`

</details>

<details><summary>fe.unit.UnitAIRobot (4/12)</summary>

- **Перенесено** — `setHero`, `save`, `alarma`, `jump`
- **Без отметки** — `UnitAIRobot`, `getWeapon`, `expl`, `damage`, `budilo`, `control`, `actPort`, `attack`

</details>

<details><summary>fe.unit.UnitAlicorn (16/25)</summary>

- **Перенесено** — `getXmlParam`, `setWeaponPos`, `setLevel`, `save`, `budilo`, `telepat`, `alarma`, `jump`, `castShit`, `castNomater`, `superSilaVse`, `findBox`, `upTeleObj`, `dropTeleObj`, `throwTele`, `visDetails`
- **Без отметки** — `UnitAlicorn`, `putLoc`, `animate`, `damage`, `die`, `setNull`, `control`, `superSila`, `actPort`

</details>

<details><summary>fe.unit.UnitAnt (6/11)</summary>

- **Перенесено** — `setHero`, `getXmlParam`, `setVisPos`, `animate`, `jump`, `checkStairs`
- **Без отметки** — `UnitAnt`, `alarma`, `expl`, `control`, `attack`

</details>

<details><summary>fe.unit.UnitBat (2/6)</summary>

- **Перенесено** — `setHero`, `animate`
- **Без отметки** — `UnitBat`, `setNull`, `alarma`, `control`

</details>

<details><summary>fe.unit.UnitBloat (6/12)</summary>

- **Перенесено** — `getXmlParam`, `setHero`, `save`, `otbros`, `incStat`, `animate`
- **Без отметки** — `UnitBloat`, `setNull`, `emit`, `expl`, `dropLoot`, `control`

</details>

<details><summary>fe.unit.UnitBloatEmitter (2/7)</summary>

- **Перенесено** — `setVisPos`, `setNull`
- **Без отметки** — `UnitBloatEmitter`, `emit`, `expl`, `dropLoot`, `control`

</details>

<details><summary>fe.unit.UnitBossAlicorn (8/20)</summary>

- **Перенесено** — `setLevel`, `setWeaponPos`, `setVisPos`, `findBox`, `upTeleObj`, `dropTeleObj`, `throwTele`, `command`
- **Без отметки** — `UnitBossAlicorn`, `dropLoot`, `expl`, `putLoc`, `setNull`, `animate`, `emit`, `teleport`, `udarBullet`, `control`, `attack`, `die`

</details>

<details><summary>fe.unit.UnitBossDron (4/12)</summary>

- **Перенесено** — `setLevel`, `setVisPos`, `castShit`, `command`
- **Без отметки** — `UnitBossDron`, `dropLoot`, `expl`, `setNull`, `animate`, `emit`, `control`, `attack`

</details>

<details><summary>fe.unit.UnitBossEncl (4/12)</summary>

- **Перенесено** — `setLevel`, `animate`, `setWeaponPos`, `command`
- **Без отметки** — `UnitBossEncl`, `die`, `putLoc`, `dropLoot`, `emit`, `setNull`, `control`, `attack`

</details>

<details><summary>fe.unit.UnitBossNecr (6/16)</summary>

- **Перенесено** — `setLevel`, `setWeaponPos`, `jump`, `resetProtect`, `setVis`, `command`
- **Без отметки** — `UnitBossNecr`, `animate`, `damage`, `setNull`, `control`, `die`, `castProtect`, `spawn`, `castCurse`, `dropLoot`

</details>

<details><summary>fe.unit.UnitBossRaider (6/14)</summary>

- **Перенесено** — `save`, `setLevel`, `animate`, `setWeaponPos`, `jump`, `command`
- **Без отметки** — `UnitBossRaider`, `dropLoot`, `damage`, `emit`, `setNull`, `control`, `attack`, `quake`

</details>

<details><summary>fe.unit.UnitBossUltra (6/15)</summary>

- **Перенесено** — `setLevel`, `save`, `setVisPos`, `setWeaponPos`, `castShit`, `command`
- **Без отметки** — `UnitBossUltra`, `dropLoot`, `expl`, `putLoc`, `setNull`, `animate`, `emit`, `control`, `attack`

</details>

<details><summary>fe.unit.UnitCaptive (2/6)</summary>

- **Перенесено** — `save`, `animate`
- **Без отметки** — `UnitCaptive`, `command`, `free`, `control`

</details>

<details><summary>fe.unit.UnitDamager (5/16)</summary>

- **Перенесено** — `save`, `getXmlParam`, `setLevel`, `setVis`, `setCel`
- **Без отметки** — `UnitDamager`, `setWeapon`, `putLoc`, `setStatus`, `expl`, `disarm`, `dropLoot`, `iExpl`, `activate`, `command`, `control`

</details>

<details><summary>fe.unit.UnitDestr (1/3)</summary>

- **Перенесено** — `setLevel`
- **Без отметки** — `UnitDestr`, `control`

</details>

<details><summary>fe.unit.UnitDron (5/9)</summary>

- **Перенесено** — `save`, `forces`, `alarma`, `animate`, `setWeaponPos`
- **Без отметки** — `UnitDron`, `expl`, `control`, `udarBullet`

</details>

<details><summary>fe.unit.UnitEncl (3/5)</summary>

- **Перенесено** — `addVisual`, `setLevel`, `animate`
- **Без отметки** — `UnitEncl`, `attack`

</details>

<details><summary>fe.unit.UnitEqd (2/4)</summary>

- **Перенесено** — `animate`, `setWeaponPos`
- **Без отметки** — `UnitEqd`, `dropLoot`

</details>

<details><summary>fe.unit.UnitFish (3/7)</summary>

- **Перенесено** — `setHero`, `animate`, `jump`
- **Без отметки** — `UnitFish`, `setNull`, `alarma`, `control`

</details>

<details><summary>fe.unit.UnitGutsy (5/8)</summary>

- **Перенесено** — `forces`, `setLevel`, `animate`, `setWeaponPos`, `jump`
- **Без отметки** — `UnitGutsy`, `setNull`, `attack`

</details>

<details><summary>fe.unit.UnitHellhound (6/9)</summary>

- **Перенесено** — `getXmlParam`, `checkJump`, `jump`, `checkStairs`, `look`, `animate`
- **Без отметки** — `UnitHellhound`, `putLoc`, `control`

</details>

<details><summary>fe.unit.UnitMWall (4/7)</summary>

- **Перенесено** — `addVisual`, `visDetails`, `control`, `setNull`
- **Без отметки** — `UnitMWall`, `expl`, `die`

</details>

<details><summary>fe.unit.UnitMerc (5/8)</summary>

- **Перенесено** — `addVisual`, `remVisual`, `setVisPos`, `setWeaponPos`, `animate`
- **Без отметки** — `UnitMerc`, `dropLoot`, `attack`

</details>

<details><summary>fe.unit.UnitMonstrik (3/8)</summary>

- **Перенесено** — `setHero`, `animate`, `jump`
- **Без отметки** — `UnitMonstrik`, `alarma`, `expl`, `control`, `attack`

</details>

<details><summary>fe.unit.UnitMsp (4/9)</summary>

- **Перенесено** — `setVisPos`, `animate`, `jump`, `setLevel`
- **Без отметки** — `UnitMsp`, `putLoc`, `expl`, `dropLoot`, `control`

</details>

<details><summary>fe.unit.UnitNPC (3/10)</summary>

- **Перенесено** — `animate`, `hide`, `findCel`
- **Без отметки** — `UnitNPC`, `addVisual`, `setInter`, `npcFun`, `command`, `analiz`, `control`

</details>

<details><summary>fe.unit.UnitNecros (2/5)</summary>

- **Перенесено** — `forces`, `animate`
- **Без отметки** — `UnitNecros`, `expl`, `control`

</details>

<details><summary>fe.unit.UnitPet (12/21)</summary>

- **Перенесено** — `forces`, `heal`, `setLevel`, `setWeaponPos`, `animate`, `visDetails`, `getFlyPoint`, `visCelUnit`, `findCel`, `goto`, `atk`, `resurrect`
- **Без отметки** — `UnitPet`, `expl`, `step`, `setNull`, `call`, `recall`, `die`, `repair`, `control`

</details>

<details><summary>fe.unit.UnitPhoenix (1/9)</summary>

- **Перенесено** — `animate`
- **Без отметки** — `UnitPhoenix`, `damage`, `die`, `expl`, `command`, `setNull`, `tame`, `control`

</details>

<details><summary>fe.unit.UnitPlayer (44/74)</summary>

- **Частично** — `UnitPlayer`, `outLoc`, `actions`, `control`, `animate`
- **Перенесено** — `testFunction`, `setNull`, `setSpeeds`, `inLoc`, `addVisual`, `forces`, `otbrosTele`, `checkPort`, `castSpell`, `spellDisact`, `throwForceRelat`, `dropTeleObj`, `controlOff`, `controlOn`, `sit`, `lookInvis`, `lineCel`, `unlurk`, `endAllEffect`, `clearAddictions`, `observation`, `heal`, `raddamage`, `setWeaponPos`, `changePaintWeapon`, `changeWeaponNow`, `getInvAmmo`, `changeSpell`, `setPunchWeaponPos`, `anim`, `chSloy`, `setFilters`, `stopAnim`, `getStayFrame`, `otherVisual`, `refreshVis`, `visDetails`, `sndStep`, `sndFall`
- **В плане** — `changeArmor`
- **Без отметки** — `attach`, `setLocPos`, `actPort`, `alicornPort`, `manaSpell`, `bindChain`, `actTele`, `throwTele`, `actAction`, `crackAction`, `chit`, `lurk`, `setAddictions`, `udarUnit`, `damage`, `electroDamage`, `udarBox`, `die`, `resurect`, `changeWeapon`, `armorAbil`, `callPet`, `uncallPet`, `alicornOn`, `alicornOff`, `ratOn`, `ratOff`, `showElectroBlock`, `replic`

</details>

<details><summary>fe.unit.UnitPon (4/6)</summary>

- **Перенесено** — `setWeaponPos`, `weaponLevit`, `sndStep`, `sndFall`
- **Без отметки** — `UnitPon`, `command`

</details>

<details><summary>fe.unit.UnitPonPon (2/6)</summary>

- **Перенесено** — `save`, `animate`
- **Без отметки** — `UnitPonPon`, `setNull`, `command`, `control`

</details>

<details><summary>fe.unit.UnitProtect (4/6)</summary>

- **Перенесено** — `setHero`, `animate`, `setWeaponPos`, `jump`
- **Без отметки** — `UnitProtect`, `dropLoot`

</details>

<details><summary>fe.unit.UnitRaider (7/18)</summary>

- **Перенесено** — `getXmlParam`, `save`, `setWeaponPos`, `animate`, `alarma`, `jump`, `checkJump`
- **Без отметки** — `UnitRaider`, `setHero`, `dropLoot`, `emit`, `actions`, `setNull`, `control`, `damage`, `replic`, `attack`, `command`

</details>

<details><summary>fe.unit.UnitRanger (1/3)</summary>

- **Перенесено** — `animate`
- **Без отметки** — `UnitRanger`, `attack`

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

<details><summary>fe.unit.UnitSentinel (4/9)</summary>

- **Перенесено** — `setLevel`, `animate`, `setWeaponPos`, `jump`
- **Без отметки** — `UnitSentinel`, `dropLoot`, `expl`, `setNull`, `attack`

</details>

<details><summary>fe.unit.UnitSlaver (0/1)</summary>

- **Без отметки** — `UnitSlaver`

</details>

<details><summary>fe.unit.UnitSlime (3/8)</summary>

- **Перенесено** — `setVisPos`, `setVis`, `setCel`
- **Без отметки** — `UnitSlime`, `setNull`, `putLoc`, `activate`, `control`

</details>

<details><summary>fe.unit.UnitSpectre (4/6)</summary>

- **Перенесено** — `forces`, `udarBullet`, `command`, `animate`
- **Без отметки** — `UnitSpectre`, `control`

</details>

<details><summary>fe.unit.UnitSpriteBot (5/9)</summary>

- **Перенесено** — `forces`, `setWeaponPos`, `alarma`, `animate`, `zlo`
- **Без отметки** — `UnitSpriteBot`, `expl`, `setNull`, `control`

</details>

<details><summary>fe.unit.UnitThunderHead (9/17)</summary>

- **Перенесено** — `dieTurret`, `setVisPos`, `run`, `setLevel`, `dopTest`, `animate`, `makeNoise`, `command`, `vzdrzhne`
- **Без отметки** — `UnitThunderHead`, `putLoc`, `setNull`, `createTurret`, `setUgolPos`, `control`, `emit`, `vsos`

</details>

<details><summary>fe.unit.UnitThunderTurret (7/10)</summary>

- **Перенесено** — `mega`, `run`, `setLevel`, `animate`, `setVisPos`, `makeNoise`, `setHpbarPos`
- **Без отметки** — `UnitThunderTurret`, `control`, `expl`

</details>

<details><summary>fe.unit.UnitTrain (4/6)</summary>

- **Перенесено** — `control`, `die`, `visDetails`, `setLevel`
- **Без отметки** — `UnitTrain`, `setNull`

</details>

<details><summary>fe.unit.UnitTransmitter (2/6)</summary>

- **Перенесено** — `setVisPos`, `locout`
- **Без отметки** — `UnitTransmitter`, `putLoc`, `expl`, `control`

</details>

<details><summary>fe.unit.UnitTrap (2/7)</summary>

- **Перенесено** — `setVis`, `save`
- **Без отметки** — `UnitTrap`, `expl`, `disarm`, `klac`, `control`

</details>

<details><summary>fe.unit.UnitTrigger (6/16)</summary>

- **Перенесено** — `save`, `getXmlParam`, `setLevel`, `setVis`, `setArea`, `areaTest`
- **Без отметки** — `UnitTrigger`, `putLoc`, `setDamager`, `setStatus`, `die`, `expl`, `disarm`, `rearm`, `activate`, `control`

</details>

<details><summary>fe.unit.UnitTurret (7/17)</summary>

- **Перенесено** — `save`, `setLevel`, `setVisPos`, `animate`, `setPos`, `setWeaponPos`, `findCel`
- **Без отметки** — `UnitTurret`, `putLoc`, `alarma`, `setNull`, `hack`, `expl`, `otryv`, `command`, `damage`, `control`

</details>

<details><summary>fe.unit.UnitVortex (3/8)</summary>

- **Перенесено** — `forces`, `alarma`, `animate`
- **Без отметки** — `UnitVortex`, `expl`, `destroyWall`, `setNull`, `control`

</details>

<details><summary>fe.unit.UnitZebra (2/5)</summary>

- **Перенесено** — `animate`, `showThis`
- **Без отметки** — `UnitZebra`, `control`, `damage`

</details>

<details><summary>fe.unit.UnitZombie (15/28)</summary>

- **Перенесено** — `setHero`, `getXmlParam`, `setLevel`, `setWeaponPos`, `save`, `setPos`, `alarma`, `command`, `jump`, `initBurn`, `zakop`, `vykop`, `checkJump`, `findSuper`, `superSilaVse`
- **Без отметки** — `UnitZombie`, `animate`, `die`, `actions`, `setNull`, `destroyWall`, `resurrect`, `quake`, `control`, `setSuper`, `superSila`, `superSila2`, `dropLoot`

</details>

<details><summary>fe.unit.VirtualUnit (5/6)</summary>

- **Перенесено** — `damage`, `udarBullet`, `udarUnit`, `udarBox`, `die`
- **Без отметки** — `VirtualUnit`

</details>

<details><summary>fe.weapon.Bullet (5/19)</summary>

- **Перенесено** — `setNull`, `err`, `accuracy`, `udar`, `sound`
- **Без отметки** — `Bullet`, `step`, `bindMove`, `popadalo`, `run`, `explosion`, `iExpl`, `explRun`, `explDestroy`, `explGas`, `explBlast`, `explBullet`, `explVis`, `explLiquid`

</details>

<details><summary>fe.weapon.MagSymbol (2/5)</summary>

- **Перенесено** — `setNull`, `err`
- **Без отметки** — `MagSymbol`, `step`, `spellCast`

</details>

<details><summary>fe.weapon.PhisBullet (0/6)</summary>

- **Без отметки** — `PhisBullet`, `step`, `sensor`, `checkWater`, `popadalo`, `run`

</details>

<details><summary>fe.weapon.SmartBullet (1/3)</summary>

- **Перенесено** — `setCel`
- **Без отметки** — `SmartBullet`, `step`

</details>

<details><summary>fe.weapon.Trasser (3/3)</summary>

- **Перенесено** — `Trasser`, `trass`, `run`

</details>

<details><summary>fe.weapon.WClub (10/12)</summary>

- **Перенесено** — `addVisual`, `remVisual`, `setPers`, `lineCel`, `shoot`, `resultDamage`, `resultRapid`, `weaponAttack`, `crash`, `animate`
- **Без отметки** — `WClub`, `actions`

</details>

<details><summary>fe.weapon.WKick (2/4)</summary>

- **Перенесено** — `attack`, `animate`
- **Без отметки** — `WKick`, `actions`

</details>

<details><summary>fe.weapon.WMagic (4/7)</summary>

- **Перенесено** — `setPers`, `resultDamage`, `resultPrec`, `animate`
- **Без отметки** — `WMagic`, `attack`, `shoot`

</details>

<details><summary>fe.weapon.WPaint (5/6)</summary>

- **Перенесено** — `lineCel`, `actions`, `attack`, `setPaint`, `animate`
- **Без отметки** — `WPaint`

</details>

<details><summary>fe.weapon.WPunch (2/4)</summary>

- **Перенесено** — `attack`, `animate`
- **Без отметки** — `WPunch`, `actions`

</details>

<details><summary>fe.weapon.WThrow (9/11)</summary>

- **Перенесено** — `attack`, `getVel`, `getRot`, `setTrass`, `reloadWeapon`, `getAmmo`, `animate`, `detonator`, `setNull`
- **Без отметки** — `WThrow`, `shoot`

</details>

<details><summary>fe.weapon.Weapon (33/40)</summary>

- **Перенесено** — `Weapon`, `err`, `getXmlParam`, `getVisParam`, `getSndParam`, `getDopParam`, `getPhisParam`, `getCharParam`, `getAmmoParam`, `updVariant`, `addVisual`, `addVisual2`, `setNull`, `setPers`, `checkAvail`, `attackPos`, `getBulXY`, `resultDamage`, `resultPrec`, `resultRapid`, `setTrass`, `isLine`, `setBullet`, `reloadWeapon`, `setAmmo`, `unloadWeapon`, `status`, `avail`, `repair`, `crash`, `detonator`, `animate`, `write`
- **Без отметки** — `create`, `step`, `actions`, `attack`, `weaponAttack`, `shoot`, `initReload`

</details>

<details><summary>visualPlayer (1/1)</summary>

- **Перенесено** — `visualPlayer`

</details>
