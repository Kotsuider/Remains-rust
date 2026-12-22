# Уровень 3 · сравнение с AIR

[Сценарии](../tools/air_cases3.txt) · [План](level-3.md) · [Методика и ограничения](level-3-results.md)

Одна строка соответствует одному совпавшему сценарию AIR, основного Rust-кода и эталонной сборки. Поле `me` обозначает получателя, `ret` — результат вызова. Значения в последнем столбце следуют порядку полей. Строки имеют префикс `s:`, знак `@` перед именем класса означает проверку только типа объекта. Для `undefined` без иных полей подтверждено только завершение вызова.

## Блок 3.01

| Метод | Наблюдения | Результат |
|---|---|---|
| `MainMenu.funNewGame` | `me.world.mmArmor,me.mm.dialNew.visible` | `false · true` |
| `Obj.err` | `ret` | `s:Error obj ` |
| `Pt.err` | `ret` | `null` |
| `Res.txt` | `ret` | `s:*undefined_test` |
| `Snd.load` | `me.globalVol,me.stepVol,me.musicVol` | `0.3 · 0.2 · 0.1` |

## Блок 3.02

| Метод | Наблюдения | Результат |
|---|---|---|
| `Appear.setColor` | `me.cFur,me.vis.colorFur.selectedColor` | `125 · 125` |
| `Appear.setTransforms` | `me.vis.slRed.value` | `0` |
| `Emitter.init` | `me.arr.length` | `0` |
| `Grafon.Grafon` | `me.visObjs.length,me.visVoda.alpha,me.visSats.visible,me.visLight.x` | `6 · 0.59765625 · false · -20` |
| `Grafon.checkLoaded` | `me.arrFront.length,me.arrBack.length,me.resIsLoad` | `0 · 0 · true` |
| `Part.initBlit` | `me.visBmp.x,me.visBmp.y,me.vis.x` | `-6 · -7 · 120` |
| `Part.setNull` | `me.loc.lastObj` | `null` |

## Блок 3.03

| Метод | Наблюдения | Результат |
|---|---|---|
| `GUI.messText` | `me.t_mess,me.mess.mess.htmlText,me.mess.y` | `80 · s: hello · 50` |
| `GUI.showPortCel` | `me.vis.portCel.visible` | `true` |
| `PipBuck.setRPanel` | `ret` | `undefined` |
| `PipPage.setStatus` | `me.scrl,me.arr.length,me.vis.scBar.visible` | `0 · 0 · false` |
| `PipPage.statScroll` | `me.scrl` | `37` |
| `PipPageOpt.optScroll` | `s.stepVol,me.pip.isSaveConf,panel.numb.text` | `s:0.37 · true · 37` |
| `PipPageOpt.unshowSetKey` | `me.pip.vissetkey.visible` | `false` |
| `SatsCel.remove` | `ret` | `undefined` |

## Блок 3.04

| Метод | Наблюдения | Результат |
|---|---|---|
| `Box.setDoor` | `t.phis,t.opac,me.loc.isRelight,me.loc.isRebuild` | `0 · 0 · true · true` |
| `CheckPoint.remVisual` | `ret` | `undefined` |
| `Game.getScript` | `ret` | `null` |
| `Land.artStep` | `me.art_t` | `199` |
| `Location.buildLoc` | `me.rad,me.wrad,me.waterLevel,me.cTransform.greenMultiplier,me.sndMusic` | `3 · 1 · 7 · 1.16 · s:test` |
| `Location.createHealBonus` | `me.firstObj.val,me.firstObj.liv` | `6 · 300` |
| `Location.lightAll` | `ret` | `undefined` |
| `Location.recalcWater` | `t.water,t.recalc,me.isRecalc,me.recalcTiles.length` | `1 · false · false · 0` |
| `Trap.die` | `me.loc.lastObj` | `null` |
| `Trap.remVisual` | `me.vis2.parent,me.vis2` | `null · @MovieClip` |

## Блок 3.05

| Метод | Наблюдения | Результат |
|---|---|---|
| `Coord.step` | `me.t1,me.t2` | `29 · 59` |
| `Effect.checkT` | `me.lvl` | `1` |
| `Interact.move` | `me.X,me.Y,me.t_move` | `30 · 40 · 10` |
| `Mine.save` | `ret.tr` | `2` |
| `NPC.init` | `me.hidden` | `true` |

## Блок 3.06

| Метод | Наблюдения | Результат |
|---|---|---|
| `Pers.Pers` | `me.hardcore,me.xpNext,me.weaponSkills.length,me.skill_ids.0.id` | `true · 3000 · 8 · xml:a` |
| `Pers.setInvParameters` | `ret` | `undefined` |
| `Pers.traumaParameters` | `me.spellsPoss,me.isDJ` | `0 · 0` |

## Блок 3.07

| Метод | Наблюдения | Результат |
|---|---|---|
| `Unit.addVisual` | `me.trigDis` | `false` |
| `Unit.exterminate` | `me.disabled,me.sost,me.levitPoss,me.radioactiv` | `true · 4 · false · 0` |
| `Unit.findGrenades` | `ret` | `false` |
| `Unit.findLevit` | `ret` | `false` |
| `Unit.initBlit` | `me.visBmp.x,me.visBmp.y` | `-6 · -4` |
| `Unit.initIco` | `me.arrIcos.length` | `0` |
| `Unit.remVisual` | `me.hpbar.parent,me.hpbar` | `null · @MovieClip` |
| `Unit.setCel` | `me.celX,me.celY,me.celDX,me.celDY` | `150 · 200 · 30 · 30` |
| `Unit.setHero` | `me.hero,me.xp,me.hp,me.maxhp,me.dam` | `0 · 0 · 100 · 100 · 0` |
| `Unit.unsit` | `me.isSit,me.scY` | `false · 70` |

## Блок 3.08

| Метод | Наблюдения | Результат |
|---|---|---|
| `UnitAIRobot.save` | `ret.tr` | `2` |
| `UnitBloat.save` | `ret.tr` | `2` |
| `UnitBossRaider.save` | `ret.tr` | `2` |
| `UnitBossUltra.save` | `ret.tr` | `2` |
| `UnitCaptive.save` | `ret.tr` | `2` |
| `UnitDamager.save` | `ret.tr` | `s:2` |
| `UnitPonPon.save` | `ret.tr` | `2` |
| `UnitTrap.save` | `ret.rearm` | `true` |
| `UnitTrigger.save` | `ret.status` | `2` |
| `UnitTurret.save` | `ret.tr` | `2` |
| `UnitZombie.save` | `ret.tr` | `2` |
| `UnitZombie.vykop` | `me.aiState,me.aiSpok,me.Y1,me.levitPoss` | `3 · 50 · 156 · true` |

## Блок 3.09

| Метод | Наблюдения | Результат |
|---|---|---|
| `UnitAlicorn.findBox` | `ret` | `null` |
| `UnitAlicorn.save` | `ret.tr` | `2` |
| `UnitAlicorn.visDetails` | `ret` | `undefined` |
| `UnitBossAlicorn.findBox` | `ret` | `null` |
| `UnitBossAlicorn.setWeaponPos` | `me.weaponX,me.weaponY,me.weaponR` | `121 · 222 · 3` |

## Блок 3.10

| Метод | Наблюдения | Результат |
|---|---|---|
| `UnitDron.forces` | `me.dx,me.dy` | `4.47213595499958 · 2.23606797749979` |
| `UnitDron.save` | `ret.tr` | `2` |
| `UnitGutsy.forces` | `me.dx,me.dy` | `8.399999999999999 · 3.7799999999999994` |
| `UnitNecros.forces` | `me.dx,me.dy` | `7.6800000000000015 · 3.8400000000000007` |
| `UnitPet.forces` | `me.dx,me.dy` | `9.600000000000001 · 4.800000000000001` |
| `UnitPet.visCelUnit` | `ret` | `true` |
| `UnitPet.visDetails` | `w.gui.pet.visible` | `false` |
| `UnitSpectre.command` | `me.vis.visible` | `true` |
| `UnitSpectre.forces` | `me.dx,me.dy` | `9.600000000000001 · 4.800000000000001` |
| `UnitSpriteBot.forces` | `me.dx,me.dy` | `11.399999999999999 · 5.699999999999999` |
| `UnitVortex.forces` | `me.dx,me.dy` | `11.399999999999999 · 5.699999999999999` |

## Блок 3.11

| Метод | Наблюдения | Результат |
|---|---|---|
| `UnitEncl.animate` | `me.animState,a.f` | `s:stay · 1` |
| `UnitEqd.animate` | `me.animState,a.f` | `s:run · 1` |
| `UnitHellhound.animate` | `me.animState,a.f` | `s:polz · 1` |
| `UnitHellhound.look` | `ret` | `20` |
| `UnitProtect.animate` | `me.animState,a.f` | `s:stay · 1` |
| `UnitRaider.animate` | `me.animState,a.f` | `s:stay · 1` |
| `UnitRaider.save` | `ret.tr` | `2` |
| `UnitRaider.setWeaponPos` | `me.weaponX,me.weaponY` | `121 · 222` |
| `UnitRanger.animate` | `me.animState,a.f` | `s:fall · 1` |

## Блок 3.12

| Метод | Наблюдения | Результат |
|---|---|---|
| `UnitPlayer.anim` | `me.animOff,me.work,me.t_work` | `false · s: · 0` |
| `UnitPlayer.dropTeleObj` | `me.teleObj` | `null` |
| `UnitPlayer.lookInvis` | `ret` | `false` |
| `UnitPlayer.setWeaponPos` | `me.weaponX,me.weaponY` | `150 · 200` |
| `UnitPlayer.sndFall` | `ret` | `undefined` |
| `UnitPlayer.sndStep` | `ret` | `undefined` |

## Блок 3.13

| Метод | Наблюдения | Результат |
|---|---|---|
| `Bullet.err` | `ret` | `s:Error bullet ??? ???` |
| `Bullet.setNull` | `me.loc.lastObj` | `null` |
| `MagSymbol.err` | `ret` | `null` |
| `MagSymbol.setNull` | `me.loc.lastObj` | `null` |
| `Trasser.trass` | `me.X,me.Y,me.dx,me.dy` | `10 · 20 · 2 · 1` |
| `WClub.addVisual` | `me.loc` | `@Location` |
| `WClub.crash` | `me.quakeX,me.quakeY` | `-3 · -4` |
| `WClub.remVisual` | `me.visvzz.parent,me.visvzz` | `null · @MovieClip` |
| `WClub.weaponAttack` | `me.combo,me.powerMult` | `0 · 1` |
| `WThrow.setNull` | `ret` | `undefined` |
| `Weapon.isLine` | `ret` | `true` |
| `Weapon.setAmmo` | `me.ammo,me.ammoPier,me.ammoDamage,me.ammoHP` | `s:test · 3 · 2 · 4` |
| `Weapon.setPers` | `me.weaponSkill,me.consMult` | `2 · 1` |
