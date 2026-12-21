# Уровень 1 · план переноса

[Карта методов](porting-levels.md#level-1) · [Реализации](porting-map.md) · [План блоков](../tools/level_one.py)

Флажок означает наличие реализации. Для сгенерированного метода он не означает соответствия AIR. Сгенерированные функции используют [remains-logic](../crates/remains-logic/src/lib.rs). Обращения к платформе и классам следующих уровней требуют обработчика. В клиенте часть методов имеет отдельную реализацию.

Для всех 525 методов есть Rust-код. Подробности подключения и границы проверки приведены в [отчёте по уровню 1](level-1-results.md). Номер блока определяет порядок работы внутри уровня.

| Блок | Подсистема | Всего | Вручную | Сгенерировано | Частично | Без кода |
|---|---|---:|---:|---:|---:|---:|
| [1.01](#block-1) | Кампания и задания | 16 | 16 | 0 | 0 | 0 |
| [1.02](#block-2) | Кадры, камера и загрузка | 6 | 6 | 0 | 0 | 0 |
| [1.03](#block-3) | Базовые объекты | 27 | 27 | 0 | 0 | 0 |
| [1.04](#block-4) | Тайлы и комнаты | 14 | 14 | 0 | 0 | 0 |
| [1.05](#block-5) | Локации | 27 | 1 | 26 | 0 | 0 |
| [1.06](#block-6) | Объекты локации | 14 | 0 | 14 | 0 | 0 |
| [1.07](#block-7) | Предметы и торговля | 20 | 0 | 20 | 0 | 0 |
| [1.08](#block-8) | Инвентарь и характеристики | 28 | 0 | 28 | 0 | 0 |
| [1.09](#block-9) | Общая логика юнитов | 30 | 0 | 30 | 0 | 0 |
| [1.10](#block-10) | Игрок и способности | 26 | 0 | 26 | 0 | 0 |
| [1.11](#block-11) | Оружие | 20 | 0 | 20 | 0 | 0 |
| [1.12](#block-12) | Снаряды и специальные атаки | 19 | 0 | 19 | 0 | 0 |
| [1.13](#block-13) | Персонажи и существа | 36 | 0 | 36 | 0 | 0 |
| [1.14](#block-14) | Роботы и механизмы | 39 | 0 | 39 | 0 | 0 |
| [1.15](#block-15) | Боссы и поезд | 39 | 0 | 39 | 0 | 0 |
| [1.16](#block-16) | Ресурсы и звук | 24 | 0 | 24 | 0 | 0 |
| [1.17](#block-17) | Графика | 18 | 0 | 18 | 0 | 0 |
| [1.18](#block-18) | Ввод и консоль | 18 | 0 | 18 | 0 | 0 |
| [1.19](#block-19) | Интерфейс и SATS | 31 | 0 | 31 | 0 | 0 |
| [1.20](#block-20) | PipBuck | 29 | 0 | 29 | 0 | 0 |
| [1.21](#block-21) | Разделы PipBuck | 17 | 0 | 17 | 0 | 0 |
| [1.22](#block-22) | Меню и мир | 27 | 0 | 27 | 0 | 0 |
| | **Итого** | 525 | 64 | 461 | 0 | 0 |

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

- [x] `fe.loc.Location.addEnSpawn` — сгенерировано
- [x] `fe.loc.Location.addPlayer` — сгенерировано
- [x] `fe.loc.Location.addSignPost` — сгенерировано
- [x] `fe.loc.Location.budilo` — сгенерировано
- [x] `fe.loc.Location.collisionUnit` — сгенерировано
- [x] `fe.loc.Location.colorFilter`
- [x] `fe.loc.Location.drawMapObj` — сгенерировано
- [x] `fe.loc.Location.electroCheck` — сгенерировано
- [x] `fe.loc.Location.getAbsTile` — сгенерировано
- [x] `fe.loc.Location.getTile` — сгенерировано
- [x] `fe.loc.Location.insKontur` — сгенерировано
- [x] `fe.loc.Location.isAct` — сгенерировано
- [x] `fe.loc.Location.lighting2` — сгенерировано
- [x] `fe.loc.Location.mainFrame` — сгенерировано
- [x] `fe.loc.Location.newGrenade` — сгенерировано
- [x] `fe.loc.Location.randomCid` — сгенерировано
- [x] `fe.loc.Location.randomUnit` — сгенерировано
- [x] `fe.loc.Location.remGrenade` — сгенерировано
- [x] `fe.loc.Location.resetUnits` — сгенерировано
- [x] `fe.loc.Location.robocellActivate` — сгенерировано
- [x] `fe.loc.Location.setKolEn` — сгенерировано
- [x] `fe.loc.Location.setNoObj` — сгенерировано
- [x] `fe.loc.Location.showSign` — сгенерировано
- [x] `fe.loc.Location.testTile` — сгенерировано
- [x] `fe.loc.Location.uslBontur` — сгенерировано
- [x] `fe.loc.Location.uslKontur` — сгенерировано
- [x] `fe.loc.Location.uslPontur` — сгенерировано

<a id="block-6"></a>

## 1.06 · Объекты локации

Опоры, двери, добыча, контрольные точки и волны.

- [x] `fe.loc.Box.addVisual` — сгенерировано
- [x] `fe.loc.Box.attDoor` — сгенерировано
- [x] `fe.loc.Box.attMoln` — сгенерировано
- [x] `fe.loc.Box.checkShelf` — сгенерировано
- [x] `fe.loc.Box.collisionTile` — сгенерировано
- [x] `fe.loc.Box.forces` — сгенерировано
- [x] `fe.loc.Box.remVisual` — сгенерировано
- [x] `fe.loc.Box.runVis` — сгенерировано
- [x] `fe.loc.CheckPoint.addVisual` — сгенерировано
- [x] `fe.loc.Loot.checkShelf` — сгенерировано
- [x] `fe.loc.Loot.shine` — сгенерировано
- [x] `fe.loc.Probation.checkAllCon` — сгенерировано
- [x] `fe.loc.Probation.resetWave` — сгенерировано
- [x] `fe.loc.Trap.addVisual` — сгенерировано

<a id="block-7"></a>

## 1.07 · Предметы и торговля

Цены, шансы, условия взаимодействий, выдача и сохранение.

- [x] `fe.serv.Item.getMultPrice` — сгенерировано
- [x] `fe.serv.Item.getPrice` — сгенерировано
- [x] `fe.serv.Item.itemTip` — сгенерировано
- [x] `fe.serv.Item.save` — сгенерировано
- [x] `fe.serv.Item.trade` — сгенерировано
- [x] `fe.serv.LootGen.getRandom` — сгенерировано
- [x] `fe.serv.LootGen.init` — сгенерировано
- [x] `fe.serv.LootGen.isrnd` — сгенерировано
- [x] `fe.serv.Vendor.reset` — сгенерировано
- [x] `fe.serv.Interact.getChance` — сгенерировано
- [x] `fe.serv.Interact.moveTo` — сгенерировано
- [x] `fe.serv.Interact.off` — сгенерировано
- [x] `fe.serv.Interact.receipt` — сгенерировано
- [x] `fe.serv.Interact.save` — сгенерировано
- [x] `fe.serv.NPC.landing` — сгенерировано
- [x] `fe.serv.NPC.save` — сгенерировано
- [x] `fe.serv.NPC.setIco` — сгенерировано
- [x] `fe.serv.NPC.setInter` — сгенерировано
- [x] `fe.serv.NPC.trig` — сгенерировано
- [x] `fe.serv.Script.analiz` — сгенерировано

<a id="block-8"></a>

## 1.08 · Инвентарь и характеристики

Количество предметов, броня, навыки, опыт и здоровье.

- [x] `fe.unit.Invent.addAllAmmo` — сгенерировано
- [x] `fe.unit.Invent.checkKol` — сгенерировано
- [x] `fe.unit.Invent.getKolAmmos` — сгенерировано
- [x] `fe.unit.Invent.getMed` — сгенерировано
- [x] `fe.unit.Invent.plusItem` — сгенерировано
- [x] `fe.unit.Invent.save` — сгенерировано
- [x] `fe.unit.Invent.takeScript` — сгенерировано
- [x] `fe.unit.Armor.needComp` — сгенерировано
- [x] `fe.unit.Armor.setArmor` — сгенерировано
- [x] `fe.unit.Pers.checkHP` — сгенерировано
- [x] `fe.unit.Pers.defaultParams` — сгенерировано
- [x] `fe.unit.Pers.dopusk` — сгенерировано
- [x] `fe.unit.Pers.getLockMaster` — сгенерировано
- [x] `fe.unit.Pers.getLockTip` — сгенерировано
- [x] `fe.unit.Pers.getPostSkLevel` — сгенерировано
- [x] `fe.unit.Pers.getSkBonus` — сгенерировано
- [x] `fe.unit.Pers.getSkLevel` — сгенерировано
- [x] `fe.unit.Pers.healAll` — сгенерировано
- [x] `fe.unit.Pers.setAllSt` — сгенерировано
- [x] `fe.unit.Pers.setBegFactor` — сгенерировано
- [x] `fe.unit.Pers.setFactor` — сгенерировано
- [x] `fe.unit.Pers.setGlobalDif` — сгенерировано
- [x] `fe.unit.Pers.setPonpon` — сгенерировано
- [x] `fe.unit.Pers.setRoboowl` — сгенерировано
- [x] `fe.unit.Pers.skillIsPost` — сгенерировано
- [x] `fe.unit.Pers.xpProgress` — сгенерировано
- [x] `fe.unit.Pers.xpProgress06` — сгенерировано
- [x] `fe.unit.Coord.rndOpened` — сгенерировано

<a id="block-9"></a>

## 1.09 · Общая логика юнитов

Столкновения, состояния, уровень, эффекты и точки крепления.

- [x] `fe.unit.Unit.animate` — сгенерировано
- [x] `fe.unit.Unit.blit` — сгенерировано
- [x] `fe.unit.Unit.checkShelf` — сгенерировано
- [x] `fe.unit.Unit.checkTrig` — сгенерировано
- [x] `fe.unit.Unit.collisionTile` — сгенерировано
- [x] `fe.unit.Unit.control` — сгенерировано
- [x] `fe.unit.Unit.dopTest` — сгенерировано
- [x] `fe.unit.Unit.emergence` — сгенерировано
- [x] `fe.unit.Unit.err` — сгенерировано
- [x] `fe.unit.Unit.hack` — сгенерировано
- [x] `fe.unit.Unit.incStat` — сгенерировано
- [x] `fe.unit.Unit.isMeet` — сгенерировано
- [x] `fe.unit.Unit.isNoResBoss` — сгенерировано
- [x] `fe.unit.Unit.isrnd` — сгенерировано
- [x] `fe.unit.Unit.listen` — сгенерировано
- [x] `fe.unit.Unit.otbros` — сгенерировано
- [x] `fe.unit.Unit.otryv` — сгенерировано
- [x] `fe.unit.Unit.remEffect` — сгенерировано
- [x] `fe.unit.Unit.run2` — сгенерировано
- [x] `fe.unit.Unit.setHeroVulners` — сгенерировано
- [x] `fe.unit.Unit.setHpbarPos` — сгенерировано
- [x] `fe.unit.Unit.setLevel` — сгенерировано
- [x] `fe.unit.Unit.setPunchWeaponPos` — сгенерировано
- [x] `fe.unit.Unit.setSkillParam` — сгенерировано
- [x] `fe.unit.Unit.setVisPos` — сгенерировано
- [x] `fe.unit.Unit.setWeaponPos` — сгенерировано
- [x] `fe.unit.Unit.sit` — сгенерировано
- [x] `fe.unit.Unit.sndFall` — сгенерировано
- [x] `fe.unit.VirtualUnit.udarBox` — сгенерировано
- [x] `fe.unit.VirtualUnit.udarUnit` — сгенерировано

<a id="block-10"></a>

## 1.10 · Игрок и способности

Управление, движение, эффекты, магия и мины.

- [x] `fe.unit.UnitPlayer.castSpell` — сгенерировано
- [x] `fe.unit.UnitPlayer.clearAddictions` — сгенерировано
- [x] `fe.unit.UnitPlayer.controlOn` — сгенерировано
- [x] `fe.unit.UnitPlayer.endAllEffect` — сгенерировано
- [x] `fe.unit.UnitPlayer.getInvAmmo` — сгенерировано
- [x] `fe.unit.UnitPlayer.getStayFrame` — сгенерировано
- [x] `fe.unit.UnitPlayer.observation` — сгенерировано
- [x] `fe.unit.UnitPlayer.otbrosTele` — сгенерировано
- [x] `fe.unit.UnitPlayer.raddamage` — сгенерировано
- [x] `fe.unit.UnitPlayer.refreshVis` — сгенерировано
- [x] `fe.unit.UnitPlayer.setFilters` — сгенерировано
- [x] `fe.unit.UnitPlayer.setPunchWeaponPos` — сгенерировано
- [x] `fe.unit.UnitPlayer.setSpeeds` — сгенерировано
- [x] `fe.unit.UnitPlayer.spellDisact` — сгенерировано
- [x] `fe.unit.UnitPlayer.stopAnim` — сгенерировано
- [x] `fe.unit.UnitPlayer.testFunction` — сгенерировано
- [x] `fe.unit.UnitPlayer.throwForceRelat` — сгенерировано
- [x] `fe.unit.UnitPlayer.unlurk` — сгенерировано
- [x] `fe.unit.UnitPon.weaponLevit` — сгенерировано
- [x] `fe.unit.UnitPonPon.animate` — сгенерировано
- [x] `fe.unit.Effect.getXmlParam` — сгенерировано
- [x] `fe.unit.Effect.visEff` — сгенерировано
- [x] `fe.unit.Spell.cast_cryst` — сгенерировано
- [x] `fe.unit.Spell.cast_mshit` — сгенерировано
- [x] `fe.unit.Spell.step` — сгенерировано
- [x] `fe.unit.Mine.setVis` — сгенерировано

<a id="block-11"></a>

## 1.11 · Оружие

Параметры, боеприпасы, износ, урон, точность и темп стрельбы.

- [x] `fe.weapon.Weapon.addVisual2` — сгенерировано
- [x] `fe.weapon.Weapon.animate` — сгенерировано
- [x] `fe.weapon.Weapon.attackPos` — сгенерировано
- [x] `fe.weapon.Weapon.avail` — сгенерировано
- [x] `fe.weapon.Weapon.crash` — сгенерировано
- [x] `fe.weapon.Weapon.detonator` — сгенерировано
- [x] `fe.weapon.Weapon.err` — сгенерировано
- [x] `fe.weapon.Weapon.getAmmoParam` — сгенерировано
- [x] `fe.weapon.Weapon.getBulXY` — сгенерировано
- [x] `fe.weapon.Weapon.getCharParam` — сгенерировано
- [x] `fe.weapon.Weapon.getDopParam` — сгенерировано
- [x] `fe.weapon.Weapon.getPhisParam` — сгенерировано
- [x] `fe.weapon.Weapon.getSndParam` — сгенерировано
- [x] `fe.weapon.Weapon.getVisParam` — сгенерировано
- [x] `fe.weapon.Weapon.repair` — сгенерировано
- [x] `fe.weapon.Weapon.resultDamage` — сгенерировано
- [x] `fe.weapon.Weapon.resultPrec` — сгенерировано
- [x] `fe.weapon.Weapon.resultRapid` — сгенерировано
- [x] `fe.weapon.Weapon.setBullet` — сгенерировано
- [x] `fe.weapon.Weapon.status` — сгенерировано

<a id="block-12"></a>

## 1.12 · Снаряды и специальные атаки

Попадания, броски, ближний бой и специальные режимы.

- [x] `fe.weapon.Bullet.accuracy` — сгенерировано
- [x] `fe.weapon.Bullet.udar` — сгенерировано
- [x] `fe.weapon.SmartBullet.setCel` — сгенерировано
- [x] `fe.weapon.WClub.animate` — сгенерировано
- [x] `fe.weapon.WClub.resultDamage` — сгенерировано
- [x] `fe.weapon.WClub.resultRapid` — сгенерировано
- [x] `fe.weapon.WKick.animate` — сгенерировано
- [x] `fe.weapon.WKick.attack` — сгенерировано
- [x] `fe.weapon.WMagic.animate` — сгенерировано
- [x] `fe.weapon.WMagic.resultDamage` — сгенерировано
- [x] `fe.weapon.WMagic.resultPrec` — сгенерировано
- [x] `fe.weapon.WPaint.animate` — сгенерировано
- [x] `fe.weapon.WPunch.animate` — сгенерировано
- [x] `fe.weapon.WPunch.attack` — сгенерировано
- [x] `fe.weapon.WThrow.detonator` — сгенерировано
- [x] `fe.weapon.WThrow.getAmmo` — сгенерировано
- [x] `fe.weapon.WThrow.getRot` — сгенерировано
- [x] `fe.weapon.WThrow.getVel` — сгенерировано
- [x] `fe.weapon.WThrow.reloadWeapon` — сгенерировано

<a id="block-13"></a>

## 1.13 · Персонажи и существа

Прыжки, анимация, укрытия и особенности видов.

- [x] `fe.unit.UnitAlicorn.castNomater` — сгенерировано
- [x] `fe.unit.UnitAlicorn.dropTeleObj` — сгенерировано
- [x] `fe.unit.UnitAlicorn.jump` — сгенерировано
- [x] `fe.unit.UnitAlicorn.setWeaponPos` — сгенерировано
- [x] `fe.unit.UnitAlicorn.superSilaVse` — сгенерировано
- [x] `fe.unit.UnitAlicorn.upTeleObj` — сгенерировано
- [x] `fe.unit.UnitAnt.jump` — сгенерировано
- [x] `fe.unit.UnitAnt.setVisPos` — сгенерировано
- [x] `fe.unit.UnitBat.animate` — сгенерировано
- [x] `fe.unit.UnitBloat.animate` — сгенерировано
- [x] `fe.unit.UnitBloatEmitter.setNull` — сгенерировано
- [x] `fe.unit.UnitBloatEmitter.setVisPos` — сгенерировано
- [x] `fe.unit.UnitCaptive.animate` — сгенерировано
- [x] `fe.unit.UnitFish.animate` — сгенерировано
- [x] `fe.unit.UnitFish.jump` — сгенерировано
- [x] `fe.unit.UnitHellhound.jump` — сгенерировано
- [x] `fe.unit.UnitMerc.setVisPos` — сгенерировано
- [x] `fe.unit.UnitMonstrik.jump` — сгенерировано
- [x] `fe.unit.UnitMsp.animate` — сгенерировано
- [x] `fe.unit.UnitMsp.jump` — сгенерировано
- [x] `fe.unit.UnitMsp.setLevel` — сгенерировано
- [x] `fe.unit.UnitMsp.setVisPos` — сгенерировано
- [x] `fe.unit.UnitNPC.animate` — сгенерировано
- [x] `fe.unit.UnitNPC.hide` — сгенерировано
- [x] `fe.unit.UnitPet.setLevel` — сгенерировано
- [x] `fe.unit.UnitPet.setWeaponPos` — сгенерировано
- [x] `fe.unit.UnitRaider.jump` — сгенерировано
- [x] `fe.unit.UnitSlime.setVis` — сгенерировано
- [x] `fe.unit.UnitSlime.setVisPos` — сгенерировано
- [x] `fe.unit.UnitSpectre.animate` — сгенерировано
- [x] `fe.unit.UnitSpectre.udarBullet` — сгенерировано
- [x] `fe.unit.UnitZombie.command` — сгенерировано
- [x] `fe.unit.UnitZombie.jump` — сгенерировано
- [x] `fe.unit.UnitZombie.setWeaponPos` — сгенерировано
- [x] `fe.unit.UnitZombie.superSilaVse` — сгенерировано
- [x] `fe.unit.UnitZombie.zakop` — сгенерировано

<a id="block-14"></a>

## 1.14 · Роботы и механизмы

Ориентация, поиск цели, движение и механизмы.

- [x] `fe.unit.UnitAIRobot.jump` — сгенерировано
- [x] `fe.unit.UnitDamager.setCel` — сгенерировано
- [x] `fe.unit.UnitDamager.setLevel` — сгенерировано
- [x] `fe.unit.UnitDamager.setVis` — сгенерировано
- [x] `fe.unit.UnitDestr.setLevel` — сгенерировано
- [x] `fe.unit.UnitDron.animate` — сгенерировано
- [x] `fe.unit.UnitDron.setWeaponPos` — сгенерировано
- [x] `fe.unit.UnitEqd.setWeaponPos` — сгенерировано
- [x] `fe.unit.UnitGutsy.jump` — сгенерировано
- [x] `fe.unit.UnitGutsy.setWeaponPos` — сгенерировано
- [x] `fe.unit.UnitMWall.addVisual` — сгенерировано
- [x] `fe.unit.UnitMWall.visDetails` — сгенерировано
- [x] `fe.unit.UnitProtect.jump` — сгенерировано
- [x] `fe.unit.UnitProtect.setWeaponPos` — сгенерировано
- [x] `fe.unit.UnitRobobrain.animate` — сгенерировано
- [x] `fe.unit.UnitRobobrain.setWeaponPos` — сгенерировано
- [x] `fe.unit.UnitRoller.animate` — сгенерировано
- [x] `fe.unit.UnitRoller.jump` — сгенерировано
- [x] `fe.unit.UnitRoller.setVisPos` — сгенерировано
- [x] `fe.unit.UnitScythe.animate` — сгенерировано
- [x] `fe.unit.UnitScythe.forces` — сгенерировано
- [x] `fe.unit.UnitScythe.getNapr` — сгенерировано
- [x] `fe.unit.UnitSentinel.animate` — сгенерировано
- [x] `fe.unit.UnitSentinel.jump` — сгенерировано
- [x] `fe.unit.UnitSentinel.setWeaponPos` — сгенерировано
- [x] `fe.unit.UnitSpriteBot.animate` — сгенерировано
- [x] `fe.unit.UnitSpriteBot.setWeaponPos` — сгенерировано
- [x] `fe.unit.UnitSpriteBot.zlo` — сгенерировано
- [x] `fe.unit.UnitTransmitter.setVisPos` — сгенерировано
- [x] `fe.unit.UnitTrap.setVis` — сгенерировано
- [x] `fe.unit.UnitTrigger.areaTest` — сгенерировано
- [x] `fe.unit.UnitTrigger.setArea` — сгенерировано
- [x] `fe.unit.UnitTrigger.setLevel` — сгенерировано
- [x] `fe.unit.UnitTrigger.setVis` — сгенерировано
- [x] `fe.unit.UnitTurret.animate` — сгенерировано
- [x] `fe.unit.UnitTurret.setLevel` — сгенерировано
- [x] `fe.unit.UnitTurret.setVisPos` — сгенерировано
- [x] `fe.unit.UnitTurret.setWeaponPos` — сгенерировано
- [x] `fe.unit.UnitVortex.animate` — сгенерировано

<a id="block-15"></a>

## 1.15 · Боссы и поезд

Команды, фазы, части составных противников и атаки.

- [x] `fe.unit.UnitBossAlicorn.command` — сгенерировано
- [x] `fe.unit.UnitBossAlicorn.dropTeleObj` — сгенерировано
- [x] `fe.unit.UnitBossAlicorn.setVisPos` — сгенерировано
- [x] `fe.unit.UnitBossAlicorn.upTeleObj` — сгенерировано
- [x] `fe.unit.UnitBossDron.castShit` — сгенерировано
- [x] `fe.unit.UnitBossDron.command` — сгенерировано
- [x] `fe.unit.UnitBossDron.setVisPos` — сгенерировано
- [x] `fe.unit.UnitBossEncl.command` — сгенерировано
- [x] `fe.unit.UnitBossEncl.setWeaponPos` — сгенерировано
- [x] `fe.unit.UnitBossNecr.command` — сгенерировано
- [x] `fe.unit.UnitBossNecr.jump` — сгенерировано
- [x] `fe.unit.UnitBossNecr.setVis` — сгенерировано
- [x] `fe.unit.UnitBossNecr.setWeaponPos` — сгенерировано
- [x] `fe.unit.UnitBossRaider.animate` — сгенерировано
- [x] `fe.unit.UnitBossRaider.command` — сгенерировано
- [x] `fe.unit.UnitBossRaider.jump` — сгенерировано
- [x] `fe.unit.UnitBossRaider.setWeaponPos` — сгенерировано
- [x] `fe.unit.UnitBossUltra.castShit` — сгенерировано
- [x] `fe.unit.UnitBossUltra.command` — сгенерировано
- [x] `fe.unit.UnitBossUltra.setVisPos` — сгенерировано
- [x] `fe.unit.UnitBossUltra.setWeaponPos` — сгенерировано
- [x] `fe.unit.UnitThunderHead.command` — сгенерировано
- [x] `fe.unit.UnitThunderHead.dieTurret` — сгенерировано
- [x] `fe.unit.UnitThunderHead.dopTest` — сгенерировано
- [x] `fe.unit.UnitThunderHead.makeNoise` — сгенерировано
- [x] `fe.unit.UnitThunderHead.run` — сгенерировано
- [x] `fe.unit.UnitThunderHead.setLevel` — сгенерировано
- [x] `fe.unit.UnitThunderHead.setVisPos` — сгенерировано
- [x] `fe.unit.UnitThunderHead.vzdrzhne` — сгенерировано
- [x] `fe.unit.UnitThunderTurret.animate` — сгенерировано
- [x] `fe.unit.UnitThunderTurret.makeNoise` — сгенерировано
- [x] `fe.unit.UnitThunderTurret.mega` — сгенерировано
- [x] `fe.unit.UnitThunderTurret.setHpbarPos` — сгенерировано
- [x] `fe.unit.UnitThunderTurret.setLevel` — сгенерировано
- [x] `fe.unit.UnitThunderTurret.setVisPos` — сгенерировано
- [x] `fe.unit.UnitTrain.control` — сгенерировано
- [x] `fe.unit.UnitTrain.die` — сгенерировано
- [x] `fe.unit.UnitTrain.setLevel` — сгенерировано
- [x] `fe.unit.UnitTrain.visDetails` — сгенерировано

<a id="block-16"></a>

## 1.16 · Ресурсы и звук

Тексты, форматирование, звук и музыка.

- [x] `fe.Res.advText` — сгенерировано
- [x] `fe.Res.formatText` — сгенерировано
- [x] `fe.Res.gameTime` — сгенерировано
- [x] `fe.Res.getClass` — сгенерировано
- [x] `fe.Res.getDate` — сгенерировано
- [x] `fe.Res.getVis` — сгенерировано
- [x] `fe.Res.istxt` — сгенерировано
- [x] `fe.Res.lpName` — сгенерировано
- [x] `fe.Res.namesArr` — сгенерировано
- [x] `fe.Res.numb` — сгенерировано
- [x] `fe.Res.rainbow` — сгенерировано
- [x] `fe.Res.repText` — сгенерировано
- [x] `fe.Snd.initSnd` — сгенерировано
- [x] `fe.Snd.loadMusic` — сгенерировано
- [x] `fe.Snd.musicLoaded` — сгенерировано
- [x] `fe.Snd.onIOError` — сгенерировано
- [x] `fe.Snd.pan` — сгенерировано
- [x] `fe.Snd.playMusic` — сгенерировано
- [x] `fe.Snd.ps` — сгенерировано
- [x] `fe.Snd.pshum` — сгенерировано
- [x] `fe.Snd.resLoaded` — сгенерировано
- [x] `fe.Snd.resetShum` — сгенерировано
- [x] `fe.Snd.save` — сгенерировано
- [x] `fe.Snd.stopMusic` — сгенерировано

<a id="block-17"></a>

## 1.17 · Графика

Фон, свет, эффекты, частицы и отрисовка.

- [x] `fe.graph.Grafon.allProgress` — сгенерировано
- [x] `fe.graph.Grafon.createCursor` — сгенерировано
- [x] `fe.graph.Grafon.decal` — сгенерировано
- [x] `fe.graph.Grafon.drawSats` — сгенерировано
- [x] `fe.graph.Grafon.getObj` — сгенерировано
- [x] `fe.graph.Grafon.gwall` — сгенерировано
- [x] `fe.graph.Grafon.onSats` — сгенерировано
- [x] `fe.graph.Grafon.paint` — сгенерировано
- [x] `fe.graph.Grafon.setFonSize` — сгенерировано
- [x] `fe.graph.Grafon.setLight` — сгенерировано
- [x] `fe.graph.Grafon.setMCT` — сгенерировано
- [x] `fe.graph.Grafon.specEffect` — сгенерировано
- [x] `fe.graph.Grafon.warShadow` — сгенерировано
- [x] `fe.graph.BackObj.onoff` — сгенерировано
- [x] `fe.graph.Displ.anim` — сгенерировано
- [x] `fe.graph.Part.Part` — сгенерировано
- [x] `fe.graph.Part.blit` — сгенерировано
- [x] `fe.graph.Part.initVis` — сгенерировано

<a id="block-18"></a>

## 1.18 · Ввод и консоль

Клавиши, мышь, привязки и состояние ввода.

- [x] `fe.inter.Ctr.checkKey` — сгенерировано
- [x] `fe.inter.Ctr.clearAll` — сгенерировано
- [x] `fe.inter.Ctr.gotoDef` — сгенерировано
- [x] `fe.inter.Ctr.onKeyboardUpEvent` — сгенерировано
- [x] `fe.inter.Ctr.onMiddleMouseUp1` — сгенерировано
- [x] `fe.inter.Ctr.onMouseMove1` — сгенерировано
- [x] `fe.inter.Ctr.onMouseUp1` — сгенерировано
- [x] `fe.inter.Ctr.onRightMouse` — сгенерировано
- [x] `fe.inter.Ctr.onRightMouseUp1` — сгенерировано
- [x] `fe.inter.Ctr.permissKey` — сгенерировано
- [x] `fe.inter.Ctr.requestKey` — сгенерировано
- [x] `fe.inter.Ctr.requestOk` — сгенерировано
- [x] `fe.inter.Ctr.retKey` — сгенерировано
- [x] `fe.inter.Ctr.save` — сгенерировано
- [x] `fe.inter.Ctr.setKeyboard` — сгенерировано
- [x] `fe.inter.Ctr.step` — сгенерировано
- [x] `fe.inter.Ctr.updateKeys` — сгенерировано
- [x] `fe.inter.Consol.off` — сгенерировано

<a id="block-19"></a>

## 1.19 · Интерфейс и SATS

Индикаторы, прицеливание, экипировка и внешность.

- [x] `fe.inter.GUI.allOff` — сгенерировано
- [x] `fe.inter.GUI.diflock` — сгенерировано
- [x] `fe.inter.GUI.hpBarBoss` — сгенерировано
- [x] `fe.inter.GUI.hpBarOnOff` — сгенерировано
- [x] `fe.inter.GUI.remStr` — сгенерировано
- [x] `fe.inter.GUI.resizeScreen` — сгенерировано
- [x] `fe.inter.GUI.scrollClick` — сгенерировано
- [x] `fe.inter.GUI.setEffects` — сгенерировано
- [x] `fe.inter.GUI.setHolder` — сгенерировано
- [x] `fe.inter.GUI.setHp` — сгенерировано
- [x] `fe.inter.GUI.setOd` — сгенерировано
- [x] `fe.inter.GUI.setOtstup` — сгенерировано
- [x] `fe.inter.GUI.setSats` — сгенерировано
- [x] `fe.inter.GUI.setStatus` — сгенерировано
- [x] `fe.inter.GUI.setXp` — сгенерировано
- [x] `fe.inter.Sats.drawUnit` — сгенерировано
- [x] `fe.inter.Sats.getReady` — сгенерировано
- [x] `fe.inter.Sats.mOut` — сгенерировано
- [x] `fe.inter.Sats.mOver` — сгенерировано
- [x] `fe.inter.Sats.offUnits` — сгенерировано
- [x] `fe.inter.SatsCel.run` — сгенерировано
- [x] `fe.inter.Stand.itemOut` — сгенерировано
- [x] `fe.inter.Stand.resizeScreen` — сгенерировано
- [x] `fe.inter.Stand.setButtons` — сгенерировано
- [x] `fe.inter.Stand.showWeapon` — сгенерировано
- [x] `fe.inter.Appear.chBut` — сгенерировано
- [x] `fe.inter.Appear.changeHair1` — сгенерировано
- [x] `fe.inter.Appear.funcOff` — сгенерировано
- [x] `fe.inter.Appear.funcOn` — сгенерировано
- [x] `fe.inter.Appear.setColors` — сгенерировано
- [x] `fe.inter.Appear.setRGB` — сгенерировано

<a id="block-20"></a>

## 1.20 · PipBuck

Страницы, вкладки, прокрутка, подсказки и выбор предметов.

- [x] `fe.inter.PipBuck.assignKey` — сгенерировано
- [x] `fe.inter.PipBuck.helpShow` — сгенерировано
- [x] `fe.inter.PipBuck.helpUnshow` — сгенерировано
- [x] `fe.inter.PipBuck.massShow` — сгенерировано
- [x] `fe.inter.PipBuck.massUnshow` — сгенерировано
- [x] `fe.inter.PipBuck.med` — сгенерировано
- [x] `fe.inter.PipBuck.resizeScreen` — сгенерировано
- [x] `fe.inter.PipBuck.ritem3` — сгенерировано
- [x] `fe.inter.PipBuck.setArmor` — сгенерировано
- [x] `fe.inter.PipBuck.setButtons` — сгенерировано
- [x] `fe.inter.PipPage.addVar` — сгенерировано
- [x] `fe.inter.PipPage.blue` — сгенерировано
- [x] `fe.inter.PipPage.checkCat` — сгенерировано
- [x] `fe.inter.PipPage.checkQuest` — сгенерировано
- [x] `fe.inter.PipPage.itemClick` — сгенерировано
- [x] `fe.inter.PipPage.itemRightClick` — сгенерировано
- [x] `fe.inter.PipPage.mass` — сгенерировано
- [x] `fe.inter.PipPage.pink` — сгенерировано
- [x] `fe.inter.PipPage.red` — сгенерировано
- [x] `fe.inter.PipPage.scroll` — сгенерировано
- [x] `fe.inter.PipPage.selCat` — сгенерировано
- [x] `fe.inter.PipPage.setButtons` — сгенерировано
- [x] `fe.inter.PipPage.setSigns` — сгенерировано
- [x] `fe.inter.PipPage.setStatItem` — сгенерировано
- [x] `fe.inter.PipPage.setStyle` — сгенерировано
- [x] `fe.inter.PipPage.setSubPages` — сгенерировано
- [x] `fe.inter.PipPage.statInfo` — сгенерировано
- [x] `fe.inter.PipPage.step` — сгенерировано
- [x] `fe.inter.PipPage.yel` — сгенерировано

<a id="block-21"></a>

## 1.21 · Разделы PipBuck

Карта, настройки, медицина, склад, торговля и мастерская.

- [x] `fe.inter.PipPageInfo.funCenter` — сгенерировано
- [x] `fe.inter.PipPageInfo.funWMapClick` — сгенерировано
- [x] `fe.inter.PipPageInfo.funWMapOver` — сгенерировано
- [x] `fe.inter.PipPageInfo.getParam` — сгенерировано
- [x] `fe.inter.PipPageInfo.isKol` — сгенерировано
- [x] `fe.inter.PipPageInfo.onMouseDown` — сгенерировано
- [x] `fe.inter.PipPageInfo.setMapSize` — сгенерировано
- [x] `fe.inter.PipPageInv.step` — сгенерировано
- [x] `fe.inter.PipPageMed.setStatItem` — сгенерировано
- [x] `fe.inter.PipPageOpt.selectHandler` — сгенерировано
- [x] `fe.inter.PipPageOpt.setVisKey` — сгенерировано
- [x] `fe.inter.PipPageStat.unselSkill` — сгенерировано
- [x] `fe.inter.PipPageVault.checkAmmo` — сгенерировано
- [x] `fe.inter.PipPageVault.nsClick` — сгенерировано
- [x] `fe.inter.PipPageVend.nsClick` — сгенерировано
- [x] `fe.inter.PipPageVend.unselBuy` — сгенерировано
- [x] `fe.inter.PipPageWork.setStatItem` — сгенерировано

<a id="block-22"></a>

## 1.22 · Меню и мир

Старт, загрузка, язык, меню, системные события и переход к игре.

- [x] `fe.MainMenu.funAboutOk` — сгенерировано
- [x] `fe.MainMenu.funOut` — сгенерировано
- [x] `fe.MainMenu.funOver` — сгенерировано
- [x] `fe.MainMenu.infoMode` — сгенерировано
- [x] `fe.MainMenu.log` — сгенерировано
- [x] `fe.MainMenu.mainLoadOff` — сгенерировано
- [x] `fe.MainMenu.mainMenuOn` — сгенерировано
- [x] `fe.MainMenu.mainNewOff` — сгенерировано
- [x] `fe.MainMenu.selectHandler` — сгенерировано
- [x] `fe.MainMenu.setLangButtons` — сгенерировано
- [x] `fe.MainMenu.setMainButton` — сгенерировано
- [x] `fe.MainMenu.setScrollInfo` — сгенерировано
- [x] `fe.MainMenu.showButtons` — сгенерировано
- [x] `fe.MainMenu.updNewMode` — сгенерировано
- [x] `fe.World.consolOnOff` — сгенерировано
- [x] `fe.World.cur` — сгенерировано
- [x] `fe.World.gc` — сгенерировано
- [x] `fe.World.getLoadScreen` — сгенерировано
- [x] `fe.World.getSave` — сгенерировано
- [x] `fe.World.initLangs` — сгенерировано
- [x] `fe.World.offLoadScreen` — сгенерировано
- [x] `fe.World.possiblyOut` — сгенерировано
- [x] `fe.World.quake` — сгенерировано
- [x] `fe.World.roomsLoadOk` — сгенерировано
- [x] `fe.World.textsLoadOk` — сгенерировано
- [x] `fe.World.time___metr` — сгенерировано
- [x] `fe.World.waitLoadClick` — сгенерировано
