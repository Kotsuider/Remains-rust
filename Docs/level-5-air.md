# Уровень 5 · сравнение с AIR

[Сценарии](../tools/air_cases5.txt) · [План](level-5.md) · [Методика и ограничения](level-5-results.md)

Одна строка соответствует одному совпавшему сценарию AIR, основного Rust-кода и эталонной сборки. Поле `me` обозначает получателя, `ret` — результат вызова. Значения в последнем столбце следуют порядку полей. Строки имеют префикс `s:`, знак `@` перед именем класса означает проверку только типа объекта. Для `undefined` без иных полей подтверждено только завершение вызова.

## Блок 5.01

| Метод | Наблюдения | Результат |
|---|---|---|
| `MainMenu.funAbout` | `me.mm.dialAbout.visible` | `true` |
| `MainMenu.funLoadFile` | `me.ffil.length,me.ffil.0.extension` | `1 · s:*.sav` |
| `MainMenu.mainMenuOff` | `me.active,me.world.vwait.visible` | `false · true` |
| `World.exitLand` | `me.t_exit,me.pip.noAct` | `21 · true` |
| `World.setLoadScreen` | `me.loadScreen,me.catPause,me.clickReq,me.vwait.story.txt.htmlText` | `3 · false · 1 · s:<i>История3</i>` |
| `World.showError` | `me.errorShowOpt` | `true` |

## Блок 5.02

| Метод | Наблюдения | Результат |
|---|---|---|
| `Camera.setZoom` | `me.isZoom,me.scaleV,me.maxvx,me.maxvy` | `1 · 0.6 · 160 · 0` |
| `Emitter.emit` | `ret` | `undefined` |
| `Grafon.drawAllObjs` | `me.visual.numChildren,me.visObjs.3` | `6 · @Sprite` |

## Блок 5.03

| Метод | Наблюдения | Результат |
|---|---|---|
| `Appear.buttonCancel` | `me.cFur,a.fHair` | `321 · 3` |
| `Appear.buttonDef` | `me.cFur,a.fHair` | `321 · 3` |
| `Appear.detach` | `me.funOk,me.funCancel,me.saved` | `null · null · null` |
| `Appear.save` | `ret.cFur` | `123` |
| `Appear.setLang` | `me.vis.butOk.text.text` | `s:OK` |

## Блок 5.04

| Метод | Наблюдения | Результат |
|---|---|---|
| `GUI.GUI` | `me.vis.mouseEnabled,me.info.multiline,me.vis.portCel.visible` | `false · true · false` |
| `GUI.setAll` | `me.hp.text,me.pet.visible,me.vitem.visible` | `s:25/50 · false · false` |
| `GUI.setCelObj` | `me.celobj.visible` | `false` |
| `GUI.showSelector` | `me.t_sel,me.wSelN` | `60 · 1` |
| `PipBuck.pageClick` | `me.page` | `3` |
| `PipBuck.supply` | `me.vis.pipError.visible,me.currentPage.vis.visible` | `true · false` |
| `PipBuck.updateLang` | `p.vis.visible,me.reqKey` | `true · false` |

## Блок 5.05

| Метод | Наблюдения | Результат |
|---|---|---|
| `PipPage.PipPage` | `me.pp,me.vis.x,me.vis.y,me.vis.visible,me.statArr.length` | `s:test · 165 · 72 · false · 18` |
| `PipPage.craftInfo` | `ret.length` | `0` |
| `PipPage.effStr` | `ret` | `s:` |
| `PipPage.factor` | `ret` | `s:` |
| `PipPage.infoQuest` | `ret` | `s:` |
| `PipPage.updateLang` | `me.vis.but1.text.text` | `s:*pip_abc1` |
| `PipPageInfo.itemClick` | `me.page2` | `1` |
| `PipPageInfo.setStatItem` | `v.id.text,v.id.visible` | `s:test · false` |
| `PipPageInfo.setSubPages` | `me.targetLand,me.vis.nazv.width` | `s: · 413` |
| `PipPageInfo.vulner` | `ret` | `s:<span class = 'blu'>*pip_tipdam2</span>: <span class = 'yel'>-100%   </span>` |

## Блок 5.06

| Метод | Наблюдения | Результат |
|---|---|---|
| `PipPageInv.buttonOk` | `me.vis.butOk.visible,me.actCurrent` | `true · s:test` |
| `PipPageInv.setStatItem` | `v.id.text,v.id.visible,v.rid.text` | `s:test · false · s:test^3` |
| `PipPageMed.showBottext` | `me.vis.bottext.htmlText` | `s:*pip_caps: <span class = 'yel'>23</span>` |
| `PipPageMed.statInfo` | `me.vis.nazv.text,me.vis.info.htmlText` | `s: · s:` |
| `PipPageStat.selSkill` | `me.skills.test.lvl,me.skillPoint` | `2 · 1` |
| `PipPageStat.setStatItem` | `v.id.text,v.id.visible` | `s:test · false` |
| `PipPageStat.showBottext` | `me.vis.bottext.text` | `s:` |

## Блок 5.07

| Метод | Наблюдения | Результат |
|---|---|---|
| `PipPageOpt.completeHandler` | `w.gui.t_info` | `150` |
| `PipPageOpt.saveObj` | `ret.id,ret.gg,ret.date` | `2 · s: · s:` |
| `PipPageOpt.setStatItem` | `v.id.text,v.id.visible` | `s:test · false` |
| `PipPageOpt.showSaveInfo` | `v.info.htmlText,v.pers.visible` | `s: · false` |
| `PipPageOpt.showSetKey` | `me.pip.vissetkey.visible,w.ctr.setkeyOn` | `true · true` |

## Блок 5.08

| Метод | Наблюдения | Результат |
|---|---|---|
| `PipPageVend.selBuy` | `me.selall` | `false` |
| `PipPageVend.setStatItem` | `v.id.text,v.id.visible` | `s:test · false` |
| `PipPageVend.showBottext` | `me.vis.bottext.htmlText` | `s:*pip_caps: <span class = 'yel'>56</span>` |
| `PipPageWork.checkScheme` | `ret` | `true` |
| `PipPageWork.setSubPages` | `me.vis.but1.visible,me.statHead.cat.visible` | `true · false` |
| `PipPageWork.showBottext` | `me.vis.bottext.htmlText` | `s:` |

## Блок 5.09

| Метод | Наблюдения | Результат |
|---|---|---|
| `Sats.getUnits` | `me.units.length` | `0` |
| `Sats.setCel` | `me.odv,w.gui.t_info` | `5 · 150` |
| `Sats.step2` | `me.od,me.odv` | `22 · 22` |
| `Sats.trass` | `ret` | `undefined` |

## Блок 5.10

| Метод | Наблюдения | Результат |
|---|---|---|
| `Interact.setDoor` | `me.owner.loc.isRelight,me.owner.loc.isRebuild` | `true · true` |
| `Interact.update` | `me.actionText,me.stateText,me.sndAct` | `s: · s: · s:` |
| `Item.Item` | `me.id,me.tip,me.kol,me.variant` | `s:abc · s:test · 5 · 2` |
| `Item.checkAuto` | `ret` | `true` |
| `Land.newLoc` | `ret.id,ret.landX,ret.landY,ret.landZ` | `s:loc3_4_2 · 3 · 4 · 2` |
| `Probation.Probation` | `me.id,me.loc,me.nazv` | `s:trial · @Location · s:*map_trial` |
| `Trap.Trap` | `me.id,me.X1,me.X2` | `s:spikes · 25 · 55` |

## Блок 5.11

| Метод | Наблюдения | Результат |
|---|---|---|
| `Armor.Armor` | `me.id,me.lvl,me.tip,me.hp,me.idComp` | `s:test · 0 · 2 · 80 · s:test_comp` |
| `Armor.upgrade` | `me.lvl,me.resist.0` | `1 · 0` |
| `Invent.favItem` | `me.fav.2,me.favIds.test` | `s:test · 2` |
| `Invent.nextItem` | `me.cItem` | `1` |
| `Invent.repWeapon` | `w.gui.t_info` | `150` |
| `Invent.repairWeapon` | `v.hp` | `14` |
| `Invent.retMass` | `ret` | `s:*pip_allmass2: <span class = 'mass'>26/55</span>` |

## Блок 5.12

| Метод | Наблюдения | Результат |
|---|---|---|
| `Pers.addSkill` | `me.skills.test` | `3` |
| `Pers.repTex` | `ret` | `s:*pip_reput0` |
| `Pers.trauma` | `w.gui.t_info,w.gui.kolStr` | `150 · 1` |
| `Unit.expl` | `me.bloodEmit` | `@Emitter` |
| `Unit.heal` | `me.hp` | `100` |
| `Unit.setNull` | `me.hp,me.stun,me.cut,me.poison` | `120 · 0 · 0 · 0` |
| `UnitPet.heal` | `me.hp` | `50` |
| `UnitPet.resurrect` | `me.X,me.Y,me.sost,me.oduplenie` | `15 · 35 · 1 · 60` |

## Блок 5.13

| Метод | Наблюдения | Результат |
|---|---|---|
| `UnitAIRobot.alarma` | `me.aiState,me.celX,me.celY` | `3 · 25 · 30` |
| `UnitAlicorn.alarma` | `me.aiState,me.celX,me.celY` | `3 · 25 · 30` |
| `UnitAlicorn.budilo` | `me.celX,me.celY` | `120 · 220` |
| `UnitAlicorn.getXmlParam` | `me.fraction,me.xp,me.stayX` | `3 · 28 · 29` |
| `UnitAnt.getXmlParam` | `me.fraction,me.xp,me.stayX` | `3 · 28 · 29` |
| `UnitBloat.getXmlParam` | `me.fraction,me.xp,me.stayX` | `3 · 28 · 29` |
| `UnitDamager.getXmlParam` | `me.fraction,me.xp,me.stayX` | `3 · 28 · 29` |
| `UnitDron.alarma` | `me.aiState,me.celX,me.celY` | `2 · 25 · 30` |
| `UnitHellhound.getXmlParam` | `me.fraction,me.xp,me.stayX` | `3 · 28 · 29` |
| `UnitProtect.setHero` | `me.hero,me.jump_m,me.hp,me.vulner.8` | `1 · 500 · 125 · 0.8` |
| `UnitRaider.alarma` | `me.aiState,me.celX,me.celY` | `3 · 25 · 30` |
| `UnitRaider.getXmlParam` | `me.fraction,me.xp,me.stayX` | `3 · 28 · 29` |
| `UnitSpriteBot.alarma` | `me.aiState,me.celX,me.celY` | `1 · 25 · 30` |
| `UnitTrigger.getXmlParam` | `me.fraction,me.xp,me.stayX` | `3 · 28 · 29` |
| `UnitTurret.findCel` | `ret` | `false` |
| `UnitTurret.setPos` | `me.X,me.Y` | `51 · 98` |
| `UnitVortex.alarma` | `me.aiState,me.celX,me.celY` | `2 · 25 · 30` |
| `UnitZombie.alarma` | `me.aiState,me.celX,me.celY` | `3 · 25 · 30` |
| `UnitZombie.getXmlParam` | `me.fraction,me.xp,me.stayX` | `3 · 28 · 29` |
| `UnitZombie.initBurn` | `me.levitPoss` | `true` |
| `UnitZombie.setPos` | `me.X,me.Y` | `51 · 98` |

## Блок 5.14

| Метод | Наблюдения | Результат |
|---|---|---|
| `UnitPlayer.chSloy` | `me.sloy` | `2` |
| `UnitPlayer.changePaintWeapon` | `me.work,me.t_work` | `s:change · 6` |
| `UnitPlayer.changeSpell` | `me.currentSpell.id` | `s:test` |
| `UnitPlayer.heal` | `me.hp,me.rad` | `90 · 10` |
| `UnitPlayer.inLoc` | `me.t_nogas,me.vis.svet.visible` | `90 · false` |

## Блок 5.15

| Метод | Наблюдения | Результат |
|---|---|---|
| `WThrow.attack` | `me.t_auto,ret` | `3 · false` |
| `Weapon.Weapon` | `me.id,me.auto,me.lvl,me.skill` | `s:test · true · 5 · 2` |
| `Weapon.checkAvail` | `ret,me.skillConf` | `true · 0.6` |
| `Weapon.unloadWeapon` | `me.hold,v.kol,w.invent.mass.2` | `0 · 13 · 28` |
| `Weapon.updVariant` | `me.variant,me.skill` | `0 · 2` |
| `Weapon.write` | `ret.length` | `54` |
