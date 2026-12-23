# Уровни переноса AS3

[Статусы и ссылки на Rust](porting-map.md) · [Генератор](../tools/porting_map.py)

[Реализация уровня 0 и порядок работы](port.md#уровень-0) · [Генератор полей](../tools/class_fields.py)

Начинайте с уровня 0. На нём находятся описания классов, поля и конструкторы без обнаруженных вызовов. Остальные методы без зависимостей попадают на уровень 1. Каждый следующий уровень выше самой глубокой прямой зависимости на единицу. Тело конструктора с вызовами располагается рядом с логикой своего уровня.

Генератор разбирает явные вызовы, конструкторы, наследование, поля и типизированные локальные переменные. Динамические свойства, события, код кадров, вызовы через XML и часть цепочек объектов требуют ручной сверки. Уровень задаёт порядок работы, статус отражает уже перенесённые части.

| Уровень | Методов | Есть код Rust | Из плана |
|---:|---:|---:|---:|
| [0](#level-0) | 32 | 32 | 0 |
| [1](#level-1) | 525 | 525 | 0 |
| [2](#level-2) | 191 | 191 | 0 |
| [3](#level-3) | 104 | 104 | 0 |
| [4](#level-4) | 69 | 69 | 0 |
| [5](#level-5) | 107 | 107 | 0 |
| [6](#level-6) | 122 | 5 | 0 |
| [7](#level-7) | 84 | 2 | 0 |
| [8](#level-8) | 36 | 0 | 0 |
| [9](#level-9) | 16 | 0 | 1 |
| [10](#level-10) | 19 | 1 | 0 |
| [11](#level-11) | 7 | 0 | 0 |
| [12](#level-12) | 2 | 0 | 0 |
| [13](#level-13) | 1 | 0 | 0 |
| [14](#level-14) | 2 | 0 | 0 |
| [15](#level-15) | 104 | 4 | 0 |
| [16](#level-16) | 161 | 0 | 0 |
| [17](#level-17) | 80 | 1 | 0 |
| [18](#level-18) | 62 | 3 | 0 |
| [19](#level-19) | 19 | 4 | 0 |
| [20](#level-20) | 12 | 0 | 0 |
| [21](#level-21) | 3 | 0 | 0 |
| [22](#level-22) | 3 | 1 | 1 |
| [23](#level-23) | 1 | 0 | 0 |
| [24](#level-24) | 1 | 0 | 0 |
| [25](#level-25) | 4 | 0 | 0 |
| [26](#level-26) | 1 | 1 | 0 |
| [27](#level-27) | 1 | 0 | 0 |

## Связанные группы

Методы внутри группы связаны циклом. Их удобно переносить одним блоком. В таблицах группы отмечены буквой G.

<details><summary>G1 · уровень 15 · 99 методов · fe.World.ativateLoc</summary>

`fe.World.ativateLoc`, `fe.World.endgame`, `fe.World.showScene`, `fe.inter.GUI.dialog`, `fe.inter.GUI.informText`, `fe.inter.GUI.offCelObj`, `fe.inter.GUI.unshowSelector`, `fe.inter.PipBuck.onoff`, `fe.inter.Stand.onoff`, `fe.loc.Area.step`, `fe.loc.Box.die`, `fe.loc.Game.addQuest`, `fe.loc.Game.checkQuests`, `fe.loc.Game.closeQuest`, `fe.loc.Game.incQuests`, `fe.loc.Game.runScript`, `fe.loc.Game.showQuest`, `fe.loc.Land.ativateLoc`, `fe.loc.Land.gotoLoc`, `fe.loc.Land.gotoProb`, `fe.loc.Land.gotoXY`, `fe.loc.Location.createUnit`, `fe.loc.Location.enemySpawn`, `fe.loc.Location.hitTile`, `fe.loc.Location.openAllPrize`, `fe.loc.Location.out`, `fe.loc.Location.reactivate`, `fe.loc.Location.signal`, `fe.loc.Loot.Loot`, `fe.loc.Probation.check`, `fe.loc.Probation.closeProb`, `fe.loc.Probation.out`, `fe.loc.Probation.over`, `fe.loc.Probation.showHelp`, `fe.loc.Quest.check`, `fe.loc.Quest.close`, `fe.loc.Quest.closeSub`, `fe.loc.Quest.isClosed`, `fe.serv.Interact.Interact`, `fe.serv.Interact.act`, `fe.serv.Interact.actOsn`, `fe.serv.Interact.allAct`, `fe.serv.Interact.command`, `fe.serv.Interact.dieCont`, `fe.serv.Interact.discharge`, `fe.serv.Interact.explosion`, `fe.serv.Interact.load`, `fe.serv.Interact.loot`, `fe.serv.Interact.setAct`, `fe.serv.Interact.step`, `fe.serv.LootGen.lootCont`, `fe.serv.LootGen.lootDrop`, `fe.serv.LootGen.lootId`, `fe.serv.LootGen.newLoot`, `fe.serv.Script.com`, `fe.serv.Script.start`, `fe.unit.Invent.addWeapon`, `fe.unit.Invent.damageItems`, `fe.unit.Invent.drop`, `fe.unit.Invent.remWeapon`, `fe.unit.Invent.take`, `fe.unit.Invent.updWeapon`, `fe.unit.Invent.useItem`, `fe.unit.Invent.useRollup`, `fe.unit.Pers.bloodDamage`, `fe.unit.Pers.damage`, `fe.unit.Pers.die`, `fe.unit.Unit.Unit`, `fe.unit.Unit.actions`, `fe.unit.Unit.create`, `fe.unit.Unit.damage`, `fe.unit.Unit.damageWall`, `fe.unit.Unit.destroyWall`, `fe.unit.Unit.die`, `fe.unit.Unit.dropLoot`, `fe.unit.Unit.putLoc`, `fe.unit.Unit.run`, `fe.unit.Unit.runScript`, `fe.unit.Unit.step`, `fe.unit.UnitMWall.UnitMWall`, `fe.unit.UnitPlayer.alicornOff`, `fe.unit.UnitPlayer.alicornOn`, `fe.unit.UnitPlayer.changeWeapon`, `fe.unit.UnitPlayer.damage`, `fe.unit.UnitPlayer.die`, `fe.unit.UnitPlayer.electroDamage`, `fe.unit.UnitPlayer.outLoc`, `fe.unit.UnitScythe.UnitScythe`, `fe.unit.UnitThunderTurret.UnitThunderTurret`, `fe.weapon.Bullet.Bullet`, `fe.weapon.Bullet.explBlast`, `fe.weapon.Bullet.explBullet`, `fe.weapon.Bullet.explDestroy`, `fe.weapon.Bullet.explGas`, `fe.weapon.Bullet.explRun`, `fe.weapon.Bullet.explosion`, `fe.weapon.Bullet.iExpl`, `fe.weapon.WClub.WClub`, `fe.weapon.Weapon.create`

</details>

<a id="level-0"></a>

## Уровень 0

<details><summary>Описания классов и полей</summary>

`fe.AllData`, `fe.GameData`, `fe.MainMenu`, `fe.Obj`, `fe.Pt`, `fe.Res`, `fe.Snd`, `fe.TextLoader`, `fe.World`, `fe.graph.BackObj`, `fe.graph.Displ`, `fe.graph.Emitter`, `fe.graph.GrLoader`, `fe.graph.Grafon`, `fe.graph.Material`, `fe.graph.Part`, `fe.inter.Appear`, `fe.inter.Camera`, `fe.inter.Consol`, `fe.inter.Ctr`, `fe.inter.GUI`, `fe.inter.PipBuck`, `fe.inter.PipPage`, `fe.inter.PipPageApp`, `fe.inter.PipPageInfo`, `fe.inter.PipPageInv`, `fe.inter.PipPageMed`, `fe.inter.PipPageOpt`, `fe.inter.PipPageStat`, `fe.inter.PipPageVault`, `fe.inter.PipPageVend`, `fe.inter.PipPageWork`, `fe.inter.Sats`, `fe.inter.SatsCel`, `fe.inter.Stand`, `fe.loc.Area`, `fe.loc.Bonus`, `fe.loc.Box`, `fe.loc.CheckPoint`, `fe.loc.Form`, `fe.loc.Game`, `fe.loc.Land`, `fe.loc.LandAct`, `fe.loc.LandLoader`, `fe.loc.Location`, `fe.loc.Loot`, `fe.loc.Probation`, `fe.loc.Quest`, `fe.loc.Room`, `fe.loc.Tile`, `fe.loc.Trap`, `fe.rooms.Rooms`, `fe.rooms.RoomsCamp`, `fe.rooms.RoomsCanter`, `fe.rooms.RoomsEncl`, `fe.rooms.RoomsMane`, `fe.rooms.RoomsMbase`, `fe.rooms.RoomsPi`, `fe.rooms.RoomsPlant`, `fe.rooms.RoomsProb`, `fe.rooms.RoomsSerial`, `fe.rooms.RoomsSerial2`, `fe.rooms.RoomsSewer`, `fe.rooms.RoomsStable`, `fe.serv.BlitAnim`, `fe.serv.Desintegr`, `fe.serv.Interact`, `fe.serv.Item`, `fe.serv.LootGen`, `fe.serv.NPC`, `fe.serv.Script`, `fe.serv.Vendor`, `fe.unit.Armor`, `fe.unit.Coord`, `fe.unit.Effect`, `fe.unit.Invent`, `fe.unit.Mine`, `fe.unit.Pers`, `fe.unit.Spell`, `fe.unit.Unit`, `fe.unit.UnitAIRobot`, `fe.unit.UnitAlicorn`, `fe.unit.UnitAnt`, `fe.unit.UnitBat`, `fe.unit.UnitBloat`, `fe.unit.UnitBloatEmitter`, `fe.unit.UnitBossAlicorn`, `fe.unit.UnitBossDron`, `fe.unit.UnitBossEncl`, `fe.unit.UnitBossNecr`, `fe.unit.UnitBossRaider`, `fe.unit.UnitBossUltra`, `fe.unit.UnitCaptive`, `fe.unit.UnitDamager`, `fe.unit.UnitDestr`, `fe.unit.UnitDron`, `fe.unit.UnitEncl`, `fe.unit.UnitEqd`, `fe.unit.UnitFish`, `fe.unit.UnitGutsy`, `fe.unit.UnitHellhound`, `fe.unit.UnitMWall`, `fe.unit.UnitMerc`, `fe.unit.UnitMonstrik`, `fe.unit.UnitMsp`, `fe.unit.UnitNPC`, `fe.unit.UnitNecros`, `fe.unit.UnitPet`, `fe.unit.UnitPhoenix`, `fe.unit.UnitPlayer`, `fe.unit.UnitPon`, `fe.unit.UnitPonPon`, `fe.unit.UnitProtect`, `fe.unit.UnitRaider`, `fe.unit.UnitRanger`, `fe.unit.UnitRobobrain`, `fe.unit.UnitRoller`, `fe.unit.UnitScythe`, `fe.unit.UnitSentinel`, `fe.unit.UnitSlaver`, `fe.unit.UnitSlime`, `fe.unit.UnitSpectre`, `fe.unit.UnitSpriteBot`, `fe.unit.UnitThunderHead`, `fe.unit.UnitThunderTurret`, `fe.unit.UnitTrain`, `fe.unit.UnitTransmitter`, `fe.unit.UnitTrap`, `fe.unit.UnitTrigger`, `fe.unit.UnitTurret`, `fe.unit.UnitVortex`, `fe.unit.UnitZebra`, `fe.unit.UnitZombie`, `fe.unit.VirtualUnit`, `fe.weapon.Bullet`, `fe.weapon.MagSymbol`, `fe.weapon.PhisBullet`, `fe.weapon.SmartBullet`, `fe.weapon.Trasser`, `fe.weapon.WClub`, `fe.weapon.WKick`, `fe.weapon.WMagic`, `fe.weapon.WPaint`, `fe.weapon.WPunch`, `fe.weapon.WThrow`, `fe.weapon.Weapon`, `visualPlayer`

</details>

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.AllData.AllData` L7041 | Перенесено | — |
| `fe.GameData.GameData` L2707 | Перенесено | — |
| `fe.Pt.Pt` L31 | Перенесено | — |
| `fe.Res.Res` L33 | Перенесено | — |
| `fe.Snd.Snd` L408 | Перенесено | — |
| `fe.TextLoader.TextLoader` L32 | Перенесено | — |
| `fe.graph.Displ.Displ` L56 | Перенесено | — |
| `fe.graph.GrLoader.GrLoader` L27 | Перенесено | — |
| `fe.inter.Camera.Camera` L64 | Перенесено | — |
| `fe.inter.Consol.Consol` L71 | Перенесено | — |
| `fe.inter.Sats.Sats` L53 | Перенесено | — |
| `fe.loc.Form.Form` L44 | Сверено | — |
| `fe.loc.LandAct.LandAct` L102 | Сверено | — |
| `fe.loc.Quest.Quest` L85 | Сверено | — |
| `fe.loc.Room.Room` L28 | Сверено | — |
| `fe.loc.Tile.Tile` L104 | Сверено | — |
| `fe.rooms.RoomsCamp.RoomsCamp` L855 | Перенесено | — |
| `fe.rooms.RoomsCanter.RoomsCanter` L6711 | Перенесено | — |
| `fe.rooms.RoomsEncl.RoomsEncl` L3248 | Перенесено | — |
| `fe.rooms.RoomsMane.RoomsMane` L5894 | Перенесено | — |
| `fe.rooms.RoomsMbase.RoomsMbase` L4319 | Перенесено | — |
| `fe.rooms.RoomsPi.RoomsPi` L4879 | Перенесено | — |
| `fe.rooms.RoomsPlant.RoomsPlant` L5737 | Перенесено | — |
| `fe.rooms.RoomsProb.RoomsProb` L6862 | Перенесено | — |
| `fe.rooms.RoomsSerial.RoomsSerial` L6832 | Перенесено | — |
| `fe.rooms.RoomsSerial2.RoomsSerial2` L7661 | Перенесено | — |
| `fe.rooms.RoomsSewer.RoomsSewer` L3790 | Перенесено | — |
| `fe.rooms.RoomsStable.RoomsStable` L4680 | Перенесено | — |
| `fe.serv.BlitAnim.BlitAnim` L3681 | Сверено | — |
| `fe.serv.LootGen.LootGen` L24 | Перенесено | — |
| `fe.weapon.Trasser.Trasser` L51 | Перенесено | — |
| `visualPlayer.visualPlayer` L23 | Перенесено | — |

<a id="level-1"></a>

## Уровень 1

[План переноса по подсистемам](level-1.md)

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.MainMenu.funAboutOk` L729 | Перенесено | — |
| `fe.MainMenu.funOut` L235 | Перенесено | — |
| `fe.MainMenu.funOver` L229 | Перенесено | — |
| `fe.MainMenu.infoMode` L669 | Перенесено | — |
| `fe.MainMenu.log` L799 | Перенесено | — |
| `fe.MainMenu.mainLoadOff` L412 | Перенесено | — |
| `fe.MainMenu.mainMenuOn` L118 | Перенесено | — |
| `fe.MainMenu.mainNewOff` L530 | Перенесено | — |
| `fe.MainMenu.selectHandler` L475 | Перенесено | — |
| `fe.MainMenu.setLangButtons` L241 | Перенесено | — |
| `fe.MainMenu.setMainButton` L310 | Перенесено | — |
| `fe.MainMenu.setScrollInfo` L335 | Перенесено | — |
| `fe.MainMenu.showButtons` L708 | Перенесено | — |
| `fe.MainMenu.updNewMode` L640 | Перенесено | — |
| `fe.Obj.Obj` L62 | Перенесено | `fe.Pt.Pt` (0) |
| `fe.Obj.areaTest` L287 | Перенесено | — |
| `fe.Obj.bindMove` L259 | Перенесено | — |
| `fe.Obj.checkStay` L192 | Перенесено | — |
| `fe.Obj.command` L221 | Перенесено | — |
| `fe.Obj.copy` L269 | Перенесено | — |
| `fe.Obj.die` L188 | Перенесено | — |
| `fe.Obj.getRasst2` L196 | Перенесено | — |
| `fe.Obj.locout` L296 | Перенесено | — |
| `fe.Obj.norma` L248 | Перенесено | — |
| `fe.Obj.save` L216 | Перенесено | — |
| `fe.Obj.setArmor` L67 | Перенесено | — |
| `fe.Obj.setColor` L117 | Перенесено | — |
| `fe.Obj.setEye` L168 | Перенесено | — |
| `fe.Obj.setHair` L173 | Перенесено | — |
| `fe.Obj.setMorda` L105 | Перенесено | — |
| `fe.Obj.setVisState` L184 | Перенесено | — |
| `fe.Obj.setVisible` L154 | Перенесено | — |
| `fe.Obj.udarBullet` L282 | Перенесено | — |
| `fe.Pt.addVisual` L36 | Перенесено | — |
| `fe.Pt.remVisual` L44 | Перенесено | — |
| `fe.Pt.setNull` L52 | Перенесено | — |
| `fe.Pt.step` L65 | Перенесено | — |
| `fe.Res.advText` L266 | Перенесено | — |
| `fe.Res.formatText` L380 | Перенесено | — |
| `fe.Res.gameTime` L385 | Перенесено | — |
| `fe.Res.getClass` L432 | Перенесено | — |
| `fe.Res.getDate` L342 | Перенесено | — |
| `fe.Res.getVis` L412 | Перенесено | — |
| `fe.Res.istxt` L38 | Перенесено | — |
| `fe.Res.lpName` L337 | Перенесено | — |
| `fe.Res.namesArr` L313 | Перенесено | — |
| `fe.Res.numb` L348 | Перенесено | — |
| `fe.Res.rainbow` L394 | Перенесено | — |
| `fe.Res.repText` L273 | Перенесено | — |
| `fe.Snd.initSnd` L447 | Перенесено | — |
| `fe.Snd.loadMusic` L478 | Перенесено | — |
| `fe.Snd.musicLoaded` L515 | Перенесено | — |
| `fe.Snd.onIOError` L503 | Перенесено | — |
| `fe.Snd.pan` L442 | Перенесено | — |
| `fe.Snd.playMusic` L582 | Перенесено | — |
| `fe.Snd.ps` L637 | Перенесено | — |
| `fe.Snd.pshum` L670 | Перенесено | — |
| `fe.Snd.resLoaded` L522 | Перенесено | — |
| `fe.Snd.resetShum` L696 | Перенесено | — |
| `fe.Snd.save` L413 | Перенесено | — |
| `fe.Snd.stopMusic` L614 | Перенесено | — |
| `fe.TextLoader.funProgress` L83 | Перенесено | — |
| `fe.World.consolOnOff` L813 | Перенесено | — |
| `fe.World.cur` L1397 | Перенесено | — |
| `fe.World.gc` L1500 | Перенесено | — |
| `fe.World.getLoadScreen` L1542 | Перенесено | — |
| `fe.World.getSave` L1687 | Перенесено | — |
| `fe.World.initLangs` L493 | Перенесено | `fe.TextLoader.TextLoader` (0) |
| `fe.World.offLoadScreen` L1554 | Перенесено | — |
| `fe.World.possiblyOut` L1448 | Перенесено | — |
| `fe.World.quake` L1419 | Перенесено | — |
| `fe.World.roomsLoadOk` L754 | Перенесено | — |
| `fe.World.textsLoadOk` L541 | Перенесено | — |
| `fe.World.time___metr` L1490 | Перенесено | — |
| `fe.World.waitLoadClick` L1548 | Перенесено | — |
| `fe.graph.BackObj.onoff` L177 | Перенесено | — |
| `fe.graph.Displ.anim` L92 | Перенесено | — |
| `fe.graph.Grafon.allProgress` L260 | Перенесено | — |
| `fe.graph.Grafon.createCursor` L279 | Перенесено | — |
| `fe.graph.Grafon.decal` L1247 | Перенесено | — |
| `fe.graph.Grafon.drawSats` L921 | Перенесено | — |
| `fe.graph.Grafon.getObj` L291 | Перенесено | — |
| `fe.graph.Grafon.gwall` L1310 | Перенесено | — |
| `fe.graph.Grafon.onSats` L927 | Перенесено | — |
| `fe.graph.Grafon.paint` L1319 | Перенесено | — |
| `fe.graph.Grafon.setFonSize` L313 | Перенесено | — |
| `fe.graph.Grafon.setLight` L671 | Перенесено | — |
| `fe.graph.Grafon.setMCT` L748 | Перенесено | — |
| `fe.graph.Grafon.specEffect` L1382 | Перенесено | — |
| `fe.graph.Grafon.warShadow` L343 | Перенесено | — |
| `fe.graph.Part.Part` L61 | Перенесено | `fe.Pt.Pt` (0) |
| `fe.graph.Part.blit` L102 | Перенесено | — |
| `fe.graph.Part.initVis` L109 | Перенесено | — |
| `fe.inter.Appear.chBut` L345 | Перенесено | — |
| `fe.inter.Appear.changeHair1` L338 | Перенесено | — |
| `fe.inter.Appear.funcOff` L163 | Перенесено | — |
| `fe.inter.Appear.funcOn` L142 | Перенесено | — |
| `fe.inter.Appear.setColors` L219 | Перенесено | — |
| `fe.inter.Appear.setRGB` L305 | Перенесено | — |
| `fe.inter.Camera.setKoord` L98 | Перенесено | — |
| `fe.inter.Consol.off` L151 | Перенесено | — |
| `fe.inter.Ctr.checkKey` L451 | Перенесено | — |
| `fe.inter.Ctr.clearAll` L325 | Перенесено | — |
| `fe.inter.Ctr.gotoDef` L397 | Перенесено | — |
| `fe.inter.Ctr.onKeyboardUpEvent` L789 | Перенесено | — |
| `fe.inter.Ctr.onMiddleMouseUp1` L624 | Перенесено | — |
| `fe.inter.Ctr.onMouseMove1` L522 | Перенесено | — |
| `fe.inter.Ctr.onMouseUp1` L568 | Перенесено | — |
| `fe.inter.Ctr.onRightMouse` L576 | Перенесено | — |
| `fe.inter.Ctr.onRightMouseUp1` L599 | Перенесено | — |
| `fe.inter.Ctr.permissKey` L496 | Перенесено | — |
| `fe.inter.Ctr.requestKey` L505 | Перенесено | — |
| `fe.inter.Ctr.requestOk` L512 | Перенесено | — |
| `fe.inter.Ctr.retKey` L474 | Перенесено | — |
| `fe.inter.Ctr.save` L419 | Перенесено | — |
| `fe.inter.Ctr.setKeyboard` L331 | Перенесено | — |
| `fe.inter.Ctr.step` L349 | Перенесено | — |
| `fe.inter.Ctr.updateKeys` L380 | Перенесено | — |
| `fe.inter.GUI.allOff` L764 | Перенесено | — |
| `fe.inter.GUI.diflock` L1499 | Перенесено | — |
| `fe.inter.GUI.hpBarBoss` L1696 | Перенесено | — |
| `fe.inter.GUI.hpBarOnOff` L759 | Перенесено | — |
| `fe.inter.GUI.remStr` L1643 | Перенесено | — |
| `fe.inter.GUI.resizeScreen` L310 | Перенесено | — |
| `fe.inter.GUI.scrollClick` L1737 | Перенесено | — |
| `fe.inter.GUI.setEffects` L1143 | Перенесено | — |
| `fe.inter.GUI.setHolder` L780 | Перенесено | — |
| `fe.inter.GUI.setHp` L938 | Перенесено | — |
| `fe.inter.GUI.setOd` L888 | Перенесено | — |
| `fe.inter.GUI.setOtstup` L1066 | Перенесено | — |
| `fe.inter.GUI.setSats` L2113 | Перенесено | — |
| `fe.inter.GUI.setStatus` L657 | Перенесено | — |
| `fe.inter.GUI.setXp` L1060 | Перенесено | — |
| `fe.inter.PipBuck.assignKey` L439 | Перенесено | — |
| `fe.inter.PipBuck.helpShow` L451 | Перенесено | — |
| `fe.inter.PipBuck.helpUnshow` L457 | Перенесено | — |
| `fe.inter.PipBuck.massShow` L462 | Перенесено | — |
| `fe.inter.PipBuck.massUnshow` L468 | Перенесено | — |
| `fe.inter.PipBuck.med` L585 | Перенесено | — |
| `fe.inter.PipBuck.resizeScreen` L356 | Перенесено | — |
| `fe.inter.PipBuck.ritem3` L572 | Перенесено | — |
| `fe.inter.PipBuck.setArmor` L598 | Перенесено | — |
| `fe.inter.PipBuck.setButtons` L206 | Перенесено | — |
| `fe.inter.PipPage.addVar` L212 | Перенесено | — |
| `fe.inter.PipPage.blue` L207 | Перенесено | — |
| `fe.inter.PipPage.checkCat` L1619 | Перенесено | — |
| `fe.inter.PipPage.checkQuest` L1508 | Перенесено | — |
| `fe.inter.PipPage.itemClick` L970 | Перенесено | — |
| `fe.inter.PipPage.itemRightClick` L974 | Перенесено | — |
| `fe.inter.PipPage.mass` L202 | Перенесено | — |
| `fe.inter.PipPage.pink` L197 | Перенесено | — |
| `fe.inter.PipPage.red` L192 | Перенесено | — |
| `fe.inter.PipPage.scroll` L1676 | Перенесено | — |
| `fe.inter.PipPage.selCat` L1595 | Перенесено | — |
| `fe.inter.PipPage.setButtons` L889 | Перенесено | — |
| `fe.inter.PipPage.setSigns` L957 | Перенесено | — |
| `fe.inter.PipPage.setStatItem` L962 | Перенесено | — |
| `fe.inter.PipPage.setStyle` L158 | Перенесено | — |
| `fe.inter.PipPage.setSubPages` L953 | Перенесено | — |
| `fe.inter.PipPage.statInfo` L966 | Перенесено | — |
| `fe.inter.PipPage.step` L1680 | Перенесено | — |
| `fe.inter.PipPage.yel` L187 | Перенесено | — |
| `fe.inter.PipPageInfo.funCenter` L810 | Перенесено | — |
| `fe.inter.PipPageInfo.funWMapClick` L852 | Перенесено | — |
| `fe.inter.PipPageInfo.funWMapOver` L857 | Перенесено | — |
| `fe.inter.PipPageInfo.getParam` L461 | Перенесено | — |
| `fe.inter.PipPageInfo.isKol` L295 | Перенесено | — |
| `fe.inter.PipPageInfo.onMouseDown` L787 | Перенесено | — |
| `fe.inter.PipPageInfo.setMapSize` L816 | Перенесено | — |
| `fe.inter.PipPageInv.step` L717 | Перенесено | — |
| `fe.inter.PipPageMed.setStatItem` L197 | Перенесено | — |
| `fe.inter.PipPageOpt.selectHandler` L731 | Перенесено | — |
| `fe.inter.PipPageOpt.setVisKey` L436 | Перенесено | — |
| `fe.inter.PipPageStat.unselSkill` L761 | Перенесено | — |
| `fe.inter.PipPageVault.checkAmmo` L246 | Перенесено | — |
| `fe.inter.PipPageVault.nsClick` L211 | Перенесено | — |
| `fe.inter.PipPageVend.nsClick` L748 | Перенесено | — |
| `fe.inter.PipPageVend.unselBuy` L727 | Перенесено | — |
| `fe.inter.PipPageWork.setStatItem` L285 | Перенесено | — |
| `fe.inter.Sats.drawUnit` L360 | Перенесено | — |
| `fe.inter.Sats.getReady` L297 | Перенесено | — |
| `fe.inter.Sats.mOut` L411 | Перенесено | — |
| `fe.inter.Sats.mOver` L394 | Перенесено | — |
| `fe.inter.Sats.offUnits` L428 | Перенесено | — |
| `fe.inter.SatsCel.run` L50 | Перенесено | — |
| `fe.inter.Stand.itemOut` L576 | Перенесено | — |
| `fe.inter.Stand.resizeScreen` L648 | Перенесено | — |
| `fe.inter.Stand.setButtons` L483 | Перенесено | — |
| `fe.inter.Stand.showWeapon` L426 | Перенесено | — |
| `fe.loc.Area.save` L250 | Перенесено | — |
| `fe.loc.Area.setSize` L376 | Перенесено | — |
| `fe.loc.Bonus.save` L58 | Перенесено | — |
| `fe.loc.Bonus.setSize` L49 | Перенесено | — |
| `fe.loc.Box.addVisual` L460 | Перенесено | — |
| `fe.loc.Box.attDoor` L695 | Перенесено | — |
| `fe.loc.Box.attMoln` L730 | Перенесено | — |
| `fe.loc.Box.checkShelf` L1191 | Перенесено | — |
| `fe.loc.Box.collisionTile` L1260 | Перенесено | — |
| `fe.loc.Box.forces` L889 | Перенесено | — |
| `fe.loc.Box.remVisual` L496 | Перенесено | — |
| `fe.loc.Box.runVis` L1248 | Перенесено | — |
| `fe.loc.CheckPoint.addVisual` L146 | Перенесено | — |
| `fe.loc.Form.setForms` L110 | Перенесено | `fe.loc.Form.Form` (0) |
| `fe.loc.Game.Encounter` L405 | Перенесено | — |
| `fe.loc.Game.Game` L53 | Перенесено | `fe.loc.LandAct.LandAct` (0) |
| `fe.loc.Game.addLimit` L696 | Перенесено | — |
| `fe.loc.Game.addNote` L666 | Перенесено | — |
| `fe.loc.Game.beginGame` L443 | Перенесено | — |
| `fe.loc.Game.checkTravel` L483 | Перенесено | — |
| `fe.loc.Game.getLimit` L681 | Перенесено | — |
| `fe.loc.Game.setTrigger` L676 | Перенесено | — |
| `fe.loc.Game.upLandLevel` L474 | Перенесено | — |
| `fe.loc.Land.createMap` L1138 | Перенесено | — |
| `fe.loc.Land.drawMap` L1518 | Перенесено | — |
| `fe.loc.Land.getAll` L1541 | Перенесено | — |
| `fe.loc.Land.prepareRooms` L153 | Перенесено | `fe.loc.Room.Room` (0) |
| `fe.loc.Land.saveObjs` L1189 | Перенесено | — |
| `fe.loc.LandAct.calcProbs` L252 | Перенесено | — |
| `fe.loc.LandAct.load` L278 | Перенесено | — |
| `fe.loc.LandAct.save` L267 | Перенесено | — |
| `fe.loc.LandLoader.ioErrorHandler` L81 | Перенесено | — |
| `fe.loc.Location.addEnSpawn` L914 | Перенесено | — |
| `fe.loc.Location.addPlayer` L342 | Перенесено | — |
| `fe.loc.Location.addSignPost` L904 | Перенесено | — |
| `fe.loc.Location.budilo` L2858 | Перенесено | — |
| `fe.loc.Location.collisionUnit` L2339 | Перенесено | — |
| `fe.loc.Location.colorFilter` L713 | Перенесено | — |
| `fe.loc.Location.drawMapObj` L2816 | Перенесено | — |
| `fe.loc.Location.electroCheck` L2884 | Перенесено | — |
| `fe.loc.Location.getAbsTile` L2330 | Перенесено | — |
| `fe.loc.Location.getTile` L2321 | Перенесено | — |
| `fe.loc.Location.insKontur` L2456 | Перенесено | — |
| `fe.loc.Location.isAct` L2243 | Перенесено | — |
| `fe.loc.Location.lighting2` L3256 | Перенесено | — |
| `fe.loc.Location.mainFrame` L977 | Перенесено | — |
| `fe.loc.Location.newGrenade` L3509 | Перенесено | — |
| `fe.loc.Location.randomCid` L1726 | Перенесено | — |
| `fe.loc.Location.randomUnit` L1425 | Перенесено | — |
| `fe.loc.Location.remGrenade` L3530 | Перенесено | — |
| `fe.loc.Location.resetUnits` L2238 | Перенесено | — |
| `fe.loc.Location.robocellActivate` L2897 | Перенесено | — |
| `fe.loc.Location.setKolEn` L1037 | Перенесено | — |
| `fe.loc.Location.setNoObj` L936 | Перенесено | — |
| `fe.loc.Location.showSign` L3499 | Перенесено | — |
| `fe.loc.Location.testTile` L2685 | Перенесено | — |
| `fe.loc.Location.uslBontur` L2491 | Перенесено | — |
| `fe.loc.Location.uslKontur` L2473 | Перенесено | — |
| `fe.loc.Location.uslPontur` L2482 | Перенесено | — |
| `fe.loc.Loot.checkShelf` L511 | Перенесено | — |
| `fe.loc.Loot.shine` L262 | Перенесено | — |
| `fe.loc.Probation.checkAllCon` L158 | Перенесено | — |
| `fe.loc.Probation.resetWave` L368 | Перенесено | — |
| `fe.loc.Quest.inc` L292 | Перенесено | — |
| `fe.loc.Quest.isResult` L549 | Перенесено | — |
| `fe.loc.Quest.save` L271 | Перенесено | — |
| `fe.loc.Quest.showSub` L594 | Перенесено | — |
| `fe.loc.Tile.getMaxY` L311 | Перенесено | — |
| `fe.loc.Tile.hole` L260 | Перенесено | — |
| `fe.loc.Tile.inForm` L115 | Перенесено | — |
| `fe.loc.Tile.mainFrame` L299 | Перенесено | — |
| `fe.loc.Tile.setZForm` L281 | Перенесено | — |
| `fe.loc.Tile.udar` L340 | Перенесено | — |
| `fe.loc.Tile.updVisi` L271 | Перенесено | — |
| `fe.loc.Trap.addVisual` L118 | Перенесено | — |
| `fe.rooms.Rooms.Rooms` L2778 | Перенесено | `fe.rooms.RoomsCamp.RoomsCamp` (0), `fe.rooms.RoomsCanter.RoomsCanter` (0), `fe.rooms.RoomsEncl.RoomsEncl` (0), `fe.rooms.RoomsMane.RoomsMane` (0), `fe.rooms.RoomsMbase.RoomsMbase` (0), `fe.rooms.RoomsPi.RoomsPi` (0), `fe.rooms.RoomsPlant.RoomsPlant` (0), `fe.rooms.RoomsProb.RoomsProb` (0), `fe.rooms.RoomsSerial.RoomsSerial` (0), `fe.rooms.RoomsSerial2.RoomsSerial2` (0), `fe.rooms.RoomsSewer.RoomsSewer` (0), `fe.rooms.RoomsStable.RoomsStable` (0) |
| `fe.serv.BlitAnim.restart` L3735 | Перенесено | — |
| `fe.serv.BlitAnim.setStab` L3741 | Перенесено | — |
| `fe.serv.BlitAnim.step` L3715 | Перенесено | — |
| `fe.serv.Interact.getChance` L1248 | Перенесено | — |
| `fe.serv.Interact.moveTo` L1889 | Перенесено | — |
| `fe.serv.Interact.off` L1547 | Перенесено | — |
| `fe.serv.Interact.receipt` L1955 | Перенесено | — |
| `fe.serv.Interact.save` L599 | Перенесено | — |
| `fe.serv.Item.getMultPrice` L376 | Перенесено | — |
| `fe.serv.Item.getPrice` L350 | Перенесено | — |
| `fe.serv.Item.itemTip` L314 | Перенесено | — |
| `fe.serv.Item.save` L522 | Перенесено | — |
| `fe.serv.Item.trade` L536 | Перенесено | — |
| `fe.serv.LootGen.getRandom` L117 | Перенесено | — |
| `fe.serv.LootGen.init` L29 | Перенесено | — |
| `fe.serv.LootGen.isrnd` L1080 | Перенесено | — |
| `fe.serv.NPC.landing` L197 | Перенесено | — |
| `fe.serv.NPC.save` L95 | Перенесено | — |
| `fe.serv.NPC.setIco` L474 | Перенесено | — |
| `fe.serv.NPC.setInter` L102 | Перенесено | — |
| `fe.serv.NPC.trig` L129 | Перенесено | — |
| `fe.serv.Script.analiz` L64 | Перенесено | — |
| `fe.serv.Vendor.reset` L260 | Перенесено | — |
| `fe.unit.Armor.needComp` L350 | Перенесено | — |
| `fe.unit.Armor.setArmor` L297 | Перенесено | — |
| `fe.unit.Coord.rndOpened` L41 | Перенесено | — |
| `fe.unit.Effect.getXmlParam` L67 | Перенесено | — |
| `fe.unit.Effect.visEff` L255 | Перенесено | — |
| `fe.unit.Invent.addAllAmmo` L1640 | Перенесено | — |
| `fe.unit.Invent.checkKol` L1412 | Перенесено | — |
| `fe.unit.Invent.getKolAmmos` L1561 | Перенесено | — |
| `fe.unit.Invent.getMed` L151 | Перенесено | — |
| `fe.unit.Invent.plusItem` L1350 | Перенесено | — |
| `fe.unit.Invent.save` L1786 | Перенесено | — |
| `fe.unit.Invent.takeScript` L1553 | Перенесено | — |
| `fe.unit.Mine.setVis` L248 | Перенесено | — |
| `fe.unit.Pers.checkHP` L1954 | Перенесено | — |
| `fe.unit.Pers.defaultParams` L842 | Перенесено | — |
| `fe.unit.Pers.dopusk` L2347 | Перенесено | — |
| `fe.unit.Pers.getLockMaster` L2356 | Перенесено | — |
| `fe.unit.Pers.getLockTip` L2314 | Перенесено | — |
| `fe.unit.Pers.getPostSkLevel` L1054 | Перенесено | — |
| `fe.unit.Pers.getSkBonus` L1020 | Перенесено | — |
| `fe.unit.Pers.getSkLevel` L995 | Перенесено | — |
| `fe.unit.Pers.healAll` L1945 | Перенесено | — |
| `fe.unit.Pers.setAllSt` L1604 | Перенесено | — |
| `fe.unit.Pers.setBegFactor` L1575 | Перенесено | — |
| `fe.unit.Pers.setFactor` L1586 | Перенесено | — |
| `fe.unit.Pers.setGlobalDif` L759 | Перенесено | — |
| `fe.unit.Pers.setPonpon` L1613 | Перенесено | — |
| `fe.unit.Pers.setRoboowl` L2369 | Перенесено | — |
| `fe.unit.Pers.skillIsPost` L1045 | Перенесено | — |
| `fe.unit.Pers.xpProgress` L1144 | Перенесено | — |
| `fe.unit.Pers.xpProgress06` L1154 | Перенесено | — |
| `fe.unit.Spell.cast_cryst` L322 | Перенесено | — |
| `fe.unit.Spell.cast_mshit` L310 | Перенесено | — |
| `fe.unit.Spell.step` L171 | Перенесено | — |
| `fe.unit.Unit.animate` L2936 | Перенесено | — |
| `fe.unit.Unit.blit` L2863 | Перенесено | — |
| `fe.unit.Unit.checkShelf` L2713 | Перенесено | — |
| `fe.unit.Unit.checkTrig` L1499 | Перенесено | — |
| `fe.unit.Unit.collisionTile` L2568 | Перенесено | — |
| `fe.unit.Unit.control` L1867 | Перенесено | — |
| `fe.unit.Unit.dopTest` L4062 | Перенесено | — |
| `fe.unit.Unit.emergence` L1910 | Перенесено | — |
| `fe.unit.Unit.err` L1756 | Перенесено | — |
| `fe.unit.Unit.hack` L4298 | Перенесено | — |
| `fe.unit.Unit.incStat` L4507 | Перенесено | — |
| `fe.unit.Unit.isMeet` L4522 | Перенесено | — |
| `fe.unit.Unit.isNoResBoss` L1743 | Перенесено | — |
| `fe.unit.Unit.isrnd` L4855 | Перенесено | — |
| `fe.unit.Unit.listen` L4532 | Перенесено | — |
| `fe.unit.Unit.otbros` L4242 | Перенесено | — |
| `fe.unit.Unit.otryv` L2828 | Перенесено | — |
| `fe.unit.Unit.remEffect` L3401 | Перенесено | — |
| `fe.unit.Unit.run2` L2476 | Перенесено | — |
| `fe.unit.Unit.setHeroVulners` L1674 | Перенесено | — |
| `fe.unit.Unit.setHpbarPos` L3021 | Перенесено | — |
| `fe.unit.Unit.setLevel` L1598 | Перенесено | — |
| `fe.unit.Unit.setPunchWeaponPos` L3296 | Перенесено | — |
| `fe.unit.Unit.setSkillParam` L3413 | Перенесено | — |
| `fe.unit.Unit.setVisPos` L2969 | Перенесено | — |
| `fe.unit.Unit.setWeaponPos` L3288 | Перенесено | — |
| `fe.unit.Unit.sit` L2510 | Перенесено | — |
| `fe.unit.Unit.sndFall` L2940 | Перенесено | — |
| `fe.unit.UnitAIRobot.jump` L579 | Перенесено | — |
| `fe.unit.UnitAlicorn.castNomater` L1098 | Перенесено | — |
| `fe.unit.UnitAlicorn.dropTeleObj` L1195 | Перенесено | — |
| `fe.unit.UnitAlicorn.jump` L484 | Перенесено | — |
| `fe.unit.UnitAlicorn.setWeaponPos` L237 | Перенесено | — |
| `fe.unit.UnitAlicorn.superSilaVse` L1134 | Перенесено | — |
| `fe.unit.UnitAlicorn.upTeleObj` L1173 | Перенесено | — |
| `fe.unit.UnitAnt.jump` L195 | Перенесено | — |
| `fe.unit.UnitAnt.setVisPos` L98 | Перенесено | — |
| `fe.unit.UnitBat.animate` L72 | Перенесено | — |
| `fe.unit.UnitBloat.animate` L197 | Перенесено | — |
| `fe.unit.UnitBloatEmitter.setNull` L42 | Перенесено | — |
| `fe.unit.UnitBloatEmitter.setVisPos` L36 | Перенесено | — |
| `fe.unit.UnitBossAlicorn.command` L743 | Перенесено | — |
| `fe.unit.UnitBossAlicorn.dropTeleObj` L646 | Перенесено | — |
| `fe.unit.UnitBossAlicorn.setVisPos` L276 | Перенесено | — |
| `fe.unit.UnitBossAlicorn.upTeleObj` L624 | Перенесено | — |
| `fe.unit.UnitBossDron.castShit` L272 | Перенесено | — |
| `fe.unit.UnitBossDron.command` L315 | Перенесено | — |
| `fe.unit.UnitBossDron.setVisPos` L146 | Перенесено | — |
| `fe.unit.UnitBossEncl.command` L315 | Перенесено | — |
| `fe.unit.UnitBossEncl.setWeaponPos` L166 | Перенесено | — |
| `fe.unit.UnitBossNecr.command` L754 | Перенесено | — |
| `fe.unit.UnitBossNecr.jump` L263 | Перенесено | — |
| `fe.unit.UnitBossNecr.setVis` L729 | Перенесено | — |
| `fe.unit.UnitBossNecr.setWeaponPos` L214 | Перенесено | — |
| `fe.unit.UnitBossRaider.animate` L133 | Перенесено | — |
| `fe.unit.UnitBossRaider.command` L573 | Перенесено | — |
| `fe.unit.UnitBossRaider.jump` L266 | Перенесено | — |
| `fe.unit.UnitBossRaider.setWeaponPos` L193 | Перенесено | — |
| `fe.unit.UnitBossUltra.castShit` L451 | Перенесено | — |
| `fe.unit.UnitBossUltra.command` L503 | Перенесено | — |
| `fe.unit.UnitBossUltra.setVisPos` L222 | Перенесено | — |
| `fe.unit.UnitBossUltra.setWeaponPos` L240 | Перенесено | — |
| `fe.unit.UnitCaptive.animate` L99 | Перенесено | — |
| `fe.unit.UnitDamager.setCel` L382 | Перенесено | — |
| `fe.unit.UnitDamager.setLevel` L216 | Перенесено | — |
| `fe.unit.UnitDamager.setVis` L279 | Перенесено | — |
| `fe.unit.UnitDestr.setLevel` L59 | Перенесено | — |
| `fe.unit.UnitDron.animate` L152 | Перенесено | — |
| `fe.unit.UnitDron.setWeaponPos` L173 | Перенесено | — |
| `fe.unit.UnitEqd.setWeaponPos` L116 | Перенесено | — |
| `fe.unit.UnitFish.animate` L68 | Перенесено | — |
| `fe.unit.UnitFish.jump` L126 | Перенесено | — |
| `fe.unit.UnitGutsy.jump` L113 | Перенесено | — |
| `fe.unit.UnitGutsy.setWeaponPos` L104 | Перенесено | — |
| `fe.unit.UnitHellhound.jump` L86 | Перенесено | — |
| `fe.unit.UnitMWall.addVisual` L42 | Перенесено | — |
| `fe.unit.UnitMWall.visDetails` L54 | Перенесено | — |
| `fe.unit.UnitMerc.setVisPos` L77 | Перенесено | — |
| `fe.unit.UnitMonstrik.jump` L156 | Перенесено | — |
| `fe.unit.UnitMsp.animate` L107 | Перенесено | — |
| `fe.unit.UnitMsp.jump` L141 | Перенесено | — |
| `fe.unit.UnitMsp.setLevel` L154 | Перенесено | — |
| `fe.unit.UnitMsp.setVisPos` L75 | Перенесено | — |
| `fe.unit.UnitNPC.animate` L243 | Перенесено | — |
| `fe.unit.UnitNPC.hide` L283 | Перенесено | — |
| `fe.unit.UnitPet.setLevel` L199 | Перенесено | — |
| `fe.unit.UnitPet.setWeaponPos` L227 | Перенесено | — |
| `fe.unit.UnitPlayer.castSpell` L1722 | Перенесено | — |
| `fe.unit.UnitPlayer.clearAddictions` L3099 | Перенесено | — |
| `fe.unit.UnitPlayer.controlOn` L2054 | Перенесено | — |
| `fe.unit.UnitPlayer.endAllEffect` L3086 | Перенесено | — |
| `fe.unit.UnitPlayer.getInvAmmo` L3718 | Перенесено | — |
| `fe.unit.UnitPlayer.getStayFrame` L4724 | Перенесено | — |
| `fe.unit.UnitPlayer.observation` L3108 | Перенесено | — |
| `fe.unit.UnitPlayer.otbrosTele` L1621 | Перенесено | — |
| `fe.unit.UnitPlayer.raddamage` L3229 | Перенесено | — |
| `fe.unit.UnitPlayer.refreshVis` L4943 | Перенесено | — |
| `fe.unit.UnitPlayer.setFilters` L4095 | Перенесено | — |
| `fe.unit.UnitPlayer.setPunchWeaponPos` L3868 | Перенесено | — |
| `fe.unit.UnitPlayer.setSpeeds` L523 | Перенесено | — |
| `fe.unit.UnitPlayer.spellDisact` L1726 | Перенесено | — |
| `fe.unit.UnitPlayer.stopAnim` L4719 | Перенесено | — |
| `fe.unit.UnitPlayer.testFunction` L388 | Перенесено | — |
| `fe.unit.UnitPlayer.throwForceRelat` L1890 | Перенесено | — |
| `fe.unit.UnitPlayer.unlurk` L3050 | Перенесено | — |
| `fe.unit.UnitPon.weaponLevit` L63 | Перенесено | — |
| `fe.unit.UnitPonPon.animate` L127 | Перенесено | — |
| `fe.unit.UnitProtect.jump` L130 | Перенесено | — |
| `fe.unit.UnitProtect.setWeaponPos` L124 | Перенесено | — |
| `fe.unit.UnitRaider.jump` L575 | Перенесено | — |
| `fe.unit.UnitRobobrain.animate` L26 | Перенесено | — |
| `fe.unit.UnitRobobrain.setWeaponPos` L51 | Перенесено | — |
| `fe.unit.UnitRoller.animate` L88 | Перенесено | — |
| `fe.unit.UnitRoller.jump` L125 | Перенесено | — |
| `fe.unit.UnitRoller.setVisPos` L73 | Перенесено | — |
| `fe.unit.UnitScythe.animate` L64 | Перенесено | — |
| `fe.unit.UnitScythe.forces` L53 | Перенесено | — |
| `fe.unit.UnitScythe.getNapr` L82 | Перенесено | — |
| `fe.unit.UnitSentinel.animate` L72 | Перенесено | — |
| `fe.unit.UnitSentinel.jump` L103 | Перенесено | — |
| `fe.unit.UnitSentinel.setWeaponPos` L97 | Перенесено | — |
| `fe.unit.UnitSlime.setVis` L124 | Перенесено | — |
| `fe.unit.UnitSlime.setVisPos` L104 | Перенесено | — |
| `fe.unit.UnitSpectre.animate` L74 | Перенесено | — |
| `fe.unit.UnitSpectre.udarBullet` L60 | Перенесено | — |
| `fe.unit.UnitSpriteBot.animate` L82 | Перенесено | — |
| `fe.unit.UnitSpriteBot.setWeaponPos` L66 | Перенесено | — |
| `fe.unit.UnitSpriteBot.zlo` L86 | Перенесено | — |
| `fe.unit.UnitThunderHead.command` L443 | Перенесено | — |
| `fe.unit.UnitThunderHead.dieTurret` L219 | Перенесено | — |
| `fe.unit.UnitThunderHead.dopTest` L273 | Перенесено | — |
| `fe.unit.UnitThunderHead.makeNoise` L439 | Перенесено | — |
| `fe.unit.UnitThunderHead.run` L233 | Перенесено | — |
| `fe.unit.UnitThunderHead.setLevel` L257 | Перенесено | — |
| `fe.unit.UnitThunderHead.setVisPos` L224 | Перенесено | — |
| `fe.unit.UnitThunderHead.vzdrzhne` L489 | Перенесено | — |
| `fe.unit.UnitThunderTurret.animate` L109 | Перенесено | — |
| `fe.unit.UnitThunderTurret.makeNoise` L134 | Перенесено | — |
| `fe.unit.UnitThunderTurret.mega` L40 | Перенесено | — |
| `fe.unit.UnitThunderTurret.setHpbarPos` L138 | Перенесено | — |
| `fe.unit.UnitThunderTurret.setLevel` L90 | Перенесено | — |
| `fe.unit.UnitThunderTurret.setVisPos` L123 | Перенесено | — |
| `fe.unit.UnitTrain.control` L54 | Перенесено | — |
| `fe.unit.UnitTrain.die` L65 | Перенесено | — |
| `fe.unit.UnitTrain.setLevel` L78 | Перенесено | — |
| `fe.unit.UnitTrain.visDetails` L70 | Перенесено | — |
| `fe.unit.UnitTransmitter.setVisPos` L74 | Перенесено | — |
| `fe.unit.UnitTrap.setVis` L53 | Перенесено | — |
| `fe.unit.UnitTrigger.areaTest` L336 | Перенесено | — |
| `fe.unit.UnitTrigger.setArea` L312 | Перенесено | — |
| `fe.unit.UnitTrigger.setLevel` L153 | Перенесено | — |
| `fe.unit.UnitTrigger.setVis` L300 | Перенесено | — |
| `fe.unit.UnitTurret.animate` L294 | Перенесено | — |
| `fe.unit.UnitTurret.setLevel` L271 | Перенесено | — |
| `fe.unit.UnitTurret.setVisPos` L288 | Перенесено | — |
| `fe.unit.UnitTurret.setWeaponPos` L422 | Перенесено | — |
| `fe.unit.UnitVortex.animate` L95 | Перенесено | — |
| `fe.unit.UnitZombie.command` L357 | Перенесено | — |
| `fe.unit.UnitZombie.jump` L388 | Перенесено | — |
| `fe.unit.UnitZombie.setWeaponPos` L175 | Перенесено | — |
| `fe.unit.UnitZombie.superSilaVse` L1209 | Перенесено | — |
| `fe.unit.UnitZombie.zakop` L414 | Перенесено | — |
| `fe.unit.VirtualUnit.udarBox` L55 | Перенесено | — |
| `fe.unit.VirtualUnit.udarUnit` L50 | Перенесено | — |
| `fe.weapon.Bullet.accuracy` L311 | Перенесено | — |
| `fe.weapon.Bullet.udar` L392 | Перенесено | — |
| `fe.weapon.SmartBullet.setCel` L26 | Перенесено | — |
| `fe.weapon.WClub.animate` L729 | Перенесено | — |
| `fe.weapon.WClub.resultDamage` L652 | Перенесено | — |
| `fe.weapon.WClub.resultRapid` L657 | Перенесено | — |
| `fe.weapon.WKick.animate` L120 | Перенесено | — |
| `fe.weapon.WKick.attack` L111 | Перенесено | — |
| `fe.weapon.WMagic.animate` L124 | Перенесено | — |
| `fe.weapon.WMagic.resultDamage` L100 | Перенесено | — |
| `fe.weapon.WMagic.resultPrec` L105 | Перенесено | — |
| `fe.weapon.WPaint.animate` L104 | Перенесено | — |
| `fe.weapon.WPunch.animate` L77 | Перенесено | — |
| `fe.weapon.WPunch.attack` L68 | Перенесено | — |
| `fe.weapon.WThrow.detonator` L297 | Перенесено | — |
| `fe.weapon.WThrow.getAmmo` L268 | Перенесено | — |
| `fe.weapon.WThrow.getRot` L122 | Перенесено | — |
| `fe.weapon.WThrow.getVel` L117 | Перенесено | — |
| `fe.weapon.WThrow.reloadWeapon` L264 | Перенесено | — |
| `fe.weapon.Weapon.addVisual2` L944 | Перенесено | — |
| `fe.weapon.Weapon.animate` L1966 | Перенесено | — |
| `fe.weapon.Weapon.attackPos` L1389 | Перенесено | — |
| `fe.weapon.Weapon.avail` L1859 | Перенесено | — |
| `fe.weapon.Weapon.crash` L1890 | Перенесено | — |
| `fe.weapon.Weapon.detonator` L1961 | Перенесено | — |
| `fe.weapon.Weapon.err` L396 | Перенесено | — |
| `fe.weapon.Weapon.getAmmoParam` L863 | Перенесено | — |
| `fe.weapon.Weapon.getBulXY` L1394 | Перенесено | — |
| `fe.weapon.Weapon.getCharParam` L777 | Перенесено | — |
| `fe.weapon.Weapon.getDopParam` L681 | Перенесено | — |
| `fe.weapon.Weapon.getPhisParam` L709 | Перенесено | — |
| `fe.weapon.Weapon.getSndParam` L641 | Перенесено | — |
| `fe.weapon.Weapon.getVisParam` L593 | Перенесено | — |
| `fe.weapon.Weapon.repair` L1881 | Перенесено | — |
| `fe.weapon.Weapon.resultDamage` L1626 | Перенесено | — |
| `fe.weapon.Weapon.resultPrec` L1631 | Перенесено | — |
| `fe.weapon.Weapon.resultRapid` L1636 | Перенесено | — |
| `fe.weapon.Weapon.setBullet` L1666 | Перенесено | — |
| `fe.weapon.Weapon.status` L1826 | Перенесено | — |

<a id="level-2"></a>

## Уровень 2

[План переноса по подсистемам](level-2.md)

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.MainMenu.funAdv` L556 | Перенесено | `fe.Res.advText` (1) |
| `fe.MainMenu.funAdvR` L567 | Перенесено | `fe.Res.advText` (1) |
| `fe.MainMenu.funLoadCancel` L435 | Перенесено | `fe.MainMenu.mainLoadOff` (1) |
| `fe.MainMenu.funNewCancel` L578 | Перенесено | `fe.MainMenu.mainNewOff` (1) |
| `fe.MainMenu.funNewDif` L615 | Перенесено | `fe.MainMenu.updNewMode` (1) |
| `fe.MainMenu.mainNewOn` L503 | Перенесено | `fe.MainMenu.updNewMode` (1) |
| `fe.MainMenu.setMenuSize` L317 | Перенесено | `fe.MainMenu.setScrollInfo` (1) |
| `fe.Obj.ggModum` L231 | Перенесено | `fe.unit.UnitPlayer.raddamage` (1) |
| `fe.Obj.remVisual` L178 | Перенесено | `fe.Pt.remVisual` (1) |
| `fe.Res.addKeys` L362 | Перенесено | `fe.inter.Ctr.retKey` (1) |
| `fe.Res.messText` L149 | Перенесено | `fe.Res.lpName` (1), `fe.inter.Ctr.retKey` (1) |
| `fe.Snd.combatMusic` L572 | Перенесено | `fe.Snd.playMusic` (1) |
| `fe.Snd.mmLoaded` L507 | Перенесено | `fe.Snd.playMusic` (1) |
| `fe.Snd.step` L700 | Перенесено | `fe.Snd.playMusic` (1) |
| `fe.Snd.updateMusicVol` L623 | Перенесено | `fe.Snd.playMusic` (1) |
| `fe.TextLoader.onCompleteLoadText` L49 | Перенесено | `fe.World.textsLoadOk` (1) |
| `fe.TextLoader.onErrorLoadText` L73 | Перенесено | `fe.World.textsLoadOk` (1) |
| `fe.World.onCompleteLoadLang` L465 | Перенесено | `fe.World.initLangs` (1) |
| `fe.World.onErrorLoadLang` L484 | Перенесено | `fe.World.initLangs` (1) |
| `fe.graph.BackObj.BackObj` L41 | Перенесено | `fe.graph.Grafon.getObj` (1) |
| `fe.graph.Emitter.Emitter` L103 | Перенесено | `fe.Res.getClass` (1) |
| `fe.graph.GrLoader.funProgress` L53 | Перенесено | `fe.graph.Grafon.allProgress` (1) |
| `fe.graph.Grafon.createCursors` L271 | Перенесено | `fe.graph.Grafon.createCursor` (1) |
| `fe.graph.Grafon.drawBackWall` L714 | Перенесено | `fe.graph.Grafon.getObj` (1) |
| `fe.graph.Grafon.drawFon` L296 | Перенесено | `fe.graph.Grafon.getObj` (1) |
| `fe.graph.Grafon.drawKusok` L769 | Перенесено | `fe.graph.Grafon.setMCT` (1), `fe.loc.Location.getTile` (1) |
| `fe.graph.Grafon.drawWater` L933 | Перенесено | `fe.loc.Location.getTile` (1) |
| `fe.graph.Grafon.getSpriteList` L897 | Перенесено | `fe.graph.Grafon.getObj` (1) |
| `fe.graph.Material.Material` L48 | Перенесено | `fe.graph.Grafon.getObj` (1) |
| `fe.inter.Appear.colorToTransform` L290 | Перенесено | `fe.inter.Appear.setRGB` (1) |
| `fe.inter.Consol.onButClose` L145 | Перенесено | `fe.World.consolOnOff` (1) |
| `fe.inter.Ctr.load` L433 | Перенесено | `fe.inter.Ctr.checkKey` (1) |
| `fe.inter.Ctr.onMiddleMouseDown1` L607 | Перенесено | `fe.inter.Ctr.requestOk` (1) |
| `fe.inter.Ctr.onMouseDown1` L540 | Перенесено | `fe.inter.Ctr.requestOk` (1) |
| `fe.inter.Ctr.onMouseWheel1` L632 | Перенесено | `fe.inter.Ctr.requestOk` (1) |
| `fe.inter.Ctr.onRightMouseDown1` L580 | Перенесено | `fe.inter.Ctr.requestOk` (1) |
| `fe.inter.GUI.critHP` L1937 | Перенесено | `fe.Snd.ps` (1) |
| `fe.inter.GUI.dialText` L1744 | Перенесено | `fe.Res.lpName` (1), `fe.inter.Ctr.retKey` (1), `fe.loc.Game.addNote` (1) |
| `fe.inter.GUI.dif` L1472 | Перенесено | `fe.unit.Pers.getLockTip` (1) |
| `fe.inter.GUI.impMess` L1908 | Перенесено | `fe.Snd.ps` (1), `fe.unit.UnitPlayer.stopAnim` (1) |
| `fe.inter.GUI.setFavs` L593 | Перенесено | `fe.inter.Ctr.retKey` (1) |
| `fe.inter.GUI.setMana` L988 | Перенесено | `fe.inter.GUI.setOtstup` (1) |
| `fe.inter.GUI.setPet` L1088 | Перенесено | `fe.inter.GUI.setOtstup` (1) |
| `fe.inter.GUI.setSelector` L666 | Перенесено | `fe.inter.Ctr.retKey` (1) |
| `fe.inter.GUI.setVisibility` L974 | Перенесено | `fe.inter.Camera.setKoord` (1) |
| `fe.inter.GUI.setWeapon` L831 | Перенесено | `fe.inter.GUI.setHolder` (1), `fe.weapon.Weapon.avail` (1) |
| `fe.inter.PipBuck.ritem1` L546 | Перенесено | `fe.inter.PipBuck.med` (1) |
| `fe.inter.PipBuck.ritem2` L559 | Перенесено | `fe.inter.PipBuck.med` (1) |
| `fe.inter.PipBuck.snd` L229 | Перенесено | `fe.Snd.ps` (1) |
| `fe.inter.PipBuck.step` L612 | Перенесено | `fe.inter.PipPage.step` (1) |
| `fe.inter.PipPage.initCats` L1540 | Перенесено | `fe.inter.PipPage.selCat` (1) |
| `fe.inter.PipPage.onMouseWheel1` L1644 | Перенесено | `fe.inter.PipPage.scroll` (1) |
| `fe.inter.PipPage.setCats` L1551 | Перенесено | `fe.inter.PipPage.selCat` (1) |
| `fe.inter.PipPage.setIco` L1000 | Перенесено | `fe.Res.getClass` (1), `fe.inter.PipBuck.setArmor` (1) |
| `fe.inter.PipPage.setStatItems` L978 | Перенесено | `fe.inter.PipPage.setStatItem` (1) |
| `fe.inter.PipPageInfo.funZoomM` L804 | Перенесено | `fe.inter.PipPageInfo.setMapSize` (1) |
| `fe.inter.PipPageInfo.funZoomP` L798 | Перенесено | `fe.inter.PipPageInfo.setMapSize` (1) |
| `fe.inter.PipPageInfo.onMouseUp` L792 | Перенесено | `fe.inter.PipPageInfo.setMapSize` (1) |
| `fe.inter.PipPageInfo.scroll` L836 | Перенесено | `fe.inter.PipPageInfo.setMapSize` (1) |
| `fe.inter.PipPageStat.setSigns` L453 | Перенесено | `fe.inter.PipPage.setSigns` (1) |
| `fe.inter.PipPageVault.setStatItem` L134 | Перенесено | `fe.Res.numb` (1) |
| `fe.inter.Sats.getPrec` L323 | Перенесено | `fe.weapon.Weapon.resultPrec` (1) |
| `fe.inter.SatsCel.SatsCel` L16 | Перенесено | `fe.Obj.Obj` (1), `fe.Pt.addVisual` (1), `fe.inter.SatsCel.run` (1) |
| `fe.loc.Area.setLift` L386 | Перенесено | `fe.loc.Location.getTile` (1) |
| `fe.loc.Bonus.Bonus` L16 | Перенесено | `fe.Obj.Obj` (1), `fe.loc.Bonus.setSize` (1) |
| `fe.loc.Box.bindMove` L1235 | Перенесено | `fe.Obj.bindMove` (1), `fe.loc.Box.runVis` (1) |
| `fe.loc.Box.collisionAll` L1207 | Перенесено | `fe.loc.Box.collisionTile` (1) |
| `fe.loc.Box.initDoor` L653 | Перенесено | `fe.loc.Location.getTile` (1) |
| `fe.loc.Box.save` L432 | Перенесено | `fe.serv.Interact.save` (1) |
| `fe.loc.Box.setNull` L480 | Перенесено | `fe.Pt.setNull` (1) |
| `fe.loc.Box.setVisState` L508 | Перенесено | `fe.Snd.ps` (1) |
| `fe.loc.Box.sound` L1255 | Перенесено | `fe.Snd.ps` (1) |
| `fe.loc.CheckPoint.save` L163 | Перенесено | `fe.serv.Interact.save` (1) |
| `fe.loc.Game.gameTime` L753 | Перенесено | `fe.Res.gameTime` (1) |
| `fe.loc.Game.save` L86 | Перенесено | `fe.loc.Land.saveObjs` (1) |
| `fe.loc.Land.artBabah` L1499 | Перенесено | `fe.Snd.ps` (1), `fe.World.quake` (1) |
| `fe.loc.Land.setLocDif` L980 | Перенесено | `fe.loc.Location.setKolEn` (1) |
| `fe.loc.LandLoader.LandLoader` L28 | Перенесено | `fe.World.roomsLoadOk` (1) |
| `fe.loc.LandLoader.onCompleteLoadRooms` L70 | Перенесено | `fe.World.roomsLoadOk` (1) |
| `fe.loc.Location.addObj` L2270 | Перенесено | `fe.Pt.addVisual` (1) |
| `fe.loc.Location.allAct` L2832 | Перенесено | `fe.Obj.command` (1) |
| `fe.loc.Location.drawMap` L2708 | Перенесено | `fe.loc.Location.drawMapObj` (1) |
| `fe.loc.Location.earthQuake` L3029 | Перенесено | `fe.World.quake` (1) |
| `fe.loc.Location.getDist` L3483 | Перенесено | `fe.loc.Location.getTile` (1) |
| `fe.loc.Location.isLine` L2365 | Перенесено | `fe.loc.Location.getAbsTile` (1) |
| `fe.loc.Location.lighting` L3107 | Перенесено | `fe.loc.Location.getAbsTile` (1) |
| `fe.loc.Location.remObj` L2294 | Перенесено | `fe.Pt.remVisual` (1) |
| `fe.loc.Location.saveObjs` L3551 | Перенесено | `fe.Obj.save` (1) |
| `fe.loc.Location.setDoor` L800 | Перенесено | `fe.loc.Location.addEnSpawn` (1), `fe.loc.Location.addSignPost` (1), `fe.loc.Location.setNoObj` (1) |
| `fe.loc.Location.tileKontur` L2387 | Перенесено | `fe.loc.Location.insKontur` (1), `fe.loc.Location.uslBontur` (1), `fe.loc.Location.uslKontur` (1), `fe.loc.Location.uslPontur` (1) |
| `fe.loc.Loot.addVisual` L250 | Перенесено | `fe.Pt.addVisual` (1) |
| `fe.loc.Loot.checkStay` L496 | Перенесено | `fe.loc.Location.getAbsTile` (1) |
| `fe.loc.Probation.checkWave` L348 | Перенесено | `fe.loc.Probation.checkAllCon` (1) |
| `fe.loc.Tile.dec` L204 | Перенесено | `fe.loc.Tile.inForm` (1), `fe.loc.Tile.setZForm` (1) |
| `fe.loc.Tile.die` L350 | Перенесено | `fe.Obj.die` (1) |
| `fe.loc.Trap.bindTile` L163 | Перенесено | `fe.loc.Location.getAbsTile` (1) |
| `fe.serv.Desintegr.Desintegr` L44 | Перенесено | `fe.Snd.ps` (1) |
| `fe.serv.Interact.beginAct` L1670 | Перенесено | `fe.Obj.setVisState` (1) |
| `fe.serv.Interact.needRuna` L1484 | Перенесено | `fe.unit.Pers.getLockMaster` (1), `fe.unit.Pers.getLockTip` (1) |
| `fe.serv.Interact.robocellFail` L1467 | Перенесено | `fe.loc.Location.robocellActivate` (1) |
| `fe.serv.Interact.sound` L1927 | Перенесено | `fe.Snd.ps` (1) |
| `fe.serv.NPC.refresh` L134 | Перенесено | `fe.Obj.command` (1), `fe.serv.NPC.trig` (1) |
| `fe.serv.Script.Script` L32 | Перенесено | `fe.serv.Script.analiz` (1) |
| `fe.serv.Vendor.save` L314 | Перенесено | `fe.serv.Item.save` (1) |
| `fe.unit.Armor.repair` L340 | Перенесено | `fe.unit.Armor.setArmor` (1) |
| `fe.unit.Coord.Coord` L30 | Перенесено | `fe.unit.Coord.rndOpened` (1) |
| `fe.unit.Effect.Effect` L50 | Перенесено | `fe.unit.Effect.getXmlParam` (1) |
| `fe.unit.Invent.plus` L1321 | Перенесено | `fe.serv.Item.trade` (1) |
| `fe.unit.Mine.activate` L277 | Перенесено | `fe.unit.Mine.setVis` (1) |
| `fe.unit.Mine.setLevel` L222 | Перенесено | `fe.unit.Unit.setLevel` (1) |
| `fe.unit.Pers.armorParameters` L2011 | Перенесено | `fe.unit.Pers.setBegFactor` (1), `fe.unit.Pers.setFactor` (1) |
| `fe.unit.Pers.getLockPickTime` L2381 | Перенесено | `fe.unit.Pers.getLockTip` (1) |
| `fe.unit.Pers.getSkillLevel` L1106 | Перенесено | `fe.unit.Pers.getSkLevel` (1) |
| `fe.unit.Pers.getWeapLevel` L1073 | Перенесено | `fe.unit.Pers.getSkLevel` (1) |
| `fe.unit.Pers.perkPoss` L1400 | Перенесено | `fe.unit.Pers.getSkLevel` (1) |
| `fe.unit.Pers.recalcXP` L1159 | Перенесено | `fe.unit.Pers.xpProgress` (1), `fe.unit.Pers.xpProgress06` (1) |
| `fe.unit.Pers.save` L711 | Перенесено | `fe.unit.Pers.setRoboowl` (1) |
| `fe.unit.Pers.setForcLevel` L1115 | Перенесено | `fe.unit.Pers.xpProgress` (1) |
| `fe.unit.Pers.setSkillParam` L1468 | Перенесено | `fe.unit.Pers.setBegFactor` (1), `fe.unit.Pers.setFactor` (1) |
| `fe.unit.Spell.cast_kdash` L335 | Перенесено | `fe.Obj.norma` (1) |
| `fe.unit.Unit.checkDiagon` L2745 | Перенесено | `fe.loc.Location.getAbsTile` (1), `fe.loc.Tile.getMaxY` (1) |
| `fe.unit.Unit.checkStairs` L2585 | Перенесено | `fe.unit.Unit.sit` (1) |
| `fe.unit.Unit.collisionAll` L2541 | Перенесено | `fe.unit.Unit.collisionTile` (1) |
| `fe.unit.Unit.forces` L1915 | Перенесено | `fe.loc.Location.getAbsTile` (1) |
| `fe.unit.Unit.getName` L1477 | Перенесено | `fe.Res.namesArr` (1) |
| `fe.unit.Unit.getTileVisi` L4527 | Перенесено | `fe.loc.Location.getAbsTile` (1) |
| `fe.unit.Unit.initIcos` L870 | Перенесено | `fe.Res.getVis` (1) |
| `fe.unit.Unit.look` L4560 | Перенесено | `fe.loc.Location.getTile` (1) |
| `fe.unit.Unit.save` L950 | Перенесено | `fe.serv.Interact.save` (1) |
| `fe.unit.Unit.setEffParams` L3466 | Перенесено | `fe.unit.Unit.setHeroVulners` (1), `fe.unit.Unit.setSkillParam` (1) |
| `fe.unit.Unit.sndRunPlay` L2944 | Перенесено | `fe.Snd.pshum` (1) |
| `fe.unit.Unit.sound` L3043 | Перенесено | `fe.Snd.ps` (1) |
| `fe.unit.Unit.visDetails` L2979 | Перенесено | `fe.inter.GUI.hpBarBoss` (1) |
| `fe.unit.UnitAlicorn.setLevel` L245 | Перенесено | `fe.unit.Unit.setLevel` (1) |
| `fe.unit.UnitAlicorn.throwTele` L1208 | Перенесено | `fe.Obj.norma` (1), `fe.unit.UnitAlicorn.dropTeleObj` (1) |
| `fe.unit.UnitAnt.animate` L127 | Перенесено | `fe.unit.Unit.blit` (1) |
| `fe.unit.UnitAnt.checkStairs` L665 | Перенесено | `fe.loc.Location.getTile` (1) |
| `fe.unit.UnitBloat.incStat` L188 | Перенесено | `fe.unit.Unit.incStat` (1) |
| `fe.unit.UnitBloat.otbros` L145 | Перенесено | `fe.unit.Unit.otbros` (1) |
| `fe.unit.UnitBossAlicorn.setLevel` L141 | Перенесено | `fe.unit.Unit.setLevel` (1) |
| `fe.unit.UnitBossAlicorn.throwTele` L659 | Перенесено | `fe.Obj.norma` (1), `fe.unit.UnitBossAlicorn.dropTeleObj` (1) |
| `fe.unit.UnitBossDron.setLevel` L76 | Перенесено | `fe.unit.Unit.setLevel` (1) |
| `fe.unit.UnitBossEncl.animate` L134 | Перенесено | `fe.unit.Unit.blit` (1) |
| `fe.unit.UnitBossEncl.setLevel` L113 | Перенесено | `fe.unit.Unit.setLevel` (1) |
| `fe.unit.UnitBossNecr.resetProtect` L721 | Перенесено | `fe.unit.UnitBossNecr.setVis` (1) |
| `fe.unit.UnitBossNecr.setLevel` L97 | Перенесено | `fe.unit.Unit.setLevel` (1) |
| `fe.unit.UnitBossRaider.setLevel` L112 | Перенесено | `fe.unit.Unit.setLevel` (1) |
| `fe.unit.UnitBossUltra.setLevel` L113 | Перенесено | `fe.unit.Unit.setLevel` (1) |
| `fe.unit.UnitEncl.setLevel` L68 | Перенесено | `fe.unit.Unit.setLevel` (1) |
| `fe.unit.UnitGutsy.animate` L74 | Перенесено | `fe.unit.Unit.blit` (1) |
| `fe.unit.UnitGutsy.setLevel` L53 | Перенесено | `fe.unit.Unit.setLevel` (1) |
| `fe.unit.UnitHellhound.checkJump` L65 | Перенесено | `fe.loc.Location.getAbsTile` (1) |
| `fe.unit.UnitHellhound.checkStairs` L549 | Перенесено | `fe.loc.Location.getTile` (1) |
| `fe.unit.UnitMerc.animate` L159 | Перенесено | `fe.unit.Unit.blit` (1) |
| `fe.unit.UnitMonstrik.animate` L99 | Перенесено | `fe.unit.Unit.blit` (1) |
| `fe.unit.UnitNecros.animate` L64 | Перенесено | `fe.unit.Unit.blit` (1) |
| `fe.unit.UnitPet.animate` L243 | Перенесено | `fe.unit.Unit.blit` (1) |
| `fe.unit.UnitPet.getFlyPoint` L303 | Перенесено | `fe.loc.Location.collisionUnit` (1), `fe.loc.Location.getAbsTile` (1) |
| `fe.unit.UnitPet.goto` L413 | Перенесено | `fe.loc.Location.getAbsTile` (1) |
| `fe.unit.UnitPhoenix.animate` L60 | Перенесено | `fe.unit.Unit.blit` (1) |
| `fe.unit.UnitPlayer.checkPort` L1691 | Перенесено | `fe.loc.Location.collisionUnit` (1), `fe.loc.Location.getAbsTile` (1) |
| `fe.unit.UnitPlayer.forces` L710 | Перенесено | `fe.loc.Location.getAbsTile` (1) |
| `fe.unit.UnitPlayer.lineCel` L2968 | Перенесено | `fe.loc.Location.getAbsTile` (1) |
| `fe.unit.UnitPlayer.otherVisual` L4780 | Перенесено | `fe.inter.GUI.setHolder` (1), `fe.unit.UnitPlayer.setFilters` (1) |
| `fe.unit.UnitPlayer.sit` L2069 | Перенесено | `fe.unit.Unit.sit` (1) |
| `fe.unit.UnitPlayer.visDetails` L4954 | Перенесено | `fe.inter.GUI.setHp` (1) |
| `fe.unit.UnitPon.setWeaponPos` L22 | Перенесено | `fe.loc.Location.getTile` (1) |
| `fe.unit.UnitPon.sndFall` L208 | Перенесено | `fe.Snd.ps` (1), `fe.unit.Unit.isrnd` (1) |
| `fe.unit.UnitPon.sndStep` L82 | Перенесено | `fe.Snd.ps` (1), `fe.unit.Unit.isrnd` (1) |
| `fe.unit.UnitRaider.checkJump` L604 | Перенесено | `fe.loc.Location.getAbsTile` (1) |
| `fe.unit.UnitSentinel.setLevel` L42 | Перенесено | `fe.unit.Unit.setLevel` (1) |
| `fe.unit.UnitSlime.setCel` L131 | Перенесено | `fe.unit.Unit.isMeet` (1) |
| `fe.unit.UnitThunderHead.animate` L399 | Перенесено | `fe.unit.UnitThunderHead.vzdrzhne` (1) |
| `fe.unit.UnitThunderTurret.run` L47 | Перенесено | `fe.unit.UnitThunderTurret.setVisPos` (1) |
| `fe.unit.UnitTransmitter.locout` L83 | Перенесено | `fe.Obj.locout` (1) |
| `fe.unit.UnitZebra.showThis` L123 | Перенесено | `fe.loc.Location.getTile` (1) |
| `fe.unit.UnitZombie.checkJump` L465 | Перенесено | `fe.loc.Location.getAbsTile` (1) |
| `fe.unit.UnitZombie.findSuper` L1042 | Перенесено | `fe.loc.Location.getTile` (1) |
| `fe.unit.UnitZombie.setLevel` L168 | Перенесено | `fe.unit.Unit.setLevel` (1) |
| `fe.unit.VirtualUnit.damage` L30 | Перенесено | `fe.Obj.command` (1) |
| `fe.unit.VirtualUnit.udarBullet` L40 | Перенесено | `fe.Obj.command` (1) |
| `fe.weapon.Bullet.sound` L613 | Перенесено | `fe.Snd.ps` (1) |
| `fe.weapon.Trasser.run` L116 | Перенесено | `fe.loc.Location.getAbsTile` (1) |
| `fe.weapon.WClub.lineCel` L208 | Перенесено | `fe.loc.Location.getAbsTile` (1) |
| `fe.weapon.WClub.shoot` L574 | Перенесено | `fe.loc.Location.getAbsTile` (1), `fe.weapon.WClub.resultDamage` (1) |
| `fe.weapon.WPaint.actions` L61 | Перенесено | `fe.Obj.norma` (1) |
| `fe.weapon.WPaint.attack` L91 | Перенесено | `fe.graph.Grafon.paint` (1) |
| `fe.weapon.WPaint.lineCel` L37 | Перенесено | `fe.loc.Location.getAbsTile` (1) |
| `fe.weapon.WThrow.animate` L282 | Перенесено | `fe.weapon.Weapon.animate` (1) |
| `fe.weapon.Weapon.addVisual` L927 | Перенесено | `fe.Pt.addVisual` (1) |
| `fe.weapon.Weapon.setNull` L952 | Перенесено | `fe.weapon.Weapon.animate` (1) |

<a id="level-3"></a>

## Уровень 3

[План переноса по подсистемам](level-3.md)

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.MainMenu.funNewGame` L184 | Перенесено | `fe.MainMenu.mainLoadOff` (1), `fe.MainMenu.mainNewOn` (2) |
| `fe.Obj.err` L239 | Перенесено | `fe.loc.Location.remObj` (2) |
| `fe.Pt.err` L56 | Перенесено | `fe.loc.Location.remObj` (2) |
| `fe.Res.txt` L55 | Перенесено | `fe.Res.addKeys` (2) |
| `fe.Snd.load` L422 | Перенесено | `fe.Snd.updateMusicVol` (2) |
| `fe.graph.Emitter.init` L129 | Перенесено | `fe.graph.Emitter.Emitter` (2) |
| `fe.graph.Grafon.Grafon` L155 | Перенесено | `fe.graph.GrLoader.GrLoader` (0), `fe.graph.Grafon.createCursors` (2) |
| `fe.graph.Grafon.checkLoaded` L235 | Перенесено | `fe.graph.Material.Material` (2) |
| `fe.graph.Part.initBlit` L80 | Перенесено | `fe.graph.Grafon.getSpriteList` (2), `fe.graph.Part.blit` (1) |
| `fe.graph.Part.setNull` L66 | Перенесено | `fe.loc.Location.remObj` (2) |
| `fe.inter.Appear.setColor` L388 | Перенесено | `fe.inter.Appear.colorToTransform` (2) |
| `fe.inter.Appear.setTransforms` L229 | Перенесено | `fe.inter.Appear.colorToTransform` (2) |
| `fe.inter.GUI.messText` L1659 | Перенесено | `fe.Res.messText` (2) |
| `fe.inter.GUI.showPortCel` L1533 | Перенесено | `fe.inter.Camera.setKoord` (1), `fe.unit.UnitPlayer.checkPort` (2) |
| `fe.inter.PipBuck.setRPanel` L500 | Перенесено | `fe.inter.PipBuck.ritem1` (2), `fe.inter.PipBuck.ritem2` (2), `fe.inter.PipBuck.ritem3` (1) |
| `fe.inter.PipPage.setStatus` L912 | Перенесено | `fe.inter.PipPage.setButtons` (1), `fe.inter.PipPage.setSigns` (1), `fe.inter.PipPage.setStatItems` (2), `fe.inter.PipPage.setSubPages` (1) |
| `fe.inter.PipPage.statScroll` L1639 | Перенесено | `fe.inter.PipPage.setStatItems` (2) |
| `fe.inter.PipPageOpt.optScroll` L524 | Перенесено | `fe.Snd.ps` (1), `fe.Snd.updateMusicVol` (2) |
| `fe.inter.PipPageOpt.unshowSetKey` L463 | Перенесено | `fe.inter.PipPage.setStatItems` (2) |
| `fe.inter.SatsCel.remove` L45 | Перенесено | `fe.Obj.remVisual` (2) |
| `fe.loc.Box.setDoor` L679 | Перенесено | `fe.loc.Box.setVisState` (2) |
| `fe.loc.CheckPoint.remVisual` L158 | Перенесено | `fe.Obj.remVisual` (2) |
| `fe.loc.Game.getScript` L739 | Перенесено | `fe.serv.Script.Script` (2) |
| `fe.loc.Land.artStep` L1505 | Перенесено | `fe.loc.Land.artBabah` (2) |
| `fe.loc.Location.buildLoc` L349 | Перенесено | `fe.graph.BackObj.BackObj` (2), `fe.loc.Location.addEnSpawn` (1), `fe.loc.Location.colorFilter` (1), `fe.loc.Tile.Tile` (0) |
| `fe.loc.Location.createHealBonus` L3038 | Перенесено | `fe.Pt.addVisual` (1), `fe.loc.Bonus.Bonus` (2), `fe.loc.Location.addObj` (2) |
| `fe.loc.Location.lightAll` L3093 | Перенесено | `fe.loc.Location.lighting` (2) |
| `fe.loc.Location.recalcWater` L2606 | Перенесено | `fe.graph.Grafon.drawWater` (2), `fe.loc.Location.getTile` (1) |
| `fe.loc.Trap.die` L175 | Перенесено | `fe.loc.Location.remObj` (2) |
| `fe.loc.Trap.remVisual` L138 | Перенесено | `fe.Obj.remVisual` (2) |
| `fe.serv.Interact.move` L1818 | Перенесено | `fe.Obj.bindMove` (1), `fe.serv.Interact.sound` (2) |
| `fe.serv.NPC.init` L110 | Перенесено | `fe.serv.NPC.refresh` (2), `fe.serv.NPC.trig` (1) |
| `fe.unit.Coord.step` L57 | Перенесено | `fe.loc.Location.allAct` (2), `fe.unit.Coord.rndOpened` (1) |
| `fe.unit.Effect.checkT` L222 | Перенесено | `fe.unit.Unit.setEffParams` (2) |
| `fe.unit.Mine.save` L237 | Перенесено | `fe.unit.Unit.save` (2) |
| `fe.unit.Pers.Pers` L501 | Перенесено | `fe.unit.Pers.recalcXP` (2), `fe.unit.Pers.setAllSt` (1), `fe.unit.Pers.setForcLevel` (2), `fe.unit.Pers.setGlobalDif` (1), `fe.unit.Pers.xpProgress` (1) |
| `fe.unit.Pers.setInvParameters` L2285 | Перенесено | `fe.unit.Pers.setSkillParam` (2) |
| `fe.unit.Pers.traumaParameters` L1978 | Перенесено | `fe.unit.Pers.setSkillParam` (2) |
| `fe.unit.Unit.addVisual` L2870 | Перенесено | `fe.Pt.addVisual` (1), `fe.unit.Unit.checkTrig` (1), `fe.unit.Unit.visDetails` (2) |
| `fe.unit.Unit.exterminate` L4411 | Перенесено | `fe.loc.Location.remObj` (2) |
| `fe.unit.Unit.findGrenades` L4737 | Перенесено | `fe.loc.Location.isLine` (2) |
| `fe.unit.Unit.findLevit` L4764 | Перенесено | `fe.loc.Location.isLine` (2), `fe.unit.Unit.isMeet` (1) |
| `fe.unit.Unit.initBlit` L2833 | Перенесено | `fe.graph.Grafon.getSpriteList` (2) |
| `fe.unit.Unit.initIco` L910 | Перенесено | `fe.graph.Grafon.getSpriteList` (2) |
| `fe.unit.Unit.remVisual` L2916 | Перенесено | `fe.Obj.remVisual` (2) |
| `fe.unit.Unit.setCel` L4703 | Перенесено | `fe.Snd.combatMusic` (2), `fe.World.cur` (1), `fe.unit.Unit.isMeet` (1) |
| `fe.unit.Unit.setHero` L1625 | Перенесено | `fe.unit.Unit.getName` (2), `fe.unit.Unit.setHeroVulners` (1) |
| `fe.unit.Unit.unsit` L2532 | Перенесено | `fe.unit.Unit.collisionAll` (2), `fe.unit.Unit.sit` (1) |
| `fe.unit.UnitAIRobot.save` L98 | Перенесено | `fe.unit.Unit.save` (2) |
| `fe.unit.UnitAlicorn.findBox` L1143 | Перенесено | `fe.Obj.getRasst2` (1), `fe.loc.Location.isLine` (2), `fe.unit.Unit.isrnd` (1), `fe.unit.UnitAlicorn.upTeleObj` (1) |
| `fe.unit.UnitAlicorn.save` L258 | Перенесено | `fe.unit.Unit.save` (2) |
| `fe.unit.UnitAlicorn.visDetails` L1322 | Перенесено | `fe.unit.Unit.visDetails` (2) |
| `fe.unit.UnitBloat.save` L134 | Перенесено | `fe.unit.Unit.save` (2) |
| `fe.unit.UnitBossAlicorn.findBox` L594 | Перенесено | `fe.Obj.getRasst2` (1), `fe.loc.Location.isLine` (2), `fe.unit.Unit.isrnd` (1), `fe.unit.UnitBossAlicorn.upTeleObj` (1) |
| `fe.unit.UnitBossAlicorn.setWeaponPos` L174 | Перенесено | `fe.unit.UnitPon.setWeaponPos` (2) |
| `fe.unit.UnitBossRaider.save` L100 | Перенесено | `fe.unit.Unit.save` (2) |
| `fe.unit.UnitBossUltra.save` L181 | Перенесено | `fe.unit.Unit.save` (2) |
| `fe.unit.UnitCaptive.save` L86 | Перенесено | `fe.unit.Unit.save` (2) |
| `fe.unit.UnitDamager.save` L186 | Перенесено | `fe.unit.Unit.save` (2) |
| `fe.unit.UnitDron.forces` L118 | Перенесено | `fe.Obj.norma` (1), `fe.unit.Unit.forces` (2) |
| `fe.unit.UnitDron.save` L100 | Перенесено | `fe.unit.Unit.save` (2) |
| `fe.unit.UnitEncl.animate` L118 | Перенесено | `fe.unit.Unit.blit` (1), `fe.unit.UnitPon.sndStep` (2) |
| `fe.unit.UnitEqd.animate` L33 | Перенесено | `fe.unit.Unit.blit` (1), `fe.unit.UnitPon.sndStep` (2) |
| `fe.unit.UnitGutsy.forces` L44 | Перенесено | `fe.unit.Unit.forces` (2) |
| `fe.unit.UnitHellhound.animate` L611 | Перенесено | `fe.unit.Unit.blit` (1), `fe.unit.UnitPon.sndStep` (2) |
| `fe.unit.UnitHellhound.look` L602 | Перенесено | `fe.unit.Unit.look` (2) |
| `fe.unit.UnitNecros.forces` L37 | Перенесено | `fe.unit.Unit.forces` (2) |
| `fe.unit.UnitPet.forces` L137 | Перенесено | `fe.unit.Unit.forces` (2) |
| `fe.unit.UnitPet.visCelUnit` L370 | Перенесено | `fe.loc.Location.isLine` (2) |
| `fe.unit.UnitPet.visDetails` L297 | Перенесено | `fe.inter.GUI.setPet` (2), `fe.unit.Unit.visDetails` (2) |
| `fe.unit.UnitPlayer.anim` L4061 | Перенесено | `fe.unit.UnitPlayer.otherVisual` (2) |
| `fe.unit.UnitPlayer.dropTeleObj` L1905 | Перенесено | `fe.inter.GUI.setMana` (2) |
| `fe.unit.UnitPlayer.lookInvis` L2955 | Перенесено | `fe.unit.Unit.look` (2) |
| `fe.unit.UnitPlayer.setWeaponPos` L3516 | Перенесено | `fe.loc.Location.getAbsTile` (1), `fe.loc.Location.getTile` (1), `fe.unit.UnitPon.setWeaponPos` (2) |
| `fe.unit.UnitPlayer.sndFall` L5009 | Перенесено | `fe.unit.UnitPon.sndFall` (2) |
| `fe.unit.UnitPlayer.sndStep` L5000 | Перенесено | `fe.unit.UnitPon.sndStep` (2) |
| `fe.unit.UnitPonPon.save` L116 | Перенесено | `fe.unit.Unit.save` (2) |
| `fe.unit.UnitProtect.animate` L47 | Перенесено | `fe.unit.Unit.blit` (1), `fe.unit.UnitPon.sndStep` (2) |
| `fe.unit.UnitRaider.animate` L399 | Перенесено | `fe.unit.Unit.blit` (1), `fe.unit.UnitPon.sndStep` (2) |
| `fe.unit.UnitRaider.save` L374 | Перенесено | `fe.unit.Unit.save` (2) |
| `fe.unit.UnitRaider.setWeaponPos` L386 | Перенесено | `fe.unit.UnitPon.setWeaponPos` (2) |
| `fe.unit.UnitRanger.animate` L86 | Перенесено | `fe.unit.Unit.blit` (1), `fe.unit.UnitPon.sndStep` (2) |
| `fe.unit.UnitSpectre.command` L65 | Перенесено | `fe.loc.Location.lighting` (2) |
| `fe.unit.UnitSpectre.forces` L39 | Перенесено | `fe.unit.Unit.forces` (2) |
| `fe.unit.UnitSpriteBot.forces` L41 | Перенесено | `fe.unit.Unit.forces` (2) |
| `fe.unit.UnitTrap.save` L82 | Перенесено | `fe.unit.Unit.save` (2) |
| `fe.unit.UnitTrigger.save` L94 | Перенесено | `fe.unit.Unit.save` (2) |
| `fe.unit.UnitTurret.save` L166 | Перенесено | `fe.unit.Unit.save` (2) |
| `fe.unit.UnitVortex.forces` L42 | Перенесено | `fe.unit.Unit.forces` (2) |
| `fe.unit.UnitZombie.save` L181 | Перенесено | `fe.unit.Unit.save` (2) |
| `fe.unit.UnitZombie.vykop` L447 | Перенесено | `fe.unit.Unit.visDetails` (2) |
| `fe.weapon.Bullet.err` L271 | Перенесено | `fe.loc.Location.remObj` (2) |
| `fe.weapon.Bullet.setNull` L266 | Перенесено | `fe.loc.Location.remObj` (2) |
| `fe.weapon.MagSymbol.err` L75 | Перенесено | `fe.loc.Location.remObj` (2) |
| `fe.weapon.MagSymbol.setNull` L58 | Перенесено | `fe.loc.Location.remObj` (2) |
| `fe.weapon.Trasser.trass` L56 | Перенесено | `fe.weapon.Trasser.run` (2) |
| `fe.weapon.WClub.addVisual` L183 | Перенесено | `fe.weapon.Weapon.addVisual` (2) |
| `fe.weapon.WClub.crash` L699 | Перенесено | `fe.World.quake` (1), `fe.inter.GUI.setWeapon` (2) |
| `fe.weapon.WClub.remVisual` L192 | Перенесено | `fe.Obj.remVisual` (2) |
| `fe.weapon.WClub.weaponAttack` L666 | Перенесено | `fe.loc.Location.getAbsTile` (1), `fe.weapon.WClub.resultRapid` (1), `fe.weapon.WClub.shoot` (2), `fe.weapon.Weapon.setBullet` (1) |
| `fe.weapon.WThrow.setNull` L314 | Перенесено | `fe.weapon.Weapon.setNull` (2) |
| `fe.weapon.Weapon.isLine` L1657 | Перенесено | `fe.loc.Location.isLine` (2) |
| `fe.weapon.Weapon.setAmmo` L1745 | Перенесено | `fe.inter.GUI.setWeapon` (2) |
| `fe.weapon.Weapon.setPers` L963 | Перенесено | `fe.unit.Pers.getWeapLevel` (2) |

<a id="level-4"></a>

## Уровень 4

[План переноса по подсистемам](level-4.md)

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.MainMenu.infoOpt` L674 | Перенесено | `fe.Res.formatText` (1), `fe.Res.txt` (3) |
| `fe.Res.guiText` L139 | Перенесено | `fe.Res.txt` (3) |
| `fe.Res.pipText` L144 | Перенесено | `fe.Res.txt` (3) |
| `fe.graph.Emitter.cast` L154 | Перенесено | `fe.graph.Part.Part` (1), `fe.graph.Part.initBlit` (3), `fe.graph.Part.initVis` (1), `fe.loc.Location.addObj` (2) |
| `fe.graph.GrLoader.funLoaded` L41 | Перенесено | `fe.graph.Grafon.checkLoaded` (3) |
| `fe.graph.Part.step` L141 | Перенесено | `fe.graph.Part.blit` (1), `fe.graph.Part.setNull` (3), `fe.loc.Location.getAbsTile` (1) |
| `fe.inter.Appear.chColor` L312 | Перенесено | `fe.inter.Appear.setColor` (3), `fe.inter.Appear.setRGB` (1) |
| `fe.inter.Appear.changeHandler` L321 | Перенесено | `fe.inter.Appear.setColor` (3) |
| `fe.inter.Appear.load` L264 | Перенесено | `fe.inter.Appear.setTransforms` (3) |
| `fe.inter.Appear.openHandler` L330 | Перенесено | `fe.inter.Appear.setColor` (3) |
| `fe.inter.Ctr.Ctr` L235 | Перенесено | `fe.Res.txt` (3), `fe.inter.Ctr.gotoDef` (1), `fe.inter.Ctr.load` (2), `fe.inter.Ctr.updateKeys` (1) |
| `fe.inter.GUI.infoEffText` L1582 | Перенесено | `fe.Res.txt` (3), `fe.inter.GUI.remStr` (1) |
| `fe.inter.GUI.infoText` L1556 | Перенесено | `fe.Res.txt` (3), `fe.inter.GUI.remStr` (1) |
| `fe.inter.GUI.setItems` L903 | Перенесено | `fe.Res.txt` (3), `fe.inter.GUI.setOtstup` (1) |
| `fe.inter.GUI.setTopText` L1126 | Перенесено | `fe.Res.txt` (3) |
| `fe.inter.PipBuck.setPage` L403 | Перенесено | `fe.inter.PipBuck.setRPanel` (3), `fe.inter.PipPage.setStatus` (3) |
| `fe.inter.PipPage.page2Click` L878 | Перенесено | `fe.inter.PipBuck.snd` (2), `fe.inter.PipPage.setStatus` (3) |
| `fe.inter.PipPage.selCatEvent` L1588 | Перенесено | `fe.inter.PipPage.setStatus` (3) |
| `fe.inter.PipPage.setTopText` L1491 | Перенесено | `fe.Res.txt` (3) |
| `fe.inter.PipPageOpt.setStatus` L500 | Перенесено | `fe.inter.PipPage.setStatus` (3) |
| `fe.inter.PipPageStat.gotoDef` L1027 | Перенесено | `fe.inter.PipBuck.snd` (2), `fe.inter.PipPage.setStatus` (3) |
| `fe.inter.Sats.act` L306 | Перенесено | `fe.inter.GUI.setOd` (1), `fe.inter.SatsCel.remove` (3), `fe.weapon.Weapon.status` (1) |
| `fe.inter.Sats.clearAll` L222 | Перенесено | `fe.inter.GUI.setOd` (1), `fe.inter.SatsCel.remove` (3) |
| `fe.inter.Stand.createArmorList` L261 | Перенесено | `fe.Res.txt` (3) |
| `fe.inter.Stand.createArtList` L242 | Перенесено | `fe.Res.txt` (3) |
| `fe.inter.Stand.createWeaponLists` L123 | Перенесено | `fe.Res.getClass` (1), `fe.Res.istxt` (1), `fe.Res.txt` (3) |
| `fe.loc.Area.Area` L67 | Перенесено | `fe.Obj.Obj` (1), `fe.Res.getVis` (1), `fe.loc.Area.setLift` (2), `fe.loc.Game.getScript` (3), `fe.loc.Location.getTile` (1), `fe.serv.Script.Script` (2) |
| `fe.loc.Location.Location` L261 | Перенесено | `fe.loc.Location.buildLoc` (3), `fe.loc.Tile.Tile` (0) |
| `fe.loc.Location.rebuild` L2600 | Перенесено | `fe.loc.Location.recalcWater` (3) |
| `fe.loc.Trap.getXmlParam` L74 | Перенесено | `fe.Res.txt` (3) |
| `fe.unit.Armor.getXmlParam` L195 | Перенесено | `fe.Res.txt` (3) |
| `fe.unit.Spell.Spell` L71 | Перенесено | `fe.Res.txt` (3) |
| `fe.unit.Unit.alarma` L4262 | Перенесено | `fe.unit.Unit.setCel` (3) |
| `fe.unit.Unit.findCel` L4643 | Перенесено | `fe.unit.Unit.isMeet` (1), `fe.unit.Unit.listen` (1), `fe.unit.Unit.look` (2), `fe.unit.Unit.setCel` (3) |
| `fe.unit.Unit.getXmlParam` L964 | Перенесено | `fe.Res.txt` (3), `fe.serv.BlitAnim.BlitAnim` (0) |
| `fe.unit.Unit.initBurn` L4469 | Перенесено | `fe.serv.Desintegr.Desintegr` (2), `fe.unit.Unit.addVisual` (3), `fe.unit.Unit.remVisual` (3), `fe.unit.Unit.setVisPos` (1) |
| `fe.unit.Unit.outLoc` L1882 | Перенесено | `fe.loc.Location.remObj` (2), `fe.unit.Unit.remVisual` (3) |
| `fe.unit.Unit.setPos` L1871 | Перенесено | `fe.unit.Unit.setCel` (3) |
| `fe.unit.UnitAIRobot.setHero` L61 | Перенесено | `fe.unit.Unit.setHero` (3) |
| `fe.unit.UnitAlicorn.castShit` L1090 | Перенесено | `fe.unit.UnitAlicorn.visDetails` (3) |
| `fe.unit.UnitAlicorn.telepat` L403 | Перенесено | `fe.unit.Unit.setCel` (3) |
| `fe.unit.UnitAnt.setHero` L66 | Перенесено | `fe.unit.Unit.setHero` (3) |
| `fe.unit.UnitBat.setHero` L52 | Перенесено | `fe.unit.Unit.setHero` (3) |
| `fe.unit.UnitBloat.setHero` L115 | Перенесено | `fe.unit.Unit.setHero` (3) |
| `fe.unit.UnitEncl.addVisual` L49 | Перенесено | `fe.unit.Unit.addVisual` (3), `fe.unit.Unit.checkTrig` (1) |
| `fe.unit.UnitFish.setHero` L48 | Перенесено | `fe.unit.Unit.setHero` (3) |
| `fe.unit.UnitMWall.control` L58 | Перенесено | `fe.unit.Unit.exterminate` (3) |
| `fe.unit.UnitMWall.setNull` L71 | Перенесено | `fe.unit.Unit.exterminate` (3) |
| `fe.unit.UnitMerc.addVisual` L38 | Перенесено | `fe.unit.Unit.addVisual` (3), `fe.unit.Unit.checkTrig` (1) |
| `fe.unit.UnitMerc.remVisual` L65 | Перенесено | `fe.unit.Unit.remVisual` (3) |
| `fe.unit.UnitMerc.setWeaponPos` L95 | Перенесено | `fe.unit.UnitRaider.setWeaponPos` (3) |
| `fe.unit.UnitMonstrik.setHero` L69 | Перенесено | `fe.unit.Unit.setHero` (3) |
| `fe.unit.UnitNPC.findCel` L444 | Перенесено | `fe.unit.Unit.look` (2), `fe.unit.Unit.setCel` (3) |
| `fe.unit.UnitPet.atk` L435 | Перенесено | `fe.unit.Unit.setCel` (3), `fe.unit.UnitPet.visCelUnit` (3) |
| `fe.unit.UnitPet.findCel` L375 | Перенесено | `fe.unit.Unit.setCel` (3), `fe.unit.UnitPet.visCelUnit` (3) |
| `fe.unit.UnitPlayer.addVisual` L679 | Перенесено | `fe.unit.Unit.addVisual` (3), `fe.weapon.Weapon.addVisual2` (1) |
| `fe.unit.UnitPlayer.changeWeaponNow` L3672 | Перенесено | `fe.Obj.remVisual` (2), `fe.inter.GUI.setWeapon` (2), `fe.unit.UnitPon.weaponLevit` (1), `fe.weapon.Weapon.addVisual` (2), `fe.weapon.Weapon.setNull` (2), `fe.weapon.Weapon.setPers` (3) |
| `fe.unit.UnitPlayer.controlOff` L2038 | Перенесено | `fe.inter.Ctr.clearAll` (1), `fe.unit.UnitPlayer.dropTeleObj` (3) |
| `fe.unit.UnitPlayer.setNull` L501 | Перенесено | `fe.unit.UnitPlayer.dropTeleObj` (3), `fe.unit.UnitPlayer.setFilters` (1), `fe.unit.UnitPlayer.setWeaponPos` (3), `fe.weapon.Weapon.setNull` (2) |
| `fe.unit.UnitZebra.animate` L35 | Перенесено | `fe.unit.UnitRaider.animate` (3), `fe.unit.UnitZebra.showThis` (2) |
| `fe.unit.UnitZombie.setHero` L135 | Перенесено | `fe.unit.Unit.setHero` (3) |
| `fe.unit.VirtualUnit.die` L60 | Перенесено | `fe.unit.Unit.exterminate` (3) |
| `fe.weapon.WClub.setPers` L201 | Перенесено | `fe.weapon.Weapon.setPers` (3) |
| `fe.weapon.WMagic.setPers` L92 | Перенесено | `fe.weapon.Weapon.setPers` (3) |
| `fe.weapon.WPaint.setPaint` L97 | Перенесено | `fe.Res.txt` (3) |
| `fe.weapon.WThrow.setTrass` L222 | Перенесено | `fe.unit.Pers.getWeapLevel` (2), `fe.weapon.Trasser.trass` (3), `fe.weapon.WThrow.getRot` (1), `fe.weapon.WThrow.getVel` (1) |
| `fe.weapon.Weapon.getXmlParam` L401 | Перенесено | `fe.Res.getClass` (1), `fe.Res.istxt` (1), `fe.Res.txt` (3), `fe.weapon.Weapon.getAmmoParam` (1), `fe.weapon.Weapon.getCharParam` (1), `fe.weapon.Weapon.getDopParam` (1), `fe.weapon.Weapon.getPhisParam` (1), `fe.weapon.Weapon.getSndParam` (1), `fe.weapon.Weapon.getVisParam` (1), `fe.weapon.Weapon.setAmmo` (3) |
| `fe.weapon.Weapon.reloadWeapon` L1706 | Перенесено | `fe.weapon.Weapon.setAmmo` (3) |
| `fe.weapon.Weapon.setTrass` L1641 | Перенесено | `fe.weapon.Trasser.trass` (3) |

<a id="level-5"></a>

## Уровень 5

[План переноса по подсистемам](level-5.md)

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.MainMenu.funAbout` L713 | Перенесено | `fe.Res.formatText` (1), `fe.Res.guiText` (4), `fe.Res.txt` (3) |
| `fe.MainMenu.funLoadFile` L469 | Перенесено | `fe.Res.pipText` (4) |
| `fe.MainMenu.mainMenuOff` L146 | Перенесено | `fe.Res.guiText` (4) |
| `fe.World.exitLand` L1116 | Перенесено | `fe.unit.UnitPlayer.controlOff` (4) |
| `fe.World.setLoadScreen` L1505 | Перенесено | `fe.Res.guiText` (4) |
| `fe.World.showError` L1465 | Перенесено | `fe.Res.pipText` (4) |
| `fe.graph.Emitter.emit` L141 | Перенесено | `fe.graph.Emitter.cast` (4) |
| `fe.graph.Grafon.drawAllObjs` L689 | Перенесено | `fe.Pt.addVisual` (1), `fe.unit.UnitPlayer.addVisual` (4) |
| `fe.inter.Appear.buttonCancel` L197 | Перенесено | `fe.inter.Appear.load` (4), `fe.inter.Appear.setColors` (1), `fe.inter.Appear.setTransforms` (3) |
| `fe.inter.Appear.buttonDef` L210 | Перенесено | `fe.inter.Appear.load` (4), `fe.inter.Appear.setColors` (1), `fe.inter.Appear.setTransforms` (3) |
| `fe.inter.Appear.detach` L126 | Перенесено | `fe.inter.Appear.funcOff` (1), `fe.inter.Appear.load` (4) |
| `fe.inter.Appear.save` L238 | Перенесено | `fe.inter.Appear.load` (4) |
| `fe.inter.Appear.setLang` L100 | Перенесено | `fe.Res.guiText` (4), `fe.Res.pipText` (4) |
| `fe.inter.Camera.setZoom` L104 | Перенесено | `fe.inter.GUI.infoText` (4) |
| `fe.inter.GUI.GUI` L184 | Перенесено | `fe.Res.guiText` (4), `fe.Res.pipText` (4), `fe.inter.GUI.setSats` (1), `fe.inter.PipPage.setStyle` (1), `fe.serv.Script.Script` (2) |
| `fe.inter.GUI.setAll` L1521 | Перенесено | `fe.inter.GUI.setEffects` (1), `fe.inter.GUI.setHp` (1), `fe.inter.GUI.setItems` (4), `fe.inter.GUI.setMana` (2), `fe.inter.GUI.setOd` (1), `fe.inter.GUI.setPet` (2), `fe.inter.GUI.setWeapon` (2), `fe.inter.GUI.setXp` (1) |
| `fe.inter.GUI.setCelObj` L1247 | Перенесено | `fe.Res.guiText` (4), `fe.Res.txt` (3), `fe.World.cur` (1), `fe.inter.Camera.setKoord` (1), `fe.inter.Ctr.retKey` (1), `fe.inter.GUI.dif` (2), `fe.inter.GUI.diflock` (1), `fe.serv.Interact.getChance` (1), `fe.serv.Interact.needRuna` (2), `fe.unit.Pers.getLockMaster` (1), `fe.unit.Pers.getLockTip` (1) |
| `fe.inter.GUI.showSelector` L351 | Перенесено | `fe.Res.guiText` (4), `fe.Res.istxt` (1), `fe.Res.txt` (3), `fe.inter.GUI.setFavs` (2), `fe.inter.GUI.setSelector` (2), `fe.inter.GUI.setStatus` (1), `fe.unit.Invent.getKolAmmos` (1), `fe.unit.Pers.setPonpon` (1), `fe.weapon.Weapon.avail` (1) |
| `fe.inter.PipBuck.pageClick` L181 | Перенесено | `fe.inter.PipBuck.setButtons` (1), `fe.inter.PipBuck.setPage` (4), `fe.inter.PipBuck.snd` (2) |
| `fe.inter.PipBuck.supply` L385 | Перенесено | `fe.Res.pipText` (4), `fe.Res.txt` (3) |
| `fe.inter.PipBuck.updateLang` L146 | Перенесено | `fe.Res.pipText` (4), `fe.inter.PipPage.setStatus` (3) |
| `fe.inter.PipPage.PipPage` L73 | Перенесено | `fe.Res.pipText` (4), `fe.inter.PipPage.setStyle` (1) |
| `fe.inter.PipPage.craftInfo` L1246 | Перенесено | `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.unit.Pers.getSkillLevel` (2) |
| `fe.inter.PipPage.effStr` L226 | Перенесено | `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.inter.PipPage.addVar` (1), `fe.inter.PipPage.mass` (1), `fe.inter.PipPage.red` (1), `fe.inter.PipPage.yel` (1) |
| `fe.inter.PipPage.factor` L1366 | Перенесено | `fe.Res.istxt` (1), `fe.Res.numb` (1), `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.inter.PipPage.yel` (1) |
| `fe.inter.PipPage.infoQuest` L1303 | Перенесено | `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.inter.PipPage.yel` (1) |
| `fe.inter.PipPage.updateLang` L866 | Перенесено | `fe.Res.pipText` (4) |
| `fe.inter.PipPageInfo.itemClick` L716 | Перенесено | `fe.inter.GUI.infoText` (4), `fe.inter.PipBuck.snd` (2), `fe.inter.PipPage.setStatItems` (2), `fe.loc.Game.checkTravel` (1) |
| `fe.inter.PipPageInfo.setStatItem` L300 | Перенесено | `fe.Res.pipText` (4) |
| `fe.inter.PipPageInfo.setSubPages` L65 | Перенесено | `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.inter.PipPage.checkQuest` (1), `fe.inter.PipPage.setTopText` (4), `fe.inter.PipPageInfo.setMapSize` (1), `fe.loc.Game.checkTravel` (1), `fe.loc.Land.drawMap` (1), `fe.loc.LandAct.calcProbs` (1), `fe.unit.Unit.initIcos` (2) |
| `fe.inter.PipPageInfo.vulner` L711 | Перенесено | `fe.Res.pipText` (4), `fe.inter.PipPage.blue` (1), `fe.inter.PipPage.yel` (1) |
| `fe.inter.PipPageInv.buttonOk` L710 | Перенесено | `fe.Res.pipText` (4) |
| `fe.inter.PipPageInv.setStatItem` L345 | Перенесено | `fe.Res.numb` (1), `fe.Res.pipText` (4), `fe.inter.Ctr.retKey` (1) |
| `fe.inter.PipPageMed.showBottext` L262 | Перенесено | `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.inter.PipPage.yel` (1) |
| `fe.inter.PipPageMed.statInfo` L226 | Перенесено | `fe.Res.pipText` (4), `fe.Res.txt` (3) |
| `fe.inter.PipPageOpt.completeHandler` L736 | Перенесено | `fe.inter.GUI.infoText` (4) |
| `fe.inter.PipPageOpt.saveObj` L54 | Перенесено | `fe.Res.gameTime` (1), `fe.Res.getDate` (1), `fe.Res.guiText` (4), `fe.Res.pipText` (4), `fe.Res.txt` (3) |
| `fe.inter.PipPageOpt.setStatItem` L350 | Перенесено | `fe.Res.pipText` (4), `fe.inter.PipPageOpt.setVisKey` (1) |
| `fe.inter.PipPageOpt.showSaveInfo` L95 | Перенесено | `fe.Res.guiText` (4), `fe.Res.pipText` (4), `fe.inter.Appear.load` (4), `fe.inter.PipBuck.setArmor` (1), `fe.inter.PipPage.red` (1), `fe.inter.PipPage.yel` (1) |
| `fe.inter.PipPageOpt.showSetKey` L456 | Перенесено | `fe.Res.guiText` (4), `fe.Res.txt` (3), `fe.inter.Ctr.requestKey` (1) |
| `fe.inter.PipPageStat.selSkill` L744 | Перенесено | `fe.inter.GUI.infoText` (4), `fe.unit.Pers.skillIsPost` (1) |
| `fe.inter.PipPageStat.setStatItem` L474 | Перенесено | `fe.Res.pipText` (4), `fe.unit.Pers.getPostSkLevel` (1), `fe.unit.Pers.getSkLevel` (1) |
| `fe.inter.PipPageStat.showBottext` L770 | Перенесено | `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.inter.PipPage.pink` (1), `fe.inter.PipPage.yel` (1), `fe.loc.Game.gameTime` (2), `fe.unit.Invent.getMed` (1) |
| `fe.inter.PipPageVend.selBuy` L670 | Перенесено | `fe.Res.pipText` (4), `fe.inter.GUI.infoText` (4) |
| `fe.inter.PipPageVend.setStatItem` L516 | Перенесено | `fe.Res.pipText` (4) |
| `fe.inter.PipPageVend.showBottext` L491 | Перенесено | `fe.Res.pipText` (4), `fe.inter.PipPage.yel` (1) |
| `fe.inter.PipPageWork.checkScheme` L371 | Перенесено | `fe.Res.txt` (3), `fe.inter.GUI.infoText` (4), `fe.unit.Pers.getSkillLevel` (2) |
| `fe.inter.PipPageWork.setSubPages` L28 | Перенесено | `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.inter.PipPage.setIco` (2), `fe.inter.PipPage.setTopText` (4), `fe.unit.Pers.getSkillLevel` (2), `fe.unit.Pers.setRoboowl` (1) |
| `fe.inter.PipPageWork.showBottext` L355 | Перенесено | `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.inter.PipPage.yel` (1) |
| `fe.inter.Sats.getUnits` L453 | Перенесено | `fe.Res.pipText` (4), `fe.inter.Sats.drawUnit` (1), `fe.inter.Sats.getPrec` (2), `fe.unit.Unit.getTileVisi` (2), `fe.unit.Unit.isMeet` (1), `fe.unit.Unit.look` (2) |
| `fe.inter.Sats.setCel` L237 | Перенесено | `fe.inter.GUI.infoText` (4), `fe.inter.GUI.setOd` (1), `fe.inter.SatsCel.SatsCel` (2) |
| `fe.inter.Sats.step2` L203 | Перенесено | `fe.inter.GUI.infoText` (4), `fe.inter.GUI.setOd` (1), `fe.inter.Sats.clearAll` (4) |
| `fe.inter.Sats.trass` L547 | Перенесено | `fe.weapon.Weapon.setTrass` (4) |
| `fe.loc.Land.newLoc` L945 | Перенесено | `fe.loc.Land.setLocDif` (2), `fe.loc.Location.Location` (4), `fe.loc.Location.addPlayer` (1) |
| `fe.loc.Probation.Probation` L64 | Перенесено | `fe.Res.guiText` (4), `fe.Res.txt` (3), `fe.serv.Script.Script` (2) |
| `fe.loc.Trap.Trap` L26 | Перенесено | `fe.Obj.Obj` (1), `fe.Res.getClass` (1), `fe.loc.Trap.bindTile` (2), `fe.loc.Trap.getXmlParam` (4) |
| `fe.serv.Interact.setDoor` L1399 | Перенесено | `fe.inter.GUI.infoText` (4) |
| `fe.serv.Interact.update` L662 | Перенесено | `fe.Res.guiText` (4) |
| `fe.serv.Item.Item` L121 | Перенесено | `fe.Res.istxt` (1), `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.serv.Item.itemTip` (1) |
| `fe.serv.Item.checkAuto` L385 | Перенесено | `fe.inter.GUI.infoText` (4) |
| `fe.unit.Armor.Armor` L88 | Перенесено | `fe.unit.Armor.getXmlParam` (4) |
| `fe.unit.Armor.upgrade` L359 | Перенесено | `fe.unit.Armor.getXmlParam` (4) |
| `fe.unit.Invent.favItem` L914 | Перенесено | `fe.Obj.remVisual` (2), `fe.inter.GUI.infoText` (4), `fe.weapon.Weapon.addVisual` (2), `fe.weapon.Weapon.setNull` (2), `fe.weapon.Weapon.setPers` (3) |
| `fe.unit.Invent.nextItem` L118 | Перенесено | `fe.inter.GUI.setItems` (4) |
| `fe.unit.Invent.repWeapon` L856 | Перенесено | `fe.inter.GUI.infoText` (4), `fe.inter.GUI.setWeapon` (2), `fe.weapon.Weapon.repair` (1) |
| `fe.unit.Invent.repairWeapon` L876 | Перенесено | `fe.Res.txt` (3), `fe.inter.GUI.infoText` (4) |
| `fe.unit.Invent.retMass` L1503 | Перенесено | `fe.Res.numb` (1), `fe.Res.pipText` (4) |
| `fe.unit.Pers.addSkill` L1191 | Перенесено | `fe.Res.txt` (3), `fe.inter.GUI.infoText` (4), `fe.unit.Pers.getPostSkLevel` (1), `fe.unit.Pers.getSkBonus` (1), `fe.unit.Pers.skillIsPost` (1) |
| `fe.unit.Pers.repTex` L2391 | Перенесено | `fe.Res.pipText` (4) |
| `fe.unit.Pers.trauma` L1629 | Перенесено | `fe.inter.GUI.infoText` (4) |
| `fe.unit.Unit.expl` L4423 | Перенесено | `fe.graph.Emitter.cast` (4) |
| `fe.unit.Unit.heal` L4032 | Перенесено | `fe.graph.Emitter.cast` (4), `fe.unit.Unit.visDetails` (2) |
| `fe.unit.Unit.setNull` L1697 | Перенесено | `fe.unit.Unit.isNoResBoss` (1), `fe.unit.Unit.setPos` (4), `fe.unit.Unit.setWeaponPos` (1), `fe.unit.Unit.visDetails` (2), `fe.weapon.Weapon.setNull` (2) |
| `fe.unit.UnitAIRobot.alarma` L134 | Перенесено | `fe.unit.Unit.alarma` (4) |
| `fe.unit.UnitAlicorn.alarma` L431 | Перенесено | `fe.unit.Unit.alarma` (4) |
| `fe.unit.UnitAlicorn.budilo` L386 | Перенесено | `fe.unit.Unit.alarma` (4) |
| `fe.unit.UnitAlicorn.getXmlParam` L231 | Перенесено | `fe.unit.Unit.getXmlParam` (4) |
| `fe.unit.UnitAnt.getXmlParam` L75 | Перенесено | `fe.unit.Unit.getXmlParam` (4) |
| `fe.unit.UnitBloat.getXmlParam` L83 | Перенесено | `fe.unit.Unit.getXmlParam` (4) |
| `fe.unit.UnitDamager.getXmlParam` L197 | Перенесено | `fe.unit.Unit.getXmlParam` (4) |
| `fe.unit.UnitDron.alarma` L142 | Перенесено | `fe.unit.Unit.alarma` (4) |
| `fe.unit.UnitHellhound.getXmlParam` L53 | Перенесено | `fe.unit.Unit.getXmlParam` (4) |
| `fe.unit.UnitPet.heal` L162 | Перенесено | `fe.graph.Emitter.cast` (4), `fe.unit.UnitPet.visDetails` (3) |
| `fe.unit.UnitPet.resurrect` L522 | Перенесено | `fe.inter.GUI.infoText` (4), `fe.inter.GUI.setPet` (2), `fe.unit.UnitPet.setLevel` (1), `fe.unit.UnitPet.visDetails` (3) |
| `fe.unit.UnitPlayer.chSloy` L4084 | Перенесено | `fe.unit.Unit.remVisual` (3), `fe.unit.UnitPlayer.addVisual` (4) |
| `fe.unit.UnitPlayer.changePaintWeapon` L3660 | Перенесено | `fe.inter.Sats.clearAll` (4) |
| `fe.unit.UnitPlayer.changeSpell` L3852 | Перенесено | `fe.inter.GUI.infoText` (4) |
| `fe.unit.UnitPlayer.heal` L3151 | Перенесено | `fe.graph.Emitter.cast` (4), `fe.inter.GUI.setHp` (1) |
| `fe.unit.UnitPlayer.inLoc` L615 | Перенесено | `fe.inter.GUI.infoText` (4) |
| `fe.unit.UnitProtect.setHero` L38 | Перенесено | `fe.unit.UnitAIRobot.setHero` (4) |
| `fe.unit.UnitRaider.alarma` L486 | Перенесено | `fe.unit.Unit.alarma` (4) |
| `fe.unit.UnitRaider.getXmlParam` L298 | Перенесено | `fe.unit.Unit.getXmlParam` (4) |
| `fe.unit.UnitSpriteBot.alarma` L72 | Перенесено | `fe.unit.Unit.alarma` (4), `fe.unit.UnitSpriteBot.zlo` (1) |
| `fe.unit.UnitTrigger.getXmlParam` L105 | Перенесено | `fe.unit.Unit.getXmlParam` (4) |
| `fe.unit.UnitTurret.findCel` L525 | Перенесено | `fe.unit.Unit.findCel` (4), `fe.unit.Unit.isMeet` (1), `fe.unit.Unit.look` (2), `fe.unit.Unit.setCel` (3) |
| `fe.unit.UnitTurret.setPos` L334 | Перенесено | `fe.loc.Location.getAbsTile` (1), `fe.unit.Unit.setPos` (4) |
| `fe.unit.UnitVortex.alarma` L85 | Перенесено | `fe.unit.Unit.alarma` (4) |
| `fe.unit.UnitZombie.alarma` L328 | Перенесено | `fe.unit.Unit.alarma` (4) |
| `fe.unit.UnitZombie.getXmlParam` L144 | Перенесено | `fe.unit.Unit.getXmlParam` (4) |
| `fe.unit.UnitZombie.initBurn` L401 | Перенесено | `fe.unit.Unit.initBurn` (4) |
| `fe.unit.UnitZombie.setPos` L192 | Перенесено | `fe.loc.Location.getAbsTile` (1), `fe.unit.Unit.exterminate` (3), `fe.unit.Unit.setPos` (4), `fe.unit.UnitZombie.zakop` (1) |
| `fe.weapon.WThrow.attack` L70 | Перенесено | `fe.inter.GUI.infoText` (4), `fe.weapon.WThrow.getAmmo` (1) |
| `fe.weapon.Weapon.Weapon` L328 | Перенесено | `fe.Obj.Obj` (1), `fe.weapon.Trasser.Trasser` (0), `fe.weapon.Weapon.getXmlParam` (4), `fe.weapon.Weapon.setNull` (2) |
| `fe.weapon.Weapon.checkAvail` L1365 | Перенесено | `fe.inter.GUI.infoText` (4) |
| `fe.weapon.Weapon.unloadWeapon` L1811 | Перенесено | `fe.Snd.ps` (1), `fe.inter.GUI.infoText` (4) |
| `fe.weapon.Weapon.updVariant` L895 | Перенесено | `fe.Obj.remVisual` (2), `fe.unit.UnitPon.weaponLevit` (1), `fe.weapon.Weapon.addVisual` (2), `fe.weapon.Weapon.getXmlParam` (4) |
| `fe.weapon.Weapon.write` L2015 | Перенесено | `fe.Res.pipText` (4), `fe.Res.txt` (3) |

<a id="level-6"></a>

## Уровень 6

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.MainMenu.completeHandler` L480 | — | `fe.MainMenu.mainLoadOff` (1), `fe.MainMenu.mainMenuOff` (5) |
| `fe.MainMenu.funContGame` L199 | — | `fe.MainMenu.mainLoadOff` (1), `fe.MainMenu.mainMenuOff` (5), `fe.MainMenu.mainNewOn` (2), `fe.World.getSave` (1) |
| `fe.MainMenu.funLoadSlot` L440 | — | `fe.MainMenu.mainLoadOff` (1), `fe.MainMenu.mainMenuOff` (5) |
| `fe.MainMenu.funOverSlot` L464 | — | `fe.inter.PipPageOpt.showSaveInfo` (5) |
| `fe.MainMenu.funVidOk` L607 | — | `fe.inter.Appear.detach` (5) |
| `fe.MainMenu.mainLoadOn` L357 | — | `fe.Res.getDate` (1), `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.World.getSave` (1), `fe.inter.PipPageOpt.saveObj` (5) |
| `fe.MainMenu.setMainLang` L265 | — | `fe.MainMenu.setMainButton` (1), `fe.MainMenu.setScrollInfo` (1), `fe.Res.advText` (1), `fe.Res.formatText` (1), `fe.Res.guiText` (4), `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.inter.Appear.setLang` (5) |
| `fe.World.ativateLand` L1057 | — | `fe.World.showError` (5), `fe.graph.Grafon.drawFon` (2) |
| `fe.World.saveConfig` L1696 | — | `fe.Snd.save` (1), `fe.World.showError` (5), `fe.inter.Appear.save` (5), `fe.inter.Ctr.save` (1) |
| `fe.World.saveToObj` L1635 | — | `fe.inter.Appear.save` (5), `fe.loc.Game.save` (2), `fe.unit.Invent.save` (1), `fe.unit.Pers.save` (2) |
| `fe.graph.Grafon.drawLoc` L357 | Частично | `fe.World.showError` (5), `fe.graph.Grafon.drawAllObjs` (5), `fe.graph.Grafon.drawBackWall` (2), `fe.graph.Grafon.drawKusok` (2), `fe.graph.Grafon.getObj` (1), `fe.graph.Grafon.setLight` (1), `fe.graph.Grafon.warShadow` (1), `fe.loc.Location.getTile` (1), `fe.loc.Location.tileKontur` (2) |
| `fe.graph.Grafon.dyrka` L1041 | — | `fe.graph.Emitter.emit` (5), `fe.graph.Grafon.decal` (1) |
| `fe.graph.Grafon.tileDie` L954 | — | `fe.graph.Emitter.emit` (5), `fe.graph.Grafon.decal` (1) |
| `fe.inter.Appear.Appear` L85 | — | `fe.inter.Appear.save` (5), `fe.inter.Appear.setColor` (3), `fe.inter.Appear.setColors` (1), `fe.inter.Appear.setTransforms` (3) |
| `fe.inter.Appear.attach` L113 | — | `fe.inter.Appear.funcOn` (1), `fe.inter.Appear.save` (5), `fe.inter.Appear.setColors` (1) |
| `fe.inter.Appear.saveOst` L256 | — | `fe.inter.Appear.save` (5) |
| `fe.inter.Camera.calc` L162 | Частично | `fe.inter.Camera.setZoom` (5) |
| `fe.inter.Camera.setLoc` L70 | Частично | `fe.inter.Camera.setZoom` (5) |
| `fe.inter.GUI.allOn` L773 | — | `fe.inter.GUI.setAll` (5) |
| `fe.inter.GUI.bulb` L1598 | — | `fe.graph.Emitter.emit` (5) |
| `fe.inter.GUI.floatText` L1611 | — | `fe.graph.Emitter.emit` (5) |
| `fe.inter.PipPage.infoStr` L388 | — | `fe.Res.guiText` (4), `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.inter.PipPage.blue` (1), `fe.inter.PipPage.effStr` (5), `fe.inter.PipPage.pink` (1), `fe.inter.PipPage.red` (1), `fe.inter.PipPage.yel` (1), `fe.unit.Pers.getWeapLevel` (2), `fe.weapon.Weapon.resultDamage` (1), `fe.weapon.Weapon.resultRapid` (1), `fe.weapon.Weapon.setPers` (3) |
| `fe.inter.PipPageApp.PipPageApp` L8 | — | `fe.inter.PipPage.PipPage` (5) |
| `fe.inter.PipPageInfo.PipPageInfo` L38 | — | `fe.inter.PipPage.PipPage` (5) |
| `fe.inter.PipPageInfo.infoUnit` L482 | — | `fe.Res.numb` (1), `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.inter.PipPage.blue` (1), `fe.inter.PipPage.yel` (1), `fe.inter.PipPageInfo.getParam` (1), `fe.inter.PipPageInfo.vulner` (5) |
| `fe.inter.PipPageInv.PipPageInv` L27 | — | `fe.inter.PipPage.PipPage` (5), `fe.inter.PipPage.initCats` (2) |
| `fe.inter.PipPageInv.assignKey` L664 | — | `fe.inter.PipBuck.snd` (2), `fe.inter.PipPage.setStatus` (3), `fe.unit.Invent.favItem` (5) |
| `fe.inter.PipPageInv.showBottext` L321 | — | `fe.Res.pipText` (4), `fe.inter.PipPage.yel` (1), `fe.unit.Invent.retMass` (5) |
| `fe.inter.PipPageMed.PipPageMed` L36 | — | `fe.inter.PipPage.PipPage` (5) |
| `fe.inter.PipPageMed.setSubPages` L44 | — | `fe.Res.pipText` (4), `fe.inter.PipPage.setIco` (2), `fe.inter.PipPage.setTopText` (4), `fe.inter.PipPageMed.showBottext` (5), `fe.unit.Pers.checkHP` (1) |
| `fe.inter.PipPageOpt.PipPageOpt` L37 | — | `fe.inter.PipPage.PipPage` (5) |
| `fe.inter.PipPageOpt.itemClick` L625 | — | `fe.inter.GUI.infoText` (4), `fe.inter.PipPage.setStatItems` (2), `fe.inter.PipPageOpt.setStatus` (4), `fe.inter.PipPageOpt.showSaveInfo` (5), `fe.inter.PipPageOpt.showSetKey` (5) |
| `fe.inter.PipPageOpt.optCheck` L547 | — | `fe.inter.Camera.setZoom` (5) |
| `fe.inter.PipPageOpt.statInfo` L797 | — | `fe.Res.txt` (3), `fe.inter.PipPageOpt.showSaveInfo` (5) |
| `fe.inter.PipPageOpt.updateLang` L517 | — | `fe.Res.pipText` (4), `fe.inter.PipPage.updateLang` (5) |
| `fe.inter.PipPageStat.PipPageStat` L30 | — | `fe.Res.txt` (3), `fe.inter.PipPage.PipPage` (5) |
| `fe.inter.PipPageStat.itemRightClick` L961 | — | `fe.inter.GUI.infoText` (4), `fe.inter.PipBuck.snd` (2), `fe.inter.PipPageStat.setStatItem` (5), `fe.inter.PipPageStat.showBottext` (5), `fe.inter.PipPageStat.unselSkill` (1) |
| `fe.inter.PipPageStat.setSubPages` L40 | — | `fe.Res.guiText` (4), `fe.Res.numb` (1), `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.inter.PipPage.setIco` (2), `fe.inter.PipPage.setTopText` (4), `fe.inter.PipPageStat.showBottext` (5), `fe.unit.Pers.checkHP` (1), `fe.unit.Pers.perkPoss` (2), `fe.unit.Pers.repTex` (5) |
| `fe.inter.PipPageStat.statInfo` L562 | — | `fe.Res.istxt` (1), `fe.Res.pipText` (4), `fe.Res.rainbow` (1), `fe.Res.txt` (3), `fe.inter.PipPage.effStr` (5), `fe.inter.PipPage.factor` (5), `fe.inter.PipPage.setIco` (2), `fe.inter.PipPageStat.showBottext` (5) |
| `fe.inter.PipPageVault.PipPageVault` L17 | — | `fe.inter.PipPage.PipPage` (5) |
| `fe.inter.PipPageVault.showBottext` L122 | — | `fe.unit.Invent.retMass` (5) |
| `fe.inter.PipPageVend.PipPageVend` L33 | — | `fe.Res.pipText` (4), `fe.inter.PipPage.PipPage` (5), `fe.inter.PipPage.initCats` (2) |
| `fe.inter.PipPageVend.itemRightClick` L886 | — | `fe.inter.PipBuck.snd` (2), `fe.inter.PipPageVend.setStatItem` (5), `fe.inter.PipPageVend.showBottext` (5), `fe.inter.PipPageVend.unselBuy` (1) |
| `fe.inter.PipPageVend.nsCh` L753 | — | `fe.inter.PipPageVend.selBuy` (5), `fe.inter.PipPageVend.setStatItem` (5), `fe.inter.PipPageVend.showBottext` (5), `fe.inter.PipPageVend.unselBuy` (1) |
| `fe.inter.PipPageVend.sell` L957 | — | `fe.inter.GUI.infoText` (4), `fe.inter.PipPage.setStatus` (3), `fe.serv.Item.Item` (5) |
| `fe.inter.PipPageVend.sellAll` L997 | — | `fe.Res.pipText` (4), `fe.inter.PipPage.setStatItems` (2), `fe.inter.PipPageVend.selBuy` (5), `fe.inter.PipPageVend.showBottext` (5) |
| `fe.inter.PipPageWork.PipPageWork` L20 | — | `fe.inter.PipPage.PipPage` (5) |
| `fe.inter.Sats.mMove` L542 | — | `fe.inter.Sats.trass` (5) |
| `fe.inter.Stand.showMass` L329 | — | `fe.unit.Invent.retMass` (5) |
| `fe.loc.Box.checkWater` L1144 | Частично | `fe.graph.Emitter.emit` (5), `fe.loc.Box.sound` (2) |
| `fe.loc.Box.run` L969 | Частично | `fe.Snd.ps` (1), `fe.World.quake` (1), `fe.graph.Emitter.emit` (5), `fe.loc.Box.checkShelf` (1), `fe.loc.Box.collisionTile` (1), `fe.loc.Box.remVisual` (1), `fe.loc.Location.budilo` (1) |
| `fe.loc.CheckPoint.deactivate` L277 | — | `fe.serv.Interact.update` (5) |
| `fe.loc.Game.gotoLand` L425 | — | `fe.World.exitLand` (5), `fe.inter.GUI.messText` (3), `fe.unit.Pers.dopusk` (1) |
| `fe.loc.Land.newRandomLoc` L889 | — | `fe.loc.Land.newLoc` (5) |
| `fe.loc.Land.newTipLoc` L865 | — | `fe.loc.Land.newLoc` (5) |
| `fe.loc.Loot.checkWater` L527 | — | `fe.Snd.ps` (1), `fe.graph.Emitter.emit` (5) |
| `fe.loc.Loot.toTake` L273 | — | `fe.serv.Item.checkAuto` (5) |
| `fe.serv.Desintegr.step` L111 | — | `fe.graph.Emitter.emit` (5) |
| `fe.serv.Interact.shine` L1678 | — | `fe.graph.Emitter.emit` (5) |
| `fe.serv.Interact.signal` L1688 | — | `fe.graph.Emitter.emit` (5) |
| `fe.serv.NPC.setStatus` L412 | — | `fe.Obj.command` (1), `fe.serv.Interact.update` (5), `fe.serv.NPC.setIco` (1), `fe.serv.NPC.trig` (1) |
| `fe.serv.Vendor.setRndBuys` L125 | — | `fe.serv.Item.Item` (5), `fe.serv.LootGen.getRandom` (1) |
| `fe.unit.Invent.addArmor` L991 | — | `fe.unit.Armor.Armor` (5) |
| `fe.unit.Invent.minusItem` L1372 | — | `fe.Snd.ps` (1), `fe.unit.Invent.nextItem` (5) |
| `fe.unit.Mine.setNull` L231 | — | `fe.unit.Unit.setNull` (5) |
| `fe.unit.Spell.cast_blast` L371 | — | `fe.World.quake` (1), `fe.graph.Emitter.emit` (5), `fe.loc.Location.budilo` (1), `fe.unit.Unit.isMeet` (1) |
| `fe.unit.Spell.gwall` L441 | — | `fe.graph.Emitter.emit` (5), `fe.graph.Grafon.gwall` (1), `fe.loc.Location.getAbsTile` (1), `fe.loc.Location.testTile` (1) |
| `fe.unit.Unit.command` L4784 | — | `fe.Obj.command` (1), `fe.graph.Emitter.emit` (5), `fe.unit.Unit.addVisual` (3), `fe.unit.Unit.setNull` (5) |
| `fe.unit.Unit.makeNoise` L3240 | — | `fe.graph.Emitter.emit` (5), `fe.unit.Unit.getTileVisi` (2) |
| `fe.unit.Unit.newPart` L2961 | — | `fe.graph.Emitter.emit` (5) |
| `fe.unit.Unit.replic` L4813 | — | `fe.Res.repText` (1), `fe.graph.Emitter.emit` (5), `fe.unit.Unit.isrnd` (1) |
| `fe.unit.Unit.teleport` L2804 | — | `fe.graph.Emitter.emit` (5), `fe.unit.Unit.setPos` (4), `fe.unit.Unit.setWeaponPos` (1), `fe.weapon.Weapon.setNull` (2) |
| `fe.unit.UnitAlicorn.animate` L269 | — | `fe.graph.Emitter.emit` (5), `fe.unit.Unit.blit` (1), `fe.unit.UnitPon.sndStep` (2) |
| `fe.unit.UnitAlicorn.setNull` L470 | — | `fe.unit.Unit.setNull` (5), `fe.unit.UnitAlicorn.dropTeleObj` (1) |
| `fe.unit.UnitAnt.expl` L93 | — | `fe.unit.Unit.expl` (5) |
| `fe.unit.UnitBat.setNull` L62 | — | `fe.unit.Unit.setNull` (5) |
| `fe.unit.UnitBloat.setNull` L124 | — | `fe.unit.Unit.setNull` (5) |
| `fe.unit.UnitBossAlicorn.setNull` L202 | — | `fe.unit.Unit.isNoResBoss` (1), `fe.unit.Unit.setNull` (5), `fe.unit.UnitBossAlicorn.dropTeleObj` (1) |
| `fe.unit.UnitBossAlicorn.teleport` L309 | — | `fe.graph.Emitter.emit` (5), `fe.loc.Location.getAbsTile` (1), `fe.unit.Unit.setPos` (4), `fe.unit.UnitBossAlicorn.setWeaponPos` (3), `fe.weapon.Weapon.setNull` (2) |
| `fe.unit.UnitBossDron.setNull` L105 | — | `fe.unit.Unit.setNull` (5), `fe.weapon.Weapon.setNull` (2) |
| `fe.unit.UnitBossEncl.setNull` L200 | — | `fe.unit.Unit.setNull` (5), `fe.unit.Unit.setPos` (4), `fe.unit.UnitBossEncl.setWeaponPos` (1) |
| `fe.unit.UnitBossNecr.setNull` L237 | — | `fe.unit.Unit.isNoResBoss` (1), `fe.unit.Unit.setNull` (5), `fe.unit.Unit.setPos` (4), `fe.unit.Unit.visDetails` (2), `fe.unit.UnitBossNecr.setVis` (1), `fe.unit.UnitBossNecr.setWeaponPos` (1) |
| `fe.unit.UnitBossRaider.quake` L567 | — | `fe.graph.Emitter.emit` (5), `fe.loc.Location.earthQuake` (2) |
| `fe.unit.UnitBossRaider.setNull` L254 | — | `fe.unit.Unit.setNull` (5), `fe.unit.Unit.setPos` (4), `fe.unit.UnitBossRaider.setWeaponPos` (1) |
| `fe.unit.UnitBossUltra.setNull` L162 | — | `fe.unit.Unit.setNull` (5) |
| `fe.unit.UnitDamager.setStatus` L263 | — | `fe.serv.Interact.update` (5) |
| `fe.unit.UnitDestr.control` L63 | — | `fe.graph.Emitter.emit` (5) |
| `fe.unit.UnitFish.setNull` L58 | — | `fe.unit.Unit.setNull` (5) |
| `fe.unit.UnitGutsy.setNull` L62 | — | `fe.unit.Unit.setNull` (5), `fe.weapon.Weapon.setNull` (2) |
| `fe.unit.UnitMWall.expl` L33 | — | `fe.graph.Emitter.emit` (5) |
| `fe.unit.UnitNPC.setInter` L230 | — | `fe.serv.Interact.update` (5), `fe.serv.NPC.setInter` (1) |
| `fe.unit.UnitPet.call` L446 | — | `fe.unit.Unit.addVisual` (3), `fe.unit.UnitPet.resurrect` (5), `fe.unit.UnitPet.setLevel` (1) |
| `fe.unit.UnitPet.repair` L543 | — | `fe.inter.GUI.infoText` (4), `fe.inter.GUI.setPet` (2), `fe.unit.UnitPet.heal` (5), `fe.unit.UnitPet.setLevel` (1), `fe.unit.UnitPet.visDetails` (3) |
| `fe.unit.UnitPet.setNull` L188 | — | `fe.unit.Unit.setNull` (5), `fe.unit.UnitPet.getFlyPoint` (2) |
| `fe.unit.UnitPlayer.replic` L4969 | — | `fe.Res.repText` (1), `fe.graph.Emitter.emit` (5) |
| `fe.unit.UnitPlayer.showElectroBlock` L4959 | — | `fe.graph.Emitter.emit` (5), `fe.loc.Location.getAbsTile` (1) |
| `fe.unit.UnitPonPon.setNull` L105 | — | `fe.unit.Unit.setNull` (5) |
| `fe.unit.UnitRaider.setHero` L362 | — | `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.setHero` (3), `fe.weapon.Weapon.updVariant` (5) |
| `fe.unit.UnitRaider.setNull` L566 | — | `fe.unit.Unit.setNull` (5) |
| `fe.unit.UnitRoller.setNull` L116 | — | `fe.unit.Unit.setNull` (5) |
| `fe.unit.UnitScythe.setNull` L47 | — | `fe.unit.Unit.setNull` (5), `fe.unit.UnitScythe.getNapr` (1) |
| `fe.unit.UnitSentinel.setNull` L56 | — | `fe.unit.Unit.setNull` (5), `fe.weapon.Weapon.setNull` (2) |
| `fe.unit.UnitSlime.setNull` L74 | — | `fe.unit.Unit.setNull` (5) |
| `fe.unit.UnitSpriteBot.setNull` L54 | — | `fe.unit.Unit.setNull` (5) |
| `fe.unit.UnitThunderHead.setNull` L192 | — | `fe.unit.Unit.setNull` (5), `fe.weapon.Weapon.setNull` (2) |
| `fe.unit.UnitThunderHead.vsos` L501 | — | `fe.Obj.norma` (1), `fe.graph.Emitter.emit` (5) |
| `fe.unit.UnitTrain.setNull` L59 | — | `fe.unit.Unit.setNull` (5) |
| `fe.unit.UnitTrap.klac` L96 | — | `fe.serv.Interact.update` (5), `fe.unit.Unit.sound` (2) |
| `fe.unit.UnitTrigger.setStatus` L275 | — | `fe.serv.Interact.update` (5) |
| `fe.unit.UnitTurret.alarma` L343 | — | `fe.unit.Unit.alarma` (4), `fe.unit.UnitTurret.findCel` (5) |
| `fe.unit.UnitTurret.setNull` L364 | — | `fe.unit.Unit.setNull` (5) |
| `fe.unit.UnitVortex.setNull` L80 | — | `fe.unit.Unit.setNull` (5) |
| `fe.unit.UnitZombie.animate` L215 | — | `fe.graph.Emitter.emit` (5), `fe.unit.Unit.blit` (1), `fe.unit.UnitPon.sndStep` (2) |
| `fe.unit.UnitZombie.quake` L526 | — | `fe.graph.Emitter.emit` (5), `fe.loc.Location.budilo` (1), `fe.loc.Location.earthQuake` (2) |
| `fe.unit.UnitZombie.setNull` L374 | — | `fe.unit.Unit.setNull` (5), `fe.unit.Unit.visDetails` (2), `fe.unit.UnitZombie.zakop` (1) |
| `fe.unit.UnitZombie.setSuper` L957 | — | `fe.weapon.Weapon.Weapon` (5) |
| `fe.weapon.Bullet.explLiquid` L1014 | — | `fe.graph.Emitter.emit` (5), `fe.loc.Location.getTile` (1) |
| `fe.weapon.PhisBullet.checkWater` L164 | — | `fe.Snd.ps` (1), `fe.graph.Emitter.emit` (5) |
| `fe.weapon.WMagic.WMagic` L12 | — | `fe.weapon.Weapon.Weapon` (5) |
| `fe.weapon.WPaint.WPaint` L30 | — | `fe.weapon.Weapon.Weapon` (5) |
| `fe.weapon.WPunch.WPunch` L12 | — | `fe.weapon.Weapon.Weapon` (5) |
| `fe.weapon.WThrow.WThrow` L30 | — | `fe.weapon.Weapon.Weapon` (5) |

<a id="level-7"></a>

## Уровень 7

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.MainMenu.funLoadGame` L191 | — | `fe.MainMenu.mainLoadOn` (6), `fe.MainMenu.mainNewOff` (1) |
| `fe.MainMenu.funNewOk` L583 | — | `fe.MainMenu.mainLoadOn` (6), `fe.MainMenu.mainMenuOff` (5), `fe.MainMenu.mainNewOff` (1) |
| `fe.MainMenu.funNewVid` L600 | — | `fe.MainMenu.setMenuSize` (2), `fe.inter.Appear.attach` (6) |
| `fe.World.World` L368 | — | `fe.Snd.load` (3), `fe.World.setLoadScreen` (5), `fe.graph.Emitter.init` (3), `fe.graph.Grafon.Grafon` (3), `fe.inter.Appear.Appear` (6), `fe.inter.Camera.Camera` (0), `fe.loc.Form.setForms` (1), `fe.serv.LootGen.init` (1) |
| `fe.World.defuxLang` L560 | — | `fe.TextLoader.TextLoader` (0), `fe.World.saveConfig` (6), `fe.inter.PipBuck.updateLang` (5) |
| `fe.World.redrawLoc` L1102 | — | `fe.World.showError` (5), `fe.graph.Grafon.drawLoc` (6), `fe.inter.Camera.setLoc` (6), `fe.inter.GUI.setAll` (5) |
| `fe.World.saveGame` L1649 | — | `fe.World.saveToObj` (6) |
| `fe.World.unshowScene` L1597 | — | `fe.inter.GUI.allOn` (6) |
| `fe.inter.Appear.buttonOk` L188 | — | `fe.World.saveConfig` (6) |
| `fe.inter.PipBuck.PipBuck` L85 | — | `fe.Res.pipText` (4), `fe.inter.PipPage.setStyle` (1), `fe.inter.PipPageApp.PipPageApp` (6), `fe.inter.PipPageInfo.PipPageInfo` (6), `fe.inter.PipPageInv.PipPageInv` (6), `fe.inter.PipPageMed.PipPageMed` (6), `fe.inter.PipPageOpt.PipPageOpt` (6), `fe.inter.PipPageStat.PipPageStat` (6), `fe.inter.PipPageVault.PipPageVault` (6), `fe.inter.PipPageVend.PipPageVend` (6), `fe.inter.PipPageWork.PipPageWork` (6) |
| `fe.inter.PipPage.infoItem` L1107 | — | `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.inter.PipPage.craftInfo` (5), `fe.inter.PipPage.infoStr` (6), `fe.inter.PipPage.setIco` (2), `fe.unit.Armor.needComp` (1) |
| `fe.inter.PipPageApp.setSubPages` L26 | — | `fe.inter.Appear.attach` (6), `fe.inter.PipPage.setTopText` (4) |
| `fe.inter.PipPageInfo.statInfo` L360 | — | `fe.Res.messText` (2), `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.inter.PipPage.infoQuest` (5), `fe.inter.PipPage.red` (1), `fe.inter.PipPageInfo.infoUnit` (6), `fe.unit.Unit.initIco` (3) |
| `fe.inter.PipPageOpt.gotoDef` L756 | — | `fe.Res.pipText` (4), `fe.World.saveConfig` (6), `fe.World.saveToObj` (6), `fe.inter.Ctr.gotoDef` (1), `fe.inter.Ctr.updateKeys` (1), `fe.inter.GUI.infoText` (4), `fe.inter.PipPageOpt.setStatus` (4) |
| `fe.inter.PipPageOpt.setSubPages` L142 | — | `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.World.getSave` (1), `fe.inter.Appear.saveOst` (6), `fe.inter.PipPage.setTopText` (4), `fe.inter.PipPageOpt.saveObj` (5), `fe.inter.PipPageOpt.showSaveInfo` (5) |
| `fe.inter.PipPageVault.chKol` L170 | — | `fe.Res.numb` (1), `fe.inter.PipBuck.setRPanel` (3), `fe.inter.PipPageVault.showBottext` (6) |
| `fe.inter.PipPageVault.sbrosHlam` L274 | — | `fe.inter.PipBuck.setRPanel` (3), `fe.inter.PipPage.setStatus` (3), `fe.inter.PipPageVault.checkAmmo` (1), `fe.inter.PipPageVault.showBottext` (6) |
| `fe.inter.PipPageWork.minusCraftComp` L390 | — | `fe.unit.Invent.minusItem` (6) |
| `fe.inter.Stand.itemOver` L517 | — | `fe.inter.PipPage.infoStr` (6) |
| `fe.inter.Stand.itemOver2` L552 | — | `fe.inter.PipPage.infoStr` (6) |
| `fe.inter.Stand.showWeaponList` L348 | — | `fe.Res.txt` (3), `fe.inter.Stand.showMass` (6), `fe.inter.Stand.showWeapon` (1) |
| `fe.loc.Area.teleport` L418 | — | `fe.loc.Location.collisionUnit` (1), `fe.unit.Unit.teleport` (6) |
| `fe.loc.Box.checkStay` L942 | — | `fe.loc.Box.checkWater` (6), `fe.loc.Box.collisionTile` (1) |
| `fe.loc.CheckPoint.teleport` L250 | — | `fe.loc.Game.gotoLand` (6) |
| `fe.loc.Game.beginMission` L447 | — | `fe.loc.Game.gotoLand` (6) |
| `fe.loc.Probation.doorsOnOff` L288 | — | `fe.serv.Interact.shine` (6) |
| `fe.serv.Interact.replic` L1947 | — | `fe.unit.UnitPlayer.replic` (6) |
| `fe.serv.LootGen.replic` L1072 | — | `fe.serv.LootGen.isrnd` (1), `fe.unit.UnitPlayer.replic` (6) |
| `fe.serv.Vendor.Vendor` L24 | — | `fe.serv.Item.Item` (5), `fe.serv.Vendor.setRndBuys` (6) |
| `fe.serv.Vendor.refill` L270 | — | `fe.serv.Vendor.setRndBuys` (6) |
| `fe.unit.Effect.unsetEff` L282 | — | `fe.Res.txt` (3), `fe.graph.Grafon.warShadow` (1), `fe.inter.GUI.infoText` (4), `fe.unit.Effect.getXmlParam` (1), `fe.unit.Unit.newPart` (6), `fe.unit.Unit.setEffParams` (2) |
| `fe.unit.Invent.addAllArmor` L1719 | — | `fe.unit.Invent.addArmor` (6) |
| `fe.unit.Invent.addBegin` L1617 | — | `fe.unit.Invent.addArmor` (6) |
| `fe.unit.Pers.invMassParam` L2077 | Частично | `fe.inter.GUI.bulb` (6), `fe.inter.GUI.infoText` (4), `fe.unit.UnitPlayer.setSpeeds` (1) |
| `fe.unit.Spell.cast_gwall` L456 | — | `fe.unit.Spell.gwall` (6) |
| `fe.unit.Unit.budilo` L4271 | — | `fe.unit.Unit.alarma` (4), `fe.unit.Unit.makeNoise` (6) |
| `fe.unit.Unit.crash` L3280 | — | `fe.unit.Unit.makeNoise` (6) |
| `fe.unit.UnitAIRobot.actPort` L500 | — | `fe.unit.Unit.collisionAll` (2), `fe.unit.Unit.findCel` (4), `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.teleport` (6), `fe.unit.UnitPon.setWeaponPos` (2) |
| `fe.unit.UnitAIRobot.expl` L110 | — | `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitAlicorn.actPort` L1251 | — | `fe.unit.Unit.collisionAll` (2), `fe.unit.Unit.findCel` (4), `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.teleport` (6), `fe.unit.UnitAlicorn.setWeaponPos` (1) |
| `fe.unit.UnitBloat.expl` L159 | — | `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitBloatEmitter.expl` L88 | — | `fe.unit.Unit.expl` (5), `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitBossAlicorn.animate` L216 | — | `fe.unit.Unit.blit` (1), `fe.unit.Unit.newPart` (6), `fe.unit.UnitPon.sndStep` (2) |
| `fe.unit.UnitBossAlicorn.expl` L191 | — | `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitBossDron.animate` L117 | — | `fe.Snd.ps` (1), `fe.graph.Emitter.emit` (5), `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitBossDron.expl` L100 | — | `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitBossNecr.animate` L120 | — | `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitBossNecr.castProtect` L600 | — | `fe.unit.Unit.heal` (5), `fe.unit.Unit.newPart` (6), `fe.unit.Unit.visDetails` (2), `fe.unit.UnitBossNecr.setVis` (1) |
| `fe.unit.UnitBossUltra.animate` L193 | — | `fe.Snd.ps` (1), `fe.graph.Emitter.emit` (5), `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitBossUltra.expl` L151 | — | `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitCaptive.control` L138 | — | `fe.unit.Unit.replic` (6) |
| `fe.unit.UnitDamager.expl` L291 | — | `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitDron.expl` L112 | — | `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitMWall.die` L76 | — | `fe.unit.Unit.exterminate` (3), `fe.unit.UnitMWall.expl` (6) |
| `fe.unit.UnitMonstrik.expl` L90 | — | `fe.unit.Unit.expl` (5), `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitMsp.expl` L69 | — | `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitNecros.expl` L58 | — | `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitPet.expl` L113 | — | `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitPhoenix.expl` L55 | — | `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitPlayer.alicornPort` L1660 | — | `fe.inter.GUI.bulb` (6), `fe.inter.GUI.infoText` (4), `fe.loc.Location.collisionUnit` (1), `fe.loc.Location.getAbsTile` (1), `fe.unit.Unit.teleport` (6), `fe.unit.UnitPlayer.dropTeleObj` (3) |
| `fe.unit.UnitPlayer.animate` L4148 | Частично | `fe.Snd.ps` (1), `fe.graph.Emitter.emit` (5), `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.newPart` (6), `fe.unit.UnitPlayer.getStayFrame` (1), `fe.unit.UnitPlayer.otherVisual` (2), `fe.unit.UnitPlayer.setFilters` (1), `fe.unit.UnitPlayer.sndStep` (3) |
| `fe.unit.UnitPlayer.chit` L2015 | — | `fe.graph.Emitter.emit` (5), `fe.loc.Location.collisionUnit` (1), `fe.unit.Unit.teleport` (6) |
| `fe.unit.UnitPlayer.ratOff` L4023 | — | `fe.unit.Unit.collisionAll` (2), `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitPlayer.setLocPos` L692 | — | `fe.unit.UnitPet.setNull` (6), `fe.unit.UnitPlayer.setNull` (4) |
| `fe.unit.UnitPon.command` L227 | — | `fe.unit.Unit.command` (6) |
| `fe.unit.UnitPonPon.command` L131 | — | `fe.unit.Unit.command` (6), `fe.unit.Unit.replic` (6) |
| `fe.unit.UnitPonPon.control` L141 | — | `fe.unit.Unit.replic` (6) |
| `fe.unit.UnitRaider.replic` L1474 | — | `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.replic` (6) |
| `fe.unit.UnitRoller.expl` L67 | — | `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitSentinel.expl` L51 | — | `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitSpriteBot.expl` L35 | — | `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitThunderTurret.expl` L102 | — | `fe.unit.Unit.newPart` (6), `fe.unit.UnitThunderHead.dieTurret` (1) |
| `fe.unit.UnitTransmitter.expl` L69 | — | `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitTrap.disarm` L61 | — | `fe.serv.Interact.update` (5), `fe.unit.Unit.sound` (2), `fe.unit.UnitTrap.klac` (6) |
| `fe.unit.UnitTrap.expl` L48 | — | `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitTrigger.disarm` L345 | — | `fe.inter.GUI.infoText` (4), `fe.unit.UnitTrigger.setStatus` (6) |
| `fe.unit.UnitTrigger.expl` L307 | — | `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitTrigger.rearm` L352 | — | `fe.unit.UnitTrigger.setStatus` (6) |
| `fe.unit.UnitTurret.expl` L416 | — | `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitVortex.expl` L36 | — | `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitZombie.superSila2` L1157 | — | `fe.unit.UnitZombie.quake` (6) |
| `fe.weapon.Bullet.explVis` L883 | — | `fe.Snd.ps` (1), `fe.World.quake` (1), `fe.graph.Emitter.emit` (5), `fe.loc.Location.budilo` (1), `fe.weapon.Bullet.explLiquid` (6) |
| `fe.weapon.WMagic.attack` L21 | — | `fe.Snd.ps` (1), `fe.inter.GUI.bulb` (6), `fe.inter.GUI.infoText` (4), `fe.weapon.Weapon.checkAvail` (5) |
| `fe.weapon.Weapon.initReload` L1894 | — | `fe.Snd.ps` (1), `fe.inter.GUI.bulb` (6), `fe.inter.GUI.infoText` (4), `fe.weapon.Weapon.reloadWeapon` (4) |

<a id="level-8"></a>

## Уровень 8

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.MainMenu.MainMenu` L76 | — | `fe.MainMenu.mainMenuOn` (1), `fe.MainMenu.setMenuSize` (2), `fe.MainMenu.showButtons` (1), `fe.Snd.initSnd` (1), `fe.World.World` (7), `fe.graph.Displ.Displ` (0) |
| `fe.MainMenu.funLang` L687 | — | `fe.MainMenu.setMainLang` (6), `fe.MainMenu.showButtons` (1), `fe.World.defuxLang` (7) |
| `fe.World.init2` L577 | — | `fe.Snd.loadMusic` (1), `fe.inter.Appear.load` (4), `fe.inter.Appear.setTransforms` (3), `fe.inter.Consol.Consol` (0), `fe.inter.Ctr.Ctr` (4), `fe.inter.PipBuck.PipBuck` (7), `fe.loc.LandLoader.LandLoader` (2) |
| `fe.inter.Ctr.onKeyboardDownEvent` L674 | — | `fe.World.consolOnOff` (1), `fe.World.redrawLoc` (7), `fe.inter.Ctr.permissKey` (1), `fe.inter.Ctr.requestOk` (1), `fe.inter.PipBuck.assignKey` (1) |
| `fe.inter.PipPageInv.statInfo` L496 | — | `fe.inter.PipPage.infoItem` (7) |
| `fe.inter.PipPageOpt.transOk` L688 | — | `fe.World.saveConfig` (6), `fe.World.saveGame` (7), `fe.inter.Ctr.updateKeys` (1), `fe.inter.GUI.infoText` (4), `fe.inter.PipPageOpt.setStatus` (4) |
| `fe.inter.PipPageVault.itemClick` L221 | — | `fe.inter.PipBuck.setRPanel` (3), `fe.inter.PipBuck.snd` (2), `fe.inter.PipPageVault.chKol` (7), `fe.inter.PipPageVault.showBottext` (6) |
| `fe.inter.PipPageVault.itemRightClick` L237 | — | `fe.inter.PipBuck.setRPanel` (3), `fe.inter.PipBuck.snd` (2), `fe.inter.PipPageVault.chKol` (7), `fe.inter.PipPageVault.showBottext` (6) |
| `fe.inter.PipPageVault.nsCh` L216 | — | `fe.inter.PipPageVault.chKol` (7) |
| `fe.inter.PipPageVault.statInfo` L165 | — | `fe.inter.PipPage.infoItem` (7) |
| `fe.inter.PipPageVault.transOk` L305 | — | `fe.inter.PipPageVault.sbrosHlam` (7) |
| `fe.inter.PipPageVend.statInfo` L634 | — | `fe.Res.messText` (2), `fe.Res.pipText` (4), `fe.inter.PipPage.infoItem` (7), `fe.inter.PipPage.infoQuest` (5), `fe.inter.PipPage.setIco` (2) |
| `fe.inter.PipPageWork.statInfo` L319 | — | `fe.inter.PipPage.infoItem` (7), `fe.inter.PipPageWork.showBottext` (5) |
| `fe.inter.Stand.Stand` L53 | — | `fe.Res.guiText` (4), `fe.inter.PipPage.setStyle` (1), `fe.inter.Stand.createArmorList` (4), `fe.inter.Stand.createArtList` (4), `fe.inter.Stand.createWeaponLists` (4), `fe.inter.Stand.resizeScreen` (1), `fe.inter.Stand.showWeaponList` (7) |
| `fe.inter.Stand.standBut` L116 | — | `fe.inter.Stand.setButtons` (1), `fe.inter.Stand.showWeaponList` (7) |
| `fe.loc.Game.refillVendors` L508 | — | `fe.inter.GUI.infoText` (4), `fe.serv.Vendor.refill` (7) |
| `fe.loc.Land.setGGToSpawnPoint` L1218 | — | `fe.loc.Location.lighting` (2), `fe.unit.UnitPlayer.setLocPos` (7) |
| `fe.loc.Location.alloff` L2951 | — | `fe.World.redrawLoc` (7), `fe.loc.Location.colorFilter` (1), `fe.unit.UnitPlayer.inLoc` (5) |
| `fe.loc.Location.allon` L2919 | — | `fe.World.redrawLoc` (7), `fe.loc.Location.colorFilter` (1), `fe.unit.UnitPlayer.inLoc` (5) |
| `fe.loc.Probation.activateProb` L272 | — | `fe.loc.Probation.doorsOnOff` (7) |
| `fe.loc.Probation.beginWave` L313 | — | `fe.loc.Probation.doorsOnOff` (7) |
| `fe.loc.Probation.defaultProb` L282 | — | `fe.loc.Probation.doorsOnOff` (7) |
| `fe.serv.NPC.NPC` L35 | — | `fe.serv.Vendor.Vendor` (7) |
| `fe.unit.Effect.setEff` L139 | — | `fe.graph.Grafon.warShadow` (1), `fe.unit.Effect.unsetEff` (7), `fe.unit.Effect.visEff` (1), `fe.unit.Unit.newPart` (6), `fe.unit.Unit.setEffParams` (2) |
| `fe.unit.Invent.calcMass` L1429 | — | `fe.unit.Pers.invMassParam` (7) |
| `fe.unit.Invent.calcWeaponMass` L1441 | — | `fe.unit.Pers.invMassParam` (7) |
| `fe.unit.Pers.setParameters` L2152 | — | `fe.inter.GUI.setHp` (1), `fe.unit.Armor.setArmor` (1), `fe.unit.Pers.armorParameters` (2), `fe.unit.Pers.defaultParams` (1), `fe.unit.Pers.getPostSkLevel` (1), `fe.unit.Pers.getSkLevel` (1), `fe.unit.Pers.invMassParam` (7), `fe.unit.Pers.setBegFactor` (1), `fe.unit.Pers.setFactor` (1), `fe.unit.Pers.setInvParameters` (3), `fe.unit.Pers.setSkillParam` (2), `fe.unit.Pers.skillIsPost` (1), `fe.unit.Pers.traumaParameters` (3), `fe.unit.UnitPet.setLevel` (1), `fe.unit.UnitPlayer.setSpeeds` (1), `fe.weapon.Weapon.setPers` (3) |
| `fe.unit.UnitAIRobot.budilo` L128 | — | `fe.loc.Location.robocellActivate` (1), `fe.unit.Unit.budilo` (7) |
| `fe.unit.UnitAnt.alarma` L81 | — | `fe.unit.Unit.alarma` (4), `fe.unit.Unit.budilo` (7) |
| `fe.unit.UnitBat.alarma` L105 | — | `fe.unit.Unit.alarma` (4), `fe.unit.Unit.budilo` (7) |
| `fe.unit.UnitFish.alarma` L115 | — | `fe.unit.Unit.alarma` (4), `fe.unit.Unit.budilo` (7) |
| `fe.unit.UnitMonstrik.alarma` L78 | — | `fe.unit.Unit.alarma` (4), `fe.unit.Unit.budilo` (7) |
| `fe.unit.UnitNPC.command` L321 | — | `fe.unit.Unit.replic` (6), `fe.unit.UnitNPC.hide` (1), `fe.unit.UnitPon.command` (7) |
| `fe.unit.UnitPet.recall` L472 | — | `fe.unit.Unit.remVisual` (3), `fe.unit.UnitPet.expl` (7) |
| `fe.unit.UnitRaider.command` L1565 | — | `fe.unit.Unit.setVisPos` (1), `fe.unit.UnitPon.command` (7) |
| `fe.weapon.Weapon.weaponAttack` L1339 | — | `fe.Snd.ps` (1), `fe.inter.GUI.infoText` (4), `fe.weapon.Weapon.initReload` (7) |

<a id="level-9"></a>

## Уровень 9

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.MainMenu.step` L735 | — | `fe.MainMenu.setLangButtons` (1), `fe.MainMenu.setMainLang` (6), `fe.MainMenu.showButtons` (1), `fe.World.init2` (8), `fe.graph.Displ.anim` (1), `fe.inter.PipBuck.updateLang` (5) |
| `fe.inter.PipPageInv.setSubPages` L37 | — | `fe.Res.istxt` (1), `fe.Res.pipText` (4), `fe.Res.rainbow` (1), `fe.Res.txt` (3), `fe.inter.PipPage.checkCat` (1), `fe.inter.PipPage.setCats` (2), `fe.inter.PipPage.setIco` (2), `fe.inter.PipPage.setTopText` (4), `fe.inter.PipPageInv.showBottext` (6), `fe.unit.Invent.calcMass` (8), `fe.unit.Invent.calcWeaponMass` (8), `fe.unit.Invent.getKolAmmos` (1), `fe.weapon.Weapon.avail` (1), `fe.weapon.Weapon.setPers` (3) |
| `fe.inter.PipPageVault.setSubPages` L43 | — | `fe.Res.istxt` (1), `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.inter.PipPage.setIco` (2), `fe.inter.PipPage.setTopText` (4), `fe.inter.PipPageVault.showBottext` (6), `fe.unit.Invent.calcMass` (8) |
| `fe.loc.Game.changeDif` L311 | — | `fe.unit.Pers.setGlobalDif` (1), `fe.unit.Pers.setParameters` (8) |
| `fe.loc.Land.refill` L1482 | — | `fe.loc.Game.refillVendors` (8) |
| `fe.unit.Pers.addPerk` L1292 | — | `fe.Res.txt` (3), `fe.Snd.ps` (1), `fe.inter.GUI.infoText` (4), `fe.unit.Pers.setParameters` (8) |
| `fe.unit.Pers.heal` L1841 | — | `fe.graph.Emitter.cast` (4), `fe.inter.GUI.setMana` (2), `fe.unit.Pers.setParameters` (8) |
| `fe.unit.Pers.manaDamage` L1810 | — | `fe.unit.Pers.setParameters` (8), `fe.unit.Pers.trauma` (5) |
| `fe.unit.Pers.setSkill` L1274 | — | `fe.inter.GUI.setAll` (5), `fe.unit.Pers.setParameters` (8) |
| `fe.unit.Pers.upSkill` L1236 | — | `fe.Res.txt` (3), `fe.Snd.ps` (1), `fe.inter.GUI.infoText` (4), `fe.inter.GUI.setAll` (5), `fe.unit.Pers.addSkill` (5), `fe.unit.Pers.setParameters` (8) |
| `fe.unit.Unit.addEffect` L3351 | — | `fe.inter.GUI.infoEffText` (4), `fe.unit.Effect.Effect` (2), `fe.unit.Effect.checkT` (3), `fe.unit.Effect.setEff` (8) |
| `fe.unit.UnitPet.die` L484 | — | `fe.inter.GUI.infoText` (4), `fe.inter.GUI.setPet` (2), `fe.unit.UnitPet.expl` (7), `fe.unit.UnitPet.recall` (8) |
| `fe.unit.UnitPlayer.callPet` L3901 | — | `fe.inter.GUI.infoText` (4), `fe.inter.GUI.setPet` (2), `fe.unit.UnitPet.call` (6), `fe.unit.UnitPet.recall` (8) |
| `fe.unit.UnitPlayer.changeArmor` L3748 | В плане | `fe.inter.GUI.infoText` (4), `fe.unit.Effect.unsetEff` (7), `fe.unit.Pers.setParameters` (8), `fe.unit.UnitPlayer.refreshVis` (1) |
| `fe.unit.UnitPlayer.uncallPet` L3949 | — | `fe.inter.GUI.infoText` (4), `fe.inter.GUI.setPet` (2), `fe.unit.UnitPet.recall` (8) |
| `fe.weapon.Weapon.attack` L1279 | — | `fe.inter.GUI.bulb` (6), `fe.inter.GUI.infoText` (4), `fe.weapon.Weapon.checkAvail` (5), `fe.weapon.Weapon.initReload` (7), `fe.weapon.Weapon.weaponAttack` (8) |

<a id="level-10"></a>

## Уровень 10

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.inter.PipPageMed.itemClick` L278 | — | `fe.inter.GUI.infoText` (4), `fe.inter.PipBuck.setRPanel` (3), `fe.inter.PipBuck.snd` (2), `fe.inter.PipPage.setStatus` (3), `fe.inter.PipPageMed.showBottext` (5), `fe.unit.Pers.heal` (9), `fe.unit.UnitPlayer.heal` (5) |
| `fe.inter.PipPageStat.transOk` L979 | — | `fe.World.saveGame` (7), `fe.inter.GUI.infoText` (4), `fe.inter.GUI.setAll` (5), `fe.inter.PipBuck.setRPanel` (3), `fe.inter.PipBuck.snd` (2), `fe.inter.PipPage.setStatus` (3), `fe.unit.Pers.addPerk` (9), `fe.unit.Pers.addSkill` (5), `fe.unit.Pers.setParameters` (8) |
| `fe.loc.Game.gotoNextLevel` L464 | — | `fe.loc.Game.gotoLand` (6), `fe.loc.Land.refill` (9) |
| `fe.unit.Armor.damage` L313 | — | `fe.unit.Armor.setArmor` (1), `fe.unit.UnitPlayer.changeArmor` (9) |
| `fe.unit.Pers.autoPump` L1326 | — | `fe.unit.Pers.addPerk` (9), `fe.unit.Pers.addSkill` (5), `fe.unit.Pers.perkPoss` (2), `fe.unit.Pers.skillIsPost` (1) |
| `fe.unit.Spell.cast_moon` L428 | — | `fe.unit.UnitPet.heal` (5), `fe.unit.UnitPlayer.callPet` (9) |
| `fe.unit.Spell.cast_slow` L420 | — | `fe.unit.Unit.addEffect` (9) |
| `fe.unit.Unit.checkWater` L2627 | Частично | `fe.graph.Emitter.emit` (5), `fe.unit.Unit.addEffect` (9), `fe.unit.Unit.sit` (1), `fe.unit.Unit.sound` (2) |
| `fe.unit.UnitAIRobot.attack` L587 | — | `fe.unit.Unit.isrnd` (1), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitAlicorn.superSila` L1105 | — | `fe.unit.Unit.isrnd` (1), `fe.unit.UnitAlicorn.actPort` (7), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitPlayer.armorAbil` L3875 | — | `fe.unit.Effect.unsetEff` (7), `fe.unit.Unit.addEffect` (9) |
| `fe.unit.UnitPlayer.bindChain` L1731 | — | `fe.unit.Unit.addEffect` (9) |
| `fe.unit.UnitPlayer.manaSpell` L1711 | — | `fe.unit.Pers.manaDamage` (9), `fe.unit.UnitPlayer.dropTeleObj` (3) |
| `fe.unit.UnitPlayer.setAddictions` L3060 | — | `fe.unit.Unit.addEffect` (9) |
| `fe.unit.UnitPlayer.throwTele` L1837 | — | `fe.Obj.norma` (1), `fe.Snd.ps` (1), `fe.graph.Emitter.emit` (5), `fe.inter.GUI.setMana` (2), `fe.unit.Pers.manaDamage` (9), `fe.unit.UnitPlayer.dropTeleObj` (3) |
| `fe.unit.UnitSpriteBot.control` L96 | — | `fe.unit.Unit.findCel` (4), `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.setCel` (3), `fe.unit.UnitSpriteBot.zlo` (1), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitThunderTurret.control` L61 | — | `fe.unit.Unit.setCel` (3), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitZombie.superSila` L1103 | — | `fe.graph.Emitter.emit` (5), `fe.loc.Location.budilo` (1), `fe.unit.Unit.heal` (5), `fe.weapon.Weapon.attack` (9) |
| `fe.weapon.MagSymbol.spellCast` L63 | — | `fe.Obj.getRasst2` (1), `fe.unit.Unit.addEffect` (9) |

<a id="level-11"></a>

## Уровень 11

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.unit.Invent.usePotion` L196 | — | `fe.Res.txt` (3), `fe.graph.Emitter.cast` (4), `fe.inter.GUI.infoText` (4), `fe.unit.Effect.unsetEff` (7), `fe.unit.Invent.minusItem` (6), `fe.unit.Pers.addPerk` (9), `fe.unit.Pers.heal` (9), `fe.unit.Pers.setParameters` (8), `fe.unit.Unit.addEffect` (9), `fe.unit.Unit.remEffect` (1), `fe.unit.UnitPet.heal` (5), `fe.unit.UnitPlayer.heal` (5), `fe.unit.UnitPlayer.setAddictions` (10) |
| `fe.unit.Pers.addSkillPoint` L1170 | — | `fe.Snd.ps` (1), `fe.inter.GUI.infoText` (4), `fe.unit.Pers.autoPump` (10) |
| `fe.unit.Spell.cast` L179 | — | `fe.Snd.ps` (1), `fe.inter.GUI.bulb` (6), `fe.inter.GUI.infoText` (4), `fe.loc.Location.isLine` (2), `fe.unit.UnitPlayer.manaSpell` (10) |
| `fe.unit.UnitAIRobot.control` L145 | — | `fe.serv.Interact.setDoor` (5), `fe.unit.Unit.findCel` (4), `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.replic` (6), `fe.unit.Unit.setCel` (3), `fe.unit.UnitAIRobot.actPort` (7), `fe.unit.UnitAIRobot.attack` (10), `fe.unit.UnitAIRobot.budilo` (8), `fe.unit.UnitAIRobot.jump` (1) |
| `fe.unit.UnitPlayer.lurk` L2994 | — | `fe.loc.Location.getAbsTile` (1), `fe.unit.UnitPlayer.armorAbil` (10) |
| `fe.unit.UnitPlayer.resurect` L3458 | — | `fe.inter.GUI.allOn` (6), `fe.unit.Effect.unsetEff` (7), `fe.unit.Pers.addPerk` (9), `fe.unit.Pers.heal` (9), `fe.unit.Pers.setParameters` (8), `fe.unit.UnitPet.resurrect` (5), `fe.unit.UnitPlayer.endAllEffect` (1), `fe.unit.UnitPlayer.heal` (5), `fe.unit.UnitPlayer.setAddictions` (10), `fe.unit.UnitPlayer.sit` (2) |
| `fe.weapon.MagSymbol.step` L41 | — | `fe.graph.Emitter.emit` (5), `fe.loc.Location.remObj` (2), `fe.weapon.MagSymbol.spellCast` (10) |

<a id="level-12"></a>

## Уровень 12

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.inter.PipPageStat.itemClick` L863 | — | `fe.inter.GUI.infoText` (4), `fe.inter.PipBuck.setRPanel` (3), `fe.inter.PipBuck.snd` (2), `fe.inter.PipPage.setStatus` (3), `fe.inter.PipPageStat.selSkill` (5), `fe.inter.PipPageStat.setStatItem` (5), `fe.inter.PipPageStat.showBottext` (5), `fe.inter.PipPageStat.unselSkill` (1), `fe.unit.Invent.getMed` (1), `fe.unit.Invent.usePotion` (11) |
| `fe.unit.Pers.upLevel` L1123 | — | `fe.Snd.ps` (1), `fe.inter.GUI.infoText` (4), `fe.inter.GUI.messText` (3), `fe.unit.Pers.addSkillPoint` (11), `fe.unit.Pers.autoPump` (10), `fe.unit.Pers.xpProgress` (1), `fe.unit.Unit.newPart` (6), `fe.unit.UnitPet.setLevel` (1) |

<a id="level-13"></a>

## Уровень 13

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.unit.Pers.expa` L961 | — | `fe.graph.Emitter.cast` (4), `fe.inter.GUI.setXp` (1), `fe.unit.Pers.upLevel` (12) |

<a id="level-14"></a>

## Уровень 14

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.loc.CheckPoint.activate` L184 | — | `fe.World.saveGame` (7), `fe.inter.GUI.infoText` (4), `fe.serv.Interact.update` (5), `fe.unit.Pers.expa` (13), `fe.unit.Pers.heal` (9) |
| `fe.loc.Location.takeXP` L3280 | — | `fe.unit.Pers.expa` (13) |

<a id="level-15"></a>

## Уровень 15

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.World.ativateLoc` L1071 G1 | — | `fe.Snd.playMusic` (1), `fe.World.gc` (1), `fe.World.showError` (5), `fe.graph.Grafon.drawLoc` (6), `fe.graph.Grafon.setFonSize` (1), `fe.inter.Camera.setLoc` (6), `fe.inter.GUI.dialText` (2), `fe.inter.GUI.hpBarBoss` (1), `fe.inter.GUI.setAll` (5), `fe.loc.Location.out` (15), `fe.unit.Pers.invMassParam` (7), `fe.unit.UnitPlayer.controlOn` (1) |
| `fe.World.endgame` L1606 G1 | — | `fe.Res.guiText` (4), `fe.Res.lpName` (1), `fe.Snd.playMusic` (1), `fe.World.showScene` (15) |
| `fe.World.showScene` L1564 G1 | — | `fe.inter.GUI.allOff` (1), `fe.inter.GUI.offCelObj` (15) |
| `fe.inter.GUI.dialog` L1720 G1 | — | `fe.serv.Script.start` (15) |
| `fe.inter.GUI.informText` L1709 G1 | — | `fe.serv.Script.start` (15) |
| `fe.inter.GUI.offCelObj` L1119 G1 | — | `fe.inter.GUI.unshowSelector` (15) |
| `fe.inter.GUI.unshowSelector` L734 G1 | — | `fe.unit.UnitPlayer.changeWeapon` (15), `fe.weapon.Weapon.initReload` (7) |
| `fe.inter.PipBuck.onoff` L234 G1 | — | `fe.Res.pipText` (4), `fe.World.cur` (1), `fe.World.gc` (1), `fe.World.saveConfig` (6), `fe.inter.Appear.detach` (5), `fe.inter.Ctr.clearAll` (1), `fe.inter.GUI.offCelObj` (15), `fe.inter.GUI.setEffects` (1), `fe.inter.PipBuck.setButtons` (1), `fe.inter.PipBuck.setPage` (4), `fe.inter.PipBuck.snd` (2), `fe.inter.PipBuck.supply` (5), `fe.inter.Stand.onoff` (15), `fe.serv.Vendor.reset` (1) |
| `fe.inter.Stand.onoff` L581 G1 | — | `fe.World.cur` (1), `fe.inter.Ctr.clearAll` (1), `fe.inter.PipBuck.onoff` (15), `fe.inter.Stand.setButtons` (1), `fe.inter.Stand.showWeaponList` (7) |
| `fe.loc.Area.step` L285 G1 | — | `fe.Obj.areaTest` (1), `fe.graph.Emitter.cast` (4), `fe.inter.GUI.messText` (3), `fe.loc.Area.teleport` (7), `fe.loc.Location.allAct` (2), `fe.serv.Script.start` (15) |
| `fe.loc.Bonus.take` L91 | — | `fe.Snd.ps` (1), `fe.inter.GUI.infoText` (4), `fe.loc.Location.takeXP` (14), `fe.unit.Pers.expa` (13), `fe.unit.UnitPlayer.heal` (5) |
| `fe.loc.Box.die` L789 G1 | — | `fe.Snd.ps` (1), `fe.graph.Emitter.emit` (5), `fe.loc.Box.remVisual` (1), `fe.loc.Box.setVisState` (2), `fe.loc.Location.budilo` (1), `fe.serv.Interact.dieCont` (15), `fe.serv.Interact.off` (1), `fe.serv.Script.start` (15) |
| `fe.loc.CheckPoint.areaActivate` L269 | — | `fe.loc.CheckPoint.activate` (14) |
| `fe.loc.CheckPoint.command` L179 | — | `fe.loc.CheckPoint.activate` (14) |
| `fe.loc.Game.addQuest` L527 G1 | — | `fe.Snd.ps` (1), `fe.inter.GUI.dialog` (15), `fe.inter.GUI.infoText` (4), `fe.inter.PipBuck.onoff` (15), `fe.loc.Quest.Quest` (0) |
| `fe.loc.Game.checkQuests` L634 G1 | — | `fe.loc.Quest.check` (15) |
| `fe.loc.Game.closeQuest` L613 G1 | — | `fe.loc.Game.addQuest` (15), `fe.loc.Quest.close` (15), `fe.loc.Quest.closeSub` (15) |
| `fe.loc.Game.incQuests` L653 G1 | — | `fe.loc.Quest.check` (15), `fe.loc.Quest.inc` (1) |
| `fe.loc.Game.runScript` L722 G1 | — | `fe.serv.Script.Script` (2), `fe.serv.Script.start` (15) |
| `fe.loc.Game.showQuest` L583 G1 | — | `fe.Snd.ps` (1), `fe.inter.GUI.infoText` (4), `fe.loc.Game.addQuest` (15), `fe.loc.Quest.showSub` (1) |
| `fe.loc.Land.ativateLoc` L1234 G1 | — | `fe.World.ativateLoc` (15), `fe.inter.Camera.setZoom` (5), `fe.loc.Location.lightAll` (3), `fe.loc.Location.reactivate` (15), `fe.unit.UnitPlayer.inLoc` (5) |
| `fe.loc.Land.gotoLoc` L1303 G1 | Частично | `fe.loc.Land.ativateLoc` (15), `fe.loc.Location.collisionUnit` (1), `fe.unit.UnitPlayer.setLocPos` (7) |
| `fe.loc.Land.gotoProb` L1392 G1 | — | `fe.loc.Land.ativateLoc` (15), `fe.loc.Land.setGGToSpawnPoint` (8), `fe.unit.UnitPlayer.setLocPos` (7) |
| `fe.loc.Land.gotoXY` L1278 G1 | — | `fe.loc.Land.ativateLoc` (15), `fe.loc.Land.setGGToSpawnPoint` (8) |
| `fe.loc.Location.createUnit` L1121 G1 | — | `fe.graph.BackObj.BackObj` (2), `fe.loc.Location.addObj` (2), `fe.loc.Location.getTile` (1), `fe.loc.Location.randomCid` (1), `fe.loc.Location.randomUnit` (1), `fe.unit.Unit.create` (15), `fe.unit.Unit.emergence` (1), `fe.unit.Unit.putLoc` (15), `fe.unit.Unit.setHero` (3), `fe.unit.Unit.setLevel` (1), `fe.unit.Unit.step` (15) |
| `fe.loc.Location.enemySpawn` L2974 G1 | — | `fe.loc.Location.createUnit` (15), `fe.unit.Unit.alarma` (4) |
| `fe.loc.Location.hitTile` L2500 G1 | — | `fe.graph.Grafon.dyrka` (6), `fe.graph.Grafon.tileDie` (6), `fe.loc.Box.die` (15), `fe.loc.Location.enemySpawn` (15), `fe.loc.Tile.die` (2), `fe.loc.Tile.udar` (1) |
| `fe.loc.Location.openAllPrize` L3471 G1 | — | `fe.serv.Interact.loot` (15) |
| `fe.loc.Location.out` L2256 G1 | — | `fe.Obj.locout` (1), `fe.loc.Probation.out` (15) |
| `fe.loc.Location.reactivate` L2213 G1 | — | `fe.Pt.setNull` (1), `fe.Snd.resetShum` (1), `fe.loc.Location.resetUnits` (1), `fe.loc.Location.showSign` (1), `fe.loc.Probation.over` (15) |
| `fe.loc.Location.signal` L2909 G1 | — | `fe.serv.Script.start` (15) |
| `fe.loc.Loot.Loot` L47 G1 | — | `fe.Obj.Obj` (1), `fe.Res.getClass` (1), `fe.loc.Location.addObj` (2), `fe.loc.Loot.shine` (1), `fe.serv.Interact.Interact` (15), `fe.serv.Interact.update` (5), `fe.serv.Item.checkAuto` (5) |
| `fe.loc.Probation.check` L146 G1 | — | `fe.loc.Probation.checkAllCon` (1), `fe.loc.Probation.closeProb` (15) |
| `fe.loc.Probation.closeProb` L196 G1 | — | `fe.Snd.ps` (1), `fe.inter.GUI.infoText` (4), `fe.loc.Probation.doorsOnOff` (7), `fe.serv.Interact.command` (15), `fe.serv.Script.start` (15) |
| `fe.loc.Probation.out` L246 G1 | — | `fe.loc.Location.openAllPrize` (15), `fe.loc.Probation.resetWave` (1), `fe.serv.Script.start` (15) |
| `fe.loc.Probation.over` L228 G1 | — | `fe.inter.GUI.messText` (3), `fe.loc.Probation.activateProb` (8), `fe.loc.Probation.defaultProb` (8), `fe.serv.Script.start` (15) |
| `fe.loc.Probation.showHelp` L266 G1 | — | `fe.Res.guiText` (4), `fe.inter.GUI.informText` (15) |
| `fe.loc.Quest.check` L343 G1 | — | `fe.loc.Quest.close` (15), `fe.loc.Quest.isResult` (1) |
| `fe.loc.Quest.close` L603 G1 | — | `fe.Snd.ps` (1), `fe.inter.GUI.dialog` (15), `fe.inter.GUI.infoText` (4), `fe.inter.PipBuck.onoff` (15), `fe.loc.Game.runScript` (15), `fe.serv.Item.Item` (5), `fe.unit.Invent.minusItem` (6), `fe.unit.Invent.remWeapon` (15), `fe.unit.Invent.take` (15), `fe.unit.Pers.addSkillPoint` (11), `fe.unit.Pers.expa` (13) |
| `fe.loc.Quest.closeSub` L577 G1 | — | `fe.loc.Quest.isClosed` (15), `fe.loc.Quest.isResult` (1) |
| `fe.loc.Quest.isClosed` L532 G1 | — | `fe.loc.Quest.close` (15) |
| `fe.serv.Interact.Interact` L186 G1 | — | `fe.Obj.copy` (1), `fe.loc.Area.Area` (4), `fe.serv.Interact.load` (15), `fe.serv.Interact.setAct` (15), `fe.serv.Interact.update` (5) |
| `fe.serv.Interact.act` L889 G1 | — | `fe.Res.txt` (3), `fe.inter.GUI.bulb` (6), `fe.inter.GUI.infoText` (4), `fe.serv.Interact.actOsn` (15), `fe.serv.Interact.discharge` (15), `fe.serv.Interact.getChance` (1), `fe.serv.Interact.replic` (7), `fe.serv.Interact.setAct` (15), `fe.serv.Interact.update` (5), `fe.serv.Script.start` (15), `fe.unit.Invent.minusItem` (6) |
| `fe.serv.Interact.actOsn` L1265 G1 | — | `fe.Obj.die` (1), `fe.Res.txt` (3), `fe.graph.Emitter.emit` (5), `fe.inter.GUI.infoText` (4), `fe.loc.Probation.check` (15), `fe.serv.Interact.allAct` (15), `fe.serv.Interact.loot` (15), `fe.serv.Interact.setAct` (15), `fe.serv.Interact.update` (5), `fe.serv.Script.start` (15), `fe.unit.Invent.minusItem` (6), `fe.unit.Unit.makeNoise` (6) |
| `fe.serv.Interact.allAct` L1554 G1 | — | `fe.World.possiblyOut` (1), `fe.inter.GUI.bulb` (6), `fe.inter.GUI.infoText` (4), `fe.inter.PipBuck.onoff` (15), `fe.inter.Stand.onoff` (15), `fe.loc.Game.gotoNextLevel` (10), `fe.loc.Land.gotoProb` (15), `fe.loc.Location.allAct` (2), `fe.loc.Location.electroCheck` (1), `fe.loc.Probation.showHelp` (15), `fe.serv.Interact.command` (15), `fe.serv.Interact.setAct` (15), `fe.unit.Unit.hack` (1), `fe.unit.UnitPlayer.bindChain` (10), `fe.unit.UnitPlayer.outLoc` (15) |
| `fe.serv.Interact.command` L1697 G1 | — | `fe.loc.Probation.check` (15), `fe.serv.Interact.actOsn` (15), `fe.serv.Interact.allAct` (15), `fe.serv.Interact.explosion` (15), `fe.serv.Interact.moveTo` (1), `fe.serv.Interact.setAct` (15), `fe.serv.Interact.shine` (6), `fe.serv.Interact.signal` (6), `fe.serv.Interact.update` (5) |
| `fe.serv.Interact.dieCont` L1330 G1 | — | `fe.inter.GUI.infoText` (4), `fe.serv.Interact.loot` (15), `fe.serv.Interact.setAct` (15), `fe.serv.Interact.update` (5), `fe.serv.Script.start` (15) |
| `fe.serv.Interact.discharge` L1430 G1 | — | `fe.unit.UnitPlayer.electroDamage` (15) |
| `fe.serv.Interact.explosion` L1413 G1 | — | `fe.Obj.die` (1), `fe.serv.Interact.setAct` (15), `fe.unit.Unit.Unit` (15), `fe.weapon.Bullet.Bullet` (15), `fe.weapon.Bullet.iExpl` (15) |
| `fe.serv.Interact.load` L1355 G1 | — | `fe.serv.Interact.loot` (15), `fe.serv.Interact.setAct` (15) |
| `fe.serv.Interact.loot` L1960 G1 | — | `fe.inter.GUI.infoText` (4), `fe.loc.Location.takeXP` (14), `fe.serv.Interact.setAct` (15), `fe.serv.LootGen.lootCont` (15), `fe.serv.LootGen.lootDrop` (15), `fe.serv.LootGen.lootId` (15) |
| `fe.serv.Interact.setAct` L787 G1 | — | `fe.Obj.setVisState` (1), `fe.Res.guiText` (4), `fe.loc.Probation.check` (15), `fe.serv.Interact.setDoor` (5), `fe.serv.Interact.update` (5) |
| `fe.serv.Interact.step` L611 G1 | — | `fe.Snd.ps` (1), `fe.graph.Emitter.emit` (5), `fe.loc.Area.step` (15), `fe.loc.Location.budilo` (1), `fe.serv.Interact.act` (15), `fe.serv.Interact.command` (15), `fe.serv.Interact.move` (3) |
| `fe.serv.LootGen.lootCont` L313 G1 | — | `fe.loc.Location.createUnit` (15), `fe.serv.LootGen.newLoot` (15), `fe.serv.LootGen.replic` (7) |
| `fe.serv.LootGen.lootDrop` L784 G1 | — | `fe.serv.LootGen.newLoot` (15) |
| `fe.serv.LootGen.lootId` L300 G1 | — | `fe.serv.LootGen.newLoot` (15) |
| `fe.serv.LootGen.newLoot` L170 G1 | — | `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.loc.Game.addLimit` (1), `fe.loc.Game.getLimit` (1), `fe.loc.Loot.Loot` (15), `fe.serv.Item.Item` (5), `fe.serv.LootGen.getRandom` (1), `fe.unit.Invent.take` (15) |
| `fe.serv.Script.com` L199 G1 | — | `fe.Obj.command` (1), `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.Snd.playMusic` (1), `fe.World.endgame` (15), `fe.World.showScene` (15), `fe.World.unshowScene` (7), `fe.graph.Grafon.specEffect` (1), `fe.inter.GUI.dialText` (2), `fe.inter.GUI.hpBarOnOff` (1), `fe.inter.GUI.infoText` (4), `fe.inter.GUI.messText` (3), `fe.inter.PipBuck.onoff` (15), `fe.loc.Game.addQuest` (15), `fe.loc.Game.closeQuest` (15), `fe.loc.Game.gotoLand` (6), `fe.loc.Game.setTrigger` (1), `fe.loc.Game.showQuest` (15), `fe.loc.Game.upLandLevel` (1), `fe.loc.Land.gotoXY` (15), `fe.loc.Land.refill` (9), `fe.loc.Location.allAct` (2), `fe.loc.Location.alloff` (8), `fe.loc.Location.allon` (8), `fe.loc.Location.robocellActivate` (1), `fe.loc.Location.signal` (15), `fe.loc.Probation.activateProb` (8), `fe.loc.Probation.beginWave` (8), `fe.serv.Item.Item` (5), `fe.unit.Invent.minusItem` (6), `fe.unit.Invent.take` (15), `fe.unit.Pers.addPerk` (9), `fe.unit.Pers.expa` (13), `fe.unit.Pers.setParameters` (8), `fe.unit.Unit.addEffect` (9), `fe.unit.Unit.command` (6), `fe.unit.Unit.remEffect` (1), `fe.unit.UnitPlayer.alicornOff` (15), `fe.unit.UnitPlayer.alicornOn` (15), `fe.unit.UnitPlayer.anim` (3), `fe.unit.UnitPlayer.changeArmor` (9), `fe.unit.UnitPlayer.changeWeapon` (15), `fe.unit.UnitPlayer.controlOff` (4), `fe.unit.UnitPlayer.controlOn` (1) |
| `fe.serv.Script.start` L123 G1 | — | `fe.serv.Script.com` (15) |
| `fe.unit.Invent.addWeapon` L759 G1 | — | `fe.weapon.Weapon.create` (15) |
| `fe.unit.Invent.damageItems` L1463 G1 | — | `fe.inter.GUI.infoText` (4), `fe.unit.Invent.drop` (15), `fe.unit.Invent.minusItem` (6) |
| `fe.unit.Invent.drop` L1534 G1 | — | `fe.loc.Loot.Loot` (15), `fe.serv.Item.Item` (5), `fe.unit.Invent.minusItem` (6) |
| `fe.unit.Invent.remWeapon` L796 G1 | — | `fe.unit.UnitPlayer.changeWeapon` (15) |
| `fe.unit.Invent.take` L1048 G1 | — | `fe.Res.txt` (3), `fe.World.showError` (5), `fe.inter.GUI.floatText` (6), `fe.inter.GUI.impMess` (2), `fe.inter.GUI.infoText` (4), `fe.inter.GUI.setItems` (4), `fe.inter.GUI.setWeapon` (2), `fe.loc.Game.addLimit` (1), `fe.loc.Game.checkQuests` (15), `fe.serv.Interact.receipt` (1), `fe.unit.Invent.addArmor` (6), `fe.unit.Invent.addWeapon` (15), `fe.unit.Invent.nextItem` (5), `fe.unit.Invent.plus` (2), `fe.unit.Invent.repairWeapon` (5), `fe.unit.Invent.takeScript` (1), `fe.unit.Invent.updWeapon` (15), `fe.unit.Pers.setParameters` (8), `fe.unit.UnitPlayer.changeWeapon` (15) |
| `fe.unit.Invent.updWeapon` L820 G1 | — | `fe.unit.Invent.addWeapon` (15) |
| `fe.unit.Invent.useItem` L545 G1 | — | `fe.Res.guiText` (4), `fe.inter.GUI.dialog` (15), `fe.inter.GUI.infoText` (4), `fe.inter.GUI.setItems` (4), `fe.inter.PipBuck.onoff` (15), `fe.loc.Game.changeDif` (9), `fe.unit.Invent.minusItem` (6), `fe.unit.Invent.repWeapon` (5), `fe.unit.Invent.usePotion` (11), `fe.unit.Invent.useRollup` (15), `fe.unit.Pers.addPerk` (9), `fe.unit.Pers.addSkillPoint` (11), `fe.unit.Pers.upSkill` (9), `fe.unit.Unit.addEffect` (9), `fe.unit.UnitPlayer.callPet` (9), `fe.unit.UnitPlayer.changePaintWeapon` (5), `fe.unit.UnitPlayer.changeSpell` (5) |
| `fe.unit.Invent.useRollup` L1578 G1 | — | `fe.inter.GUI.infoText` (4), `fe.inter.PipBuck.onoff` (15), `fe.serv.Script.Script` (2), `fe.serv.Script.start` (15) |
| `fe.unit.Pers.bloodDamage` L1771 G1 | — | `fe.unit.Pers.die` (15), `fe.unit.Pers.setParameters` (8), `fe.unit.Pers.trauma` (5) |
| `fe.unit.Pers.damage` L1659 G1 | — | `fe.unit.Pers.die` (15), `fe.unit.Pers.setParameters` (8), `fe.unit.Pers.trauma` (5) |
| `fe.unit.Pers.die` L1756 G1 | — | `fe.inter.GUI.messText` (3), `fe.unit.UnitPlayer.die` (15) |
| `fe.unit.Unit.Unit` L578 G1 | — | `fe.Obj.Obj` (1), `fe.Res.txt` (3), `fe.serv.Interact.Interact` (15), `fe.unit.Unit.isrnd` (1) |
| `fe.unit.Unit.actions` L3048 G1 | — | `fe.graph.Emitter.emit` (5), `fe.unit.Unit.damage` (15), `fe.unit.Unit.makeNoise` (6), `fe.unit.Unit.otryv` (1) |
| `fe.unit.Unit.create` L678 G1 | — | `fe.unit.UnitMWall.UnitMWall` (15), `fe.unit.UnitScythe.UnitScythe` (15), `fe.unit.UnitThunderTurret.UnitThunderTurret` (15) |
| `fe.unit.Unit.damage` L3505 G1 | — | `fe.Res.guiText` (4), `fe.Res.txt` (3), `fe.graph.Emitter.cast` (4), `fe.graph.Emitter.emit` (5), `fe.inter.GUI.infoText` (4), `fe.unit.Unit.addEffect` (9), `fe.unit.Unit.alarma` (4), `fe.unit.Unit.die` (15), `fe.unit.Unit.heal` (5), `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.replic` (6), `fe.unit.Unit.visDetails` (2) |
| `fe.unit.Unit.damageWall` L3992 G1 | — | `fe.Snd.ps` (1), `fe.graph.Emitter.emit` (5), `fe.unit.Unit.damage` (15) |
| `fe.unit.Unit.destroyWall` L3303 G1 | — | `fe.loc.Location.hitTile` (15) |
| `fe.unit.Unit.die` L4302 G1 | — | `fe.Snd.combatMusic` (2), `fe.inter.GUI.hpBarBoss` (1), `fe.inter.GUI.infoText` (4), `fe.loc.Location.createHealBonus` (3), `fe.loc.Location.takeXP` (14), `fe.loc.Probation.check` (15), `fe.unit.Unit.dropLoot` (15), `fe.unit.Unit.expl` (5), `fe.unit.Unit.exterminate` (3), `fe.unit.Unit.incStat` (1), `fe.unit.Unit.initBurn` (4), `fe.unit.Unit.replic` (6), `fe.unit.Unit.runScript` (15), `fe.unit.Unit.sound` (2) |
| `fe.unit.Unit.dropLoot` L4450 G1 | — | `fe.serv.Interact.loot` (15), `fe.serv.LootGen.lootId` (15), `fe.unit.Unit.isrnd` (1) |
| `fe.unit.Unit.putLoc` L1515 G1 | — | `fe.loc.Game.getScript` (3), `fe.serv.Interact.loot` (15), `fe.serv.Script.Script` (2), `fe.unit.Unit.collisionAll` (2), `fe.unit.Unit.die` (15), `fe.unit.Unit.setCel` (3), `fe.unit.Unit.setPos` (4) |
| `fe.unit.Unit.run` L2029 G1 | Частично | `fe.unit.Unit.checkDiagon` (2), `fe.unit.Unit.checkShelf` (1), `fe.unit.Unit.collisionAll` (2), `fe.unit.Unit.collisionTile` (1), `fe.unit.Unit.damageWall` (15), `fe.unit.Unit.destroyWall` (15), `fe.unit.Unit.makeNoise` (6), `fe.unit.Unit.outLoc` (4), `fe.unit.Unit.run2` (1), `fe.unit.Unit.sit` (1), `fe.unit.Unit.sndFall` (1), `fe.unit.Unit.unsit` (3) |
| `fe.unit.Unit.runScript` L4483 G1 | — | `fe.loc.Game.incQuests` (15), `fe.loc.Probation.checkWave` (2), `fe.serv.Script.start` (15) |
| `fe.unit.Unit.step` L1761 G1 | Частично | `fe.Obj.getRasst2` (1), `fe.Obj.ggModum` (2), `fe.serv.Desintegr.step` (6), `fe.serv.Interact.step` (15), `fe.unit.Unit.actions` (15), `fe.unit.Unit.animate` (1), `fe.unit.Unit.checkWater` (10), `fe.unit.Unit.control` (1), `fe.unit.Unit.die` (15), `fe.unit.Unit.exterminate` (3), `fe.unit.Unit.forces` (2), `fe.unit.Unit.run` (15), `fe.unit.Unit.setHpbarPos` (1), `fe.unit.Unit.setVisPos` (1), `fe.unit.Unit.sndRunPlay` (2) |
| `fe.unit.UnitMWall.UnitMWall` L11 G1 | — | `fe.Res.getVis` (1), `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4) |
| `fe.unit.UnitPlayer.alicornOff` L3993 G1 | — | `fe.unit.Pers.setParameters` (8), `fe.unit.UnitPlayer.changeWeapon` (15), `fe.unit.UnitPlayer.refreshVis` (1) |
| `fe.unit.UnitPlayer.alicornOn` L3966 G1 | — | `fe.Snd.ps` (1), `fe.unit.Effect.unsetEff` (7), `fe.unit.Invent.addWeapon` (15), `fe.unit.Pers.healAll` (1), `fe.unit.Pers.setParameters` (8), `fe.unit.Unit.newPart` (6), `fe.unit.UnitPlayer.changeArmor` (9), `fe.unit.UnitPlayer.clearAddictions` (1), `fe.unit.UnitPlayer.endAllEffect` (1), `fe.unit.UnitPlayer.refreshVis` (1), `fe.unit.UnitPlayer.uncallPet` (9) |
| `fe.unit.UnitPlayer.changeWeapon` L3589 G1 | — | `fe.inter.GUI.infoText` (4), `fe.inter.Sats.clearAll` (4), `fe.unit.Invent.useItem` (15), `fe.unit.Pers.getWeapLevel` (2), `fe.unit.UnitPlayer.changeWeaponNow` (4) |
| `fe.unit.UnitPlayer.damage` L3253 G1 | — | `fe.inter.GUI.allOff` (1), `fe.inter.GUI.critHP` (2), `fe.inter.Sats.clearAll` (4), `fe.unit.Armor.damage` (10), `fe.unit.Invent.damageItems` (15), `fe.unit.Pers.bloodDamage` (15), `fe.unit.Pers.damage` (15), `fe.unit.Pers.manaDamage` (9), `fe.unit.Unit.addEffect` (9), `fe.unit.Unit.damage` (15), `fe.unit.Unit.isrnd` (1), `fe.unit.UnitPlayer.dropTeleObj` (3), `fe.unit.UnitPlayer.replic` (6), `fe.unit.UnitPlayer.spellDisact` (1) |
| `fe.unit.UnitPlayer.die` L3386 G1 | — | `fe.Snd.playMusic` (1), `fe.World.saveGame` (7), `fe.inter.GUI.messText` (3), `fe.inter.GUI.unshowSelector` (15), `fe.unit.Pers.damage` (15), `fe.unit.Unit.addEffect` (9), `fe.unit.Unit.remEffect` (1), `fe.unit.UnitPlayer.changeWeaponNow` (4), `fe.unit.UnitPlayer.controlOff` (4), `fe.unit.UnitPlayer.heal` (5) |
| `fe.unit.UnitPlayer.electroDamage` L3347 G1 | — | `fe.Snd.ps` (1), `fe.graph.Emitter.emit` (5), `fe.unit.UnitPlayer.damage` (15) |
| `fe.unit.UnitPlayer.outLoc` L540 G1 | Частично | `fe.World.possiblyOut` (1), `fe.inter.GUI.infoText` (4), `fe.inter.Sats.clearAll` (4), `fe.loc.Land.gotoLoc` (15), `fe.unit.Unit.checkStairs` (2), `fe.unit.UnitPlayer.die` (15) |
| `fe.unit.UnitScythe.UnitScythe` L31 G1 | — | `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4) |
| `fe.unit.UnitThunderTurret.UnitThunderTurret` L21 G1 | — | `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4), `fe.weapon.Weapon.Weapon` (5) |
| `fe.unit.UnitTurret.hack` L385 | — | `fe.loc.Location.takeXP` (14) |
| `fe.unit.UnitTurret.otryv` L443 | — | `fe.loc.Location.takeXP` (14), `fe.unit.Unit.newPart` (6) |
| `fe.weapon.Bullet.Bullet` L135 G1 | — | `fe.Obj.Obj` (1), `fe.loc.Location.addObj` (2), `fe.unit.Unit.Unit` (15) |
| `fe.weapon.Bullet.explBlast` L803 G1 | — | `fe.Obj.norma` (1), `fe.weapon.Bullet.explBullet` (15) |
| `fe.weapon.Bullet.explBullet` L847 G1 | — | `fe.weapon.Bullet.Bullet` (15) |
| `fe.weapon.Bullet.explDestroy` L729 G1 | — | `fe.loc.Location.getTile` (1), `fe.loc.Location.hitTile` (15) |
| `fe.weapon.Bullet.explGas` L754 G1 | — | `fe.unit.Unit.damage` (15) |
| `fe.weapon.Bullet.explRun` L712 G1 | — | `fe.weapon.Bullet.explBlast` (15), `fe.weapon.Bullet.explDestroy` (15), `fe.weapon.Bullet.explGas` (15), `fe.weapon.Bullet.explVis` (7) |
| `fe.weapon.Bullet.explosion` L672 G1 | — | `fe.loc.Location.getAbsTile` (1), `fe.weapon.Bullet.explRun` (15) |
| `fe.weapon.Bullet.iExpl` L701 G1 | — | `fe.weapon.Bullet.explosion` (15) |
| `fe.weapon.WClub.WClub` L83 G1 | — | `fe.weapon.Bullet.Bullet` (15), `fe.weapon.Weapon.Weapon` (5), `fe.weapon.Weapon.setBullet` (1) |
| `fe.weapon.Weapon.create` L345 G1 | — | `fe.weapon.WClub.WClub` (15), `fe.weapon.WMagic.WMagic` (6), `fe.weapon.WPaint.WPaint` (6), `fe.weapon.WPunch.WPunch` (6), `fe.weapon.WThrow.WThrow` (6), `fe.weapon.Weapon.Weapon` (5) |

<a id="level-16"></a>

## Уровень 16

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.MainMenu.funOpt` L680 | — | `fe.MainMenu.mainLoadOff` (1), `fe.MainMenu.mainNewOff` (1), `fe.inter.PipBuck.onoff` (15) |
| `fe.World.onDeactivate` L768 | — | `fe.World.saveGame` (7), `fe.inter.PipBuck.onoff` (15) |
| `fe.World.resizeScreen` L784 | — | `fe.graph.Grafon.setFonSize` (1), `fe.inter.Camera.setLoc` (6), `fe.inter.GUI.resizeScreen` (1), `fe.inter.PipBuck.onoff` (15), `fe.inter.PipBuck.resizeScreen` (1), `fe.inter.Stand.resizeScreen` (1) |
| `fe.World.weaponWrite` L1741 | — | `fe.unit.Unit.Unit` (15), `fe.weapon.Weapon.Weapon` (5), `fe.weapon.Weapon.write` (5) |
| `fe.inter.GUI.showHelp` L1726 | — | `fe.inter.GUI.informText` (15) |
| `fe.inter.PipBuck.allItems` L473 | — | `fe.unit.Armor.Armor` (5), `fe.unit.Unit.Unit` (15), `fe.weapon.Weapon.create` (15) |
| `fe.inter.PipBuck.pipClose` L197 | — | `fe.inter.PipBuck.onoff` (15) |
| `fe.inter.PipPageApp.funVidCancel` L21 | — | `fe.inter.PipBuck.onoff` (15) |
| `fe.inter.PipPageApp.funVidOk` L15 | — | `fe.inter.PipBuck.onoff` (15), `fe.unit.UnitPlayer.refreshVis` (1) |
| `fe.inter.PipPageInfo.transOk` L750 | — | `fe.inter.GUI.infoText` (4), `fe.inter.PipBuck.onoff` (15), `fe.inter.PipPage.checkQuest` (1), `fe.inter.PipPage.setStatus` (3), `fe.loc.Game.addQuest` (15), `fe.loc.Game.beginMission` (7) |
| `fe.inter.PipPageInv.showH` L677 | — | `fe.inter.PipBuck.onoff` (15), `fe.inter.PipBuck.snd` (2), `fe.inter.PipPage.setStatus` (3), `fe.loc.Game.gotoLand` (6), `fe.unit.Invent.drop` (15), `fe.unit.Invent.minusItem` (6) |
| `fe.inter.PipPageMed.page2Click` L241 | — | `fe.inter.PipBuck.onoff` (15), `fe.inter.PipBuck.snd` (2), `fe.inter.PipPage.setStatus` (3) |
| `fe.inter.PipPageVend.page2Click` L472 | — | `fe.inter.PipBuck.onoff` (15), `fe.inter.PipBuck.snd` (2), `fe.inter.PipPage.setStatus` (3) |
| `fe.inter.PipPageVend.trade` L927 | — | `fe.inter.PipPage.setStatus` (3), `fe.unit.Invent.calcMass` (8), `fe.unit.Invent.calcWeaponMass` (8), `fe.unit.Invent.take` (15) |
| `fe.inter.PipPageWork.itemClick` L399 | — | `fe.Res.txt` (3), `fe.inter.GUI.impMess` (2), `fe.inter.GUI.infoText` (4), `fe.inter.PipBuck.onoff` (15), `fe.inter.PipBuck.setRPanel` (3), `fe.inter.PipBuck.snd` (2), `fe.inter.PipPage.infoItem` (7), `fe.inter.PipPage.setStatus` (3), `fe.inter.PipPageWork.checkScheme` (5), `fe.inter.PipPageWork.minusCraftComp` (7), `fe.inter.PipPageWork.setStatItem` (1), `fe.inter.PipPageWork.showBottext` (5), `fe.loc.Game.checkQuests` (15), `fe.unit.Armor.needComp` (1), `fe.unit.Armor.repair` (2), `fe.unit.Armor.upgrade` (5), `fe.unit.Invent.calcMass` (8), `fe.unit.Invent.calcWeaponMass` (8), `fe.unit.Invent.checkKol` (1), `fe.unit.Invent.minusItem` (6), `fe.unit.Invent.plusItem` (1), `fe.unit.Invent.repWeapon` (5), `fe.unit.Invent.takeScript` (1), `fe.unit.Invent.updWeapon` (15), `fe.unit.Pers.setParameters` (8), `fe.unit.UnitPet.repair` (6) |
| `fe.inter.Sats.onoff` L66 | — | `fe.graph.Grafon.drawSats` (1), `fe.graph.Grafon.onSats` (1), `fe.inter.Ctr.clearAll` (1), `fe.inter.GUI.infoText` (4), `fe.inter.GUI.offCelObj` (15), `fe.inter.GUI.setOd` (1), `fe.inter.GUI.setSats` (1), `fe.inter.GUI.setTopText` (4), `fe.inter.Sats.clearAll` (4), `fe.inter.Sats.getUnits` (5), `fe.inter.Sats.offUnits` (1), `fe.inter.Sats.trass` (5), `fe.unit.Pers.getWeapLevel` (2), `fe.weapon.Weapon.status` (1) |
| `fe.inter.Stand.standClose` L111 | — | `fe.inter.Stand.onoff` (15) |
| `fe.loc.Area.damTiles` L402 | — | `fe.loc.Location.getTile` (1), `fe.loc.Location.hitTile` (15) |
| `fe.loc.Bonus.step` L65 | — | `fe.Obj.areaTest` (1), `fe.loc.Bonus.take` (15), `fe.loc.Location.remObj` (2) |
| `fe.loc.Box.command` L446 | — | `fe.Obj.command` (1), `fe.loc.Box.die` (15), `fe.serv.Interact.command` (15) |
| `fe.loc.Box.damage` L776 | — | `fe.loc.Box.die` (15) |
| `fe.loc.Box.funGenerator` L1298 | — | `fe.inter.GUI.infoText` (4), `fe.loc.Game.runScript` (15) |
| `fe.loc.Box.initFun` L1277 | — | `fe.serv.Interact.Interact` (15), `fe.serv.Interact.update` (5) |
| `fe.loc.CheckPoint.CheckPoint` L28 | — | `fe.Obj.Obj` (1), `fe.Res.getClass` (1), `fe.Res.txt` (3), `fe.loc.Area.Area` (4), `fe.loc.Area.setSize` (1), `fe.loc.Location.getAbsTile` (1), `fe.serv.Interact.Interact` (15), `fe.serv.Interact.update` (5) |
| `fe.loc.CheckPoint.step` L293 | — | `fe.loc.Area.step` (15), `fe.loc.CheckPoint.deactivate` (6), `fe.serv.Interact.step` (15) |
| `fe.loc.Game.init` L165 | — | `fe.loc.Game.addNote` (1), `fe.loc.Game.addQuest` (15), `fe.serv.NPC.NPC` (8), `fe.serv.Vendor.Vendor` (7) |
| `fe.loc.Land.gotoCheckPoint` L1441 | — | `fe.loc.CheckPoint.activate` (14), `fe.loc.Land.ativateLoc` (15), `fe.loc.Land.setGGToSpawnPoint` (8), `fe.loc.Location.reactivate` (15), `fe.unit.UnitPlayer.setLocPos` (7), `fe.unit.UnitPlayer.setNull` (4) |
| `fe.loc.Location.createSur` L1299 | — | `fe.loc.Loot.Loot` (15), `fe.serv.Item.Item` (5) |
| `fe.loc.Location.dieTile` L2571 | — | `fe.graph.Grafon.tileDie` (6), `fe.loc.Box.die` (15), `fe.loc.Tile.die` (2) |
| `fe.loc.Location.getAll` L3448 | — | `fe.serv.Interact.loot` (15), `fe.unit.Pers.expa` (13), `fe.unit.Unit.damage` (15) |
| `fe.loc.Location.putRandomLoot` L1111 | — | `fe.serv.LootGen.lootCont` (15) |
| `fe.loc.Location.waveSpawn` L2997 | — | `fe.graph.Emitter.emit` (5), `fe.loc.Location.createUnit` (15), `fe.unit.Unit.alarma` (4) |
| `fe.loc.Loot.take` L281 | — | `fe.loc.Location.remObj` (2), `fe.serv.Item.checkAuto` (5), `fe.unit.Invent.take` (15) |
| `fe.loc.Probation.prepare` L133 | — | `fe.serv.Interact.setAct` (15), `fe.serv.Interact.update` (5) |
| `fe.loc.Quest.chGive` L444 | — | `fe.Res.txt` (3), `fe.inter.GUI.infoText` (4), `fe.loc.Quest.check` (15), `fe.loc.Quest.close` (15), `fe.unit.Invent.minusItem` (6) |
| `fe.loc.Quest.chReport` L499 | — | `fe.loc.Quest.check` (15), `fe.loc.Quest.close` (15) |
| `fe.loc.Quest.deposit` L308 | — | `fe.serv.Item.Item` (5), `fe.unit.Invent.take` (15) |
| `fe.loc.Trap.attKorp` L180 | — | `fe.unit.Unit.damage` (15) |
| `fe.serv.Interact.alarm` L1440 | — | `fe.loc.Location.robocellActivate` (1), `fe.loc.Location.signal` (15), `fe.serv.Interact.setAct` (15) |
| `fe.serv.Interact.alarm2` L1452 | — | `fe.Obj.setVisState` (1), `fe.loc.Location.signal` (15), `fe.serv.Interact.update` (5) |
| `fe.serv.Interact.genRobot` L1472 | — | `fe.Obj.setVisState` (1), `fe.loc.Location.createUnit` (15), `fe.serv.Interact.update` (5) |
| `fe.serv.Interact.useRuna` L1511 | — | `fe.inter.GUI.bulb` (6), `fe.inter.GUI.infoText` (4), `fe.serv.Interact.actOsn` (15), `fe.serv.Interact.command` (15), `fe.serv.Interact.setAct` (15), `fe.serv.Interact.update` (5), `fe.unit.Invent.minusItem` (6) |
| `fe.serv.NPC.check` L262 | — | `fe.Snd.playMusic` (1), `fe.inter.GUI.dialog` (15), `fe.loc.Game.setTrigger` (1), `fe.serv.Item.Item` (5), `fe.serv.NPC.setStatus` (6), `fe.serv.NPC.trig` (1), `fe.serv.Script.Script` (2), `fe.serv.Script.start` (15), `fe.unit.Invent.take` (15), `fe.unit.Pers.getSkLevel` (1) |
| `fe.serv.NPC.patient` L563 | — | `fe.Obj.command` (1), `fe.inter.GUI.dialog` (15), `fe.loc.Game.closeQuest` (15), `fe.loc.Game.showQuest` (15), `fe.serv.NPC.refresh` (2), `fe.serv.NPC.trig` (1), `fe.unit.Invent.minusItem` (6), `fe.unit.Pers.getSkLevel` (1) |
| `fe.serv.NPC.pip` L250 | — | `fe.Obj.command` (1), `fe.inter.PipBuck.onoff` (15) |
| `fe.serv.NPC.repair` L492 | — | `fe.inter.GUI.dialog` (15), `fe.inter.GUI.infoText` (4), `fe.loc.Game.addQuest` (15), `fe.loc.Game.closeQuest` (15), `fe.serv.NPC.setStatus` (6), `fe.unit.Invent.minusItem` (6), `fe.unit.Pers.getSkLevel` (1) |
| `fe.serv.Script.step` L146 | — | `fe.inter.GUI.dialText` (2), `fe.serv.Script.com` (15), `fe.unit.UnitPlayer.controlOn` (1) |
| `fe.unit.Effect.secEffect` L405 | — | `fe.graph.Emitter.emit` (5), `fe.unit.Effect.checkT` (3), `fe.unit.Unit.damage` (15), `fe.unit.Unit.heal` (5), `fe.unit.Unit.isMeet` (1) |
| `fe.unit.Effect.stepEffect` L474 | — | `fe.graph.Emitter.emit` (5), `fe.unit.Unit.damage` (15), `fe.unit.Unit.newPart` (6) |
| `fe.unit.Invent.addAllItem` L1653 | — | `fe.serv.Item.Item` (5), `fe.unit.Invent.take` (15) |
| `fe.unit.Invent.addAllWeapon` L1623 | — | `fe.unit.Invent.addWeapon` (15) |
| `fe.unit.Invent.addLoad` L1736 | — | `fe.unit.Invent.addArmor` (6), `fe.unit.Invent.addWeapon` (15), `fe.unit.Invent.favItem` (5), `fe.weapon.Weapon.setAmmo` (3) |
| `fe.unit.Invent.addMin` L1599 | — | `fe.unit.Invent.addArmor` (6), `fe.unit.Invent.addWeapon` (15), `fe.unit.Invent.favItem` (5) |
| `fe.unit.Invent.addSpell` L1017 | — | `fe.unit.Invent.addWeapon` (15), `fe.unit.Spell.Spell` (4) |
| `fe.unit.Invent.respectWeapon` L829 | — | `fe.unit.Invent.calcWeaponMass` (8), `fe.unit.UnitPlayer.changeSpell` (5), `fe.unit.UnitPlayer.changeWeapon` (15) |
| `fe.unit.Invent.useFav` L730 | — | `fe.unit.Invent.useItem` (15), `fe.unit.UnitPlayer.changeArmor` (9), `fe.unit.UnitPlayer.changeWeapon` (15) |
| `fe.unit.Mine.Mine` L40 | — | `fe.Res.getVis` (1), `fe.Res.txt` (3), `fe.serv.Interact.update` (5), `fe.unit.Mine.setVis` (1), `fe.unit.Unit.Unit` (15) |
| `fe.unit.Mine.die` L285 | — | `fe.unit.Unit.die` (15) |
| `fe.unit.Mine.putLoc` L213 | — | `fe.unit.Unit.putLoc` (15) |
| `fe.unit.Mine.remine` L261 | — | `fe.Snd.ps` (1), `fe.loc.Location.remObj` (2), `fe.serv.LootGen.lootId` (15) |
| `fe.unit.Spell.cast_invulner` L468 | — | `fe.unit.Pers.bloodDamage` (15), `fe.unit.Unit.addEffect` (9) |
| `fe.unit.Spell.cast_mwall` L299 | — | `fe.loc.Location.createUnit` (15) |
| `fe.unit.Unit.explosion` L3328 | — | `fe.weapon.Bullet.Bullet` (15), `fe.weapon.Bullet.explosion` (15) |
| `fe.unit.Unit.getXmlWeapon` L1450 | — | `fe.unit.Unit.isrnd` (1), `fe.weapon.Weapon.create` (15) |
| `fe.unit.Unit.udarBox` L4209 | — | `fe.unit.Unit.damage` (15) |
| `fe.unit.Unit.udarUnit` L4125 | — | `fe.Snd.ps` (1), `fe.graph.Emitter.cast` (4), `fe.graph.Emitter.emit` (5), `fe.unit.Unit.damage` (15), `fe.unit.Unit.isrnd` (1) |
| `fe.unit.UnitAIRobot.damage` L116 | — | `fe.unit.Unit.damage` (15), `fe.unit.UnitAIRobot.budilo` (8) |
| `fe.unit.UnitAlicorn.damage` L415 | — | `fe.unit.Spell.cast` (11), `fe.unit.Unit.damage` (15), `fe.unit.UnitAlicorn.actPort` (7) |
| `fe.unit.UnitAlicorn.die` L452 | — | `fe.loc.Location.allAct` (2), `fe.unit.Unit.die` (15), `fe.unit.UnitAlicorn.budilo` (5), `fe.unit.UnitAlicorn.dropTeleObj` (1), `fe.unit.UnitAlicorn.superSilaVse` (1) |
| `fe.unit.UnitAlicorn.putLoc` L252 | — | `fe.unit.Unit.putLoc` (15), `fe.unit.Unit.unsit` (3) |
| `fe.unit.UnitAnt.UnitAnt` L30 | — | `fe.unit.Unit.Unit` (15), `fe.unit.Unit.initBlit` (3), `fe.unit.UnitAnt.getXmlParam` (5), `fe.weapon.Weapon.Weapon` (5) |
| `fe.unit.UnitBat.UnitBat` L18 | — | `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4) |
| `fe.unit.UnitBloat.emit` L154 | — | `fe.loc.Location.createUnit` (15) |
| `fe.unit.UnitBloatEmitter.UnitBloatEmitter` L12 | — | `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4) |
| `fe.unit.UnitBloatEmitter.emit` L63 | — | `fe.loc.Location.createUnit` (15), `fe.loc.Location.randomCid` (1) |
| `fe.unit.UnitBossAlicorn.dropLoot` L166 | — | `fe.Snd.ps` (1), `fe.unit.Unit.dropLoot` (15), `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitBossAlicorn.emit` L294 | — | `fe.loc.Location.createUnit` (15) |
| `fe.unit.UnitBossAlicorn.putLoc` L196 | — | `fe.unit.Unit.putLoc` (15), `fe.unit.Unit.setCel` (3) |
| `fe.unit.UnitBossDron.UnitBossDron` L39 | — | `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4), `fe.weapon.Weapon.create` (15) |
| `fe.unit.UnitBossDron.dropLoot` L69 | — | `fe.Snd.ps` (1), `fe.unit.Unit.dropLoot` (15), `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitBossDron.emit` L163 | — | `fe.loc.Location.createUnit` (15) |
| `fe.unit.UnitBossEncl.die` L96 | — | `fe.unit.Unit.die` (15) |
| `fe.unit.UnitBossEncl.dropLoot` L172 | — | `fe.serv.LootGen.lootId` (15), `fe.unit.Unit.dropLoot` (15) |
| `fe.unit.UnitBossEncl.emit` L191 | — | `fe.loc.Location.createUnit` (15) |
| `fe.unit.UnitBossEncl.putLoc` L102 | — | `fe.unit.Coord.Coord` (2), `fe.unit.Unit.putLoc` (15) |
| `fe.unit.UnitBossNecr.damage` L220 | — | `fe.unit.Unit.damage` (15) |
| `fe.unit.UnitBossNecr.die` L569 | — | `fe.unit.Unit.die` (15), `fe.unit.Unit.visDetails` (2), `fe.unit.UnitBossNecr.resetProtect` (2), `fe.unit.UnitBossNecr.setVis` (1) |
| `fe.unit.UnitBossNecr.dropLoot` L747 | — | `fe.Snd.ps` (1), `fe.unit.Unit.dropLoot` (15), `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitBossRaider.damage` L229 | — | `fe.loc.Location.enemySpawn` (15), `fe.unit.Unit.damage` (15) |
| `fe.unit.UnitBossRaider.dropLoot` L199 | — | `fe.serv.LootGen.lootId` (15), `fe.unit.Unit.dropLoot` (15), `fe.unit.Unit.setCel` (3), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitBossRaider.emit` L245 | — | `fe.loc.Location.createUnit` (15) |
| `fe.unit.UnitBossUltra.UnitBossUltra` L71 | — | `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4), `fe.weapon.Weapon.create` (15) |
| `fe.unit.UnitBossUltra.dropLoot` L105 | — | `fe.Snd.ps` (1), `fe.unit.Unit.dropLoot` (15), `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitBossUltra.emit` L246 | — | `fe.loc.Location.createUnit` (15) |
| `fe.unit.UnitBossUltra.putLoc` L156 | — | `fe.unit.Unit.putLoc` (15), `fe.unit.Unit.setCel` (3) |
| `fe.unit.UnitCaptive.UnitCaptive` L16 | — | `fe.Res.txt` (3), `fe.serv.Interact.update` (5), `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4) |
| `fe.unit.UnitCaptive.command` L103 | — | `fe.serv.Interact.command` (15) |
| `fe.unit.UnitCaptive.free` L108 | — | `fe.Res.txt` (3), `fe.loc.Game.incQuests` (15), `fe.loc.Location.takeXP` (14), `fe.unit.Unit.replic` (6), `fe.unit.Unit.sound` (2) |
| `fe.unit.UnitDamager.disarm` L296 | — | `fe.loc.Location.remObj` (2), `fe.serv.LootGen.lootCont` (15), `fe.serv.LootGen.lootId` (15) |
| `fe.unit.UnitDamager.iExpl` L334 | — | `fe.weapon.Bullet.Bullet` (15), `fe.weapon.Bullet.iExpl` (15) |
| `fe.unit.UnitDamager.putLoc` L236 | — | `fe.unit.Unit.putLoc` (15) |
| `fe.unit.UnitDamager.setWeapon` L105 | — | `fe.weapon.Weapon.create` (15) |
| `fe.unit.UnitDestr.UnitDestr` L13 | — | `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4), `fe.unit.Unit.isrnd` (1) |
| `fe.unit.UnitEqd.dropLoot` L27 | — | `fe.unit.Unit.dropLoot` (15) |
| `fe.unit.UnitFish.UnitFish` L16 | — | `fe.Res.getVis` (1), `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4) |
| `fe.unit.UnitHellhound.putLoc` L59 | — | `fe.unit.Unit.putLoc` (15), `fe.unit.Unit.unsit` (3) |
| `fe.unit.UnitMonstrik.UnitMonstrik` L22 | — | `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4), `fe.unit.Unit.initBlit` (3), `fe.weapon.WPunch.WPunch` (6) |
| `fe.unit.UnitMsp.UnitMsp` L15 | — | `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4) |
| `fe.unit.UnitMsp.control` L166 | — | `fe.unit.Unit.budilo` (7), `fe.unit.Unit.die` (15), `fe.unit.Unit.findCel` (4), `fe.unit.Unit.isrnd` (1), `fe.unit.UnitMsp.jump` (1) |
| `fe.unit.UnitMsp.putLoc` L43 | — | `fe.loc.Location.getAbsTile` (1), `fe.unit.Unit.putLoc` (15) |
| `fe.unit.UnitNecros.UnitNecros` L12 | — | `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4), `fe.unit.Unit.initBlit` (3) |
| `fe.unit.UnitPet.step` L129 | — | `fe.unit.Unit.step` (15) |
| `fe.unit.UnitPhoenix.UnitPhoenix` L13 | — | `fe.serv.Interact.update` (5), `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4), `fe.unit.Unit.initBlit` (3) |
| `fe.unit.UnitPhoenix.die` L40 | — | `fe.unit.Unit.exterminate` (3), `fe.unit.Unit.runScript` (15), `fe.unit.UnitPhoenix.expl` (7) |
| `fe.unit.UnitPlayer.actAction` L1923 | — | `fe.inter.GUI.infoText` (4), `fe.loc.Location.isLine` (2), `fe.serv.Interact.beginAct` (2), `fe.serv.Interact.sound` (2), `fe.unit.Pers.getLockMaster` (1), `fe.unit.Pers.getLockPickTime` (2), `fe.unit.Pers.getLockTip` (1), `fe.unit.Pers.getSkillLevel` (2), `fe.unit.UnitPlayer.electroDamage` (15) |
| `fe.unit.UnitPlayer.actPort` L1626 | — | `fe.inter.GUI.bulb` (6), `fe.inter.GUI.infoText` (4), `fe.unit.Unit.addEffect` (9), `fe.unit.Unit.newPart` (6), `fe.unit.Unit.sound` (2), `fe.unit.Unit.teleport` (6), `fe.unit.UnitPlayer.checkPort` (2), `fe.unit.UnitPlayer.electroDamage` (15), `fe.unit.UnitPlayer.manaSpell` (10) |
| `fe.unit.UnitPlayer.actTele` L1738 | — | `fe.inter.GUI.infoText` (4), `fe.loc.Location.isLine` (2), `fe.unit.UnitPlayer.dropTeleObj` (3), `fe.unit.UnitPlayer.electroDamage` (15) |
| `fe.unit.UnitPlayer.ratOn` L4002 | — | `fe.unit.Unit.newPart` (6), `fe.unit.UnitPlayer.changeWeapon` (15), `fe.unit.UnitPlayer.dropTeleObj` (3), `fe.unit.UnitPlayer.uncallPet` (9), `fe.unit.UnitPlayer.unlurk` (1) |
| `fe.unit.UnitPon.UnitPon` L16 | — | `fe.unit.Unit.Unit` (15) |
| `fe.unit.UnitPonPon.UnitPonPon` L18 | — | `fe.Res.txt` (3), `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4) |
| `fe.unit.UnitProtect.dropLoot` L32 | — | `fe.unit.Unit.dropLoot` (15) |
| `fe.unit.UnitRaider.actions` L550 | — | `fe.unit.Unit.actions` (15) |
| `fe.unit.UnitRaider.damage` L1461 | — | `fe.unit.Unit.budilo` (7), `fe.unit.Unit.damage` (15) |
| `fe.unit.UnitRaider.dropLoot` L503 | — | `fe.serv.LootGen.lootId` (15), `fe.unit.Unit.dropLoot` (15), `fe.unit.Unit.setCel` (3), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitRaider.emit` L541 | — | `fe.loc.Location.createUnit` (15) |
| `fe.unit.UnitRoller.UnitRoller` L19 | — | `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4) |
| `fe.unit.UnitScythe.putLoc` L57 | — | `fe.unit.Unit.putLoc` (15), `fe.unit.UnitScythe.getNapr` (1) |
| `fe.unit.UnitScythe.run` L95 | — | `fe.unit.Unit.die` (15) |
| `fe.unit.UnitSentinel.dropLoot` L35 | — | `fe.unit.Unit.dropLoot` (15), `fe.unit.Unit.newPart` (6) |
| `fe.unit.UnitSlime.putLoc` L80 | — | `fe.loc.Location.getAbsTile` (1), `fe.unit.Unit.putLoc` (15) |
| `fe.unit.UnitSpectre.UnitSpectre` L16 | — | `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4) |
| `fe.unit.UnitSpriteBot.UnitSpriteBot` L17 | — | `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4), `fe.weapon.Weapon.Weapon` (5) |
| `fe.unit.UnitThunderHead.UnitThunderHead` L109 | — | `fe.graph.Grafon.getSpriteList` (2), `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4) |
| `fe.unit.UnitThunderHead.createTurret` L204 | — | `fe.loc.Location.createUnit` (15) |
| `fe.unit.UnitThunderHead.emit` L460 | — | `fe.loc.Location.createUnit` (15) |
| `fe.unit.UnitThunderHead.setUgolPos` L241 | — | `fe.unit.Unit.run` (15) |
| `fe.unit.UnitTrain.UnitTrain` L10 | — | `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4), `fe.unit.Unit.isrnd` (1) |
| `fe.unit.UnitTransmitter.UnitTransmitter` L22 | — | `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4) |
| `fe.unit.UnitTransmitter.control` L89 | — | `fe.Snd.pshum` (1), `fe.graph.Emitter.emit` (5), `fe.unit.UnitPlayer.damage` (15) |
| `fe.unit.UnitTransmitter.putLoc` L38 | — | `fe.loc.Location.getAbsTile` (1), `fe.unit.Unit.putLoc` (15) |
| `fe.unit.UnitTrap.UnitTrap` L13 | — | `fe.Res.getVis` (1), `fe.serv.Interact.Interact` (15), `fe.serv.Interact.update` (5), `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4), `fe.unit.UnitTrap.setVis` (1) |
| `fe.unit.UnitTrigger.UnitTrigger` L44 | — | `fe.Res.getVis` (1), `fe.serv.Interact.Interact` (15), `fe.unit.Unit.Unit` (15), `fe.unit.UnitTrigger.getXmlParam` (5), `fe.unit.UnitTrigger.setStatus` (6), `fe.unit.UnitTrigger.setVis` (1) |
| `fe.unit.UnitTrigger.activate` L358 | — | `fe.inter.GUI.infoText` (4), `fe.loc.Location.allAct` (2), `fe.loc.Location.enemySpawn` (15), `fe.unit.Unit.budilo` (7), `fe.unit.Unit.command` (6), `fe.unit.Unit.sound` (2), `fe.unit.UnitTrigger.setStatus` (6), `fe.unit.UnitTrigger.setVis` (1) |
| `fe.unit.UnitTrigger.setDamager` L168 | — | `fe.loc.Location.createUnit` (15), `fe.loc.Location.getAbsTile` (1), `fe.unit.Unit.isrnd` (1) |
| `fe.unit.UnitTurret.UnitTurret` L43 | — | `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4), `fe.unit.UnitTurret.hack` (15), `fe.weapon.Weapon.Weapon` (5) |
| `fe.unit.UnitTurret.command` L465 | — | `fe.unit.Unit.teleport` (6), `fe.unit.UnitTurret.alarma` (6), `fe.unit.UnitTurret.hack` (15), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitTurret.damage` L493 | — | `fe.unit.Unit.damage` (15) |
| `fe.unit.UnitTurret.putLoc` L179 | — | `fe.serv.Interact.Interact` (15), `fe.unit.Unit.putLoc` (15) |
| `fe.unit.UnitVortex.UnitVortex` L16 | — | `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4) |
| `fe.unit.UnitVortex.destroyWall` L63 | — | `fe.loc.Location.hitTile` (15) |
| `fe.unit.UnitZombie.actions` L367 | — | `fe.unit.Unit.actions` (15) |
| `fe.unit.UnitZombie.destroyWall` L486 | — | `fe.unit.Unit.destroyWall` (15), `fe.unit.Unit.isrnd` (1), `fe.unit.UnitZombie.quake` (6) |
| `fe.unit.UnitZombie.die` L351 | — | `fe.unit.Unit.die` (15), `fe.unit.UnitZombie.superSilaVse` (1) |
| `fe.unit.VirtualUnit.VirtualUnit` L14 | — | `fe.unit.Unit.Unit` (15) |
| `fe.weapon.Bullet.popadalo` L324 | — | `fe.graph.Emitter.emit` (5), `fe.weapon.Bullet.explosion` (15) |
| `fe.weapon.MagSymbol.MagSymbol` L21 | — | `fe.Obj.Obj` (1), `fe.loc.Location.addObj` (2), `fe.unit.Unit.Unit` (15) |
| `fe.weapon.PhisBullet.PhisBullet` L31 | — | `fe.weapon.Bullet.Bullet` (15) |
| `fe.weapon.PhisBullet.popadalo` L189 | — | `fe.weapon.Bullet.explosion` (15) |
| `fe.weapon.PhisBullet.sensor` L148 | — | `fe.weapon.Bullet.explosion` (15) |
| `fe.weapon.SmartBullet.SmartBullet` L20 | — | `fe.weapon.Bullet.Bullet` (15) |
| `fe.weapon.WKick.WKick` L13 | — | `fe.weapon.Bullet.Bullet` (15), `fe.weapon.Weapon.Weapon` (5), `fe.weapon.Weapon.setBullet` (1) |

<a id="level-17"></a>

## Уровень 17

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.MainMenu.resizeDisplay` L348 | — | `fe.MainMenu.setMenuSize` (2), `fe.World.resizeScreen` (16) |
| `fe.inter.GUI.step` L1947 | — | `fe.inter.Camera.setKoord` (1), `fe.inter.GUI.remStr` (1), `fe.inter.GUI.setCelObj` (5), `fe.inter.GUI.setEffects` (1), `fe.inter.GUI.setHolder` (1), `fe.inter.GUI.setItems` (4), `fe.inter.GUI.setMana` (2), `fe.inter.GUI.setVisibility` (2), `fe.inter.GUI.showPortCel` (3), `fe.inter.GUI.showSelector` (5), `fe.inter.GUI.unshowSelector` (15), `fe.serv.Script.step` (16), `fe.unit.UnitPlayer.throwForceRelat` (1) |
| `fe.inter.PipBuck.toNormalMode` L160 | — | `fe.Res.pipText` (4), `fe.inter.PipBuck.allItems` (16) |
| `fe.inter.PipPageInv.itemRightClick` L619 | — | `fe.inter.GUI.infoText` (4), `fe.inter.PipBuck.setRPanel` (3), `fe.inter.PipBuck.snd` (2), `fe.inter.PipPageInv.buttonOk` (5), `fe.inter.PipPageInv.setStatItem` (5), `fe.inter.PipPageInv.showBottext` (6), `fe.unit.Invent.respectWeapon` (16) |
| `fe.inter.PipPageVend.itemClick` L777 | — | `fe.inter.GUI.setWeapon` (2), `fe.inter.PipBuck.setRPanel` (3), `fe.inter.PipBuck.snd` (2), `fe.inter.PipPage.setStatus` (3), `fe.inter.PipPageVend.selBuy` (5), `fe.inter.PipPageVend.setStatItem` (5), `fe.inter.PipPageVend.showBottext` (5), `fe.inter.PipPageVend.unselBuy` (1), `fe.loc.Game.addQuest` (15), `fe.loc.Quest.chGive` (16), `fe.loc.Quest.chReport` (16), `fe.unit.Armor.repair` (2), `fe.unit.UnitPet.repair` (6), `fe.weapon.Weapon.repair` (1) |
| `fe.inter.PipPageVend.setSigns` L439 | — | `fe.inter.PipPage.checkQuest` (1), `fe.inter.PipPage.setSigns` (1), `fe.loc.Quest.chGive` (16), `fe.loc.Quest.chReport` (16) |
| `fe.inter.PipPageVend.setSubPages` L62 | — | `fe.Res.messText` (2), `fe.Res.pipText` (4), `fe.Res.txt` (3), `fe.inter.PipPage.checkCat` (1), `fe.inter.PipPage.checkQuest` (1), `fe.inter.PipPage.setCats` (2), `fe.inter.PipPage.setIco` (2), `fe.inter.PipPage.setTopText` (4), `fe.inter.PipPageVend.showBottext` (5), `fe.loc.Quest.chGive` (16), `fe.loc.Quest.chReport` (16), `fe.serv.Item.getMultPrice` (1), `fe.serv.Item.getPrice` (1), `fe.unit.Pers.setRoboowl` (1) |
| `fe.inter.PipPageVend.transOk` L906 | — | `fe.inter.PipBuck.setRPanel` (3), `fe.inter.PipBuck.snd` (2), `fe.inter.PipPageVend.sell` (6), `fe.inter.PipPageVend.sellAll` (6), `fe.inter.PipPageVend.trade` (16) |
| `fe.inter.Sats.unsetCel` L267 | — | `fe.inter.GUI.setOd` (1), `fe.inter.Sats.onoff` (16), `fe.inter.SatsCel.remove` (3) |
| `fe.inter.Stand.itemClick` L502 | — | `fe.inter.Stand.showMass` (6), `fe.inter.Stand.showWeapon` (1), `fe.unit.Invent.respectWeapon` (16) |
| `fe.loc.Area.command` L257 | — | `fe.loc.Area.damTiles` (16), `fe.loc.Area.setLift` (2) |
| `fe.loc.Box.attDrop` L914 | — | `fe.unit.Unit.udarBox` (16) |
| `fe.loc.Box.bindUnit` L1227 | — | `fe.Obj.copy` (1), `fe.unit.VirtualUnit.VirtualUnit` (16) |
| `fe.loc.Box.udarBullet` L745 | — | `fe.loc.Box.damage` (16), `fe.unit.UnitPlayer.otbrosTele` (1) |
| `fe.loc.Land.enterLand` L1143 | — | `fe.loc.CheckPoint.activate` (14), `fe.loc.Land.ativateLoc` (15), `fe.loc.Land.gotoCheckPoint` (16), `fe.loc.Land.setGGToSpawnPoint` (8) |
| `fe.loc.Location.createPhoenix` L1258 | — | `fe.loc.Location.addObj` (2), `fe.loc.Location.collisionUnit` (1), `fe.unit.Unit.putLoc` (15), `fe.unit.UnitPhoenix.UnitPhoenix` (16) |
| `fe.loc.Location.createTransmitter` L1277 | — | `fe.loc.Location.addObj` (2), `fe.loc.Location.collisionUnit` (1), `fe.unit.Unit.putLoc` (15), `fe.unit.Unit.setLevel` (1), `fe.unit.UnitTransmitter.UnitTransmitter` (16) |
| `fe.loc.Location.gwalls` L3054 | — | `fe.loc.Location.dieTile` (16) |
| `fe.loc.Loot.run` L402 | — | `fe.Snd.ps` (1), `fe.loc.Location.getAbsTile` (1), `fe.loc.Loot.checkShelf` (1), `fe.loc.Loot.take` (16) |
| `fe.loc.Probation.createWave` L326 | — | `fe.loc.Location.waveSpawn` (16) |
| `fe.loc.Trap.step` L147 | — | `fe.loc.Trap.attKorp` (16) |
| `fe.serv.NPC.activate` L205 | — | `fe.Obj.command` (1), `fe.inter.GUI.dialog` (15), `fe.inter.PipBuck.onoff` (15), `fe.serv.NPC.check` (16), `fe.serv.NPC.patient` (16), `fe.serv.NPC.pip` (16), `fe.serv.NPC.repair` (16) |
| `fe.unit.Effect.step` L490 | — | `fe.unit.Effect.secEffect` (16), `fe.unit.Effect.stepEffect` (16), `fe.unit.Effect.unsetEff` (7) |
| `fe.unit.Invent.Invent` L63 | — | `fe.serv.Item.Item` (5), `fe.unit.Invent.addBegin` (7), `fe.unit.Invent.addLoad` (16), `fe.unit.Invent.addMin` (16) |
| `fe.unit.Invent.addAll` L1728 | — | `fe.unit.Invent.addAllAmmo` (1), `fe.unit.Invent.addAllArmor` (7), `fe.unit.Invent.addAllItem` (16), `fe.unit.Invent.addAllWeapon` (16) |
| `fe.unit.Invent.addAllSpells` L1039 | — | `fe.unit.Invent.addSpell` (16) |
| `fe.unit.Mine.control` L290 | — | `fe.Snd.ps` (1), `fe.unit.Mine.activate` (2), `fe.unit.Mine.die` (16), `fe.unit.Mine.setVis` (1), `fe.unit.Unit.isMeet` (1), `fe.unit.Unit.isrnd` (1), `fe.unit.UnitPlayer.bindChain` (10), `fe.unit.UnitPlayer.lookInvis` (3) |
| `fe.unit.Mine.dropLoot` L256 | — | `fe.unit.Unit.explosion` (16) |
| `fe.unit.Unit.attKorp` L3267 | — | `fe.unit.Unit.udarUnit` (16) |
| `fe.unit.Unit.udarBullet` L4067 | — | `fe.graph.Emitter.cast` (4), `fe.unit.Unit.damage` (15), `fe.unit.Unit.otbros` (1), `fe.unit.Unit.udarUnit` (16), `fe.weapon.Bullet.accuracy` (1) |
| `fe.unit.UnitAIRobot.UnitAIRobot` L30 | — | `fe.unit.UnitPon.UnitPon` (16) |
| `fe.unit.UnitAIRobot.getWeapon` L70 | — | `fe.unit.Unit.getXmlWeapon` (16), `fe.weapon.Weapon.create` (15) |
| `fe.unit.UnitAlicorn.UnitAlicorn` L121 | — | `fe.unit.Spell.Spell` (4), `fe.unit.Unit.initBlit` (3), `fe.unit.Unit.sit` (1), `fe.unit.UnitAlicorn.getXmlParam` (5), `fe.unit.UnitPon.UnitPon` (16), `fe.weapon.Weapon.create` (15) |
| `fe.unit.UnitBloat.UnitBloat` L31 | — | `fe.Res.getClass` (1), `fe.Res.txt` (3), `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlWeapon` (16), `fe.unit.Unit.isrnd` (1), `fe.unit.UnitBloat.getXmlParam` (5) |
| `fe.unit.UnitBloat.dropLoot` L165 | — | `fe.loc.Location.createUnit` (15), `fe.unit.Unit.dropLoot` (15), `fe.unit.UnitBloat.emit` (16) |
| `fe.unit.UnitBloatEmitter.dropLoot` L101 | — | `fe.unit.Unit.dropLoot` (15), `fe.unit.UnitBloatEmitter.emit` (16) |
| `fe.unit.UnitBossAlicorn.UnitBossAlicorn` L109 | — | `fe.unit.Unit.getXmlParam` (4), `fe.unit.Unit.initBlit` (3), `fe.unit.UnitPon.UnitPon` (16), `fe.weapon.Weapon.create` (15) |
| `fe.unit.UnitBossAlicorn.die` L706 | — | `fe.graph.Emitter.cast` (4), `fe.unit.Unit.die` (15), `fe.unit.Unit.visDetails` (2), `fe.unit.UnitBossAlicorn.dropTeleObj` (1), `fe.unit.UnitBossAlicorn.emit` (16) |
| `fe.unit.UnitBossEncl.UnitBossEncl` L39 | — | `fe.unit.Unit.getXmlParam` (4), `fe.unit.Unit.initBlit` (3), `fe.unit.UnitPon.UnitPon` (16), `fe.weapon.Weapon.create` (15), `fe.weapon.Weapon.updVariant` (5) |
| `fe.unit.UnitBossNecr.UnitBossNecr` L62 | — | `fe.unit.Unit.getXmlParam` (4), `fe.unit.UnitPon.UnitPon` (16), `fe.weapon.Weapon.create` (15) |
| `fe.unit.UnitBossNecr.castCurse` L688 | — | `fe.weapon.MagSymbol.MagSymbol` (16) |
| `fe.unit.UnitBossNecr.spawn` L631 | — | `fe.loc.Location.resetUnits` (1), `fe.loc.Location.waveSpawn` (16) |
| `fe.unit.UnitBossRaider.UnitBossRaider` L46 | — | `fe.unit.Unit.getXmlParam` (4), `fe.unit.UnitPon.UnitPon` (16), `fe.weapon.Weapon.create` (15), `fe.weapon.Weapon.updVariant` (5) |
| `fe.unit.UnitDamager.UnitDamager` L42 | — | `fe.Res.getVis` (1), `fe.serv.Interact.Interact` (15), `fe.unit.Unit.Unit` (15), `fe.unit.UnitDamager.getXmlParam` (5), `fe.unit.UnitDamager.setStatus` (6), `fe.unit.UnitDamager.setVis` (1), `fe.unit.UnitDamager.setWeapon` (16) |
| `fe.unit.UnitDamager.activate` L354 | — | `fe.unit.UnitDamager.disarm` (16), `fe.unit.UnitDamager.iExpl` (16), `fe.unit.UnitDamager.setVis` (1) |
| `fe.unit.UnitDamager.control` L386 | — | `fe.unit.UnitDamager.disarm` (16), `fe.unit.UnitDamager.setVis` (1), `fe.unit.UnitPlayer.lookInvis` (3), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitDamager.dropLoot` L321 | — | `fe.serv.LootGen.lootId` (15), `fe.unit.Unit.dropLoot` (15), `fe.unit.UnitDamager.iExpl` (16) |
| `fe.unit.UnitDron.UnitDron` L34 | — | `fe.Res.getClass` (1), `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4), `fe.unit.Unit.getXmlWeapon` (16), `fe.weapon.Weapon.create` (15) |
| `fe.unit.UnitHellhound.UnitHellhound` L22 | — | `fe.unit.Unit.initBlit` (3), `fe.unit.Unit.sit` (1), `fe.unit.UnitHellhound.getXmlParam` (5), `fe.unit.UnitPon.UnitPon` (16) |
| `fe.unit.UnitMerc.dropLoot` L111 | — | `fe.unit.Unit.budilo` (7), `fe.unit.UnitRaider.dropLoot` (16) |
| `fe.unit.UnitMsp.dropLoot` L149 | — | `fe.unit.Unit.explosion` (16) |
| `fe.unit.UnitNPC.UnitNPC` L61 | — | `fe.Res.getClass` (1), `fe.Res.istxt` (1), `fe.Res.txt` (3), `fe.serv.NPC.NPC` (8), `fe.serv.NPC.init` (3), `fe.unit.Unit.getXmlParam` (4), `fe.unit.Unit.setCel` (3), `fe.unit.UnitNPC.hide` (1), `fe.unit.UnitNPC.setInter` (6), `fe.unit.UnitPon.UnitPon` (16), `fe.weapon.Weapon.create` (15) |
| `fe.unit.UnitNPC.addVisual` L213 | — | `fe.serv.NPC.check` (16), `fe.serv.NPC.refresh` (2), `fe.unit.Unit.addVisual` (3) |
| `fe.unit.UnitNPC.analiz` L383 | — | `fe.serv.NPC.check` (16), `fe.unit.Unit.replic` (6), `fe.unit.Unit.setVisPos` (1), `fe.unit.UnitNPC.hide` (1) |
| `fe.unit.UnitPet.UnitPet` L52 | — | `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4), `fe.unit.Unit.getXmlWeapon` (16), `fe.unit.Unit.initBlit` (3) |
| `fe.unit.UnitPhoenix.command` L82 | — | `fe.unit.Unit.setPos` (4), `fe.unit.UnitPhoenix.die` (16), `fe.unit.UnitPlayer.callPet` (9) |
| `fe.unit.UnitPhoenix.control` L145 | — | `fe.loc.Game.addQuest` (15), `fe.unit.UnitPhoenix.die` (16) |
| `fe.unit.UnitPhoenix.damage` L34 | — | `fe.unit.UnitPhoenix.die` (16) |
| `fe.unit.UnitPhoenix.setNull` L95 | — | `fe.unit.UnitPhoenix.die` (16) |
| `fe.unit.UnitPhoenix.tame` L103 | — | `fe.inter.GUI.messText` (3), `fe.loc.Game.addQuest` (15), `fe.loc.Game.incQuests` (15), `fe.loc.Game.runScript` (15), `fe.unit.Invent.minusItem` (6), `fe.unit.UnitPhoenix.die` (16) |
| `fe.unit.UnitPlayer.UnitPlayer` L329 | Частично | `fe.unit.Unit.getXmlParam` (4), `fe.unit.UnitPon.UnitPon` (16), `visualPlayer.visualPlayer` (0) |
| `fe.unit.UnitPlayer.crackAction` L2004 | — | `fe.serv.Interact.needRuna` (2), `fe.serv.Interact.useRuna` (16) |
| `fe.unit.UnitPlayer.udarBox` L3376 | — | `fe.unit.Unit.udarBox` (16), `fe.unit.UnitPlayer.electroDamage` (15) |
| `fe.unit.UnitPlayer.udarUnit` L3216 | — | `fe.unit.Unit.udarUnit` (16) |
| `fe.unit.UnitRaider.UnitRaider` L119 | — | `fe.unit.Unit.getXmlWeapon` (16), `fe.unit.Unit.initBlit` (3), `fe.unit.UnitPon.UnitPon` (16), `fe.unit.UnitPon.weaponLevit` (1), `fe.unit.UnitRaider.getXmlParam` (5), `fe.weapon.Weapon.create` (15) |
| `fe.unit.UnitRoller.dropLoot` L79 | — | `fe.unit.Unit.dropLoot` (15), `fe.unit.Unit.explosion` (16) |
| `fe.unit.UnitSlime.UnitSlime` L21 | — | `fe.unit.Unit.Unit` (15), `fe.unit.Unit.getXmlParam` (4), `fe.unit.Unit.getXmlWeapon` (16), `fe.unit.UnitSlime.setVis` (1) |
| `fe.unit.UnitSlime.activate` L152 | — | `fe.unit.Unit.die` (15), `fe.unit.Unit.explosion` (16), `fe.unit.UnitSlime.setVis` (1) |
| `fe.unit.UnitThunderHead.control` L288 | — | `fe.unit.Unit.setCel` (3), `fe.unit.UnitThunderHead.emit` (16), `fe.unit.UnitThunderHead.setUgolPos` (16), `fe.unit.UnitThunderHead.vsos` (6) |
| `fe.unit.UnitThunderHead.putLoc` L157 | — | `fe.unit.Unit.putLoc` (15), `fe.unit.UnitThunderHead.createTurret` (16), `fe.unit.UnitThunderHead.setUgolPos` (16) |
| `fe.unit.UnitTrigger.control` L415 | — | `fe.unit.Unit.isMeet` (1), `fe.unit.UnitPlayer.lookInvis` (3), `fe.unit.UnitTrigger.activate` (16), `fe.unit.UnitTrigger.areaTest` (1), `fe.unit.UnitTrigger.rearm` (7), `fe.unit.UnitTrigger.setVis` (1) |
| `fe.unit.UnitTrigger.die` L291 | — | `fe.unit.Unit.die` (15), `fe.unit.UnitTrigger.activate` (16) |
| `fe.unit.UnitTrigger.putLoc` L139 | — | `fe.unit.Unit.putLoc` (15), `fe.unit.UnitTrigger.setArea` (1), `fe.unit.UnitTrigger.setDamager` (16) |
| `fe.unit.UnitZebra.damage` L114 | — | `fe.unit.UnitRaider.damage` (16) |
| `fe.unit.UnitZombie.UnitZombie` L81 | — | `fe.unit.Unit.initBlit` (3), `fe.unit.Unit.isrnd` (1), `fe.unit.UnitPon.UnitPon` (16), `fe.unit.UnitZombie.getXmlParam` (5), `fe.unit.UnitZombie.setSuper` (6) |
| `fe.unit.UnitZombie.dropLoot` L1232 | — | `fe.unit.Unit.dropLoot` (15), `fe.unit.Unit.explosion` (16) |
| `fe.unit.UnitZombie.resurrect` L495 | — | `fe.loc.Location.dieTile` (16), `fe.unit.Unit.collisionTile` (1) |
| `fe.weapon.PhisBullet.run` L211 | — | `fe.Snd.ps` (1), `fe.loc.Location.getAbsTile` (1), `fe.weapon.PhisBullet.popadalo` (16) |
| `fe.weapon.WThrow.shoot` L127 | — | `fe.Snd.ps` (1), `fe.loc.Location.addObj` (2), `fe.loc.Location.newGrenade` (1), `fe.unit.Mine.Mine` (16), `fe.unit.Mine.putLoc` (16), `fe.unit.Mine.setVis` (1), `fe.unit.Unit.collisionAll` (2), `fe.unit.Unit.setPos` (4), `fe.weapon.PhisBullet.PhisBullet` (16), `fe.weapon.WThrow.getRot` (1), `fe.weapon.WThrow.getVel` (1), `fe.weapon.Weapon.setBullet` (1) |
| `fe.weapon.Weapon.shoot` L1421 | — | `fe.Snd.ps` (1), `fe.graph.Emitter.cast` (4), `fe.inter.GUI.infoText` (4), `fe.loc.Location.getAbsTile` (1), `fe.unit.Unit.makeNoise` (6), `fe.weapon.Bullet.Bullet` (15), `fe.weapon.SmartBullet.SmartBullet` (16), `fe.weapon.Weapon.getBulXY` (1), `fe.weapon.Weapon.resultDamage` (1), `fe.weapon.Weapon.resultPrec` (1), `fe.weapon.Weapon.setBullet` (1) |

<a id="level-18"></a>

## Уровень 18

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.World.newGame` L823 | — | `fe.World.showError` (5), `fe.World.time___metr` (1), `fe.inter.GUI.GUI` (5), `fe.inter.GUI.resizeScreen` (1), `fe.inter.PipBuck.resizeScreen` (1), `fe.inter.PipBuck.toNormalMode` (17), `fe.inter.Sats.Sats` (0), `fe.loc.Game.Game` (1), `fe.loc.Game.init` (16) |
| `fe.inter.Consol.analis` L156 | — | `fe.World.redrawLoc` (7), `fe.World.saveConfig` (6), `fe.inter.Consol.off` (1), `fe.inter.GUI.infoText` (4), `fe.inter.GUI.setAll` (5), `fe.loc.Game.checkQuests` (15), `fe.loc.Game.refillVendors` (8), `fe.loc.Land.getAll` (1), `fe.loc.Land.gotoCheckPoint` (16), `fe.loc.Land.gotoXY` (15), `fe.loc.Location.getAll` (16), `fe.unit.Invent.addAll` (17), `fe.unit.Invent.addAllAmmo` (1), `fe.unit.Invent.addAllArmor` (7), `fe.unit.Invent.addAllItem` (16), `fe.unit.Invent.addAllWeapon` (16), `fe.unit.Invent.addArmor` (6), `fe.unit.Invent.addMin` (16), `fe.unit.Invent.addWeapon` (15), `fe.unit.Invent.remWeapon` (15), `fe.unit.Invent.updWeapon` (15), `fe.unit.Pers.addPerk` (9), `fe.unit.Pers.addSkillPoint` (11), `fe.unit.Pers.expa` (13), `fe.unit.Pers.setForcLevel` (2), `fe.unit.Pers.setGlobalDif` (1), `fe.unit.Pers.setParameters` (8), `fe.unit.Pers.setSkill` (9), `fe.unit.Unit.addEffect` (9), `fe.unit.UnitPlayer.alicornOff` (15), `fe.unit.UnitPlayer.alicornOn` (15), `fe.unit.UnitPlayer.anim` (3), `fe.unit.UnitPlayer.controlOn` (1), `fe.unit.UnitPlayer.damage` (15), `fe.unit.UnitPlayer.heal` (5), `fe.weapon.Weapon.repair` (1) |
| `fe.inter.PipPageInv.itemClick` L532 | — | `fe.World.possiblyOut` (1), `fe.inter.GUI.infoText` (4), `fe.inter.GUI.setHp` (1), `fe.inter.PipBuck.onoff` (15), `fe.inter.PipBuck.setRPanel` (3), `fe.inter.PipBuck.snd` (2), `fe.inter.PipPage.setStatus` (3), `fe.inter.PipPageInv.buttonOk` (5), `fe.inter.PipPageInv.itemRightClick` (17), `fe.inter.PipPageInv.showBottext` (6), `fe.unit.Invent.useItem` (15), `fe.unit.UnitPlayer.changeArmor` (9), `fe.unit.UnitPlayer.changeWeapon` (15), `fe.weapon.Weapon.initReload` (7) |
| `fe.inter.Sats.step` L181 | — | `fe.inter.Sats.onoff` (16), `fe.inter.Sats.setCel` (5), `fe.inter.Sats.unsetCel` (17) |
| `fe.loc.Box.Box` L118 | Частично | `fe.Obj.Obj` (1), `fe.Res.txt` (3), `fe.graph.Grafon.getObj` (1), `fe.loc.Box.bindUnit` (17), `fe.loc.Box.die` (15), `fe.loc.Box.initDoor` (2), `fe.loc.Box.initFun` (16), `fe.loc.Game.getScript` (3), `fe.serv.Interact.Interact` (15), `fe.serv.Script.Script` (2) |
| `fe.loc.Box.step` L534 | Частично | `fe.Obj.getRasst2` (1), `fe.Obj.ggModum` (2), `fe.loc.Box.attDrop` (17), `fe.loc.Box.attMoln` (1), `fe.loc.Box.checkWater` (6), `fe.loc.Box.collisionAll` (2), `fe.loc.Box.forces` (1), `fe.loc.Box.run` (6), `fe.loc.Box.runVis` (1), `fe.serv.Interact.step` (15) |
| `fe.loc.Location.stepInvis` L3301 | — | `fe.Pt.err` (3), `fe.Pt.step` (1), `fe.World.showError` (5), `fe.loc.Location.gwalls` (17), `fe.loc.Location.rebuild` (4), `fe.loc.Location.recalcWater` (3) |
| `fe.loc.Loot.step` L332 | — | `fe.loc.Loot.checkWater` (6), `fe.loc.Loot.run` (17), `fe.loc.Loot.take` (16), `fe.serv.Interact.step` (15), `fe.serv.Item.checkAuto` (5) |
| `fe.loc.Probation.step` L382 | — | `fe.inter.GUI.messText` (3), `fe.loc.Probation.createWave` (17) |
| `fe.unit.UnitAlicorn.control` L493 | — | `fe.Obj.norma` (1), `fe.graph.Emitter.emit` (5), `fe.loc.Location.allAct` (2), `fe.loc.Location.enemySpawn` (15), `fe.loc.Location.getAbsTile` (1), `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.collisionAll` (2), `fe.unit.Unit.findCel` (4), `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.setCel` (3), `fe.unit.Unit.sit` (1), `fe.unit.Unit.unsit` (3), `fe.unit.UnitAlicorn.budilo` (5), `fe.unit.UnitAlicorn.castNomater` (1), `fe.unit.UnitAlicorn.castShit` (4), `fe.unit.UnitAlicorn.dropTeleObj` (1), `fe.unit.UnitAlicorn.findBox` (3), `fe.unit.UnitAlicorn.jump` (1), `fe.unit.UnitAlicorn.superSila` (10), `fe.unit.UnitAlicorn.superSilaVse` (1), `fe.unit.UnitAlicorn.telepat` (4), `fe.unit.UnitAlicorn.throwTele` (2), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitAnt.attack` L718 | — | `fe.unit.Unit.attKorp` (17), `fe.unit.UnitAnt.jump` (1) |
| `fe.unit.UnitBat.control` L116 | — | `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.findCel` (4), `fe.unit.Unit.isrnd` (1) |
| `fe.unit.UnitBloat.control` L201 | — | `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.findCel` (4), `fe.unit.Unit.isMeet` (1), `fe.unit.Unit.isrnd` (1), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitBloatEmitter.control` L112 | — | `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.findCel` (4), `fe.unit.UnitBloatEmitter.emit` (16) |
| `fe.unit.UnitBossAlicorn.attack` L571 | — | `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.isrnd` (1), `fe.unit.UnitBossAlicorn.emit` (16), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitBossAlicorn.udarBullet` L339 | — | `fe.unit.Unit.udarBullet` (17) |
| `fe.unit.UnitBossDron.attack` L281 | — | `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.isrnd` (1), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitBossEncl.attack` L303 | — | `fe.unit.Unit.attKorp` (17), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitBossNecr.control` L282 | — | `fe.unit.Unit.findCel` (4), `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.newPart` (6), `fe.unit.Unit.setCel` (3), `fe.unit.UnitBossNecr.castCurse` (17), `fe.unit.UnitBossNecr.castProtect` (7), `fe.unit.UnitBossNecr.jump` (1), `fe.unit.UnitBossNecr.resetProtect` (2), `fe.unit.UnitBossNecr.spawn` (17), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitBossRaider.attack` L513 | — | `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.isrnd` (1), `fe.unit.UnitBossRaider.emit` (16), `fe.unit.UnitBossRaider.quake` (6), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitBossUltra.attack` L460 | — | `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.isrnd` (1), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitDamager.command` L374 | — | `fe.unit.UnitDamager.activate` (17) |
| `fe.unit.UnitDron.control` L183 | — | `fe.Obj.norma` (1), `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.findCel` (4), `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.setCel` (3), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitDron.udarBullet` L321 | — | `fe.Obj.norma` (1), `fe.graph.Emitter.cast` (4), `fe.unit.Unit.udarBullet` (17) |
| `fe.unit.UnitEncl.UnitEncl` L15 | — | `fe.unit.UnitRaider.UnitRaider` (17), `fe.weapon.Weapon.create` (15) |
| `fe.unit.UnitEncl.attack` L77 | — | `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.isrnd` (1), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitEqd.UnitEqd` L10 | — | `fe.unit.Unit.getXmlParam` (4), `fe.unit.Unit.initBlit` (3), `fe.unit.UnitAIRobot.UnitAIRobot` (17), `fe.unit.UnitAIRobot.getWeapon` (17) |
| `fe.unit.UnitFish.control` L135 | — | `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.findCel` (4), `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.setCel` (3), `fe.unit.UnitFish.jump` (1) |
| `fe.unit.UnitGutsy.UnitGutsy` L14 | — | `fe.unit.Unit.getXmlParam` (4), `fe.unit.Unit.initBlit` (3), `fe.unit.UnitAIRobot.UnitAIRobot` (17), `fe.unit.UnitAIRobot.getWeapon` (17), `fe.weapon.Weapon.create` (15) |
| `fe.unit.UnitGutsy.attack` L121 | — | `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.isrnd` (1), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitHellhound.control` L100 | — | `fe.loc.Location.getAbsTile` (1), `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.budilo` (7), `fe.unit.Unit.findCel` (4), `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.setCel` (3), `fe.unit.Unit.sit` (1), `fe.unit.Unit.unsit` (3), `fe.unit.UnitHellhound.checkJump` (2), `fe.unit.UnitHellhound.checkStairs` (2), `fe.unit.UnitHellhound.jump` (1) |
| `fe.unit.UnitMerc.UnitMerc` L19 | — | `fe.Res.getVis` (1), `fe.unit.UnitRaider.UnitRaider` (17), `fe.weapon.Weapon.create` (15) |
| `fe.unit.UnitMerc.attack` L118 | — | `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.isrnd` (1), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitMonstrik.attack` L521 | — | `fe.unit.Unit.attKorp` (17), `fe.unit.UnitMonstrik.jump` (1) |
| `fe.unit.UnitNPC.control` L462 | — | `fe.Obj.norma` (1), `fe.serv.NPC.landing` (1), `fe.unit.Unit.newPart` (6), `fe.unit.Unit.replic` (6), `fe.unit.Unit.setCel` (3), `fe.unit.UnitNPC.analiz` (17), `fe.unit.UnitNPC.findCel` (4), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitNPC.npcFun` L297 | — | `fe.serv.NPC.activate` (17) |
| `fe.unit.UnitNecros.control` L71 | — | `fe.Obj.norma` (1), `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.findCel` (4), `fe.unit.Unit.isrnd` (1) |
| `fe.unit.UnitPet.control` L575 | — | `fe.Obj.norma` (1), `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.collisionAll` (2), `fe.unit.Unit.damage` (15), `fe.unit.Unit.setCel` (3), `fe.unit.UnitPet.findCel` (4), `fe.unit.UnitPet.getFlyPoint` (2), `fe.unit.UnitPet.visCelUnit` (3), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitPlayer.attach` L401 | — | `fe.unit.Invent.addAllSpells` (17), `fe.unit.Invent.nextItem` (5), `fe.unit.Pers.setParameters` (8), `fe.unit.UnitPet.UnitPet` (17), `fe.unit.UnitPet.call` (6), `fe.unit.UnitPet.setLevel` (1), `fe.unit.UnitPlayer.alicornOn` (15), `fe.unit.UnitPlayer.anim` (3), `fe.unit.UnitPlayer.changeArmor` (9), `fe.unit.UnitPlayer.changeSpell` (5), `fe.unit.UnitPlayer.changeWeapon` (15), `fe.unit.UnitPlayer.controlOff` (4), `fe.unit.UnitPlayer.setAddictions` (10), `fe.unit.UnitPon.weaponLevit` (1), `fe.weapon.WKick.WKick` (16), `fe.weapon.WPaint.WPaint` (6), `fe.weapon.Weapon.setNull` (2), `fe.weapon.Weapon.setPers` (3) |
| `fe.unit.UnitPlayer.control` L2078 | Частично | `fe.graph.Emitter.emit` (5), `fe.inter.Ctr.clearAll` (1), `fe.inter.GUI.setWeapon` (2), `fe.inter.GUI.showSelector` (5), `fe.inter.GUI.unshowSelector` (15), `fe.inter.Sats.clearAll` (4), `fe.unit.Invent.damageItems` (15), `fe.unit.Invent.nextItem` (5), `fe.unit.Invent.useFav` (16), `fe.unit.Invent.useItem` (15), `fe.unit.Invent.usePotion` (11), `fe.unit.Spell.cast` (11), `fe.unit.Unit.checkStairs` (2), `fe.unit.Unit.remEffect` (1), `fe.unit.Unit.unsit` (3), `fe.unit.UnitPet.atk` (4), `fe.unit.UnitPet.goto` (2), `fe.unit.UnitPlayer.actAction` (16), `fe.unit.UnitPlayer.actPort` (16), `fe.unit.UnitPlayer.actTele` (16), `fe.unit.UnitPlayer.alicornPort` (7), `fe.unit.UnitPlayer.armorAbil` (10), `fe.unit.UnitPlayer.chit` (7), `fe.unit.UnitPlayer.crackAction` (17), `fe.unit.UnitPlayer.lurk` (11), `fe.unit.UnitPlayer.sit` (2), `fe.unit.UnitPlayer.spellDisact` (1), `fe.unit.UnitPlayer.testFunction` (1), `fe.unit.UnitPlayer.throwTele` (10), `fe.unit.UnitPlayer.unlurk` (1), `fe.weapon.Weapon.attack` (9), `fe.weapon.Weapon.detonator` (1), `fe.weapon.Weapon.initReload` (7), `fe.weapon.Weapon.unloadWeapon` (5) |
| `fe.unit.UnitProtect.UnitProtect` L12 | — | `fe.unit.Unit.getXmlParam` (4), `fe.unit.Unit.initBlit` (3), `fe.unit.UnitAIRobot.UnitAIRobot` (17), `fe.unit.UnitAIRobot.getWeapon` (17) |
| `fe.unit.UnitRaider.attack` L1490 | — | `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.isrnd` (1), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitRanger.UnitRanger` L16 | — | `fe.unit.UnitRaider.UnitRaider` (17), `fe.weapon.Weapon.create` (15) |
| `fe.unit.UnitRanger.attack` L41 | — | `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.isrnd` (1), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitRobobrain.UnitRobobrain` L8 | — | `fe.unit.Unit.getXmlParam` (4), `fe.unit.UnitAIRobot.UnitAIRobot` (17), `fe.unit.UnitAIRobot.getWeapon` (17) |
| `fe.unit.UnitRoller.attack` L301 | — | `fe.unit.Unit.attKorp` (17), `fe.unit.UnitRoller.jump` (1) |
| `fe.unit.UnitScythe.control` L117 | — | `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.die` (15) |
| `fe.unit.UnitSentinel.UnitSentinel` L15 | — | `fe.unit.Unit.getXmlParam` (4), `fe.unit.UnitAIRobot.UnitAIRobot` (17), `fe.unit.UnitAIRobot.getWeapon` (17), `fe.weapon.Weapon.create` (15) |
| `fe.unit.UnitSentinel.attack` L119 | — | `fe.unit.Unit.attKorp` (17), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitSlaver.UnitSlaver` L6 | — | `fe.unit.UnitRaider.UnitRaider` (17) |
| `fe.unit.UnitSlime.control` L168 | — | `fe.loc.Location.getAbsTile` (1), `fe.unit.Unit.addEffect` (9), `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.isMeet` (1), `fe.unit.UnitPlayer.lookInvis` (3), `fe.unit.UnitSlime.activate` (17), `fe.unit.UnitSlime.setCel` (2), `fe.unit.UnitSlime.setVis` (1), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitSpectre.control` L80 | — | `fe.Obj.norma` (1), `fe.unit.Unit.addEffect` (9), `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.findCel` (4) |
| `fe.unit.UnitTrap.control` L107 | — | `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.damage` (15), `fe.unit.Unit.isMeet` (1), `fe.unit.UnitPlayer.lookInvis` (3), `fe.unit.UnitTrap.klac` (6), `fe.unit.UnitTrap.setVis` (1) |
| `fe.unit.UnitTurret.control` L562 | — | `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.budilo` (7), `fe.unit.Unit.die` (15), `fe.unit.Unit.findLevit` (3), `fe.unit.Unit.setCel` (3), `fe.unit.UnitTurret.findCel` (5), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitVortex.control` L101 | — | `fe.Obj.norma` (1), `fe.Snd.ps` (1), `fe.graph.Emitter.cast` (4), `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.findCel` (4), `fe.unit.Unit.isrnd` (1) |
| `fe.unit.UnitZebra.UnitZebra` L17 | — | `fe.unit.UnitRaider.UnitRaider` (17) |
| `fe.unit.UnitZombie.control` L533 | — | `fe.loc.Location.getAbsTile` (1), `fe.unit.Unit.attKorp` (17), `fe.unit.Unit.budilo` (7), `fe.unit.Unit.findCel` (4), `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.setCel` (3), `fe.unit.Unit.sound` (2), `fe.unit.UnitZombie.checkJump` (2), `fe.unit.UnitZombie.findSuper` (2), `fe.unit.UnitZombie.jump` (1), `fe.unit.UnitZombie.resurrect` (17), `fe.unit.UnitZombie.superSila` (10), `fe.unit.UnitZombie.superSila2` (7), `fe.unit.UnitZombie.superSilaVse` (1), `fe.unit.UnitZombie.vykop` (3), `fe.weapon.Weapon.attack` (9) |
| `fe.weapon.Bullet.run` L411 | — | `fe.graph.Emitter.emit` (5), `fe.loc.Box.udarBullet` (17), `fe.loc.Location.getAbsTile` (1), `fe.loc.Location.hitTile` (15), `fe.unit.Unit.crash` (7), `fe.unit.Unit.dopTest` (1), `fe.unit.Unit.udarBullet` (17), `fe.weapon.Bullet.popadalo` (16), `fe.weapon.Bullet.sound` (2), `fe.weapon.Bullet.udar` (1), `fe.weapon.Weapon.crash` (1), `fe.weapon.Weapon.isLine` (3) |
| `fe.weapon.PhisBullet.step` L46 | — | `fe.loc.Location.remGrenade` (1), `fe.loc.Location.remObj` (2), `fe.weapon.Bullet.explRun` (15), `fe.weapon.Bullet.explosion` (15), `fe.weapon.PhisBullet.checkWater` (6), `fe.weapon.PhisBullet.run` (17), `fe.weapon.PhisBullet.sensor` (16) |
| `fe.weapon.WMagic.shoot` L110 | — | `fe.unit.Pers.manaDamage` (9), `fe.weapon.Weapon.shoot` (17) |
| `fe.weapon.WPunch.actions` L18 | — | `fe.Snd.ps` (1), `fe.unit.Unit.setPunchWeaponPos` (1), `fe.weapon.Weapon.shoot` (17) |
| `fe.weapon.Weapon.actions` L1051 | — | `fe.Snd.ps` (1), `fe.inter.GUI.setWeapon` (2), `fe.weapon.Weapon.reloadWeapon` (4), `fe.weapon.Weapon.shoot` (17) |

<a id="level-19"></a>

## Уровень 19

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.World.newGame1` L890 | — | `fe.Res.guiText` (4), `fe.World.showError` (5), `fe.World.time___metr` (1), `fe.World.waitLoadClick` (1), `fe.inter.Appear.load` (4), `fe.inter.Stand.Stand` (8), `fe.unit.Invent.Invent` (17), `fe.unit.Pers.Pers` (3), `fe.unit.UnitPlayer.UnitPlayer` (17), `fe.unit.UnitPlayer.attach` (18) |
| `fe.inter.Consol.onButEnter` L139 | — | `fe.inter.Consol.analis` (18) |
| `fe.inter.Consol.onKeyboardDownEvent` L104 | — | `fe.World.consolOnOff` (1), `fe.inter.Consol.analis` (18) |
| `fe.loc.Location.createObj` L1980 | Частично | `fe.loc.Area.Area` (4), `fe.loc.Bonus.Bonus` (2), `fe.loc.Box.Box` (18), `fe.loc.CheckPoint.CheckPoint` (16), `fe.loc.Location.addObj` (2), `fe.loc.Location.createPhoenix` (17), `fe.loc.Location.createSur` (16), `fe.loc.Location.createTransmitter` (17), `fe.loc.Trap.Trap` (5) |
| `fe.loc.Location.preStep` L2203 | Частично | `fe.loc.Location.stepInvis` (18) |
| `fe.loc.Location.step` L3347 | Частично | `fe.Pt.err` (3), `fe.Pt.step` (1), `fe.World.possiblyOut` (1), `fe.World.quake` (1), `fe.World.showError` (5), `fe.loc.Location.enemySpawn` (15), `fe.loc.Location.getDist` (2), `fe.loc.Location.gwalls` (17), `fe.loc.Location.lighting` (2), `fe.loc.Location.lighting2` (1), `fe.loc.Location.rebuild` (4), `fe.loc.Location.recalcWater` (3), `fe.loc.Location.showSign` (1), `fe.loc.Probation.step` (18), `fe.unit.Unit.step` (15) |
| `fe.unit.UnitAnt.control` L212 | — | `fe.loc.Location.getAbsTile` (1), `fe.unit.Unit.findCel` (4), `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.setCel` (3), `fe.unit.UnitAnt.attack` (18), `fe.unit.UnitAnt.checkStairs` (2), `fe.unit.UnitAnt.jump` (1), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitBossAlicorn.control` L349 | — | `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.setCel` (3), `fe.unit.UnitBossAlicorn.attack` (18), `fe.unit.UnitBossAlicorn.dropTeleObj` (1), `fe.unit.UnitBossAlicorn.findBox` (3), `fe.unit.UnitBossAlicorn.teleport` (6), `fe.unit.UnitBossAlicorn.throwTele` (2) |
| `fe.unit.UnitBossDron.control` L180 | — | `fe.Obj.norma` (1), `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.setCel` (3), `fe.unit.UnitBossDron.attack` (18), `fe.unit.UnitBossDron.emit` (16) |
| `fe.unit.UnitBossEncl.control` L212 | — | `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.setCel` (3), `fe.unit.UnitBossEncl.attack` (18) |
| `fe.unit.UnitBossRaider.control` L287 | — | `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.setCel` (3), `fe.unit.UnitBossRaider.attack` (18), `fe.unit.UnitBossRaider.jump` (1) |
| `fe.unit.UnitBossUltra.control` L255 | — | `fe.Obj.norma` (1), `fe.graph.Emitter.emit` (5), `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.replic` (6), `fe.unit.Unit.setCel` (3), `fe.unit.UnitBossUltra.attack` (18), `fe.unit.UnitBossUltra.castShit` (1) |
| `fe.unit.UnitMonstrik.control` L173 | — | `fe.loc.Location.getAbsTile` (1), `fe.unit.Unit.findCel` (4), `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.setCel` (3), `fe.unit.UnitMonstrik.attack` (18), `fe.unit.UnitMonstrik.jump` (1), `fe.weapon.Weapon.attack` (9) |
| `fe.unit.UnitPlayer.actions` L891 | Частично | `fe.graph.Emitter.emit` (5), `fe.inter.GUI.allOn` (6), `fe.inter.GUI.setHp` (1), `fe.inter.GUI.setMana` (2), `fe.inter.GUI.setPet` (2), `fe.inter.GUI.setWeapon` (2), `fe.inter.Sats.act` (4), `fe.inter.Sats.clearAll` (4), `fe.inter.Sats.getReady` (1), `fe.inter.Sats.unsetCel` (17), `fe.unit.Effect.unsetEff` (7), `fe.unit.Pers.manaDamage` (9), `fe.unit.Spell.step` (1), `fe.unit.Unit.actions` (15), `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.sound` (2), `fe.unit.UnitPet.heal` (5), `fe.unit.UnitPet.resurrect` (5), `fe.unit.UnitPlayer.chSloy` (5), `fe.unit.UnitPlayer.changeWeaponNow` (4), `fe.unit.UnitPlayer.damage` (15), `fe.unit.UnitPlayer.die` (15), `fe.unit.UnitPlayer.dropTeleObj` (3), `fe.unit.UnitPlayer.electroDamage` (15), `fe.unit.UnitPlayer.showElectroBlock` (6), `fe.weapon.Weapon.actions` (18), `fe.weapon.Weapon.animate` (1), `fe.weapon.Weapon.attack` (9), `fe.weapon.Weapon.attackPos` (1), `fe.weapon.Weapon.status` (1) |
| `fe.unit.UnitRaider.control` L625 | — | `fe.Obj.norma` (1), `fe.loc.Location.getAbsTile` (1), `fe.serv.Interact.setDoor` (5), `fe.serv.Script.start` (15), `fe.unit.Unit.budilo` (7), `fe.unit.Unit.checkStairs` (2), `fe.unit.Unit.findCel` (4), `fe.unit.Unit.findGrenades` (3), `fe.unit.Unit.findLevit` (3), `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.setCel` (3), `fe.unit.UnitRaider.alarma` (5), `fe.unit.UnitRaider.attack` (18), `fe.unit.UnitRaider.checkJump` (2), `fe.unit.UnitRaider.emit` (16), `fe.unit.UnitRaider.jump` (1), `fe.unit.UnitRaider.replic` (7) |
| `fe.unit.UnitRoller.control` L133 | — | `fe.unit.Unit.die` (15), `fe.unit.Unit.findCel` (4), `fe.unit.Unit.isrnd` (1), `fe.unit.Unit.setCel` (3), `fe.unit.UnitRoller.attack` (18), `fe.unit.UnitRoller.jump` (1) |
| `fe.weapon.Bullet.bindMove` L280 | — | `fe.weapon.Bullet.run` (18) |
| `fe.weapon.Bullet.step` L170 | — | `fe.loc.Location.remObj` (2), `fe.weapon.Bullet.explRun` (15), `fe.weapon.Bullet.explosion` (15), `fe.weapon.Bullet.run` (18), `fe.weapon.Weapon.getBulXY` (1) |
| `fe.weapon.Weapon.step` L914 | — | `fe.unit.Unit.setWeaponPos` (1), `fe.weapon.Weapon.actions` (18), `fe.weapon.Weapon.animate` (1) |

<a id="level-20"></a>

## Уровень 20

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.loc.Land.buildProb` L771 | — | `fe.loc.Land.newLoc` (5), `fe.loc.Location.createObj` (19), `fe.loc.Probation.Probation` (5), `fe.loc.Room.Room` (0) |
| `fe.loc.Land.step` L1568 | — | `fe.loc.Land.artStep` (3), `fe.loc.Location.step` (19), `fe.loc.Location.stepInvis` (18), `fe.serv.Script.step` (16) |
| `fe.loc.Location.createCheck` L2085 | — | `fe.loc.CheckPoint.activate` (14), `fe.loc.Location.createObj` (19) |
| `fe.loc.Location.createClouds` L1357 | — | `fe.loc.Location.createObj` (19) |
| `fe.loc.Location.createDoorProb` L2121 | — | `fe.Res.txt` (3), `fe.loc.Location.createObj` (19) |
| `fe.loc.Location.createExit` L2110 | — | `fe.loc.Location.createObj` (19) |
| `fe.loc.Location.createHidden` L1333 | — | `fe.loc.Location.createObj` (19), `fe.loc.Location.createUnit` (15) |
| `fe.loc.Location.createXpBonuses` L2134 | — | `fe.loc.Location.createObj` (19), `fe.loc.Location.getTile` (1) |
| `fe.unit.UnitZebra.control` L100 | — | `fe.unit.UnitRaider.control` (19) |
| `fe.weapon.SmartBullet.step` L32 | — | `fe.Obj.norma` (1), `fe.weapon.Bullet.step` (19) |
| `fe.weapon.WClub.actions` L232 | — | `fe.Obj.norma` (1), `fe.Snd.ps` (1), `fe.weapon.Bullet.bindMove` (19), `fe.weapon.WClub.lineCel` (2), `fe.weapon.Weapon.reloadWeapon` (4) |
| `fe.weapon.WKick.actions` L24 | — | `fe.Snd.ps` (1), `fe.loc.Location.getAbsTile` (1), `fe.weapon.Bullet.bindMove` (19) |

<a id="level-21"></a>

## Уровень 21

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.loc.Land.buildProbs` L752 | — | `fe.loc.Land.buildProb` (20) |
| `fe.loc.Land.newRandomProb` L809 | — | `fe.loc.Land.buildProb` (20), `fe.loc.Location.createDoorProb` (20) |
| `fe.loc.Location.setRandomUnits` L1053 | — | `fe.loc.Location.createHidden` (20), `fe.loc.Location.createUnit` (15) |

<a id="level-22"></a>

## Уровень 22

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.loc.Land.buildRandomLand` L163 | — | `fe.loc.Land.buildProbs` (21), `fe.loc.Land.newLoc` (5), `fe.loc.Land.newRandomLoc` (6), `fe.loc.Land.newRandomProb` (21), `fe.loc.Land.newTipLoc` (6), `fe.loc.Location.mainFrame` (1), `fe.loc.Location.setDoor` (2) |
| `fe.loc.Land.buildSpecifLand` L684 | Частично | `fe.loc.Land.buildProbs` (21), `fe.loc.Land.newLoc` (5) |
| `fe.loc.Location.setObjects` L1012 | В плане | `fe.loc.Location.createObj` (19), `fe.loc.Location.createUnit` (15), `fe.loc.Location.putRandomLoot` (16), `fe.loc.Location.setRandomUnits` (21) |

<a id="level-23"></a>

## Уровень 23

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.loc.Land.Land` L103 | — | `fe.loc.Land.buildRandomLand` (22), `fe.loc.Land.buildSpecifLand` (22), `fe.loc.Land.createMap` (1), `fe.loc.Land.prepareRooms` (1), `fe.serv.Script.Script` (2) |

<a id="level-24"></a>

## Уровень 24

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.loc.Game.enterToCurLand` L331 | — | `fe.Res.txt` (3), `fe.World.ativateLand` (6), `fe.World.time___metr` (1), `fe.inter.GUI.messText` (3), `fe.loc.Game.Encounter` (1), `fe.loc.Land.Land` (23), `fe.loc.Land.enterLand` (17), `fe.loc.Land.saveObjs` (1), `fe.unit.Unit.remEffect` (1) |

<a id="level-25"></a>

## Уровень 25

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.World.exitStep` L1134 | — | `fe.World.cur` (1), `fe.World.getLoadScreen` (1), `fe.World.offLoadScreen` (1), `fe.World.setLoadScreen` (5), `fe.World.showError` (5), `fe.World.waitLoadClick` (1), `fe.inter.GUI.allOn` (6), `fe.loc.Game.enterToCurLand` (24), `fe.unit.UnitPlayer.controlOn` (1) |
| `fe.World.ggDieStep` L1181 | — | `fe.World.showError` (5), `fe.loc.Game.enterToCurLand` (24), `fe.loc.Game.runScript` (15), `fe.loc.Land.gotoCheckPoint` (16), `fe.unit.UnitPlayer.controlOn` (1), `fe.unit.UnitPlayer.resurect` (11) |
| `fe.World.loadGame` L969 | — | `fe.World.cur` (1), `fe.World.offLoadScreen` (1), `fe.World.showError` (5), `fe.World.time___metr` (1), `fe.inter.Appear.load` (4), `fe.inter.GUI.allOn` (6), `fe.inter.GUI.setAll` (5), `fe.inter.PipBuck.onoff` (15), `fe.inter.Stand.Stand` (8), `fe.loc.Game.Game` (1), `fe.loc.Game.beginGame` (1), `fe.loc.Game.enterToCurLand` (24), `fe.loc.Game.init` (16), `fe.loc.Location.out` (15), `fe.unit.Invent.Invent` (17), `fe.unit.Pers.Pers` (3), `fe.unit.UnitPlayer.UnitPlayer` (17), `fe.unit.UnitPlayer.attach` (18) |
| `fe.World.newGame2` L942 | — | `fe.World.offLoadScreen` (1), `fe.World.resizeScreen` (16), `fe.World.showError` (5), `fe.inter.GUI.setAll` (5), `fe.inter.PipBuck.onoff` (15), `fe.loc.Game.beginGame` (1), `fe.loc.Game.enterToCurLand` (24) |

<a id="level-26"></a>

## Уровень 26

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.World.step` L1227 | Частично | `fe.Snd.step` (2), `fe.World.exitStep` (25), `fe.World.ggDieStep` (25), `fe.World.loadGame` (25), `fe.World.newGame1` (19), `fe.World.newGame2` (25), `fe.World.saveGame` (7), `fe.World.setLoadScreen` (5), `fe.World.showError` (5), `fe.inter.Camera.calc` (6), `fe.inter.Ctr.step` (1), `fe.inter.GUI.step` (17), `fe.inter.PipBuck.onoff` (15), `fe.inter.PipBuck.step` (2), `fe.inter.Sats.onoff` (16), `fe.inter.Sats.step` (18), `fe.inter.Sats.step2` (5), `fe.loc.Land.step` (20), `fe.unit.Invent.calcMass` (8), `fe.unit.Invent.calcWeaponMass` (8) |

<a id="level-27"></a>

## Уровень 27

| Метод AS3 | Статус | Прямые зависимости |
|---|---|---|
| `fe.MainMenu.mainStep` L804 | — | `fe.MainMenu.step` (9), `fe.World.newGame` (18), `fe.World.setLoadScreen` (5), `fe.World.step` (26) |
