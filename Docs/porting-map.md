# Карта переноса AS3 → Rust

[Порядок переноса по уровням и прямые вызовы](porting-levels.md)

Включены классы пакета `fe` и `visualPlayer` из базового `pfe.swf`. Сгенерированные клипы `pfe_fla`, Flash UI, DLC и вариант pfe60 вне реестра. Номер строки относится к локальной выгрузке `extracted/pfe/scripts`. Точки в имени класса соответствуют каталогам.

Всего классов **147**, методов и конструкторов **1769**. Счётчики отражают разметку, а объём работы у методов разный.

| Состояние | Методов | Критерий |
|---|---:|---|
| Сверено | 0 | Есть проверка поведения против AIR |
| Перенесено | 1 | Все известные ветки реализованы |
| Частично | 41 | Перенесена часть поведения |
| В плане | 6 | Ближайшие задачи |
| Без отметки | 1721 | Соответствие пока не указано |

## Реализация

При нескольких реализациях метод засчитывается один раз по наименее полному статусу.

| Уровень | AS3 | Статус | Rust | Что охвачено |
|---|---|---|---|---|
| 0 | `fe.loc.Form.Form` L44 | Частично | [import::from_xml](../crates/remains-import/src/materials.rs#L108) | Base and modifier definitions. No destruction parameters. |
| 0 | `fe.loc.Room.Room` L28 | Частично | [import::visit_rooms](../crates/remains-import/src/lib.rs#L103) | Room coordinates, tiles, backdrops, water and decoration placement. |
| 0 | `visualPlayer.visualPlayer` L23 | Частично | [import::load](../crates/remains-import/src/player/mod.rs#L232) | Base visual only, loaded from the local SWF. |
| 1 | `fe.Obj.setColor` L117 | Частично | [import::scene](../crates/remains-import/src/player/mod.rs#L168) | Default layers and PipBuck attachment. No dynamic hair or magic. |
| 1 | `fe.loc.Form.setForms` L110 | Частично | [import::from_xml](../crates/remains-import/src/materials.rs#L108) | Base and modifier definitions. No destruction parameters. |
| 1 | `fe.loc.Location.collisionUnit` L2321 | Частично | [sim::entry_clear](../crates/remains-sim/src/travel.rs#L70) | Destination probe for static exits only. |
| 1 | `fe.loc.Location.colorFilter` L711 | Перенесено | [import::color_filter](../crates/remains-import/src/textures.rs#L119) | RGB multipliers for all named presets and the identity fallback. |
| 1 | `fe.loc.Tile.getMaxY` L309 | Частично | [data::slope_y](../crates/remains-data/src/lib.rs#L27) | Height inside the sloped cell. Flat tiles use top. |
| 1 | `fe.loc.Tile.inForm` L115 | Частично | [import::apply](../crates/remains-import/src/materials.rs#L54) | Geometry, water and texture layers. |
| 1 | `fe.unit.Unit.collisionTile` L2562 | Частично | [sim::blocked](../crates/remains-sim/src/lib.rs#L218) | Solid geometry only, no interactive objects. |
| 1 | `fe.unit.Unit.setVisPos` L2963 | Частично | [client::set_pose](../crates/remains-client/src/graphics.rs#L179) | Foot anchor and facing, without camera effects. |
| 1 | `fe.unit.Unit.sit` L2508 | Частично | [sim::control](../crates/remains-sim/src/lib.rs#L265) | Movement, sprint and clearance. No dash, flight or stat modifiers. |
| 1 | `fe.unit.UnitPlayer.getStayFrame` L4718 | Частично | [client::advance](../crates/remains-client/src/animation.rs#L40) | Locomotion and stance changes. No combat, aim or idle variants. |
| 2 | `fe.graph.BackObj.BackObj` L41 | Частично | [import::decoration](../crates/remains-import/src/materials.rs#L175) | XML positions, layer, scale, opacity and fixed frame. No randomized mirroring or light switches. |
| 2 | `fe.graph.Grafon.drawBackWall` L706 | Частично | [import::backdrop](../crates/remains-import/src/textures.rs#L243) | Repeat the room wall or default concrete, excluding sky and cutout variants. |
| 2 | `fe.graph.Grafon.drawWater` L921 | Частично | [import::water](../crates/remains-import/src/player/scenery.rs#L261) | Surface and submerged frames for each room type. Destruction updates pending. |
| 2 | `fe.inter.Appear.colorToTransform` L290 | Частично | [import::palette](../crates/remains-import/src/player/mod.rs#L101) | Default RGB multipliers without the appearance editor. |
| 2 | `fe.loc.Tile.dec` L204 | Частично | [import::decode](../crates/remains-import/src/materials.rs#L223) | Tile codes and mirror variants. |
| 2 | `fe.unit.Unit.checkStairs` L2579 | Частично | [sim::climb](../crates/remains-sim/src/terrain.rs#L64) | Ladder alignment, ascent, descent and release. |
| 2 | `fe.unit.Unit.collisionAll` L2539 | Частично | [sim::blocked](../crates/remains-sim/src/lib.rs#L218) | Solid geometry only, no interactive objects. |
| 2 | `fe.unit.Unit.forces` L1913 | Частично | [sim::forces](../crates/remains-sim/src/lib.rs#L226) | Gravity, drag and water. External forces and perks pending. |
| 2 | `fe.unit.UnitPlayer.forces` L710 | Частично | [sim::forces](../crates/remains-sim/src/lib.rs#L226) | Gravity, drag and water. External forces and perks pending. |
| 2 | `fe.unit.UnitPlayer.otherVisual` L4774 | Частично | [import::scene](../crates/remains-import/src/player/mod.rs#L168) | Default layers and PipBuck attachment. No dynamic hair or magic. |
| 2 | `fe.unit.UnitPlayer.sit` L2069 | Частично | [sim::control](../crates/remains-sim/src/lib.rs#L265) | Movement, sprint and clearance. No dash, flight or stat modifiers. |
| 3 | `fe.inter.Appear.setTransforms` L229 | Частично | [import::palette](../crates/remains-import/src/player/mod.rs#L101) | Default RGB multipliers without the appearance editor. |
| 3 | `fe.loc.Location.buildLoc` L347 | Частично | [import::visit_rooms](../crates/remains-import/src/lib.rs#L103) | Room coordinates, tiles, backdrops, water and decoration placement. |
| 3 | `fe.unit.Unit.unsit` L2530 | Частично | [sim::control](../crates/remains-sim/src/lib.rs#L265) | Movement, sprint and clearance. No dash, flight or stat modifiers. |
| 4 | `fe.unit.Unit.outLoc` L1880 | Частично | [sim::tick_land](../crates/remains-sim/src/travel.rs#L83) | Open XY exits only. Doors and scripted restrictions pending. |
| 5 | `fe.inter.Camera.setZoom` L104 | Частично | [client::cycle](../crates/remains-client/src/camera.rs#L28) | Native view, cover and fit using the logical stage. No menu persistence. |
| 6 | `fe.graph.Grafon.drawLoc` L355 | Частично | [import::lights](../crates/remains-import/src/player/scenery.rs#L209) | Static light overlays from the corresponding back_*_l clips. No dynamic occlusion. |
| 6 | `fe.graph.Grafon.drawLoc` L355 | Частично | [import::compose](../crates/remains-import/src/textures.rs#L281) | Material fills, back objects, layered stair and ladder clips. Border masks pending. |
| 6 | `fe.inter.Camera.calc` L162 | Частично | [client::tick](../crates/remains-client/src/camera.rs#L18) | Player tracking, small upward motion damping and vertical offset. Aim and shake pending. |
| 6 | `fe.inter.Camera.setLoc` L70 | Частично | [client::enter](../crates/remains-client/src/camera.rs#L12) | Recenter at spawn and room transitions. The opening land uses fixed dimensions. |
| 7 | `fe.unit.UnitPlayer.animate` L4142 | Частично | [client::advance](../crates/remains-client/src/animation.rs#L40) | Locomotion and stance changes. No combat, aim or idle variants. |
| 10 | `fe.unit.Unit.checkWater` L2621 | Частично | [sim::check_water](../crates/remains-sim/src/terrain.rs#L22) | Two immersion probes. Oxygen and hazards pending. |
| 15 | `fe.loc.Land.gotoLoc` L1263 | Частично | [sim::tick_land](../crates/remains-sim/src/travel.rs#L83) | Open XY exits only. Doors and scripted restrictions pending. |
| 15 | `fe.unit.Unit.run` L2027 | Частично | [sim::run](../crates/remains-sim/src/lib.rs#L356) | Substeps and axis resolution for the player. |
| 15 | `fe.unit.Unit.step` L1759 | Частично | [sim::tick](../crates/remains-sim/src/lib.rs#L140) | Fixed player tick only, no entity scheduling or effects. |
| 15 | `fe.unit.UnitPlayer.outLoc` L540 | Частично | [sim::tick_land](../crates/remains-sim/src/travel.rs#L83) | Open XY exits only. Doors and scripted restrictions pending. |
| 17 | `fe.unit.UnitPlayer.UnitPlayer` L329 | Частично | [import::load](../crates/remains-import/src/player/mod.rs#L232) | Base visual only, loaded from the local SWF. |
| 18 | `fe.unit.UnitPlayer.control` L2078 | Частично | [sim::control](../crates/remains-sim/src/lib.rs#L265) | Movement, sprint and clearance. No dash, flight or stat modifiers. |
| 18 | `fe.unit.UnitPlayer.control` L2078 | Частично | [sim::climb](../crates/remains-sim/src/terrain.rs#L64) | Ladder alignment, ascent, descent and release. |
| 22 | `fe.loc.Land.buildSpecifLand` L662 | Частично | [import::placed_rooms](../crates/remains-import/src/lib.rs#L112) | Fixed opening rooms. No procedural generation. |
| 26 | `fe.World.step` L1225 | Частично | [sim::tick](../crates/remains-sim/src/lib.rs#L140) | Fixed player tick only, no entity scheduling or effects. |

## В плане

- Уровень 1 · `fe.graph.Grafon.setLight` L669 — Свет и управление источниками освещения
- Уровень 2 · `fe.loc.Location.setDoor` L798 — Размещение дверей
- Уровень 3 · `fe.unit.UnitPlayer.setWeaponPos` L3510 — Точка крепления оружия
- Уровень 4 · `fe.unit.Unit.getXmlParam` L962 — Параметры тела и скорости из данных персонажа
- Уровень 9 · `fe.unit.UnitPlayer.changeArmor` L3742 — Выбор слоёв экипировки
- Уровень 22 · `fe.loc.Location.setObjects` L1006 — Объекты и триггеры комнаты

## Обновление

Над функцией Rust поставьте строку вида `// @as3 partial fe.unit.Unit.run | Player motion only.` Имена методов разделяются пробелами. Допустимы `partial`, `ported`, `verified`. Для `verified` укажите проверку в комментарии. Перенесённые задачи удалите из NEXT в генераторе.

После `cargo fmt` запустите `python tools/porting_map.py`. Опция `--check` проверяет актуальность без записи. Требуются Python 3.9+ и [локальная выгрузка FFDec](extraction.md). Для сборки клиента они не нужны.

## Указатель классов

В скобках указано число методов с реализацией в Rust и общее число методов. Раскройте класс для поиска оставшихся методов.

<details><summary>fe.AllData (0/1)</summary>

- **Без отметки** — `AllData`

</details>

<details><summary>fe.GameData (0/1)</summary>

- **Без отметки** — `GameData`

</details>

<details><summary>fe.MainMenu (0/42)</summary>

- **Без отметки** — `MainMenu`, `mainMenuOn`, `mainMenuOff`, `funNewGame`, `funLoadGame`, `funContGame`, `funOver`, `funOut`, `setLangButtons`, `setMainLang`, `setMainButton`, `setMenuSize`, `setScrollInfo`, `resizeDisplay`, `mainLoadOn`, `mainLoadOff`, `funLoadCancel`, `funLoadSlot`, `funOverSlot`, `funLoadFile`, `selectHandler`, `completeHandler`, `mainNewOn`, `mainNewOff`, `funAdv`, `funAdvR`, `funNewCancel`, `funNewOk`, `funNewVid`, `funVidOk`, `funNewDif`, `updNewMode`, `infoMode`, `infoOpt`, `funOpt`, `funLang`, `showButtons`, `funAbout`, `funAboutOk`, `step`, `log`, `mainStep`

</details>

<details><summary>fe.Obj (1/22)</summary>

- **Частично** — `setColor`
- **Без отметки** — `Obj`, `setArmor`, `setMorda`, `setVisible`, `setEye`, `setHair`, `remVisual`, `setVisState`, `die`, `checkStay`, `getRasst2`, `save`, `command`, `ggModum`, `err`, `norma`, `bindMove`, `copy`, `udarBullet`, `areaTest`, `locout`

</details>

<details><summary>fe.Pt (0/6)</summary>

- **Без отметки** — `Pt`, `addVisual`, `remVisual`, `setNull`, `err`, `step`

</details>

<details><summary>fe.Res (0/18)</summary>

- **Без отметки** — `Res`, `istxt`, `txt`, `guiText`, `pipText`, `messText`, `advText`, `repText`, `namesArr`, `lpName`, `getDate`, `numb`, `addKeys`, `formatText`, `gameTime`, `rainbow`, `getVis`, `getClass`

</details>

<details><summary>fe.Snd (0/18)</summary>

- **Без отметки** — `Snd`, `save`, `load`, `pan`, `initSnd`, `loadMusic`, `onIOError`, `mmLoaded`, `musicLoaded`, `resLoaded`, `combatMusic`, `playMusic`, `stopMusic`, `updateMusicVol`, `ps`, `pshum`, `resetShum`, `step`

</details>

<details><summary>fe.TextLoader (0/4)</summary>

- **Без отметки** — `TextLoader`, `onCompleteLoadText`, `onErrorLoadText`, `funProgress`

</details>

<details><summary>fe.World (1/40)</summary>

- **Частично** — `step`
- **Без отметки** — `World`, `onCompleteLoadLang`, `onErrorLoadLang`, `initLangs`, `textsLoadOk`, `defuxLang`, `init2`, `roomsLoadOk`, `onDeactivate`, `resizeScreen`, `consolOnOff`, `newGame`, `newGame1`, `newGame2`, `loadGame`, `ativateLand`, `ativateLoc`, `redrawLoc`, `exitLand`, `exitStep`, `ggDieStep`, `cur`, `quake`, `possiblyOut`, `showError`, `time___metr`, `gc`, `setLoadScreen`, `getLoadScreen`, `waitLoadClick`, `offLoadScreen`, `showScene`, `unshowScene`, `endgame`, `saveToObj`, `saveGame`, `getSave`, `saveConfig`, `weaponWrite`

</details>

<details><summary>fe.graph.BackObj (1/2)</summary>

- **Частично** — `BackObj`
- **Без отметки** — `onoff`

</details>

<details><summary>fe.graph.Displ (0/2)</summary>

- **Без отметки** — `Displ`, `anim`

</details>

<details><summary>fe.graph.Emitter (0/4)</summary>

- **Без отметки** — `Emitter`, `init`, `emit`, `cast`

</details>

<details><summary>fe.graph.GrLoader (0/3)</summary>

- **Без отметки** — `GrLoader`, `funLoaded`, `funProgress`

</details>

<details><summary>fe.graph.Grafon (3/25)</summary>

- **Частично** — `drawLoc`, `drawBackWall`, `drawWater`
- **В плане** — `setLight`
- **Без отметки** — `Grafon`, `checkLoaded`, `allProgress`, `createCursors`, `createCursor`, `getObj`, `drawFon`, `setFonSize`, `warShadow`, `drawAllObjs`, `setMCT`, `drawKusok`, `getSpriteList`, `drawSats`, `onSats`, `tileDie`, `dyrka`, `decal`, `gwall`, `paint`, `specEffect`

</details>

<details><summary>fe.graph.Material (0/1)</summary>

- **Без отметки** — `Material`

</details>

<details><summary>fe.graph.Part (0/6)</summary>

- **Без отметки** — `Part`, `setNull`, `initBlit`, `blit`, `initVis`, `step`

</details>

<details><summary>fe.inter.Appear (2/22)</summary>

- **Частично** — `setTransforms`, `colorToTransform`
- **Без отметки** — `Appear`, `setLang`, `attach`, `detach`, `funcOn`, `funcOff`, `buttonOk`, `buttonCancel`, `buttonDef`, `setColors`, `save`, `saveOst`, `load`, `setRGB`, `chColor`, `changeHandler`, `openHandler`, `changeHair1`, `chBut`, `setColor`

</details>

<details><summary>fe.inter.Camera (3/5)</summary>

- **Частично** — `setLoc`, `setZoom`, `calc`
- **Без отметки** — `Camera`, `setKoord`

</details>

<details><summary>fe.inter.Consol (0/6)</summary>

- **Без отметки** — `Consol`, `onKeyboardDownEvent`, `onButEnter`, `onButClose`, `off`, `analis`

</details>

<details><summary>fe.inter.Ctr (0/24)</summary>

- **Без отметки** — `Ctr`, `clearAll`, `setKeyboard`, `step`, `updateKeys`, `gotoDef`, `save`, `load`, `checkKey`, `retKey`, `permissKey`, `requestKey`, `requestOk`, `onMouseMove1`, `onMouseDown1`, `onMouseUp1`, `onRightMouse`, `onRightMouseDown1`, `onRightMouseUp1`, `onMiddleMouseDown1`, `onMiddleMouseUp1`, `onMouseWheel1`, `onKeyboardDownEvent`, `onKeyboardUpEvent`

</details>

<details><summary>fe.inter.GUI (0/44)</summary>

- **Без отметки** — `GUI`, `resizeScreen`, `showSelector`, `setFavs`, `setStatus`, `setSelector`, `unshowSelector`, `hpBarOnOff`, `allOff`, `allOn`, `setHolder`, `setWeapon`, `setOd`, `setItems`, `setHp`, `setVisibility`, `setMana`, `setXp`, `setOtstup`, `setPet`, `offCelObj`, `setTopText`, `setEffects`, `setCelObj`, `dif`, `diflock`, `setAll`, `showPortCel`, `infoText`, `infoEffText`, `bulb`, `floatText`, `remStr`, `messText`, `hpBarBoss`, `informText`, `dialog`, `showHelp`, `scrollClick`, `dialText`, `impMess`, `critHP`, `step`, `setSats`

</details>

<details><summary>fe.inter.PipBuck (0/24)</summary>

- **Без отметки** — `PipBuck`, `updateLang`, `toNormalMode`, `pageClick`, `pipClose`, `setButtons`, `snd`, `onoff`, `resizeScreen`, `supply`, `setPage`, `assignKey`, `helpShow`, `helpUnshow`, `massShow`, `massUnshow`, `allItems`, `setRPanel`, `ritem1`, `ritem2`, `ritem3`, `med`, `setArmor`, `step`

</details>

<details><summary>fe.inter.PipPage (0/37)</summary>

- **Без отметки** — `PipPage`, `setStyle`, `yel`, `red`, `pink`, `mass`, `blue`, `addVar`, `effStr`, `infoStr`, `updateLang`, `page2Click`, `setButtons`, `setStatus`, `setSubPages`, `setSigns`, `setStatItem`, `statInfo`, `itemClick`, `itemRightClick`, `setStatItems`, `setIco`, `infoItem`, `craftInfo`, `infoQuest`, `factor`, `setTopText`, `checkQuest`, `initCats`, `setCats`, `selCatEvent`, `selCat`, `checkCat`, `statScroll`, `onMouseWheel1`, `scroll`, `step`

</details>

<details><summary>fe.inter.PipPageApp (0/4)</summary>

- **Без отметки** — `PipPageApp`, `funVidOk`, `funVidCancel`, `setSubPages`

</details>

<details><summary>fe.inter.PipPageInfo (0/19)</summary>

- **Без отметки** — `PipPageInfo`, `setSubPages`, `isKol`, `setStatItem`, `statInfo`, `getParam`, `infoUnit`, `vulner`, `itemClick`, `transOk`, `onMouseDown`, `onMouseUp`, `funZoomP`, `funZoomM`, `funCenter`, `setMapSize`, `scroll`, `funWMapClick`, `funWMapOver`

</details>

<details><summary>fe.inter.PipPageInv (0/11)</summary>

- **Без отметки** — `PipPageInv`, `setSubPages`, `showBottext`, `setStatItem`, `statInfo`, `itemClick`, `itemRightClick`, `assignKey`, `showH`, `buttonOk`, `step`

</details>

<details><summary>fe.inter.PipPageMed (0/7)</summary>

- **Без отметки** — `PipPageMed`, `setSubPages`, `setStatItem`, `statInfo`, `page2Click`, `showBottext`, `itemClick`

</details>

<details><summary>fe.inter.PipPageOpt (0/18)</summary>

- **Без отметки** — `PipPageOpt`, `saveObj`, `showSaveInfo`, `setSubPages`, `setStatItem`, `setVisKey`, `showSetKey`, `unshowSetKey`, `setStatus`, `updateLang`, `optScroll`, `optCheck`, `itemClick`, `transOk`, `selectHandler`, `completeHandler`, `gotoDef`, `statInfo`

</details>

<details><summary>fe.inter.PipPageStat (0/12)</summary>

- **Без отметки** — `PipPageStat`, `setSubPages`, `setSigns`, `setStatItem`, `statInfo`, `selSkill`, `unselSkill`, `showBottext`, `itemClick`, `itemRightClick`, `transOk`, `gotoDef`

</details>

<details><summary>fe.inter.PipPageVault (0/13)</summary>

- **Без отметки** — `PipPageVault`, `setSubPages`, `showBottext`, `setStatItem`, `statInfo`, `chKol`, `nsClick`, `nsCh`, `itemClick`, `itemRightClick`, `checkAmmo`, `sbrosHlam`, `transOk`

</details>

<details><summary>fe.inter.PipPageVend (0/17)</summary>

- **Без отметки** — `PipPageVend`, `setSubPages`, `setSigns`, `page2Click`, `showBottext`, `setStatItem`, `statInfo`, `selBuy`, `unselBuy`, `nsClick`, `nsCh`, `itemClick`, `itemRightClick`, `transOk`, `trade`, `sell`, `sellAll`

</details>

<details><summary>fe.inter.PipPageWork (0/8)</summary>

- **Без отметки** — `PipPageWork`, `setSubPages`, `setStatItem`, `statInfo`, `showBottext`, `checkScheme`, `minusCraftComp`, `itemClick`

</details>

<details><summary>fe.inter.Sats (0/17)</summary>

- **Без отметки** — `Sats`, `onoff`, `step`, `step2`, `clearAll`, `setCel`, `unsetCel`, `getReady`, `act`, `getPrec`, `drawUnit`, `mOver`, `mOut`, `offUnits`, `getUnits`, `mMove`, `trass`

</details>

<details><summary>fe.inter.SatsCel (0/3)</summary>

- **Без отметки** — `SatsCel`, `remove`, `run`

</details>

<details><summary>fe.inter.Stand (0/16)</summary>

- **Без отметки** — `Stand`, `standClose`, `standBut`, `createWeaponLists`, `createArtList`, `createArmorList`, `showMass`, `showWeaponList`, `showWeapon`, `setButtons`, `itemClick`, `itemOver`, `itemOver2`, `itemOut`, `onoff`, `resizeScreen`

</details>

<details><summary>fe.loc.Area (0/8)</summary>

- **Без отметки** — `Area`, `save`, `command`, `step`, `setSize`, `setLift`, `damTiles`, `teleport`

</details>

<details><summary>fe.loc.Bonus (0/5)</summary>

- **Без отметки** — `Bonus`, `setSize`, `save`, `step`, `take`

</details>

<details><summary>fe.loc.Box (0/29)</summary>

- **Без отметки** — `Box`, `save`, `command`, `addVisual`, `setNull`, `remVisual`, `setVisState`, `step`, `initDoor`, `setDoor`, `attDoor`, `attMoln`, `udarBullet`, `damage`, `die`, `forces`, `attDrop`, `checkStay`, `run`, `checkWater`, `checkShelf`, `collisionAll`, `bindUnit`, `bindMove`, `runVis`, `sound`, `collisionTile`, `initFun`, `funGenerator`

</details>

<details><summary>fe.loc.CheckPoint (0/10)</summary>

- **Без отметки** — `CheckPoint`, `addVisual`, `remVisual`, `save`, `command`, `activate`, `teleport`, `areaActivate`, `deactivate`, `step`

</details>

<details><summary>fe.loc.Form (2/2)</summary>

- **Частично** — `Form`, `setForms`

</details>

<details><summary>fe.loc.Game (0/25)</summary>

- **Без отметки** — `Game`, `save`, `init`, `changeDif`, `enterToCurLand`, `Encounter`, `gotoLand`, `beginGame`, `beginMission`, `gotoNextLevel`, `upLandLevel`, `checkTravel`, `refillVendors`, `addQuest`, `showQuest`, `closeQuest`, `checkQuests`, `incQuests`, `addNote`, `setTrigger`, `getLimit`, `addLimit`, `runScript`, `getScript`, `gameTime`

</details>

<details><summary>fe.loc.Land (2/26)</summary>

- **Частично** — `buildSpecifLand`, `gotoLoc`
- **Без отметки** — `Land`, `prepareRooms`, `buildRandomLand`, `buildProbs`, `buildProb`, `newRandomProb`, `newTipLoc`, `newRandomLoc`, `newLoc`, `setLocDif`, `createMap`, `enterLand`, `saveObjs`, `setGGToSpawnPoint`, `ativateLoc`, `gotoXY`, `gotoProb`, `gotoCheckPoint`, `refill`, `artBabah`, `artStep`, `drawMap`, `getAll`, `step`

</details>

<details><summary>fe.loc.LandAct (0/4)</summary>

- **Без отметки** — `LandAct`, `calcProbs`, `save`, `load`

</details>

<details><summary>fe.loc.LandLoader (0/3)</summary>

- **Без отметки** — `LandLoader`, `onCompleteLoadRooms`, `ioErrorHandler`

</details>

<details><summary>fe.loc.Location (3/74)</summary>

- **Частично** — `buildLoc`, `collisionUnit`
- **Перенесено** — `colorFilter`
- **В плане** — `setDoor`, `setObjects`
- **Без отметки** — `Location`, `addPlayer`, `addSignPost`, `addEnSpawn`, `setNoObj`, `mainFrame`, `setKolEn`, `setRandomUnits`, `putRandomLoot`, `createUnit`, `createPhoenix`, `createTransmitter`, `createSur`, `createHidden`, `createClouds`, `randomUnit`, `randomCid`, `createObj`, `createCheck`, `createExit`, `createDoorProb`, `createXpBonuses`, `preStep`, `reactivate`, `resetUnits`, `isAct`, `out`, `addObj`, `remObj`, `getTile`, `getAbsTile`, `isLine`, `tileKontur`, `insKontur`, `uslKontur`, `uslPontur`, `uslBontur`, `hitTile`, `dieTile`, `rebuild`, `recalcWater`, `testTile`, `drawMap`, `drawMapObj`, `allAct`, `budilo`, `electroCheck`, `robocellActivate`, `signal`, `allon`, `alloff`, `enemySpawn`, `waveSpawn`, `earthQuake`, `createHealBonus`, `gwalls`, `lightAll`, `lighting`, `lighting2`, `takeXP`, `stepInvis`, `step`, `getAll`, `openAllPrize`, `getDist`, `showSign`, `newGrenade`, `remGrenade`, `saveObjs`

</details>

<details><summary>fe.loc.Loot (0/10)</summary>

- **Без отметки** — `Loot`, `addVisual`, `shine`, `toTake`, `take`, `step`, `run`, `checkStay`, `checkShelf`, `checkWater`

</details>

<details><summary>fe.loc.Probation (0/16)</summary>

- **Без отметки** — `Probation`, `prepare`, `check`, `checkAllCon`, `closeProb`, `over`, `out`, `showHelp`, `activateProb`, `defaultProb`, `doorsOnOff`, `beginWave`, `createWave`, `checkWave`, `resetWave`, `step`

</details>

<details><summary>fe.loc.Quest (0/12)</summary>

- **Без отметки** — `Quest`, `save`, `inc`, `deposit`, `check`, `chGive`, `chReport`, `isClosed`, `isResult`, `closeSub`, `showSub`, `close`

</details>

<details><summary>fe.loc.Room (1/1)</summary>

- **Частично** — `Room`

</details>

<details><summary>fe.loc.Tile (3/10)</summary>

- **Частично** — `inForm`, `dec`, `getMaxY`
- **Без отметки** — `Tile`, `hole`, `updVisi`, `setZForm`, `mainFrame`, `udar`, `die`

</details>

<details><summary>fe.loc.Trap (0/8)</summary>

- **Без отметки** — `Trap`, `getXmlParam`, `addVisual`, `remVisual`, `step`, `bindTile`, `die`, `attKorp`

</details>

<details><summary>fe.rooms.Rooms (0/1)</summary>

- **Без отметки** — `Rooms`

</details>

<details><summary>fe.rooms.RoomsCamp (0/1)</summary>

- **Без отметки** — `RoomsCamp`

</details>

<details><summary>fe.rooms.RoomsCanter (0/1)</summary>

- **Без отметки** — `RoomsCanter`

</details>

<details><summary>fe.rooms.RoomsEncl (0/1)</summary>

- **Без отметки** — `RoomsEncl`

</details>

<details><summary>fe.rooms.RoomsMane (0/1)</summary>

- **Без отметки** — `RoomsMane`

</details>

<details><summary>fe.rooms.RoomsMbase (0/1)</summary>

- **Без отметки** — `RoomsMbase`

</details>

<details><summary>fe.rooms.RoomsPi (0/1)</summary>

- **Без отметки** — `RoomsPi`

</details>

<details><summary>fe.rooms.RoomsPlant (0/1)</summary>

- **Без отметки** — `RoomsPlant`

</details>

<details><summary>fe.rooms.RoomsProb (0/1)</summary>

- **Без отметки** — `RoomsProb`

</details>

<details><summary>fe.rooms.RoomsSerial (0/1)</summary>

- **Без отметки** — `RoomsSerial`

</details>

<details><summary>fe.rooms.RoomsSerial2 (0/1)</summary>

- **Без отметки** — `RoomsSerial2`

</details>

<details><summary>fe.rooms.RoomsSewer (0/1)</summary>

- **Без отметки** — `RoomsSewer`

</details>

<details><summary>fe.rooms.RoomsStable (0/1)</summary>

- **Без отметки** — `RoomsStable`

</details>

<details><summary>fe.serv.BlitAnim (0/4)</summary>

- **Без отметки** — `BlitAnim`, `step`, `restart`, `setStab`

</details>

<details><summary>fe.serv.Desintegr (0/2)</summary>

- **Без отметки** — `Desintegr`, `step`

</details>

<details><summary>fe.serv.Interact (0/31)</summary>

- **Без отметки** — `Interact`, `save`, `step`, `update`, `setAct`, `act`, `getChance`, `actOsn`, `dieCont`, `load`, `setDoor`, `explosion`, `discharge`, `alarm`, `alarm2`, `robocellFail`, `genRobot`, `needRuna`, `useRuna`, `off`, `allAct`, `beginAct`, `shine`, `signal`, `command`, `move`, `moveTo`, `sound`, `replic`, `receipt`, `loot`

</details>

<details><summary>fe.serv.Item (0/7)</summary>

- **Без отметки** — `Item`, `itemTip`, `getPrice`, `getMultPrice`, `checkAuto`, `save`, `trade`

</details>

<details><summary>fe.serv.LootGen (0/9)</summary>

- **Без отметки** — `LootGen`, `init`, `getRandom`, `newLoot`, `lootId`, `lootCont`, `lootDrop`, `replic`, `isrnd`

</details>

<details><summary>fe.serv.NPC (0/14)</summary>

- **Без отметки** — `NPC`, `save`, `setInter`, `init`, `trig`, `refresh`, `landing`, `activate`, `pip`, `check`, `setStatus`, `setIco`, `repair`, `patient`

</details>

<details><summary>fe.serv.Script (0/5)</summary>

- **Без отметки** — `Script`, `analiz`, `start`, `step`, `com`

</details>

<details><summary>fe.serv.Vendor (0/5)</summary>

- **Без отметки** — `Vendor`, `setRndBuys`, `reset`, `refill`, `save`

</details>

<details><summary>fe.unit.Armor (0/7)</summary>

- **Без отметки** — `Armor`, `getXmlParam`, `setArmor`, `damage`, `repair`, `needComp`, `upgrade`

</details>

<details><summary>fe.unit.Coord (0/3)</summary>

- **Без отметки** — `Coord`, `rndOpened`, `step`

</details>

<details><summary>fe.unit.Effect (0/9)</summary>

- **Без отметки** — `Effect`, `getXmlParam`, `setEff`, `checkT`, `visEff`, `unsetEff`, `secEffect`, `stepEffect`, `step`

</details>

<details><summary>fe.unit.Invent (0/38)</summary>

- **Без отметки** — `Invent`, `nextItem`, `getMed`, `usePotion`, `useItem`, `useFav`, `addWeapon`, `remWeapon`, `updWeapon`, `respectWeapon`, `repWeapon`, `repairWeapon`, `favItem`, `addArmor`, `addSpell`, `addAllSpells`, `take`, `plus`, `plusItem`, `minusItem`, `checkKol`, `calcMass`, `calcWeaponMass`, `damageItems`, `retMass`, `drop`, `takeScript`, `getKolAmmos`, `useRollup`, `addMin`, `addBegin`, `addAllWeapon`, `addAllAmmo`, `addAllItem`, `addAllArmor`, `addAll`, `addLoad`, `save`

</details>

<details><summary>fe.unit.Mine (0/11)</summary>

- **Без отметки** — `Mine`, `putLoc`, `setLevel`, `setNull`, `save`, `setVis`, `dropLoot`, `remine`, `activate`, `die`, `control`

</details>

<details><summary>fe.unit.Pers (0/47)</summary>

- **Без отметки** — `Pers`, `save`, `setGlobalDif`, `defaultParams`, `expa`, `getSkLevel`, `getSkBonus`, `skillIsPost`, `getPostSkLevel`, `getWeapLevel`, `getSkillLevel`, `setForcLevel`, `upLevel`, `xpProgress`, `xpProgress06`, `recalcXP`, `addSkillPoint`, `addSkill`, `upSkill`, `setSkill`, `addPerk`, `autoPump`, `perkPoss`, `setSkillParam`, `setBegFactor`, `setFactor`, `setAllSt`, `setPonpon`, `trauma`, `damage`, `die`, `bloodDamage`, `manaDamage`, `heal`, `healAll`, `checkHP`, `traumaParameters`, `armorParameters`, `invMassParam`, `setParameters`, `setInvParameters`, `getLockTip`, `dopusk`, `getLockMaster`, `setRoboowl`, `getLockPickTime`, `repTex`

</details>

<details><summary>fe.unit.Spell (0/13)</summary>

- **Без отметки** — `Spell`, `step`, `cast`, `cast_mwall`, `cast_mshit`, `cast_cryst`, `cast_kdash`, `cast_blast`, `cast_slow`, `cast_moon`, `gwall`, `cast_gwall`, `cast_invulner`

</details>

<details><summary>fe.unit.Unit (11/87)</summary>

- **Частично** — `step`, `outLoc`, `forces`, `run`, `sit`, `unsit`, `collisionAll`, `collisionTile`, `checkStairs`, `checkWater`, `setVisPos`
- **В плане** — `getXmlParam`
- **Без отметки** — `Unit`, `create`, `initIcos`, `initIco`, `save`, `getXmlWeapon`, `getName`, `checkTrig`, `putLoc`, `setLevel`, `setHero`, `setHeroVulners`, `setNull`, `isNoResBoss`, `err`, `control`, `setPos`, `emergence`, `run2`, `checkShelf`, `checkDiagon`, `teleport`, `otryv`, `initBlit`, `blit`, `addVisual`, `remVisual`, `animate`, `sndFall`, `sndRunPlay`, `newPart`, `visDetails`, `setHpbarPos`, `sound`, `actions`, `makeNoise`, `attKorp`, `crash`, `setWeaponPos`, `setPunchWeaponPos`, `destroyWall`, `explosion`, `addEffect`, `remEffect`, `setSkillParam`, `setEffParams`, `damage`, `damageWall`, `heal`, `dopTest`, `udarBullet`, `udarUnit`, `udarBox`, `otbros`, `alarma`, `budilo`, `hack`, `die`, `exterminate`, `expl`, `dropLoot`, `initBurn`, `runScript`, `incStat`, `isMeet`, `getTileVisi`, `listen`, `look`, `findCel`, `setCel`, `findGrenades`, `findLevit`, `command`, `replic`, `isrnd`

</details>

<details><summary>fe.unit.UnitAIRobot (0/12)</summary>

- **Без отметки** — `UnitAIRobot`, `setHero`, `getWeapon`, `save`, `expl`, `damage`, `budilo`, `alarma`, `control`, `actPort`, `jump`, `attack`

</details>

<details><summary>fe.unit.UnitAlicorn (0/25)</summary>

- **Без отметки** — `UnitAlicorn`, `getXmlParam`, `setWeaponPos`, `setLevel`, `putLoc`, `save`, `animate`, `budilo`, `telepat`, `damage`, `alarma`, `die`, `setNull`, `jump`, `control`, `castShit`, `castNomater`, `superSila`, `superSilaVse`, `findBox`, `upTeleObj`, `dropTeleObj`, `throwTele`, `actPort`, `visDetails`

</details>

<details><summary>fe.unit.UnitAnt (0/11)</summary>

- **Без отметки** — `UnitAnt`, `setHero`, `getXmlParam`, `alarma`, `expl`, `setVisPos`, `animate`, `jump`, `control`, `checkStairs`, `attack`

</details>

<details><summary>fe.unit.UnitBat (0/6)</summary>

- **Без отметки** — `UnitBat`, `setHero`, `setNull`, `animate`, `alarma`, `control`

</details>

<details><summary>fe.unit.UnitBloat (0/12)</summary>

- **Без отметки** — `UnitBloat`, `getXmlParam`, `setHero`, `setNull`, `save`, `otbros`, `emit`, `expl`, `dropLoot`, `incStat`, `animate`, `control`

</details>

<details><summary>fe.unit.UnitBloatEmitter (0/7)</summary>

- **Без отметки** — `UnitBloatEmitter`, `setVisPos`, `setNull`, `emit`, `expl`, `dropLoot`, `control`

</details>

<details><summary>fe.unit.UnitBossAlicorn (0/20)</summary>

- **Без отметки** — `UnitBossAlicorn`, `setLevel`, `dropLoot`, `setWeaponPos`, `expl`, `putLoc`, `setNull`, `animate`, `setVisPos`, `emit`, `teleport`, `udarBullet`, `control`, `attack`, `findBox`, `upTeleObj`, `dropTeleObj`, `throwTele`, `die`, `command`

</details>

<details><summary>fe.unit.UnitBossDron (0/12)</summary>

- **Без отметки** — `UnitBossDron`, `dropLoot`, `setLevel`, `expl`, `setNull`, `animate`, `setVisPos`, `emit`, `control`, `castShit`, `attack`, `command`

</details>

<details><summary>fe.unit.UnitBossEncl (0/12)</summary>

- **Без отметки** — `UnitBossEncl`, `die`, `putLoc`, `setLevel`, `animate`, `setWeaponPos`, `dropLoot`, `emit`, `setNull`, `control`, `attack`, `command`

</details>

<details><summary>fe.unit.UnitBossNecr (0/16)</summary>

- **Без отметки** — `UnitBossNecr`, `setLevel`, `animate`, `setWeaponPos`, `damage`, `setNull`, `jump`, `control`, `die`, `castProtect`, `spawn`, `castCurse`, `resetProtect`, `setVis`, `dropLoot`, `command`

</details>

<details><summary>fe.unit.UnitBossRaider (0/14)</summary>

- **Без отметки** — `UnitBossRaider`, `save`, `setLevel`, `animate`, `setWeaponPos`, `dropLoot`, `damage`, `emit`, `setNull`, `jump`, `control`, `attack`, `quake`, `command`

</details>

<details><summary>fe.unit.UnitBossUltra (0/15)</summary>

- **Без отметки** — `UnitBossUltra`, `dropLoot`, `setLevel`, `expl`, `putLoc`, `setNull`, `save`, `animate`, `setVisPos`, `setWeaponPos`, `emit`, `control`, `castShit`, `attack`, `command`

</details>

<details><summary>fe.unit.UnitCaptive (0/6)</summary>

- **Без отметки** — `UnitCaptive`, `save`, `animate`, `command`, `free`, `control`

</details>

<details><summary>fe.unit.UnitDamager (0/16)</summary>

- **Без отметки** — `UnitDamager`, `setWeapon`, `save`, `getXmlParam`, `setLevel`, `putLoc`, `setStatus`, `setVis`, `expl`, `disarm`, `dropLoot`, `iExpl`, `activate`, `command`, `setCel`, `control`

</details>

<details><summary>fe.unit.UnitDestr (0/3)</summary>

- **Без отметки** — `UnitDestr`, `setLevel`, `control`

</details>

<details><summary>fe.unit.UnitDron (0/9)</summary>

- **Без отметки** — `UnitDron`, `save`, `expl`, `forces`, `alarma`, `animate`, `setWeaponPos`, `control`, `udarBullet`

</details>

<details><summary>fe.unit.UnitEncl (0/5)</summary>

- **Без отметки** — `UnitEncl`, `addVisual`, `setLevel`, `attack`, `animate`

</details>

<details><summary>fe.unit.UnitEqd (0/4)</summary>

- **Без отметки** — `UnitEqd`, `dropLoot`, `animate`, `setWeaponPos`

</details>

<details><summary>fe.unit.UnitFish (0/7)</summary>

- **Без отметки** — `UnitFish`, `setHero`, `setNull`, `animate`, `alarma`, `jump`, `control`

</details>

<details><summary>fe.unit.UnitGutsy (0/8)</summary>

- **Без отметки** — `UnitGutsy`, `forces`, `setLevel`, `setNull`, `animate`, `setWeaponPos`, `jump`, `attack`

</details>

<details><summary>fe.unit.UnitHellhound (0/9)</summary>

- **Без отметки** — `UnitHellhound`, `getXmlParam`, `putLoc`, `checkJump`, `jump`, `control`, `checkStairs`, `look`, `animate`

</details>

<details><summary>fe.unit.UnitMWall (0/7)</summary>

- **Без отметки** — `UnitMWall`, `expl`, `addVisual`, `visDetails`, `control`, `setNull`, `die`

</details>

<details><summary>fe.unit.UnitMerc (0/8)</summary>

- **Без отметки** — `UnitMerc`, `addVisual`, `remVisual`, `setVisPos`, `setWeaponPos`, `dropLoot`, `attack`, `animate`

</details>

<details><summary>fe.unit.UnitMonstrik (0/8)</summary>

- **Без отметки** — `UnitMonstrik`, `setHero`, `alarma`, `expl`, `animate`, `jump`, `control`, `attack`

</details>

<details><summary>fe.unit.UnitMsp (0/9)</summary>

- **Без отметки** — `UnitMsp`, `putLoc`, `expl`, `setVisPos`, `animate`, `jump`, `dropLoot`, `setLevel`, `control`

</details>

<details><summary>fe.unit.UnitNPC (0/10)</summary>

- **Без отметки** — `UnitNPC`, `addVisual`, `setInter`, `animate`, `hide`, `npcFun`, `command`, `analiz`, `findCel`, `control`

</details>

<details><summary>fe.unit.UnitNecros (0/5)</summary>

- **Без отметки** — `UnitNecros`, `forces`, `expl`, `animate`, `control`

</details>

<details><summary>fe.unit.UnitPet (0/21)</summary>

- **Без отметки** — `UnitPet`, `expl`, `step`, `forces`, `heal`, `setNull`, `setLevel`, `setWeaponPos`, `animate`, `visDetails`, `getFlyPoint`, `visCelUnit`, `findCel`, `goto`, `atk`, `call`, `recall`, `die`, `resurrect`, `repair`, `control`

</details>

<details><summary>fe.unit.UnitPhoenix (0/9)</summary>

- **Без отметки** — `UnitPhoenix`, `damage`, `die`, `expl`, `animate`, `command`, `setNull`, `tame`, `control`

</details>

<details><summary>fe.unit.UnitPlayer (8/74)</summary>

- **Частично** — `UnitPlayer`, `outLoc`, `forces`, `sit`, `control`, `animate`, `getStayFrame`, `otherVisual`
- **В плане** — `setWeaponPos`, `changeArmor`
- **Без отметки** — `testFunction`, `attach`, `setNull`, `setSpeeds`, `inLoc`, `addVisual`, `setLocPos`, `actions`, `otbrosTele`, `actPort`, `alicornPort`, `checkPort`, `manaSpell`, `castSpell`, `spellDisact`, `bindChain`, `actTele`, `throwTele`, `throwForceRelat`, `dropTeleObj`, `actAction`, `crackAction`, `chit`, `controlOff`, `controlOn`, `lookInvis`, `lineCel`, `lurk`, `unlurk`, `setAddictions`, `endAllEffect`, `clearAddictions`, `observation`, `heal`, `udarUnit`, `raddamage`, `damage`, `electroDamage`, `udarBox`, `die`, `resurect`, `changeWeapon`, `changePaintWeapon`, `changeWeaponNow`, `getInvAmmo`, `changeSpell`, `setPunchWeaponPos`, `armorAbil`, `callPet`, `uncallPet`, `alicornOn`, `alicornOff`, `ratOn`, `ratOff`, `anim`, `chSloy`, `setFilters`, `stopAnim`, `refreshVis`, `visDetails`, `showElectroBlock`, `replic`, `sndStep`, `sndFall`

</details>

<details><summary>fe.unit.UnitPon (0/6)</summary>

- **Без отметки** — `UnitPon`, `setWeaponPos`, `weaponLevit`, `sndStep`, `sndFall`, `command`

</details>

<details><summary>fe.unit.UnitPonPon (0/6)</summary>

- **Без отметки** — `UnitPonPon`, `setNull`, `save`, `animate`, `command`, `control`

</details>

<details><summary>fe.unit.UnitProtect (0/6)</summary>

- **Без отметки** — `UnitProtect`, `dropLoot`, `setHero`, `animate`, `setWeaponPos`, `jump`

</details>

<details><summary>fe.unit.UnitRaider (0/18)</summary>

- **Без отметки** — `UnitRaider`, `getXmlParam`, `setHero`, `save`, `setWeaponPos`, `animate`, `alarma`, `dropLoot`, `emit`, `actions`, `setNull`, `jump`, `checkJump`, `control`, `damage`, `replic`, `attack`, `command`

</details>

<details><summary>fe.unit.UnitRanger (0/3)</summary>

- **Без отметки** — `UnitRanger`, `attack`, `animate`

</details>

<details><summary>fe.unit.UnitRobobrain (0/3)</summary>

- **Без отметки** — `UnitRobobrain`, `animate`, `setWeaponPos`

</details>

<details><summary>fe.unit.UnitRoller (0/9)</summary>

- **Без отметки** — `UnitRoller`, `expl`, `setVisPos`, `dropLoot`, `animate`, `setNull`, `jump`, `control`, `attack`

</details>

<details><summary>fe.unit.UnitScythe (0/8)</summary>

- **Без отметки** — `UnitScythe`, `setNull`, `forces`, `putLoc`, `animate`, `getNapr`, `run`, `control`

</details>

<details><summary>fe.unit.UnitSentinel (0/9)</summary>

- **Без отметки** — `UnitSentinel`, `dropLoot`, `setLevel`, `expl`, `setNull`, `animate`, `setWeaponPos`, `jump`, `attack`

</details>

<details><summary>fe.unit.UnitSlaver (0/1)</summary>

- **Без отметки** — `UnitSlaver`

</details>

<details><summary>fe.unit.UnitSlime (0/8)</summary>

- **Без отметки** — `UnitSlime`, `setNull`, `putLoc`, `setVisPos`, `setVis`, `setCel`, `activate`, `control`

</details>

<details><summary>fe.unit.UnitSpectre (0/6)</summary>

- **Без отметки** — `UnitSpectre`, `forces`, `udarBullet`, `command`, `animate`, `control`

</details>

<details><summary>fe.unit.UnitSpriteBot (0/9)</summary>

- **Без отметки** — `UnitSpriteBot`, `expl`, `forces`, `setNull`, `setWeaponPos`, `alarma`, `animate`, `zlo`, `control`

</details>

<details><summary>fe.unit.UnitThunderHead (0/17)</summary>

- **Без отметки** — `UnitThunderHead`, `putLoc`, `setNull`, `createTurret`, `dieTurret`, `setVisPos`, `run`, `setUgolPos`, `setLevel`, `dopTest`, `control`, `animate`, `makeNoise`, `command`, `emit`, `vzdrzhne`, `vsos`

</details>

<details><summary>fe.unit.UnitThunderTurret (0/10)</summary>

- **Без отметки** — `UnitThunderTurret`, `mega`, `run`, `control`, `setLevel`, `expl`, `animate`, `setVisPos`, `makeNoise`, `setHpbarPos`

</details>

<details><summary>fe.unit.UnitTrain (0/6)</summary>

- **Без отметки** — `UnitTrain`, `control`, `setNull`, `die`, `visDetails`, `setLevel`

</details>

<details><summary>fe.unit.UnitTransmitter (0/6)</summary>

- **Без отметки** — `UnitTransmitter`, `putLoc`, `expl`, `setVisPos`, `locout`, `control`

</details>

<details><summary>fe.unit.UnitTrap (0/7)</summary>

- **Без отметки** — `UnitTrap`, `expl`, `setVis`, `disarm`, `save`, `klac`, `control`

</details>

<details><summary>fe.unit.UnitTrigger (0/16)</summary>

- **Без отметки** — `UnitTrigger`, `save`, `getXmlParam`, `putLoc`, `setLevel`, `setDamager`, `setStatus`, `die`, `setVis`, `expl`, `setArea`, `areaTest`, `disarm`, `rearm`, `activate`, `control`

</details>

<details><summary>fe.unit.UnitTurret (0/17)</summary>

- **Без отметки** — `UnitTurret`, `save`, `putLoc`, `setLevel`, `setVisPos`, `animate`, `setPos`, `alarma`, `setNull`, `hack`, `expl`, `setWeaponPos`, `otryv`, `command`, `damage`, `findCel`, `control`

</details>

<details><summary>fe.unit.UnitVortex (0/8)</summary>

- **Без отметки** — `UnitVortex`, `expl`, `forces`, `destroyWall`, `setNull`, `alarma`, `animate`, `control`

</details>

<details><summary>fe.unit.UnitZebra (0/5)</summary>

- **Без отметки** — `UnitZebra`, `animate`, `control`, `damage`, `showThis`

</details>

<details><summary>fe.unit.UnitZombie (0/28)</summary>

- **Без отметки** — `UnitZombie`, `setHero`, `getXmlParam`, `setLevel`, `setWeaponPos`, `save`, `setPos`, `animate`, `alarma`, `die`, `command`, `actions`, `setNull`, `jump`, `initBurn`, `zakop`, `vykop`, `checkJump`, `destroyWall`, `resurrect`, `quake`, `control`, `setSuper`, `findSuper`, `superSila`, `superSila2`, `superSilaVse`, `dropLoot`

</details>

<details><summary>fe.unit.VirtualUnit (0/6)</summary>

- **Без отметки** — `VirtualUnit`, `damage`, `udarBullet`, `udarUnit`, `udarBox`, `die`

</details>

<details><summary>fe.weapon.Bullet (0/19)</summary>

- **Без отметки** — `Bullet`, `step`, `setNull`, `err`, `bindMove`, `accuracy`, `popadalo`, `udar`, `run`, `sound`, `explosion`, `iExpl`, `explRun`, `explDestroy`, `explGas`, `explBlast`, `explBullet`, `explVis`, `explLiquid`

</details>

<details><summary>fe.weapon.MagSymbol (0/5)</summary>

- **Без отметки** — `MagSymbol`, `step`, `setNull`, `spellCast`, `err`

</details>

<details><summary>fe.weapon.PhisBullet (0/6)</summary>

- **Без отметки** — `PhisBullet`, `step`, `sensor`, `checkWater`, `popadalo`, `run`

</details>

<details><summary>fe.weapon.SmartBullet (0/3)</summary>

- **Без отметки** — `SmartBullet`, `setCel`, `step`

</details>

<details><summary>fe.weapon.Trasser (0/3)</summary>

- **Без отметки** — `Trasser`, `trass`, `run`

</details>

<details><summary>fe.weapon.WClub (0/12)</summary>

- **Без отметки** — `WClub`, `addVisual`, `remVisual`, `setPers`, `lineCel`, `actions`, `shoot`, `resultDamage`, `resultRapid`, `weaponAttack`, `crash`, `animate`

</details>

<details><summary>fe.weapon.WKick (0/4)</summary>

- **Без отметки** — `WKick`, `actions`, `attack`, `animate`

</details>

<details><summary>fe.weapon.WMagic (0/7)</summary>

- **Без отметки** — `WMagic`, `attack`, `setPers`, `resultDamage`, `resultPrec`, `shoot`, `animate`

</details>

<details><summary>fe.weapon.WPaint (0/6)</summary>

- **Без отметки** — `WPaint`, `lineCel`, `actions`, `attack`, `setPaint`, `animate`

</details>

<details><summary>fe.weapon.WPunch (0/4)</summary>

- **Без отметки** — `WPunch`, `actions`, `attack`, `animate`

</details>

<details><summary>fe.weapon.WThrow (0/11)</summary>

- **Без отметки** — `WThrow`, `attack`, `getVel`, `getRot`, `shoot`, `setTrass`, `reloadWeapon`, `getAmmo`, `animate`, `detonator`, `setNull`

</details>

<details><summary>fe.weapon.Weapon (0/40)</summary>

- **Без отметки** — `Weapon`, `create`, `err`, `getXmlParam`, `getVisParam`, `getSndParam`, `getDopParam`, `getPhisParam`, `getCharParam`, `getAmmoParam`, `updVariant`, `step`, `addVisual`, `addVisual2`, `setNull`, `setPers`, `actions`, `attack`, `weaponAttack`, `checkAvail`, `attackPos`, `getBulXY`, `shoot`, `resultDamage`, `resultPrec`, `resultRapid`, `setTrass`, `isLine`, `setBullet`, `reloadWeapon`, `setAmmo`, `unloadWeapon`, `status`, `avail`, `repair`, `crash`, `initReload`, `detonator`, `animate`, `write`

</details>

<details><summary>visualPlayer (1/1)</summary>

- **Частично** — `visualPlayer`

</details>
