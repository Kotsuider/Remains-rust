# Уровень 1 · план переноса

[Карта методов](porting-levels.md#level-1) · [Реализации](porting-map.md) · [План блоков](../tools/level_one.py)

Флажок означает наличие реализации. Все 525 методов уровня 1 перенесены в идиоматичный Rust (64 в `remains-data`/`remains-import`/`remains-sim`, 461 в [remains-logic::native](../crates/remains-logic/src/native/mod.rs)). Модуль `generated/` сохранён как эталон для дифференциальных тестов эквивалентности. Обращения к платформе и классам следующих уровней требуют обработчика. В клиенте часть методов имеет отдельную реализацию.

Для всех 525 методов есть Rust-код. Подробности подключения и границы проверки приведены в [отчёте по уровню 1](level-1-results.md). Номер блока определяет порядок работы внутри уровня.

| Блок | Подсистема | Всего | Вручную | Сгенерировано | Частично | Без кода |
|---|---|---:|---:|---:|---:|---:|
| [1.01](#block-1) | Кампания и задания | 16 | 16 | 0 | 0 | 0 |
| [1.02](#block-2) | Кадры, камера и загрузка | 6 | 6 | 0 | 0 | 0 |
| [1.03](#block-3) | Базовые объекты | 27 | 27 | 0 | 0 | 0 |
| [1.04](#block-4) | Тайлы и комнаты | 14 | 14 | 0 | 0 | 0 |
| [1.05](#block-5) | Локации | 27 | 27 | 0 | 0 | 0 |
| [1.06](#block-6) | Объекты локации | 14 | 14 | 0 | 0 | 0 |
| [1.07](#block-7) | Предметы и торговля | 20 | 20 | 0 | 0 | 0 |
| [1.08](#block-8) | Инвентарь и характеристики | 28 | 28 | 0 | 0 | 0 |
| [1.09](#block-9) | Общая логика юнитов | 30 | 30 | 0 | 0 | 0 |
| [1.10](#block-10) | Игрок и способности | 26 | 26 | 0 | 0 | 0 |
| [1.11](#block-11) | Оружие | 20 | 20 | 0 | 0 | 0 |
| [1.12](#block-12) | Снаряды и специальные атаки | 19 | 19 | 0 | 0 | 0 |
| [1.13](#block-13) | Персонажи и существа | 36 | 36 | 0 | 0 | 0 |
| [1.14](#block-14) | Роботы и механизмы | 39 | 39 | 0 | 0 | 0 |
| [1.15](#block-15) | Боссы и поезд | 39 | 39 | 0 | 0 | 0 |
| [1.16](#block-16) | Ресурсы и звук | 24 | 24 | 0 | 0 | 0 |
| [1.17](#block-17) | Графика | 18 | 18 | 0 | 0 | 0 |
| [1.18](#block-18) | Ввод и консоль | 18 | 18 | 0 | 0 | 0 |
| [1.19](#block-19) | Интерфейс и SATS | 31 | 31 | 0 | 0 | 0 |
| [1.20](#block-20) | PipBuck | 29 | 29 | 0 | 0 | 0 |
| [1.21](#block-21) | Разделы PipBuck | 17 | 17 | 0 | 0 | 0 |
| [1.22](#block-22) | Меню и мир | 27 | 27 | 0 | 0 | 0 |
| | **Итого** | 525 | 525 | 0 | 0 | 0 |

После переноса проверяем рабочую область и сценарии клиента. В AIR сравниваем начальные данные, изменения состояния, события и результаты сохранения по блокам. Для случайных веток задаём одинаковые входные значения. Проверки отрисовки и звука фиксируем отдельно от проверок логики.

<a id="block-1"></a>

## 1.01 · Кампания и задания

Состояние мира, переходы, триггеры, счётчики и сохранение заданий.

- [x] `fe.loc.Game.Encounter`
- [x] `fe.loc.Game.Game`
- [x] `fe.loc.Game.addLimit`
- [x] `fe.loc.Game.addNote`
- [x] `fe.loc.Game.beginGame`
- [x] `fe.loc.Game.checkTravel`
- [x] `fe.loc.Game.getLimit`
- [x] `fe.loc.Game.setTrigger`
- [x] `fe.loc.Game.upLandLevel`
- [x] `fe.loc.LandAct.calcProbs`
- [x] `fe.loc.LandAct.load`
- [x] `fe.loc.LandAct.save`
- [x] `fe.loc.Quest.inc`
- [x] `fe.loc.Quest.isResult`
- [x] `fe.loc.Quest.save`
- [x] `fe.loc.Quest.showSub`

<a id="block-2"></a>

## 1.02 · Кадры, камера и загрузка

Кадры анимации, экранные координаты, прогресс и ошибки загрузки.

- [x] `fe.serv.BlitAnim.restart`
- [x] `fe.serv.BlitAnim.setStab`
- [x] `fe.serv.BlitAnim.step`
- [x] `fe.inter.Camera.setKoord`
- [x] `fe.TextLoader.funProgress`
- [x] `fe.loc.LandLoader.ioErrorHandler`

<a id="block-3"></a>

## 1.03 · Базовые объекты

Координаты, границы, видимость и состояние объектов.

- [x] `fe.Pt.addVisual`
- [x] `fe.Pt.remVisual`
- [x] `fe.Pt.setNull`
- [x] `fe.Pt.step`
- [x] `fe.Obj.Obj`
- [x] `fe.Obj.areaTest`
- [x] `fe.Obj.bindMove`
- [x] `fe.Obj.checkStay`
- [x] `fe.Obj.command`
- [x] `fe.Obj.copy`
- [x] `fe.Obj.die`
- [x] `fe.Obj.getRasst2`
- [x] `fe.Obj.locout`
- [x] `fe.Obj.norma`
- [x] `fe.Obj.save`
- [x] `fe.Obj.setArmor`
- [x] `fe.Obj.setColor`
- [x] `fe.Obj.setEye`
- [x] `fe.Obj.setHair`
- [x] `fe.Obj.setMorda`
- [x] `fe.Obj.setVisState`
- [x] `fe.Obj.setVisible`
- [x] `fe.Obj.udarBullet`
- [x] `fe.loc.Area.save`
- [x] `fe.loc.Area.setSize`
- [x] `fe.loc.Bonus.save`
- [x] `fe.loc.Bonus.setSize`

<a id="block-4"></a>

## 1.04 · Тайлы и комнаты

Шаблоны, формы, карта, освещение тайлов и сохранение объектов.

- [x] `fe.rooms.Rooms.Rooms`
- [x] `fe.loc.Form.setForms`
- [x] `fe.loc.Tile.getMaxY`
- [x] `fe.loc.Tile.hole`
- [x] `fe.loc.Tile.inForm`
- [x] `fe.loc.Tile.mainFrame`
- [x] `fe.loc.Tile.setZForm`
- [x] `fe.loc.Tile.udar`
- [x] `fe.loc.Tile.updVisi`
- [x] `fe.loc.Land.createMap`
- [x] `fe.loc.Land.drawMap`
- [x] `fe.loc.Land.getAll`
- [x] `fe.loc.Land.prepareRooms`
- [x] `fe.loc.Land.saveObjs`

<a id="block-5"></a>

## 1.05 · Локации

Доступ к клеткам, размещение, столкновения, освещение и события комнаты.

- [x] `fe.loc.Location.addEnSpawn`
- [x] `fe.loc.Location.addPlayer`
- [x] `fe.loc.Location.addSignPost`
- [x] `fe.loc.Location.budilo`
- [x] `fe.loc.Location.collisionUnit`
- [x] `fe.loc.Location.colorFilter`
- [x] `fe.loc.Location.drawMapObj`
- [x] `fe.loc.Location.electroCheck`
- [x] `fe.loc.Location.getAbsTile`
- [x] `fe.loc.Location.getTile`
- [x] `fe.loc.Location.insKontur`
- [x] `fe.loc.Location.isAct`
- [x] `fe.loc.Location.lighting2`
- [x] `fe.loc.Location.mainFrame`
- [x] `fe.loc.Location.newGrenade`
- [x] `fe.loc.Location.randomCid`
- [x] `fe.loc.Location.randomUnit`
- [x] `fe.loc.Location.remGrenade`
- [x] `fe.loc.Location.resetUnits`
- [x] `fe.loc.Location.robocellActivate`
- [x] `fe.loc.Location.setKolEn`
- [x] `fe.loc.Location.setNoObj`
- [x] `fe.loc.Location.showSign`
- [x] `fe.loc.Location.testTile`
- [x] `fe.loc.Location.uslBontur`
- [x] `fe.loc.Location.uslKontur`
- [x] `fe.loc.Location.uslPontur`

<a id="block-6"></a>

## 1.06 · Объекты локации

Опоры, двери, добыча, контрольные точки и волны.

- [x] `fe.loc.Box.addVisual`
- [x] `fe.loc.Box.attDoor`
- [x] `fe.loc.Box.attMoln`
- [x] `fe.loc.Box.checkShelf`
- [x] `fe.loc.Box.collisionTile`
- [x] `fe.loc.Box.forces`
- [x] `fe.loc.Box.remVisual`
- [x] `fe.loc.Box.runVis`
- [x] `fe.loc.CheckPoint.addVisual`
- [x] `fe.loc.Loot.checkShelf`
- [x] `fe.loc.Loot.shine`
- [x] `fe.loc.Probation.checkAllCon`
- [x] `fe.loc.Probation.resetWave`
- [x] `fe.loc.Trap.addVisual`

<a id="block-7"></a>

## 1.07 · Предметы и торговля

Цены, шансы, условия взаимодействий, выдача и сохранение.

- [x] `fe.serv.Item.getMultPrice`
- [x] `fe.serv.Item.getPrice`
- [x] `fe.serv.Item.itemTip`
- [x] `fe.serv.Item.save`
- [x] `fe.serv.Item.trade`
- [x] `fe.serv.LootGen.getRandom`
- [x] `fe.serv.LootGen.init`
- [x] `fe.serv.LootGen.isrnd`
- [x] `fe.serv.Vendor.reset`
- [x] `fe.serv.Interact.getChance`
- [x] `fe.serv.Interact.moveTo`
- [x] `fe.serv.Interact.off`
- [x] `fe.serv.Interact.receipt`
- [x] `fe.serv.Interact.save`
- [x] `fe.serv.NPC.landing`
- [x] `fe.serv.NPC.save`
- [x] `fe.serv.NPC.setIco`
- [x] `fe.serv.NPC.setInter`
- [x] `fe.serv.NPC.trig`
- [x] `fe.serv.Script.analiz`

<a id="block-8"></a>

## 1.08 · Инвентарь и характеристики

Количество предметов, броня, навыки, опыт и здоровье.

- [x] `fe.unit.Invent.addAllAmmo`
- [x] `fe.unit.Invent.checkKol`
- [x] `fe.unit.Invent.getKolAmmos`
- [x] `fe.unit.Invent.getMed`
- [x] `fe.unit.Invent.plusItem`
- [x] `fe.unit.Invent.save`
- [x] `fe.unit.Invent.takeScript`
- [x] `fe.unit.Armor.needComp`
- [x] `fe.unit.Armor.setArmor`
- [x] `fe.unit.Pers.checkHP`
- [x] `fe.unit.Pers.defaultParams`
- [x] `fe.unit.Pers.dopusk`
- [x] `fe.unit.Pers.getLockMaster`
- [x] `fe.unit.Pers.getLockTip`
- [x] `fe.unit.Pers.getPostSkLevel`
- [x] `fe.unit.Pers.getSkBonus`
- [x] `fe.unit.Pers.getSkLevel`
- [x] `fe.unit.Pers.healAll`
- [x] `fe.unit.Pers.setAllSt`
- [x] `fe.unit.Pers.setBegFactor`
- [x] `fe.unit.Pers.setFactor`
- [x] `fe.unit.Pers.setGlobalDif`
- [x] `fe.unit.Pers.setPonpon`
- [x] `fe.unit.Pers.setRoboowl`
- [x] `fe.unit.Pers.skillIsPost`
- [x] `fe.unit.Pers.xpProgress`
- [x] `fe.unit.Pers.xpProgress06`
- [x] `fe.unit.Coord.rndOpened`

<a id="block-9"></a>

## 1.09 · Общая логика юнитов

Столкновения, состояния, уровень, эффекты и точки крепления.

- [x] `fe.unit.Unit.animate`
- [x] `fe.unit.Unit.blit`
- [x] `fe.unit.Unit.checkShelf`
- [x] `fe.unit.Unit.checkTrig`
- [x] `fe.unit.Unit.collisionTile`
- [x] `fe.unit.Unit.control`
- [x] `fe.unit.Unit.dopTest`
- [x] `fe.unit.Unit.emergence`
- [x] `fe.unit.Unit.err`
- [x] `fe.unit.Unit.hack`
- [x] `fe.unit.Unit.incStat`
- [x] `fe.unit.Unit.isMeet`
- [x] `fe.unit.Unit.isNoResBoss`
- [x] `fe.unit.Unit.isrnd`
- [x] `fe.unit.Unit.listen`
- [x] `fe.unit.Unit.otbros`
- [x] `fe.unit.Unit.otryv`
- [x] `fe.unit.Unit.remEffect`
- [x] `fe.unit.Unit.run2`
- [x] `fe.unit.Unit.setHeroVulners`
- [x] `fe.unit.Unit.setHpbarPos`
- [x] `fe.unit.Unit.setLevel`
- [x] `fe.unit.Unit.setPunchWeaponPos`
- [x] `fe.unit.Unit.setSkillParam`
- [x] `fe.unit.Unit.setVisPos`
- [x] `fe.unit.Unit.setWeaponPos`
- [x] `fe.unit.Unit.sit`
- [x] `fe.unit.Unit.sndFall`
- [x] `fe.unit.VirtualUnit.udarBox`
- [x] `fe.unit.VirtualUnit.udarUnit`

<a id="block-10"></a>

## 1.10 · Игрок и способности

Управление, движение, эффекты, магия и мины.

- [x] `fe.unit.UnitPlayer.castSpell`
- [x] `fe.unit.UnitPlayer.clearAddictions`
- [x] `fe.unit.UnitPlayer.controlOn`
- [x] `fe.unit.UnitPlayer.endAllEffect`
- [x] `fe.unit.UnitPlayer.getInvAmmo`
- [x] `fe.unit.UnitPlayer.getStayFrame`
- [x] `fe.unit.UnitPlayer.observation`
- [x] `fe.unit.UnitPlayer.otbrosTele`
- [x] `fe.unit.UnitPlayer.raddamage`
- [x] `fe.unit.UnitPlayer.refreshVis`
- [x] `fe.unit.UnitPlayer.setFilters`
- [x] `fe.unit.UnitPlayer.setPunchWeaponPos`
- [x] `fe.unit.UnitPlayer.setSpeeds`
- [x] `fe.unit.UnitPlayer.spellDisact`
- [x] `fe.unit.UnitPlayer.stopAnim`
- [x] `fe.unit.UnitPlayer.testFunction`
- [x] `fe.unit.UnitPlayer.throwForceRelat`
- [x] `fe.unit.UnitPlayer.unlurk`
- [x] `fe.unit.UnitPon.weaponLevit`
- [x] `fe.unit.UnitPonPon.animate`
- [x] `fe.unit.Effect.getXmlParam`
- [x] `fe.unit.Effect.visEff`
- [x] `fe.unit.Spell.cast_cryst`
- [x] `fe.unit.Spell.cast_mshit`
- [x] `fe.unit.Spell.step`
- [x] `fe.unit.Mine.setVis`

<a id="block-11"></a>

## 1.11 · Оружие

Параметры, боеприпасы, износ, урон, точность и темп стрельбы.

- [x] `fe.weapon.Weapon.addVisual2`
- [x] `fe.weapon.Weapon.animate`
- [x] `fe.weapon.Weapon.attackPos`
- [x] `fe.weapon.Weapon.avail`
- [x] `fe.weapon.Weapon.crash`
- [x] `fe.weapon.Weapon.detonator`
- [x] `fe.weapon.Weapon.err`
- [x] `fe.weapon.Weapon.getAmmoParam`
- [x] `fe.weapon.Weapon.getBulXY`
- [x] `fe.weapon.Weapon.getCharParam`
- [x] `fe.weapon.Weapon.getDopParam`
- [x] `fe.weapon.Weapon.getPhisParam`
- [x] `fe.weapon.Weapon.getSndParam`
- [x] `fe.weapon.Weapon.getVisParam`
- [x] `fe.weapon.Weapon.repair`
- [x] `fe.weapon.Weapon.resultDamage`
- [x] `fe.weapon.Weapon.resultPrec`
- [x] `fe.weapon.Weapon.resultRapid`
- [x] `fe.weapon.Weapon.setBullet`
- [x] `fe.weapon.Weapon.status`

<a id="block-12"></a>

## 1.12 · Снаряды и специальные атаки

Попадания, броски, ближний бой и специальные режимы.

- [x] `fe.weapon.Bullet.accuracy`
- [x] `fe.weapon.Bullet.udar`
- [x] `fe.weapon.SmartBullet.setCel`
- [x] `fe.weapon.WClub.animate`
- [x] `fe.weapon.WClub.resultDamage`
- [x] `fe.weapon.WClub.resultRapid`
- [x] `fe.weapon.WKick.animate`
- [x] `fe.weapon.WKick.attack`
- [x] `fe.weapon.WMagic.animate`
- [x] `fe.weapon.WMagic.resultDamage`
- [x] `fe.weapon.WMagic.resultPrec`
- [x] `fe.weapon.WPaint.animate`
- [x] `fe.weapon.WPunch.animate`
- [x] `fe.weapon.WPunch.attack`
- [x] `fe.weapon.WThrow.detonator`
- [x] `fe.weapon.WThrow.getAmmo`
- [x] `fe.weapon.WThrow.getRot`
- [x] `fe.weapon.WThrow.getVel`
- [x] `fe.weapon.WThrow.reloadWeapon`

<a id="block-13"></a>

## 1.13 · Персонажи и существа

Прыжки, анимация, укрытия и особенности видов.

- [x] `fe.unit.UnitAlicorn.castNomater`
- [x] `fe.unit.UnitAlicorn.dropTeleObj`
- [x] `fe.unit.UnitAlicorn.jump`
- [x] `fe.unit.UnitAlicorn.setWeaponPos`
- [x] `fe.unit.UnitAlicorn.superSilaVse`
- [x] `fe.unit.UnitAlicorn.upTeleObj`
- [x] `fe.unit.UnitAnt.jump`
- [x] `fe.unit.UnitAnt.setVisPos`
- [x] `fe.unit.UnitBat.animate`
- [x] `fe.unit.UnitBloat.animate`
- [x] `fe.unit.UnitBloatEmitter.setNull`
- [x] `fe.unit.UnitBloatEmitter.setVisPos`
- [x] `fe.unit.UnitCaptive.animate`
- [x] `fe.unit.UnitFish.animate`
- [x] `fe.unit.UnitFish.jump`
- [x] `fe.unit.UnitHellhound.jump`
- [x] `fe.unit.UnitMerc.setVisPos`
- [x] `fe.unit.UnitMonstrik.jump`
- [x] `fe.unit.UnitMsp.animate`
- [x] `fe.unit.UnitMsp.jump`
- [x] `fe.unit.UnitMsp.setLevel`
- [x] `fe.unit.UnitMsp.setVisPos`
- [x] `fe.unit.UnitNPC.animate`
- [x] `fe.unit.UnitNPC.hide`
- [x] `fe.unit.UnitPet.setLevel`
- [x] `fe.unit.UnitPet.setWeaponPos`
- [x] `fe.unit.UnitRaider.jump`
- [x] `fe.unit.UnitSlime.setVis`
- [x] `fe.unit.UnitSlime.setVisPos`
- [x] `fe.unit.UnitSpectre.animate`
- [x] `fe.unit.UnitSpectre.udarBullet`
- [x] `fe.unit.UnitZombie.command`
- [x] `fe.unit.UnitZombie.jump`
- [x] `fe.unit.UnitZombie.setWeaponPos`
- [x] `fe.unit.UnitZombie.superSilaVse`
- [x] `fe.unit.UnitZombie.zakop`

<a id="block-14"></a>

## 1.14 · Роботы и механизмы

Ориентация, поиск цели, движение и механизмы.

- [x] `fe.unit.UnitAIRobot.jump`
- [x] `fe.unit.UnitDamager.setCel`
- [x] `fe.unit.UnitDamager.setLevel`
- [x] `fe.unit.UnitDamager.setVis`
- [x] `fe.unit.UnitDestr.setLevel`
- [x] `fe.unit.UnitDron.animate`
- [x] `fe.unit.UnitDron.setWeaponPos`
- [x] `fe.unit.UnitEqd.setWeaponPos`
- [x] `fe.unit.UnitGutsy.jump`
- [x] `fe.unit.UnitGutsy.setWeaponPos`
- [x] `fe.unit.UnitMWall.addVisual`
- [x] `fe.unit.UnitMWall.visDetails`
- [x] `fe.unit.UnitProtect.jump`
- [x] `fe.unit.UnitProtect.setWeaponPos`
- [x] `fe.unit.UnitRobobrain.animate`
- [x] `fe.unit.UnitRobobrain.setWeaponPos`
- [x] `fe.unit.UnitRoller.animate`
- [x] `fe.unit.UnitRoller.jump`
- [x] `fe.unit.UnitRoller.setVisPos`
- [x] `fe.unit.UnitScythe.animate`
- [x] `fe.unit.UnitScythe.forces`
- [x] `fe.unit.UnitScythe.getNapr`
- [x] `fe.unit.UnitSentinel.animate`
- [x] `fe.unit.UnitSentinel.jump`
- [x] `fe.unit.UnitSentinel.setWeaponPos`
- [x] `fe.unit.UnitSpriteBot.animate`
- [x] `fe.unit.UnitSpriteBot.setWeaponPos`
- [x] `fe.unit.UnitSpriteBot.zlo`
- [x] `fe.unit.UnitTransmitter.setVisPos`
- [x] `fe.unit.UnitTrap.setVis`
- [x] `fe.unit.UnitTrigger.areaTest`
- [x] `fe.unit.UnitTrigger.setArea`
- [x] `fe.unit.UnitTrigger.setLevel`
- [x] `fe.unit.UnitTrigger.setVis`
- [x] `fe.unit.UnitTurret.animate`
- [x] `fe.unit.UnitTurret.setLevel`
- [x] `fe.unit.UnitTurret.setVisPos`
- [x] `fe.unit.UnitTurret.setWeaponPos`
- [x] `fe.unit.UnitVortex.animate`

<a id="block-15"></a>

## 1.15 · Боссы и поезд

Команды, фазы, части составных противников и атаки.

- [x] `fe.unit.UnitBossAlicorn.command`
- [x] `fe.unit.UnitBossAlicorn.dropTeleObj`
- [x] `fe.unit.UnitBossAlicorn.setVisPos`
- [x] `fe.unit.UnitBossAlicorn.upTeleObj`
- [x] `fe.unit.UnitBossDron.castShit`
- [x] `fe.unit.UnitBossDron.command`
- [x] `fe.unit.UnitBossDron.setVisPos`
- [x] `fe.unit.UnitBossEncl.command`
- [x] `fe.unit.UnitBossEncl.setWeaponPos`
- [x] `fe.unit.UnitBossNecr.command`
- [x] `fe.unit.UnitBossNecr.jump`
- [x] `fe.unit.UnitBossNecr.setVis`
- [x] `fe.unit.UnitBossNecr.setWeaponPos`
- [x] `fe.unit.UnitBossRaider.animate`
- [x] `fe.unit.UnitBossRaider.command`
- [x] `fe.unit.UnitBossRaider.jump`
- [x] `fe.unit.UnitBossRaider.setWeaponPos`
- [x] `fe.unit.UnitBossUltra.castShit`
- [x] `fe.unit.UnitBossUltra.command`
- [x] `fe.unit.UnitBossUltra.setVisPos`
- [x] `fe.unit.UnitBossUltra.setWeaponPos`
- [x] `fe.unit.UnitThunderHead.command`
- [x] `fe.unit.UnitThunderHead.dieTurret`
- [x] `fe.unit.UnitThunderHead.dopTest`
- [x] `fe.unit.UnitThunderHead.makeNoise`
- [x] `fe.unit.UnitThunderHead.run`
- [x] `fe.unit.UnitThunderHead.setLevel`
- [x] `fe.unit.UnitThunderHead.setVisPos`
- [x] `fe.unit.UnitThunderHead.vzdrzhne`
- [x] `fe.unit.UnitThunderTurret.animate`
- [x] `fe.unit.UnitThunderTurret.makeNoise`
- [x] `fe.unit.UnitThunderTurret.mega`
- [x] `fe.unit.UnitThunderTurret.setHpbarPos`
- [x] `fe.unit.UnitThunderTurret.setLevel`
- [x] `fe.unit.UnitThunderTurret.setVisPos`
- [x] `fe.unit.UnitTrain.control`
- [x] `fe.unit.UnitTrain.die`
- [x] `fe.unit.UnitTrain.setLevel`
- [x] `fe.unit.UnitTrain.visDetails`

<a id="block-16"></a>

## 1.16 · Ресурсы и звук

Тексты, форматирование, звук и музыка.

- [x] `fe.Res.advText`
- [x] `fe.Res.formatText`
- [x] `fe.Res.gameTime`
- [x] `fe.Res.getClass`
- [x] `fe.Res.getDate`
- [x] `fe.Res.getVis`
- [x] `fe.Res.istxt`
- [x] `fe.Res.lpName`
- [x] `fe.Res.namesArr`
- [x] `fe.Res.numb`
- [x] `fe.Res.rainbow`
- [x] `fe.Res.repText`
- [x] `fe.Snd.initSnd`
- [x] `fe.Snd.loadMusic`
- [x] `fe.Snd.musicLoaded`
- [x] `fe.Snd.onIOError`
- [x] `fe.Snd.pan`
- [x] `fe.Snd.playMusic`
- [x] `fe.Snd.ps`
- [x] `fe.Snd.pshum`
- [x] `fe.Snd.resLoaded`
- [x] `fe.Snd.resetShum`
- [x] `fe.Snd.save`
- [x] `fe.Snd.stopMusic`

<a id="block-17"></a>

## 1.17 · Графика

Фон, свет, эффекты, частицы и отрисовка.

- [x] `fe.graph.Grafon.allProgress`
- [x] `fe.graph.Grafon.createCursor`
- [x] `fe.graph.Grafon.decal`
- [x] `fe.graph.Grafon.drawSats`
- [x] `fe.graph.Grafon.getObj`
- [x] `fe.graph.Grafon.gwall`
- [x] `fe.graph.Grafon.onSats`
- [x] `fe.graph.Grafon.paint`
- [x] `fe.graph.Grafon.setFonSize`
- [x] `fe.graph.Grafon.setLight`
- [x] `fe.graph.Grafon.setMCT`
- [x] `fe.graph.Grafon.specEffect`
- [x] `fe.graph.Grafon.warShadow`
- [x] `fe.graph.BackObj.onoff`
- [x] `fe.graph.Displ.anim`
- [x] `fe.graph.Part.Part`
- [x] `fe.graph.Part.blit`
- [x] `fe.graph.Part.initVis`

<a id="block-18"></a>

## 1.18 · Ввод и консоль

Клавиши, мышь, привязки и состояние ввода.

- [x] `fe.inter.Ctr.checkKey`
- [x] `fe.inter.Ctr.clearAll`
- [x] `fe.inter.Ctr.gotoDef`
- [x] `fe.inter.Ctr.onKeyboardUpEvent`
- [x] `fe.inter.Ctr.onMiddleMouseUp1`
- [x] `fe.inter.Ctr.onMouseMove1`
- [x] `fe.inter.Ctr.onMouseUp1`
- [x] `fe.inter.Ctr.onRightMouse`
- [x] `fe.inter.Ctr.onRightMouseUp1`
- [x] `fe.inter.Ctr.permissKey`
- [x] `fe.inter.Ctr.requestKey`
- [x] `fe.inter.Ctr.requestOk`
- [x] `fe.inter.Ctr.retKey`
- [x] `fe.inter.Ctr.save`
- [x] `fe.inter.Ctr.setKeyboard`
- [x] `fe.inter.Ctr.step`
- [x] `fe.inter.Ctr.updateKeys`
- [x] `fe.inter.Consol.off`

<a id="block-19"></a>

## 1.19 · Интерфейс и SATS

Индикаторы, прицеливание, экипировка и внешность.

- [x] `fe.inter.GUI.allOff`
- [x] `fe.inter.GUI.diflock`
- [x] `fe.inter.GUI.hpBarBoss`
- [x] `fe.inter.GUI.hpBarOnOff`
- [x] `fe.inter.GUI.remStr`
- [x] `fe.inter.GUI.resizeScreen`
- [x] `fe.inter.GUI.scrollClick`
- [x] `fe.inter.GUI.setEffects`
- [x] `fe.inter.GUI.setHolder`
- [x] `fe.inter.GUI.setHp`
- [x] `fe.inter.GUI.setOd`
- [x] `fe.inter.GUI.setOtstup`
- [x] `fe.inter.GUI.setSats`
- [x] `fe.inter.GUI.setStatus`
- [x] `fe.inter.GUI.setXp`
- [x] `fe.inter.Sats.drawUnit`
- [x] `fe.inter.Sats.getReady`
- [x] `fe.inter.Sats.mOut`
- [x] `fe.inter.Sats.mOver`
- [x] `fe.inter.Sats.offUnits`
- [x] `fe.inter.SatsCel.run`
- [x] `fe.inter.Stand.itemOut`
- [x] `fe.inter.Stand.resizeScreen`
- [x] `fe.inter.Stand.setButtons`
- [x] `fe.inter.Stand.showWeapon`
- [x] `fe.inter.Appear.chBut`
- [x] `fe.inter.Appear.changeHair1`
- [x] `fe.inter.Appear.funcOff`
- [x] `fe.inter.Appear.funcOn`
- [x] `fe.inter.Appear.setColors`
- [x] `fe.inter.Appear.setRGB`

<a id="block-20"></a>

## 1.20 · PipBuck

Страницы, вкладки, прокрутка, подсказки и выбор предметов.

- [x] `fe.inter.PipBuck.assignKey`
- [x] `fe.inter.PipBuck.helpShow`
- [x] `fe.inter.PipBuck.helpUnshow`
- [x] `fe.inter.PipBuck.massShow`
- [x] `fe.inter.PipBuck.massUnshow`
- [x] `fe.inter.PipBuck.med`
- [x] `fe.inter.PipBuck.resizeScreen`
- [x] `fe.inter.PipBuck.ritem3`
- [x] `fe.inter.PipBuck.setArmor`
- [x] `fe.inter.PipBuck.setButtons`
- [x] `fe.inter.PipPage.addVar`
- [x] `fe.inter.PipPage.blue`
- [x] `fe.inter.PipPage.checkCat`
- [x] `fe.inter.PipPage.checkQuest`
- [x] `fe.inter.PipPage.itemClick`
- [x] `fe.inter.PipPage.itemRightClick`
- [x] `fe.inter.PipPage.mass`
- [x] `fe.inter.PipPage.pink`
- [x] `fe.inter.PipPage.red`
- [x] `fe.inter.PipPage.scroll`
- [x] `fe.inter.PipPage.selCat`
- [x] `fe.inter.PipPage.setButtons`
- [x] `fe.inter.PipPage.setSigns`
- [x] `fe.inter.PipPage.setStatItem`
- [x] `fe.inter.PipPage.setStyle`
- [x] `fe.inter.PipPage.setSubPages`
- [x] `fe.inter.PipPage.statInfo`
- [x] `fe.inter.PipPage.step`
- [x] `fe.inter.PipPage.yel`

<a id="block-21"></a>

## 1.21 · Разделы PipBuck

Карта, настройки, медицина, склад, торговля и мастерская.

- [x] `fe.inter.PipPageInfo.funCenter`
- [x] `fe.inter.PipPageInfo.funWMapClick`
- [x] `fe.inter.PipPageInfo.funWMapOver`
- [x] `fe.inter.PipPageInfo.getParam`
- [x] `fe.inter.PipPageInfo.isKol`
- [x] `fe.inter.PipPageInfo.onMouseDown`
- [x] `fe.inter.PipPageInfo.setMapSize`
- [x] `fe.inter.PipPageInv.step`
- [x] `fe.inter.PipPageMed.setStatItem`
- [x] `fe.inter.PipPageOpt.selectHandler`
- [x] `fe.inter.PipPageOpt.setVisKey`
- [x] `fe.inter.PipPageStat.unselSkill`
- [x] `fe.inter.PipPageVault.checkAmmo`
- [x] `fe.inter.PipPageVault.nsClick`
- [x] `fe.inter.PipPageVend.nsClick`
- [x] `fe.inter.PipPageVend.unselBuy`
- [x] `fe.inter.PipPageWork.setStatItem`

<a id="block-22"></a>

## 1.22 · Меню и мир

Старт, загрузка, язык, меню, системные события и переход к игре.

- [x] `fe.MainMenu.funAboutOk`
- [x] `fe.MainMenu.funOut`
- [x] `fe.MainMenu.funOver`
- [x] `fe.MainMenu.infoMode`
- [x] `fe.MainMenu.log`
- [x] `fe.MainMenu.mainLoadOff`
- [x] `fe.MainMenu.mainMenuOn`
- [x] `fe.MainMenu.mainNewOff`
- [x] `fe.MainMenu.selectHandler`
- [x] `fe.MainMenu.setLangButtons`
- [x] `fe.MainMenu.setMainButton`
- [x] `fe.MainMenu.setScrollInfo`
- [x] `fe.MainMenu.showButtons`
- [x] `fe.MainMenu.updNewMode`
- [x] `fe.World.consolOnOff`
- [x] `fe.World.cur`
- [x] `fe.World.gc`
- [x] `fe.World.getLoadScreen`
- [x] `fe.World.getSave`
- [x] `fe.World.initLangs`
- [x] `fe.World.offLoadScreen`
- [x] `fe.World.possiblyOut`
- [x] `fe.World.quake`
- [x] `fe.World.roomsLoadOk`
- [x] `fe.World.textsLoadOk`
- [x] `fe.World.time___metr`
- [x] `fe.World.waitLoadClick`
