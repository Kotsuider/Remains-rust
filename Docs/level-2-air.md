# Уровень 2 · сравнение с AIR

[Сценарии](../tools/air_cases2.txt) · [План](level-2.md) · [Методика и ограничения](level-2-results.md)

Одна строка соответствует одному совпавшему сценарию AIR, основного Rust-кода и эталонной сборки. Поле `me` обозначает получателя, `ret` — результат вызова. Значения в последнем столбце следуют порядку полей. Строки имеют префикс `s:`, знак `@` перед именем класса означает проверку только типа объекта. Для `undefined` без иных полей подтверждено только завершение вызова.

## Блок 2.01

| Метод | Наблюдения | Результат |
|---|---|---|
| `Snd.combatMusic` | `me.t_combat,me.currentMusicPrior` | `99 · 2` |
| `Snd.mmLoaded` | `me.musicName` | `s:` |
| `Snd.step` | `me.t_hit,me.t_combat,me.t_shum` | `3 · 6 · 1` |
| `Snd.updateMusicVol` | `me.musicName` | `s:` |

## Блок 2.02

| Метод | Наблюдения | Результат |
|---|---|---|
| `GrLoader.funProgress` | `me.progressLoad` | `0.25` |
| `Res.addKeys` | `ret` | `s:use <span class='imp'>?</span>` |
| `Res.messText` | `ret` | `s:hello<br>hero` |
| `TextLoader.onCompleteLoadText` | `me.loaded,me.errLoad` | `true · false` |
| `TextLoader.onErrorLoadText` | `me.errLoad` | `true` |
| `World.onCompleteLoadLang` | `me.kolLangs,me.langDef` | `1 · s:ru` |
| `World.onErrorLoadLang` | `me.kolLangs,me.langDef` | `2 · s:ru` |

## Блок 2.03

| Метод | Наблюдения | Результат |
|---|---|---|
| `Consol.onButClose` | `w.onConsol` | `false` |
| `Ctr.load` | `a.a1,a.a2` | `5 · 6` |
| `Ctr.onMiddleMouseDown1` | `me.keyLeft` | `true` |
| `Ctr.onMouseDown1` | `w.clickReq` | `2` |
| `Ctr.onMouseWheel1` | `me.scr_t` | `4` |
| `Ctr.onRightMouseDown1` | `me.keyPressed,me.keyPressed2` | `true · true` |
| `MainMenu.funAdv` | `me.world.nadv` | `0` |
| `MainMenu.funAdvR` | `me.world.nadv` | `3` |
| `MainMenu.funLoadCancel` | `me.mm.dialLoad.visible` | `false` |
| `MainMenu.funNewCancel` | `me.mm.dialNew.visible` | `false` |
| `MainMenu.funNewDif` | `me.newGameDif` | `3` |
| `MainMenu.mainNewOn` | `me.animOn,me.mm.dialNew.visible` | `false · true` |
| `MainMenu.setMenuSize` | `me.mm.version.y,me.mm.dialLoad.x` | `742 · 640` |

## Блок 2.04

| Метод | Наблюдения | Результат |
|---|---|---|
| `GUI.critHP` | `me.vis.blood.visible` | `true` |
| `GUI.dialText` | `ret,me.dial.visible,me.inform.visible` | `false · false · false` |
| `GUI.dif` | `ret` | `s:` |
| `GUI.impMess` | `me.t_bulb,w.ctr.active` | `30 · false` |
| `GUI.setFavs` | `ret` | `undefined` |
| `GUI.setMana` | `me.mana.text` | `s:low` |
| `GUI.setPet` | `me.pet.visible` | `false` |
| `GUI.setSelector` | `ret` | `undefined` |
| `GUI.setVisibility` | `me.vis.visibility.visible` | `false` |
| `GUI.setWeapon` | `me.ammo.text` | `s:` |

## Блок 2.05

| Метод | Наблюдения | Результат |
|---|---|---|
| `PipBuck.ritem1` | `me.ritems.0.txt.htmlText` | `s:<span class = 'or'>2</span> / 5` |
| `PipBuck.ritem2` | `me.ritems.0.txt.htmlText` | `s:<span class = 'or'>40%</span>` |
| `PipBuck.snd` | `ret` | `undefined` |
| `PipBuck.step` | `ret` | `undefined` |
| `PipPage.initCats` | `me.curTip` | `s:cat` |
| `PipPage.onMouseWheel1` | `me.scrl` | `0` |
| `PipPage.setCats` | `me.vis.cats.visible` | `false` |
| `PipPage.setIco` | `me.vis.skill.visible` | `true` |
| `PipPage.setStatItems` | `me.scrl` | `3` |
| `PipPageInfo.funZoomM` | `me.mapScale` | `2` |
| `PipPageInfo.funZoomP` | `me.mapScale` | `4` |
| `PipPageInfo.onMouseUp` | `me.mapScale` | `3` |
| `PipPageInfo.scroll` | `me.mapScale` | `4` |
| `PipPageStat.setSigns` | `me.signs.2` | `1` |
| `PipPageVault.setStatItem` | `i.id.text,i.ns.maximum` | `s:A · 5` |

## Блок 2.06

| Метод | Наблюдения | Результат |
|---|---|---|
| `Sats.getPrec` | `ret` | `0.625` |
| `SatsCel.SatsCel` | `me.X,me.Y,me.cons` | `10 · 20 · 3` |

## Блок 2.07

| Метод | Наблюдения | Результат |
|---|---|---|
| `Appear.colorToTransform` | `me.vis.slRed.value` | `0` |
| `BackObj.BackObj` | `me.id,me.X,me.Y` | `s:test · 4 · 8` |
| `Emitter.Emitter` | `me.visClass` | `null` |
| `Grafon.createCursors` | `ret` | `undefined` |
| `Grafon.drawBackWall` | `ret` | `undefined` |
| `Grafon.drawFon` | `me.visFon` | `@MovieClip` |
| `Grafon.drawKusok` | `ret` | `undefined` |
| `Grafon.drawWater` | `me.m.tx,me.m.ty` | `40 · 40` |
| `Grafon.getSpriteList` | `ret` | `@BitmapData` |
| `Material.Material` | `me.id` | `s:stone` |

## Блок 2.08

| Метод | Наблюдения | Результат |
|---|---|---|
| `CheckPoint.save` | `ret` | `null` |
| `Game.gameTime` | `ret` | `s:0:02:03` |
| `Game.save` | `ret.dif` | `2` |
| `Land.artBabah` | `w.cam.quakeX,w.cam.quakeY` | `10 · 3` |
| `Land.setLocDif` | `l.enemyLevel` | `5` |
| `LandLoader.LandLoader` | `me.id,me.loaded` | `s:test · true` |
| `LandLoader.onCompleteLoadRooms` | `me.loaded` | `true` |
| `Probation.checkWave` | `me.killEn` | `2` |

## Блок 2.09

| Метод | Наблюдения | Результат |
|---|---|---|
| `Area.setLift` | `me.loc.otstoy.grav` | `0.5` |
| `Location.addObj` | `me.firstObj,me.lastObj` | `@Pt · @Pt` |
| `Location.allAct` | `ret` | `undefined` |
| `Location.drawMap` | `ret` | `undefined` |
| `Location.earthQuake` | `me.quake` | `4` |
| `Location.getDist` | `me.celDist` | `-1` |
| `Location.isLine` | `ret` | `true` |
| `Location.lighting` | `me.relight_t` | `0` |
| `Location.remObj` | `me.lastObj,me.firstObj` | `null · null` |
| `Location.saveObjs` | `out.box` | `@Object` |
| `Location.setDoor` | `me.space.5.0.phis,me.space.6.1.phis,me.signposts.length` | `0 · 0 · 1` |
| `Location.tileKontur` | `ret` | `undefined` |
| `Tile.dec` | `me.phis,me.vid` | `0 · 0` |
| `Tile.die` | `me.front,me.phis,me.opac,me.vid,me.vid2` | `s: · 0 · 0 · 0 · 0` |
| `Trap.bindTile` | `me.loc.otstoy.trap` | `@Trap` |

## Блок 2.10

| Метод | Наблюдения | Результат |
|---|---|---|
| `Bonus.Bonus` | `me.id,me.sost` | `s:test · 1` |
| `Box.bindMove` | `me.X1,me.Y1` | `100 · 60` |
| `Box.collisionAll` | `ret` | `false` |
| `Box.initDoor` | `me.tiles` | `@Array` |
| `Box.save` | `ret.dead` | `true` |
| `Box.setNull` | `me.invis` | `false` |
| `Box.setVisState` | `ret` | `undefined` |
| `Box.sound` | `ret` | `null` |
| `Loot.addVisual` | `ret` | `undefined` |
| `Loot.checkStay` | `ret` | `false` |
| `Obj.ggModum` | `ret` | `undefined` |
| `Obj.remVisual` | `me.onCursor` | `0` |

## Блок 2.11

| Метод | Наблюдения | Результат |
|---|---|---|
| `Desintegr.Desintegr` | `me.burnTip,me.burnBmp.width` | `2 · 10` |
| `Interact.beginAct` | `ret` | `undefined` |
| `Interact.needRuna` | `ret` | `0` |
| `Interact.robocellFail` | `ret` | `undefined` |
| `Interact.sound` | `me.moveCh` | `null` |
| `NPC.refresh` | `me.hidden,me.zzzGen` | `false · false` |
| `Script.Script` | `me.land,me.owner,me.acts,me.eve,me.onTimer` | `null · null · @Array · null · false` |
| `Vendor.save` | `ret` | `null` |

## Блок 2.12

| Метод | Наблюдения | Результат |
|---|---|---|
| `Pers.armorParameters` | `me.gg.showObsInd` | `true` |
| `Pers.getLockPickTime` | `ret` | `30` |
| `Pers.getSkillLevel` | `ret` | `5` |
| `Pers.getWeapLevel` | `ret` | `5` |
| `Pers.perkPoss` | `ret` | `-1` |
| `Pers.recalcXP` | `me.xpCur` | `0` |
| `Pers.save` | `ret` | `@Object` |
| `Pers.setForcLevel` | `me.level,me.xpPrev,me.xpCur,me.xpNext` | `2 · 5000 · 5000 · 15000` |
| `Pers.setSkillParam` | `me.weaponSkills.rifle` | `8` |

## Блок 2.13

| Метод | Наблюдения | Результат |
|---|---|---|
| `Armor.repair` | `me.hp` | `22` |
| `Coord.Coord` | `me.loc,me.tip,me.tr,me.t1,me.t2` | `@Location · null · 1 · 100 · 150` |
| `Effect.Effect` | `me.id` | `s:test` |
| `Invent.plus` | `me.items.money.kol` | `5` |
| `Mine.activate` | `me.aiState,me.inter.active` | `2 · false` |
| `Mine.setLevel` | `me.level,me.hp,me.maxhp` | `2 · 122 · 122` |
| `Spell.cast_kdash` | `me.owner.dx` | `0` |

## Блок 2.14

| Метод | Наблюдения | Результат |
|---|---|---|
| `Unit.checkDiagon` | `me.stayPhis` | `0` |
| `Unit.checkStairs` | `me.isLaz` | `0` |
| `Unit.collisionAll` | `ret` | `false` |
| `Unit.forces` | `me.dx,me.dy,me.stay` | `0 · 1 · false` |
| `Unit.getName` | `ret` | `s:` |
| `Unit.getTileVisi` | `ret` | `true` |
| `Unit.initIcos` | `me.arrIcos.length` | `0` |
| `Unit.look` | `ret` | `20` |
| `Unit.save` | `ret` | `@Object` |
| `Unit.setEffParams` | `me.tormoz,me.precMultCont,me.rapidMultCont` | `1 · 1 · 1` |
| `Unit.sndRunPlay` | `me.sndVolkoef` | `1` |
| `Unit.sound` | `ret` | `null` |
| `Unit.visDetails` | `ret` | `undefined` |
| `VirtualUnit.damage` | `ret` | `0` |
| `VirtualUnit.udarBullet` | `ret` | `0` |

## Блок 2.15

| Метод | Наблюдения | Результат |
|---|---|---|
| `UnitPlayer.checkPort` | `ret` | `false` |
| `UnitPlayer.forces` | `me.dx,me.dy,me.stay` | `0 · 1 · false` |
| `UnitPlayer.lineCel` | `ret` | `1` |
| `UnitPlayer.otherVisual` | `me.reloadbar.visible` | `false` |
| `UnitPlayer.sit` | `me.isSit` | `true` |
| `UnitPlayer.visDetails` | `w.gui.hp.text` | `s:50/100` |
| `UnitPon.setWeaponPos` | `me.weaponX,me.weaponY` | `150 · 185` |
| `UnitPon.sndFall` | `ret` | `undefined` |
| `UnitPon.sndStep` | `ret` | `undefined` |

## Блок 2.16

| Метод | Наблюдения | Результат |
|---|---|---|
| `Bullet.sound` | `ret` | `undefined` |
| `Trasser.run` | `me.vse` | `false` |
| `WClub.lineCel` | `ret` | `1` |
| `WClub.shoot` | `me.b.off` | `false` |
| `WPaint.actions` | `ret` | `undefined` |
| `WPaint.attack` | `ret` | `true` |
| `WPaint.lineCel` | `ret` | `1` |
| `WThrow.animate` | `me.vis.alpha` | `0` |
| `Weapon.addVisual` | `me.loc` | `@Location` |
| `Weapon.setNull` | `me.t_attack,me.t_reload` | `0 · 0` |

## Блок 2.17

| Метод | Наблюдения | Результат |
|---|---|---|
| `UnitBossAlicorn.setLevel` | `me.level,me.hp` | `2 · 122` |
| `UnitBossAlicorn.throwTele` | `ret` | `undefined` |
| `UnitBossDron.setLevel` | `me.level,me.hp,me.maxhp` | `2 · 122 · 122` |
| `UnitBossEncl.animate` | `me.animState,a.f` | `s:stay · 1` |
| `UnitBossEncl.setLevel` | `me.level,me.hp,me.maxhp` | `2 · 122 · 122` |
| `UnitBossNecr.resetProtect` | `me.vis.blendMode` | `s:normal` |
| `UnitBossNecr.setLevel` | `me.level,me.hp,me.maxhp` | `2 · 122 · 122` |
| `UnitBossRaider.setLevel` | `me.level,me.hp,me.maxhp` | `2 · 122 · 122` |
| `UnitBossUltra.setLevel` | `me.level,me.hp` | `2 · 122` |

## Блок 2.18

| Метод | Наблюдения | Результат |
|---|---|---|
| `UnitAlicorn.setLevel` | `me.level,me.hp,me.maxhp` | `2 · 122 · 122` |
| `UnitAlicorn.throwTele` | `ret` | `undefined` |
| `UnitAnt.animate` | `me.animState,a.f` | `s:stay · 1` |
| `UnitAnt.checkStairs` | `ret` | `false` |
| `UnitBloat.incStat` | `ret` | `undefined` |
| `UnitBloat.otbros` | `me.isGryz` | `false` |
| `UnitEncl.setLevel` | `me.level,me.hp,me.maxhp` | `2 · 122 · 122` |
| `UnitGutsy.animate` | `me.animState,a.f` | `s:stay · 1` |
| `UnitGutsy.setLevel` | `me.level,me.hp,me.maxhp` | `2 · 122 · 122` |
| `UnitHellhound.checkJump` | `ret` | `true` |
| `UnitHellhound.checkStairs` | `ret` | `false` |
| `UnitMerc.animate` | `me.animState,a.f` | `s:stay · 1` |
| `UnitMonstrik.animate` | `me.animState,a.f` | `s:stay · 1` |
| `UnitNecros.animate` | `me.animState,a.f` | `s:stay · 1` |
| `UnitRaider.checkJump` | `ret` | `true` |
| `UnitSentinel.setLevel` | `me.level,me.hp,me.maxhp` | `2 · 122 · 122` |
| `UnitSlime.setCel` | `me.celX,me.celY` | `50 · 150` |
| `UnitThunderHead.animate` | `me.t_moln` | `4` |
| `UnitThunderTurret.run` | `me.X1,me.Y1,me.X2,me.Y2` | `105 · 170 · 135 · 220` |
| `UnitTransmitter.locout` | `me.upKoef` | `0` |
| `UnitZebra.showThis` | `ret` | `true` |
| `UnitZombie.checkJump` | `ret` | `true` |
| `UnitZombie.findSuper` | `me.superX,me.superY` | `-1 · 0` |
| `UnitZombie.setLevel` | `me.level,me.hp,me.maxhp` | `2 · 122 · 122` |

## Блок 2.19

| Метод | Наблюдения | Результат |
|---|---|---|
| `UnitPet.animate` | `me.animState,a.f` | `s:stay · 1` |
| `UnitPet.getFlyPoint` | `me.flyX,me.flyY` | `60 · 130` |
| `UnitPet.goto` | `me.tempUnmat,me.flyBox,me.flyX,me.flyY` | `false · null · 0 · 0` |
| `UnitPhoenix.animate` | `me.animState,a.f` | `s:stay · 1` |
