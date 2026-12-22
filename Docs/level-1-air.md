# Уровень 1 · сравнение 461 метода с AIR

[Результаты и ограничения](level-1-results.md) · [Сценарии](../tools/air_cases.txt) · [Генератор](../tools/air_matrix.py)

Одна строка соответствует одному совпавшему сценарию. В столбце наблюдений ret означает результат вызова, me — получатель. Для объектов без выбранных полей проверяется имя класса. Пустое тело означает, что в AS3 метод не содержит инструкций исходного кода. Для undefined проверено завершение вызова, дополнительные эффекты не подтверждены.

## Блок 1.05

| Метод | Наблюдения |
|---|---|
| Location.addEnSpawn | me.enspawn.length,me.enspawn.0.x,me.enspawn.0.y |
| Location.addPlayer | me.gg,me.units.length |
| Location.addSignPost | me.signposts.length,me.signposts.0.x,me.signposts.0.y |
| Location.budilo | undefined |
| Location.collisionUnit | ret |
| Location.drawMapObj | pixel |
| Location.electroCheck | me.electroDam |
| Location.getAbsTile | ret.phis |
| Location.getTile | ret.phis |
| Location.insKontur | ret |
| Location.isAct | ret |
| Location.lighting2 | me.relight_t |
| Location.mainFrame | undefined |
| Location.newGrenade | me.grenades.0 |
| Location.randomCid | ret |
| Location.randomUnit | ret |
| Location.remGrenade | me.grenades.0,me.grenades.length |
| Location.resetUnits | me.units.length |
| Location.robocellActivate | me.objs.length |
| Location.setKolEn | me.kolEn.2 |
| Location.setNoObj | t.place |
| Location.showSign | me.sign_vis |
| Location.testTile | ret |
| Location.uslBontur | ret |
| Location.uslKontur | ret |
| Location.uslPontur | ret |

## Блок 1.06

| Метод | Наблюдения |
|---|---|
| Box.addVisual | v.numChildren |
| Box.attDoor | me.loc.units.length |
| Box.attMoln | me.loc.units.length |
| Box.checkShelf | ret |
| Box.collisionTile | ret |
| Box.forces | me.dx,me.dy |
| Box.remVisual | me.vis.parent,me.shad.parent |
| Box.runVis | me.shad.x,me.shad.y,me.vis.x,me.vis.y |
| CheckPoint.addVisual | v.numChildren |
| Loot.checkShelf | ret |
| Loot.shine | me.vis.numChildren |
| Probation.checkAllCon | ret |
| Probation.resetWave | me.onWave,u.disabled,u.sost |
| Trap.addVisual | v.numChildren |

## Блок 1.07

| Метод | Наблюдения |
|---|---|
| Interact.getChance | ret |
| Interact.moveTo | me.moveSt,me.t_move |
| Interact.off | me.stateText,me.active,me.lock |
| Interact.receipt | me.saveLoot |
| Interact.save | o.lock,o.lockLevel |
| Item.getMultPrice | ret |
| Item.getPrice | me.price |
| Item.itemTip | me.xml,me.tip |
| Item.save | ret.id,ret.kol |
| Item.trade | me.kol,me.bou |
| LootGen.getRandom | null |
| LootGen.init | me.arr.weapon.length,me.arr.magic.length |
| LootGen.isrnd | ret |
| NPC.landing | me.rep |
| NPC.save | ret.rep |
| NPC.setIco | me.owner.ico.currentFrame |
| NPC.setInter | me.inter.t_action |
| NPC.trig | ret |
| Script.analiz | me.onTimer |
| Vendor.reset | me.kolBou |

## Блок 1.08

| Метод | Наблюдения |
|---|---|
| Armor.needComp | ret |
| Armor.setArmor | me.owner.armor |
| Coord.rndOpened | me.opened.1,me.opened.3 |
| Invent.addAllAmmo | a.kol |
| Invent.checkKol | ret |
| Invent.getKolAmmos | me.ammos.x |
| Invent.getMed | ret |
| Invent.plusItem | me.items.money.kol |
| Invent.save | ret.cAmulId,ret.cSpellId,ret.weapons.length |
| Invent.takeScript | undefined |
| Pers.checkHP | me.headHP,me.torsHP,me.legsHP,me.bloodHP,me.manaHP |
| Pers.defaultParams | me.gg.maxhp,me.maxOd |
| Pers.dopusk | ret |
| Pers.getLockMaster | ret |
| Pers.getLockTip | ret |
| Pers.getPostSkLevel | ret |
| Pers.getSkBonus | ret |
| Pers.getSkLevel | ret |
| Pers.healAll | me.headHP,me.torsHP,me.legsHP,me.bloodHP,me.manaHP |
| Pers.setAllSt | me.headSt,me.torsSt,me.legsSt,me.bloodSt,me.manaSt |
| Pers.setBegFactor | me.factor.x.0.id,me.factor.x.0.res |
| Pers.setFactor | me.factor.x.0.id,me.factor.x.0.val |
| Pers.setGlobalDif | me.begHP,me.lvlHP,me.organMult,me.dieDamage,me.critHeal |
| Pers.setPonpon | b.tors.currentFrame |
| Pers.setRoboowl | me.owlhp |
| Pers.skillIsPost | ret |
| Pers.xpProgress | ret |
| Pers.xpProgress06 | ret |

## Блок 1.09

| Метод | Наблюдения |
|---|---|
| Unit.animate | пустое тело |
| Unit.blit | me.blitRect.x,me.blitRect.y |
| Unit.checkShelf | ret |
| Unit.checkTrig | ret |
| Unit.collisionTile | ret |
| Unit.control | пустое тело |
| Unit.dopTest | ret |
| Unit.emergence | me.t_emerg,me.max_emerg |
| Unit.err | ret |
| Unit.hack | пустое тело |
| Unit.incStat | w.game.triggers.frag_ant |
| Unit.isMeet | ret |
| Unit.isNoResBoss | ret |
| Unit.isrnd | ret |
| Unit.listen | ret |
| Unit.otbros | me.dx,me.dy |
| Unit.otryv | me.fixed |
| Unit.remEffect | me.effects.length |
| Unit.run2 | me.X,me.Y,me.dx,me.dy |
| Unit.setHeroVulners | me.vulner.8 |
| Unit.setHpbarPos | me.hpbar.x,me.hpbar.y |
| Unit.setLevel | me.level,me.hp,me.maxhp |
| Unit.setPunchWeaponPos | p.X,p.Y,p.rot |
| Unit.setSkillParam | me.hp |
| Unit.setVisPos | me.vis.x,me.vis.y |
| Unit.setWeaponPos | me.weaponX,me.weaponY |
| Unit.sit | me.isSit |
| Unit.sndFall | пустое тело |
| VirtualUnit.udarBox | ret |
| VirtualUnit.udarUnit | ret |

## Блок 1.10

| Метод | Наблюдения |
|---|---|
| Effect.getXmlParam | me.t,me.post,me.postBad,me.del,me.him |
| Effect.visEff | me.owner.vis.inh.visible |
| Mine.setVis | me.vis.visible |
| Spell.cast_cryst | me.est |
| Spell.cast_mshit | me.owner.shithp |
| Spell.step | me.t_culd |
| UnitPlayer.castSpell | пустое тело |
| UnitPlayer.clearAddictions | me.pers.addictions.0 |
| UnitPlayer.controlOn | me.ggControl,me.invulner,w.pip.noAct |
| UnitPlayer.endAllEffect | me.effects.length |
| UnitPlayer.getInvAmmo | ret |
| UnitPlayer.getStayFrame | ret |
| UnitPlayer.observation | me.obs,me.isObs |
| UnitPlayer.otbrosTele | me.mana |
| UnitPlayer.raddamage | me.drad |
| UnitPlayer.refreshVis | me.levitFilter1.color,me.teleFilter.color |
| UnitPlayer.setFilters | me.vis.alpha |
| UnitPlayer.setPunchWeaponPos | p.X,p.Y,p.rot |
| UnitPlayer.setSpeeds | me.walkSpeed,me.runSpeed |
| UnitPlayer.spellDisact | me.ctr.keyDef |
| UnitPlayer.stopAnim | undefined |
| UnitPlayer.testFunction | w.godMode |
| UnitPlayer.throwForceRelat | ret |
| UnitPlayer.unlurk | me.t_work,me.work,me.lurked |
| UnitPon.weaponLevit | me.currentWeapon.vis.filters.length |
| UnitPonPon.animate | пустое тело |

## Блок 1.11

| Метод | Наблюдения |
|---|---|
| Weapon.addVisual2 | v.numChildren |
| Weapon.animate | me.vis.x,me.vis.y,me.vis.scaleX |
| Weapon.attackPos | ret |
| Weapon.avail | ret |
| Weapon.crash | пустое тело |
| Weapon.detonator | ret |
| Weapon.err | ret |
| Weapon.getAmmoParam | me.holder,me.rashod,me.reload,me.recharg,me.mana |
| Weapon.getBulXY | me.bulX,me.bulY |
| Weapon.getCharParam | me.maxhp,me.damage,me.damageExpl,me.rapid,me.pier |
| Weapon.getDopParam | me.visionMult,me.dopEffect,me.dopDamage,me.dopCh,me.probiv |
| Weapon.getPhisParam | me.mass,me.drot,me.drot2,me.recoil,me.speed |
| Weapon.getSndParam | me.sndShoot,me.sndShoot_n,me.sndReload,me.sndHit,me.sndPrep |
| Weapon.getVisParam | me.svisv,me.tipDecal,me.shell,me.spring,me.bulAnim |
| Weapon.repair | me.hp |
| Weapon.resultDamage | ret |
| Weapon.resultPrec | ret |
| Weapon.resultRapid | ret |
| Weapon.setBullet | b.tipDamage,b.tipDecal,b.otbros |
| Weapon.status | ret |

## Блок 1.12

| Метод | Наблюдения |
|---|---|
| Bullet.accuracy | ret |
| Bullet.udar | ret,me.parr.length |
| SmartBullet.setCel | me.cel,me.manevr |
| WClub.animate | me.vis.x,me.vis.y |
| WClub.resultDamage | ret |
| WClub.resultRapid | ret |
| WKick.animate | пустое тело |
| WKick.attack | ret |
| WMagic.animate | me.vis.x,me.vis.y |
| WMagic.resultDamage | ret |
| WMagic.resultPrec | ret |
| WPaint.animate | me.vis.x,me.vis.y |
| WPunch.animate | пустое тело |
| WPunch.attack | ret |
| WThrow.detonator | ret |
| WThrow.getAmmo | ret,me.kolAmmo |
| WThrow.getRot | ret |
| WThrow.getVel | ret |
| WThrow.reloadWeapon | пустое тело |

## Блок 1.13

| Метод | Наблюдения |
|---|---|
| UnitAlicorn.castNomater | me.t_nomater,me.t_gotov |
| UnitAlicorn.dropTeleObj | u.levit,me.teleObj |
| UnitAlicorn.jump | me.dx,me.dy,me.isFly,me.isLaz |
| UnitAlicorn.setWeaponPos | me.weaponX,me.weaponY |
| UnitAlicorn.superSilaVse | me.superInvis |
| UnitAlicorn.upTeleObj | me.teleObj |
| UnitAnt.jump | me.dx,me.dy,me.isFly,me.isLaz |
| UnitAnt.setVisPos | me.vis.x,me.vis.y |
| UnitBat.animate | me.animState,me.vis.osn.rotation |
| UnitBloat.animate | пустое тело |
| UnitBloatEmitter.setNull | me.disabled |
| UnitBloatEmitter.setVisPos | me.vis.x,me.vis.y |
| UnitCaptive.animate | пустое тело |
| UnitFish.animate | me.animState,me.vis.osn.rotation |
| UnitFish.jump | me.dx,me.dy,me.isFly,me.isLaz |
| UnitHellhound.jump | me.dx,me.dy,me.isFly,me.isLaz |
| UnitMerc.setVisPos | me.vis.x,me.vis.y |
| UnitMonstrik.jump | me.dx,me.dy,me.isFly,me.isLaz |
| UnitMsp.animate | me.animState,me.vis.osn.rotation |
| UnitMsp.jump | me.dx,me.dy,me.isFly,me.isLaz |
| UnitMsp.setLevel | me.level,me.hp,me.maxhp |
| UnitMsp.setVisPos | me.vis.x,me.vis.y |
| UnitNPC.animate | me.animState,me.vis.osn.rotation |
| UnitNPC.hide | me.inter.active |
| UnitPet.setLevel | me.level,me.hp,me.maxhp |
| UnitPet.setWeaponPos | me.weaponX,me.weaponY |
| UnitRaider.jump | me.dx,me.dy,me.isFly,me.isLaz |
| UnitSlime.setVis | me.vis.visible,me.vis.alpha |
| UnitSlime.setVisPos | me.vis.x,me.vis.y |
| UnitSpectre.animate | me.animState,me.vis.osn.rotation |
| UnitSpectre.udarBullet | ret |
| UnitZombie.command | me.digger,me.aiState,me.aiTCh |
| UnitZombie.jump | me.dx,me.dy,me.isFly,me.isLaz |
| UnitZombie.setWeaponPos | me.weaponX,me.weaponY |
| UnitZombie.superSilaVse | me.super_on,me.teleUnit |
| UnitZombie.zakop | me.aiState,me.scY,me.invis,me.ear |

## Блок 1.14

| Метод | Наблюдения |
|---|---|
| UnitAIRobot.jump | me.dx,me.dy,me.isFly,me.isLaz |
| UnitDamager.setCel | пустое тело |
| UnitDamager.setLevel | me.inter.needSkillLvl |
| UnitDamager.setVis | me.vis.visible,me.vis.alpha |
| UnitDestr.setLevel | пустое тело |
| UnitDron.animate | me.br,me.vis.osn.rotation |
| UnitDron.setWeaponPos | me.weaponX,me.weaponY |
| UnitEqd.setWeaponPos | me.weaponX,me.weaponY |
| UnitGutsy.jump | me.dx,me.dy,me.isFly,me.isLaz |
| UnitGutsy.setWeaponPos | me.weaponX,me.weaponY |
| UnitMWall.addVisual | v.numChildren |
| UnitMWall.visDetails | пустое тело |
| UnitProtect.jump | me.dx,me.dy,me.isFly,me.isLaz |
| UnitProtect.setWeaponPos | me.weaponX,me.weaponY |
| UnitRobobrain.animate | me.animState,me.vis.osn.rotation |
| UnitRobobrain.setWeaponPos | me.weaponX,me.weaponY |
| UnitRoller.animate | me.animState,me.vis.osn.rotation |
| UnitRoller.jump | me.dx,me.dy,me.isFly,me.isLaz |
| UnitRoller.setVisPos | me.vis.x,me.vis.y |
| UnitScythe.animate | me.vis.osn.rotation,me.dr |
| UnitScythe.forces | пустое тело |
| UnitScythe.getNapr | me.napr |
| UnitSentinel.animate | me.animState,me.vis.osn.rotation |
| UnitSentinel.jump | me.dx,me.dy,me.isFly,me.isLaz |
| UnitSentinel.setWeaponPos | me.weaponX,me.weaponY |
| UnitSpriteBot.animate | пустое тело |
| UnitSpriteBot.setWeaponPos | me.weaponX,me.weaponY |
| UnitSpriteBot.zlo | me.vis.osn.rotation |
| UnitTransmitter.setVisPos | me.vis.x,me.vis.y |
| UnitTrap.setVis | me.vis.visible,me.vis.alpha |
| UnitTrigger.areaTest | ret |
| UnitTrigger.setArea | me.ax1,me.ax2,me.ay1,me.ay2 |
| UnitTrigger.setLevel | me.level,me.hp,me.maxhp |
| UnitTrigger.setVis | me.vis.visible,me.vis.alpha |
| UnitTurret.animate | me.animState,me.vis.osn.rotation |
| UnitTurret.setLevel | me.level,me.hp,me.maxhp |
| UnitTurret.setVisPos | me.vis.x,me.vis.y |
| UnitTurret.setWeaponPos | me.weaponX,me.weaponY |
| UnitVortex.animate | me.animState,me.vis.osn.rotation |

## Блок 1.15

| Метод | Наблюдения |
|---|---|
| UnitBossAlicorn.command | me.controlOn,me.walk |
| UnitBossAlicorn.dropTeleObj | u.levit,me.teleObj |
| UnitBossAlicorn.setVisPos | me.vis.x,me.vis.y |
| UnitBossAlicorn.upTeleObj | me.teleObj |
| UnitBossDron.castShit | me.t_shit |
| UnitBossDron.command | me.controlOn,me.walk |
| UnitBossDron.setVisPos | me.vis.x,me.vis.y |
| UnitBossEncl.command | me.controlOn,me.walk |
| UnitBossEncl.setWeaponPos | me.weaponX,me.weaponY |
| UnitBossNecr.command | me.controlOn,me.walk |
| UnitBossNecr.jump | me.dx,me.dy,me.isFly,me.isLaz |
| UnitBossNecr.setVis | me.vis.visible,me.vis.alpha |
| UnitBossNecr.setWeaponPos | me.weaponX,me.weaponY |
| UnitBossRaider.animate | me.animState |
| UnitBossRaider.command | me.controlOn,me.walk |
| UnitBossRaider.jump | me.dx,me.dy,me.isFly,me.isLaz |
| UnitBossRaider.setWeaponPos | me.weaponX,me.weaponY |
| UnitBossUltra.castShit | me.t_shit |
| UnitBossUltra.command | me.controlOn,me.walk |
| UnitBossUltra.setVisPos | me.vis.x,me.vis.y |
| UnitBossUltra.setWeaponPos | me.weaponX,me.weaponY |
| UnitThunderHead.command | me.controlOn,me.walk |
| UnitThunderHead.dieTurret | me.reloadDiv |
| UnitThunderHead.dopTest | me.t_doptest |
| UnitThunderHead.makeNoise | пустое тело |
| UnitThunderHead.run | me.X1,me.Y1,me.X2,me.Y2 |
| UnitThunderHead.setLevel | me.level,me.hp,me.maxhp |
| UnitThunderHead.setVisPos | me.vis.x,me.vis.y |
| UnitThunderHead.vzdrzhne | me.dieTransform.greenOffset,me.dieTransform.blueOffset |
| UnitThunderTurret.animate | me.animState,me.vis.osn.rotation |
| UnitThunderTurret.makeNoise | пустое тело |
| UnitThunderTurret.mega | me.maxhp,me.hp,me.invulner |
| UnitThunderTurret.setHpbarPos | me.hpbar.x,me.hpbar.y |
| UnitThunderTurret.setLevel | me.level,me.hp,me.maxhp |
| UnitThunderTurret.setVisPos | me.vis.x,me.vis.y |
| UnitTrain.control | me.hp |
| UnitTrain.die | me.hp |
| UnitTrain.setLevel | пустое тело |
| UnitTrain.visDetails | me.hpbar.visible |

## Блок 1.16

| Метод | Наблюдения |
|---|---|
| Res.advText | ret |
| Res.formatText | ret |
| Res.gameTime | ret |
| Res.getClass | null |
| Res.getDate | ret |
| Res.getVis | ret |
| Res.istxt | ret |
| Res.lpName | ret |
| Res.namesArr | ret.length,ret.0 |
| Res.numb | ret |
| Res.rainbow | ret |
| Res.repText | ret |
| Snd.initSnd | me.inited |
| Snd.loadMusic | w.musicKol |
| Snd.musicLoaded | w.musicLoaded |
| Snd.onIOError | пустое тело |
| Snd.pan | ret |
| Snd.playMusic | me.musicName |
| Snd.ps | null |
| Snd.pshum | me.shumArr.test.maxVol |
| Snd.resLoaded | me.resSounds.n |
| Snd.resetShum | пустое тело |
| Snd.save | ret.globalVol,ret.stepVol,ret.musicVol |
| Snd.stopMusic | undefined |

## Блок 1.17

| Метод | Наблюдения |
|---|---|
| BackObj.onoff | me.frame |
| Displ.anim | me.t_anim,me.t_klip |
| Grafon.allProgress | me.progressLoad |
| Grafon.createCursor | undefined |
| Grafon.decal | me.m |
| Grafon.drawSats | undefined |
| Grafon.getObj | ret.id |
| Grafon.gwall | undefined |
| Grafon.onSats | me.visSats.visible,me.visObjs.2.visible |
| Grafon.paint | me.brPoint.x,me.brPoint.y,me.brRect.right,me.brRect.bottom |
| Grafon.setFonSize | me.visFon.x,me.visFon.y |
| Grafon.setLight | me.lightBmp.width |
| Grafon.setMCT | b.c1.currentFrame,b.c2.currentFrame,b.c3.currentFrame,b.c4.currentFrame |
| Grafon.specEffect | me.visual.filters.length |
| Grafon.warShadow | me.visLight.blendMode |
| Part.Part | me.liv,me.mliv,me.brake |
| Part.blit | me.blitRect.x |
| Part.initVis | me.vis.x,me.vis.y,me.vis.cacheAsBitmap |

## Блок 1.18

| Метод | Наблюдения |
|---|---|
| Consol.off | me.visoff |
| Ctr.checkKey | k.a1,k.a2 |
| Ctr.clearAll | me.keyLeft,me.keyRight,me.keyJump,me.keyAttack,me.keySit |
| Ctr.gotoDef | me.keyObj.length |
| Ctr.onKeyboardUpEvent | me.keyDowns.65 |
| Ctr.onMiddleMouseUp1 | me.keyLeft |
| Ctr.onMouseMove1 | w.cam.celX,w.cam.celY |
| Ctr.onMouseUp1 | me.keyLeft |
| Ctr.onRightMouse | пустое тело |
| Ctr.onRightMouseUp1 | me.keyLeft |
| Ctr.permissKey | ret |
| Ctr.requestKey | me.setkeyOn,me.setkeyRequest,me.setkeyFun |
| Ctr.requestOk | me.setkeyOn,me.setkeyRequest |
| Ctr.retKey | ret |
| Ctr.save | ret.0.a1,ret.0.a2 |
| Ctr.setKeyboard | me.KeyboardA,me.KeyboardZ,me.KeyboardW,me.KeyboardQ |
| Ctr.step | me.kR_t,me.kL_t,me.kD_t |
| Ctr.updateKeys | me.keys.65.id,me.keys.42.id |

## Блок 1.19

| Метод | Наблюдения |
|---|---|
| Appear.chBut | a.fEye |
| Appear.changeHair1 | a.visHair1 |
| Appear.funcOff | me.vis.butOk.visible |
| Appear.funcOn | me.vis.butOk.visible |
| Appear.setColors | me.vis.checkHair1.selected |
| Appear.setRGB | me.vis.nRed.text,me.vis.nBlue.text |
| GUI.allOff | me.active,me.vis.hpBar.visible |
| GUI.diflock | ret |
| GUI.hpBarBoss | me.vis.hpbarboss.visible |
| GUI.hpBarOnOff | me.vis.hpBar.visible,me.vis.manaBar.visible |
| GUI.remStr | me.kolStr |
| GUI.resizeScreen | me.screenX,me.screenY,me.vis.textWeapon.y,me.vis.info.x |
| GUI.scrollClick | w.ctr.active,w.ctr.keyPressed |
| GUI.setEffects | me.effIsVis |
| GUI.setHolder | me.holder.htmlText |
| GUI.setHp | me.vis.hpBar.hp.scaleX,me.vis.hpBar.healhp.scaleX,me.hp.text |
| GUI.setOd | me.t_od,me.vis.odBar.bar.scaleX |
| GUI.setOtstup | me.vitem.y,me.vis.textItem.y,me.vis.textMana.y |
| GUI.setSats | me.vis.sats.visible |
| GUI.setStatus | me.vis.status.visible |
| GUI.setXp | me.vis.xpBar.xp.scaleX |
| Sats.drawUnit | ret.scaleX,ret.scaleY,u.hpbar.visible |
| Sats.getReady | ret |
| Sats.mOut | trigger.filters.length |
| Sats.mOver | trigger.filters.length |
| Sats.offUnits | me.units.length,u.vis.visible |
| SatsCel.run | me.vis.x,me.vis.y |
| Stand.itemOut | me.info.visible |
| Stand.resizeScreen | me.vis.x,me.vis.y |
| Stand.setButtons | me.buttons.length |
| Stand.showWeapon | b.weapon.visible,b.weapon2.visible,b.goldstar.visible |

## Блок 1.20

| Метод | Наблюдения |
|---|---|
| PipBuck.assignKey | undefined |
| PipBuck.helpShow | me.vishelp.visible |
| PipBuck.helpUnshow | me.vishelp.visible |
| PipBuck.massShow | me.vishelp.visible |
| PipBuck.massUnshow | me.vishelp.visible |
| PipBuck.med | ret |
| PipBuck.resizeScreen | me.vis.x,me.vis.y |
| PipBuck.ritem3 | me.ritems.0.visible |
| PipBuck.setArmor | me.ArmorId,me.hideMane |
| PipBuck.setButtons | me.kolPages |
| PipPage.addVar | ret |
| PipPage.blue | ret |
| PipPage.checkCat | ret |
| PipPage.checkQuest | ret |
| PipPage.itemClick | пустое тело |
| PipPage.itemRightClick | пустое тело |
| PipPage.mass | ret |
| PipPage.pink | ret |
| PipPage.red | ret |
| PipPage.scroll | пустое тело |
| PipPage.selCat | me.curTip |
| PipPage.setButtons | me.page2 |
| PipPage.setSigns | me.signs.length,me.signs.0 |
| PipPage.setStatItem | пустое тело |
| PipPage.setStyle | f.styleSheet |
| PipPage.setSubPages | пустое тело |
| PipPage.statInfo | пустое тело |
| PipPage.step | пустое тело |
| PipPage.yel | ret |

## Блок 1.21

| Метод | Наблюдения |
|---|---|
| PipPageInfo.funCenter | me.visMap.vmap.x,me.visMap.vmap.y |
| PipPageInfo.funWMapClick | trigger.name |
| PipPageInfo.funWMapOver | пустое тело |
| PipPageInfo.getParam | ret |
| PipPageInfo.isKol | ret |
| PipPageInfo.onMouseDown | me.visMap.vmap.x |
| PipPageInfo.setMapSize | me.mapScale,me.visMap.vmap.x,me.visMap.vmap.y,me.plTag.x |
| PipPageInv.step | me.over_t |
| PipPageMed.setStatItem | b.id.text,b.price.text,b.hpbar.bar.scaleX |
| PipPageOpt.selectHandler | имя файла и число прочитанных байтов |
| PipPageOpt.setVisKey | v.txt.text |
| PipPageStat.unselSkill | s.lvl,me.skillPoint |
| PipPageVault.checkAmmo | ret |
| PipPageVault.nsClick | stopped |
| PipPageVend.nsClick | stopped |
| PipPageVend.unselBuy | o.bou,me.vend.kolBou |
| PipPageWork.setStatItem | b.id.text,b.hp.text,b.alpha |

## Блок 1.22

| Метод | Наблюдения |
|---|---|
| MainMenu.funAboutOk | me.mm.dialAbout.visible |
| MainMenu.funOut | trigger.fon.scaleX,trigger.fon.alpha |
| MainMenu.funOver | trigger.fon.scaleX,trigger.fon.alpha |
| MainMenu.infoMode | me.mm.dialNew.modeinfo.htmlText |
| MainMenu.log | me.mm.loading.text |
| MainMenu.mainLoadOff | me.mm.dialLoad.visible,me.animOn |
| MainMenu.mainMenuOn | me.active |
| MainMenu.mainNewOff | me.mm.dialNew.visible |
| MainMenu.selectHandler | имя файла и число прочитанных байтов |
| MainMenu.setLangButtons | me.butsLang.length |
| MainMenu.setMainButton | b.txt.text,b.glow.text,b.txt.visible |
| MainMenu.setScrollInfo | me.mm.info.scroll.maxScrollPosition |
| MainMenu.showButtons | me.mm.butOpt.visible,me.mm.lang.visible,me.mm.butAbout.visible |
| MainMenu.updNewMode | me.newGameDif |
| World.consolOnOff | me.onConsol,me.consol.vis.visible |
| World.cur | me.ccur |
| World.gc | undefined |
| World.getLoadScreen | ret |
| World.getSave | null |
| World.initLangs | me.kolLangs,me.langDef |
| World.offLoadScreen | me.vwait.visible,me.clickReq |
| World.possiblyOut | ret |
| World.quake | me.cam.quakeX,me.cam.quakeY |
| World.roomsLoadOk | me.allLandsLoaded |
| World.textsLoadOk | me.textLoaded |
| World.time___metr | d1 = d2 в интервале измерения |
| World.waitLoadClick | me.vwait.story.lmb.visible |
