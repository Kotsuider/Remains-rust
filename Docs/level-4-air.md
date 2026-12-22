# Уровень 4 · сравнение с AIR

[Сценарии](../tools/air_cases4.txt) · [План](level-4.md) · [Методика и ограничения](level-4-results.md)

Одна строка соответствует одному совпавшему сценарию AIR, основного Rust-кода и эталонной сборки. Поле `me` обозначает получателя, `ret` — результат вызова. Значения в последнем столбце следуют порядку полей. Строки имеют префикс `s:`, знак `@` перед именем класса означает проверку только типа объекта. Для `undefined` без иных полей подтверждено только завершение вызова.

## Блок 4.01

| Метод | Наблюдения | Результат |
|---|---|---|
| `MainMenu.infoOpt` | `me.mm.dialNew.modeinfo.htmlText` | `s:` |
| `Res.guiText` | `ret` | `s:Play` |
| `Res.pipText` | `ret` | `s:Save` |

## Блок 4.02

| Метод | Наблюдения | Результат |
|---|---|---|
| `Emitter.cast` | `ret` | `null` |
| `GrLoader.funLoaded` | `me.isLoad,me.progressLoad` | `true · 1` |
| `Part.step` | `me.otklad,me.vis.visible` | `2 · false` |

## Блок 4.03

| Метод | Наблюдения | Результат |
|---|---|---|
| `Appear.chColor` | `me.vis.nRed.text,me.vis.nBlue.text` | `s:R:1 · s:B:3` |
| `Appear.changeHandler` | `me.tek,me.cFur` | `s:Fur · 0` |
| `Appear.load` | `me.cFur,a.fHair` | `321 · 3` |
| `Appear.openHandler` | `me.tek,me.cFur` | `s:Fur · 0` |
| `Ctr.Ctr` | `me.keyNames.65,me.keyNames.57,me.keyNames.112,me.keyNames.32,me.keyObj.length,me.keys.65.id,me.keyDowns.65,me.keyNames.0` | `s:A · s:9 · s:F1 · s:Spacebar · 52 · xml:keyLeft · null · null` |

## Блок 4.04

| Метод | Наблюдения | Результат |
|---|---|---|
| `GUI.infoEffText` | `me.t_info,me.kolStr` | `150 · 1` |
| `GUI.infoText` | `me.bulbText,me.t_info,me.kolStr` | `s:<span class = 'r'>Hello <b>test</b></span> · 150 · 1` |
| `GUI.setItems` | `me.vitem.visible,me.item.visible,me.item.text` | `false · false · s:` |
| `GUI.setTopText` | `me.vis.toptext.visible,me.vis.toptext.txt.htmlText` | `true · s:Test` |
| `PipBuck.setPage` | `me.vishelp.visible` | `false` |
| `PipPage.page2Click` | `me.page2` | `2` |
| `PipPage.selCatEvent` | `me.cat.0` | `3` |
| `PipPage.setTopText` | `me.pip.vis.toptext.visible` | `false` |
| `PipPageOpt.setStatus` | `me.page2,me.vis.but5.visible` | `3 · false` |
| `PipPageStat.gotoDef` | `me.page2` | `4` |

## Блок 4.05

| Метод | Наблюдения | Результат |
|---|---|---|
| `Sats.act` | `me.od,q.kol,q.begined` | `35 · 1 · true` |
| `Sats.clearAll` | `me.odv,w.gui.t_od` | `40 · 200` |
| `Stand.createArmorList` | `a.transp,me.armors.stat_aj.art.y,me.armors.stat_aj.id.visible,me.armors.stat_aj.x` | `false · 100 · false · 80` |
| `Stand.createArtList` | `me.arts.length,me.arts.5.x,me.arts.0.id.text` | `6 · 880 · s:stat_aj` |
| `Stand.createWeaponLists` | `me.pages.2.numChildren` | `0` |

## Блок 4.06

| Метод | Наблюдения | Результат |
|---|---|---|
| `Area.Area` | `me.bx,me.by,me.rx,me.ry` | `3 · 5 · 2 · 4` |
| `Location.Location` | `me.spaceX,me.spaceY,me.limX,me.ramka,me.waterLevel,me.backform,me.space.0.0.phis,me.space.1.8.water,me.space.47.24.phX2` | `48 · 25 · 1920 · 5 · 8 · 1 · 1 · 1 · 1920` |
| `Location.rebuild` | `me.isRebuild` | `false` |
| `Trap.getXmlParam` | `me.scX,me.scY,me.dam` | `21 · 32 · 0` |

## Блок 4.07

| Метод | Наблюдения | Результат |
|---|---|---|
| `Armor.getXmlParam` | `me.armor,me.marmor,me.armor_qual,me.dexter` | `25 · 13 · 2 · 4` |
| `Spell.Spell` | `me.id,me.hp,me.mana,me.magic,me.atk` | `s:test · 32 · 12 · 6 · true` |

## Блок 4.08

| Метод | Наблюдения | Результат |
|---|---|---|
| `Unit.alarma` | `me.oduplenie,me.celX,me.celY` | `0 · 25 · 30` |
| `Unit.findCel` | `ret` | `false` |
| `Unit.getXmlParam` | `me.fraction,me.xp,me.stayX,me.stayY,me.sitY` | `3 · 28 · 29 · 70 · 35` |
| `Unit.initBurn` | `me.burn,me.levitPoss` | `@Desintegr · true` |
| `Unit.outLoc` | `me.dx,me.dy,ret` | `-3 · -8 · false` |
| `Unit.setPos` | `me.X1,me.Y1,me.X2,me.Y2` | `36 · 48 · 66 · 98` |

## Блок 4.09

| Метод | Наблюдения | Результат |
|---|---|---|
| `UnitAIRobot.setHero` | `me.hero,me.maxhp,me.kol_port` | `1 · 100 · 20` |
| `UnitAnt.setHero` | `me.hero,me.maxhp,me.skin` | `1 · 100 · 4` |
| `UnitBat.setHero` | `me.hero,me.maxhp,me.runSpeed` | `1 · 100 · 10` |
| `UnitBloat.setHero` | `me.hero,me.maxhp,me.shootCh` | `1 · 100 · 0.3` |
| `UnitFish.setHero` | `me.hero,me.maxhp,me.runSpeed` | `1 · 100 · 10` |
| `UnitMonstrik.setHero` | `me.hero,me.maxhp,me.hp` | `1 · 200 · 200` |
| `UnitZombie.setHero` | `me.hero,me.maxhp,me.tZlo` | `1 · 100 · 72` |

## Блок 4.10

| Метод | Наблюдения | Результат |
|---|---|---|
| `UnitAlicorn.castShit` | `me.shithp,me.curA,me.t_shit` | `35 · 100 · 1000` |
| `UnitAlicorn.telepat` | `a.celX,a.celY,a.celUnit` | `77.5 · 85 · @Unit` |
| `UnitMWall.control` | `me.hp,me.vis.alpha` | `24.8 · 0.4921875` |
| `UnitMWall.setNull` | `me.disabled,me.sost` | `true · 4` |
| `UnitNPC.findCel` | `ret` | `false` |
| `UnitPet.atk` | `me.tempUnmat,me.aiState` | `false · 2` |
| `UnitPet.findCel` | `me.celUnit` | `null` |
| `VirtualUnit.die` | `me.disabled,me.sost` | `true · 4` |

## Блок 4.11

| Метод | Наблюдения | Результат |
|---|---|---|
| `UnitEncl.addVisual` | `me.currentWeapon.recoil,me.trigDis` | `0 · false` |
| `UnitMerc.addVisual` | `me.trigDis` | `false` |
| `UnitMerc.remVisual` | `me.vis.parent` | `null` |
| `UnitMerc.setWeaponPos` | `me.weaponX,me.weaponY,me.magicY` | `120 · 195 · 90` |
| `UnitZebra.animate` | `me.animState,a.f` | `s:stay · 1` |

## Блок 4.12

| Метод | Наблюдения | Результат |
|---|---|---|
| `UnitPlayer.addVisual` | `me.trigDis` | `false` |
| `UnitPlayer.changeWeaponNow` | `me.vision,me.currentWeapon` | `1 · null` |
| `UnitPlayer.controlOff` | `me.ggControl,me.invulner,me.isRun` | `false · true · false` |
| `UnitPlayer.setNull` | `me.X1,me.Y1,me.f_die,me.f_dash` | `105 · 170 · false · false` |

## Блок 4.13

| Метод | Наблюдения | Результат |
|---|---|---|
| `WClub.setPers` | `me.rapidMult,me.weaponSkill` | `0.5 · 2` |
| `WMagic.setPers` | `me.dmana,me.dmagic` | `10 · 12` |
| `WPaint.setPaint` | `me.paintId,me.paintNazv` | `s:test · s:*item_test` |
| `WThrow.setTrass` | `me.skillConf,me.trasser.begx,me.trasser.is_skok` | `1 · 10 · true` |
| `Weapon.getXmlParam` | `me.tip,me.lvl,me.skill,me.cat` | `0 · 5 · 2 · 1` |
| `Weapon.reloadWeapon` | `me.jammed,me.hold,ammo.kol,w.invent.mass.2` | `false · 9 · 0 · 16` |
| `Weapon.setTrass` | `me.trasser.begx,me.trasser.begy,me.trasser.begdx,me.trasser.begdy` | `10 · 50 · 10 · 0` |
