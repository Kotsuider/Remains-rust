# Уровень 5 · план переноса

[Зависимости](porting-levels.md#level-5) · [Код](porting-map.md) · [Порядок блоков](../tools/level_five.py)

[Отчёт по каждому методу](level-5-air.md) · [Как повторить сверку](level-5-results.md)

Флажок означает наличие реализации. Для каждого метода приводится наиболее полный статус из карты. При сверке проверяются только наблюдения из отчёта. Частичные реализации отдельных подсистем клиента остаются в карте.

Обычная сборка использует [основные реализации](../crates/remains-logic/src/native/stage_five/mod.rs). Для сравнения с первоначальным переводом включите флаг Cargo `level-five-reference`. Команда `python tools/lower_level_one.py --level 5` обновляет только [эталонный перевод](../crates/remains-logic/src/level_five/mod.rs).

| Блок | Подсистема | Всего | Основной код | Только перевод | Частично | Без кода |
|---|---|---:|---:|---:|---:|---:|
| [5.01](#block-1) | Меню и мир | 6 | 6 | 0 | 0 | 0 |
| [5.02](#block-2) | Графика и камера | 3 | 3 | 0 | 0 | 0 |
| [5.03](#block-3) | Внешность | 5 | 5 | 0 | 0 | 0 |
| [5.04](#block-4) | Интерфейс | 7 | 7 | 0 | 0 | 0 |
| [5.05](#block-5) | Справка | 10 | 10 | 0 | 0 | 0 |
| [5.06](#block-6) | Инвентарь и медицина | 7 | 7 | 0 | 0 | 0 |
| [5.07](#block-7) | Настройки | 5 | 5 | 0 | 0 | 0 |
| [5.08](#block-8) | Торговля и мастерская | 6 | 6 | 0 | 0 | 0 |
| [5.09](#block-9) | SATS | 4 | 4 | 0 | 0 | 0 |
| [5.10](#block-10) | Мир и взаимодействия | 7 | 7 | 0 | 0 | 0 |
| [5.11](#block-11) | Экипировка | 7 | 7 | 0 | 0 | 0 |
| [5.12](#block-12) | Персонаж | 8 | 8 | 0 | 0 | 0 |
| [5.13](#block-13) | Противники | 21 | 21 | 0 | 0 | 0 |
| [5.14](#block-14) | Игрок | 5 | 5 | 0 | 0 | 0 |
| [5.15](#block-15) | Оружие | 6 | 6 | 0 | 0 | 0 |
| | **Итого** | 107 | 107 | 0 | 0 | 0 |

<a id="block-1"></a>

## 5.01 · Меню и мир

Меню, загрузка, выход и сообщения.

- [x] `fe.MainMenu.funAbout`
- [x] `fe.MainMenu.funLoadFile`
- [x] `fe.MainMenu.mainMenuOff`
- [x] `fe.World.exitLand`
- [x] `fe.World.setLoadScreen`
- [x] `fe.World.showError`

<a id="block-2"></a>

## 5.02 · Графика и камера

Частицы, объекты и масштаб.

- [x] `fe.graph.Emitter.emit`
- [x] `fe.graph.Grafon.drawAllObjs`
- [x] `fe.inter.Camera.setZoom`

<a id="block-3"></a>

## 5.03 · Внешность

Настройки, язык и сохранение.

- [x] `fe.inter.Appear.buttonCancel`
- [x] `fe.inter.Appear.buttonDef`
- [x] `fe.inter.Appear.detach`
- [x] `fe.inter.Appear.save`
- [x] `fe.inter.Appear.setLang`

<a id="block-4"></a>

## 5.04 · Интерфейс

HUD, выбор цели и страницы.

- [x] `fe.inter.GUI.GUI`
- [x] `fe.inter.GUI.setAll`
- [x] `fe.inter.GUI.setCelObj`
- [x] `fe.inter.GUI.showSelector`
- [x] `fe.inter.PipBuck.pageClick`
- [x] `fe.inter.PipBuck.supply`
- [x] `fe.inter.PipBuck.updateLang`

<a id="block-5"></a>

## 5.05 · Справка

Тексты, задания, статистика и уязвимости.

- [x] `fe.inter.PipPage.PipPage`
- [x] `fe.inter.PipPage.craftInfo`
- [x] `fe.inter.PipPage.effStr`
- [x] `fe.inter.PipPage.factor`
- [x] `fe.inter.PipPage.infoQuest`
- [x] `fe.inter.PipPage.updateLang`
- [x] `fe.inter.PipPageInfo.itemClick`
- [x] `fe.inter.PipPageInfo.setStatItem`
- [x] `fe.inter.PipPageInfo.setSubPages`
- [x] `fe.inter.PipPageInfo.vulner`

<a id="block-6"></a>

## 5.06 · Инвентарь и медицина

Предметы, состояние и навыки.

- [x] `fe.inter.PipPageInv.buttonOk`
- [x] `fe.inter.PipPageInv.setStatItem`
- [x] `fe.inter.PipPageMed.showBottext`
- [x] `fe.inter.PipPageMed.statInfo`
- [x] `fe.inter.PipPageStat.selSkill`
- [x] `fe.inter.PipPageStat.setStatItem`
- [x] `fe.inter.PipPageStat.showBottext`

<a id="block-7"></a>

## 5.07 · Настройки

Клавиши и сохранения.

- [x] `fe.inter.PipPageOpt.completeHandler`
- [x] `fe.inter.PipPageOpt.saveObj`
- [x] `fe.inter.PipPageOpt.setStatItem`
- [x] `fe.inter.PipPageOpt.showSaveInfo`
- [x] `fe.inter.PipPageOpt.showSetKey`

<a id="block-8"></a>

## 5.08 · Торговля и мастерская

Выбор покупки и схемы.

- [x] `fe.inter.PipPageVend.selBuy`
- [x] `fe.inter.PipPageVend.setStatItem`
- [x] `fe.inter.PipPageVend.showBottext`
- [x] `fe.inter.PipPageWork.checkScheme`
- [x] `fe.inter.PipPageWork.setSubPages`
- [x] `fe.inter.PipPageWork.showBottext`

<a id="block-9"></a>

## 5.09 · SATS

Цели и траектория.

- [x] `fe.inter.Sats.getUnits`
- [x] `fe.inter.Sats.setCel`
- [x] `fe.inter.Sats.step2`
- [x] `fe.inter.Sats.trass`

<a id="block-10"></a>

## 5.10 · Мир и взаимодействия

Создание локации, испытания, ловушки и предметы.

- [x] `fe.loc.Land.newLoc`
- [x] `fe.loc.Probation.Probation`
- [x] `fe.loc.Trap.Trap`
- [x] `fe.serv.Interact.setDoor`
- [x] `fe.serv.Interact.update`
- [x] `fe.serv.Item.Item`
- [x] `fe.serv.Item.checkAuto`

<a id="block-11"></a>

## 5.11 · Экипировка

Броня, ремонт и масса.

- [x] `fe.unit.Armor.Armor`
- [x] `fe.unit.Armor.upgrade`
- [x] `fe.unit.Invent.favItem`
- [x] `fe.unit.Invent.nextItem`
- [x] `fe.unit.Invent.repWeapon`
- [x] `fe.unit.Invent.repairWeapon`
- [x] `fe.unit.Invent.retMass`

<a id="block-12"></a>

## 5.12 · Персонаж

Навыки, травмы и лечение.

- [x] `fe.unit.Pers.addSkill`
- [x] `fe.unit.Pers.repTex`
- [x] `fe.unit.Pers.trauma`
- [x] `fe.unit.Unit.expl`
- [x] `fe.unit.Unit.heal`
- [x] `fe.unit.Unit.setNull`
- [x] `fe.unit.UnitPet.heal`
- [x] `fe.unit.UnitPet.resurrect`

<a id="block-13"></a>

## 5.13 · Противники

Тревога, параметры и позиция.

- [x] `fe.unit.UnitAIRobot.alarma`
- [x] `fe.unit.UnitAlicorn.alarma`
- [x] `fe.unit.UnitAlicorn.budilo`
- [x] `fe.unit.UnitAlicorn.getXmlParam`
- [x] `fe.unit.UnitAnt.getXmlParam`
- [x] `fe.unit.UnitBloat.getXmlParam`
- [x] `fe.unit.UnitDamager.getXmlParam`
- [x] `fe.unit.UnitDron.alarma`
- [x] `fe.unit.UnitHellhound.getXmlParam`
- [x] `fe.unit.UnitProtect.setHero`
- [x] `fe.unit.UnitRaider.alarma`
- [x] `fe.unit.UnitRaider.getXmlParam`
- [x] `fe.unit.UnitSpriteBot.alarma`
- [x] `fe.unit.UnitTrigger.getXmlParam`
- [x] `fe.unit.UnitTurret.findCel`
- [x] `fe.unit.UnitTurret.setPos`
- [x] `fe.unit.UnitVortex.alarma`
- [x] `fe.unit.UnitZombie.alarma`
- [x] `fe.unit.UnitZombie.getXmlParam`
- [x] `fe.unit.UnitZombie.initBurn`
- [x] `fe.unit.UnitZombie.setPos`

<a id="block-14"></a>

## 5.14 · Игрок

Лечение, смена оружия и заклинания, вход в комнату.

- [x] `fe.unit.UnitPlayer.chSloy`
- [x] `fe.unit.UnitPlayer.changePaintWeapon`
- [x] `fe.unit.UnitPlayer.changeSpell`
- [x] `fe.unit.UnitPlayer.heal`
- [x] `fe.unit.UnitPlayer.inLoc`

<a id="block-15"></a>

## 5.15 · Оружие

Создание, атака, варианты и боеприпасы.

- [x] `fe.weapon.WThrow.attack`
- [x] `fe.weapon.Weapon.Weapon`
- [x] `fe.weapon.Weapon.checkAvail`
- [x] `fe.weapon.Weapon.unloadWeapon`
- [x] `fe.weapon.Weapon.updVariant`
- [x] `fe.weapon.Weapon.write`
