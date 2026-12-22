# Уровень 4 · план переноса

[Зависимости](porting-levels.md#level-4) · [Код](porting-map.md) · [Порядок блоков](../tools/level_four.py)

[Отчёт по каждому методу](level-4-air.md) · [Как повторить сверку](level-4-results.md)

Флажок означает наличие реализации. Для каждого метода приводится наиболее полный статус из карты. При сверке проверяются только наблюдения из отчёта. Частичные реализации отдельных подсистем клиента остаются в карте.

Обычная сборка использует [основные реализации](../crates/remains-logic/src/native/stage_four/mod.rs). Для сравнения с первоначальным переводом включите флаг Cargo `level-four-reference`. Команда `python tools/lower_level_one.py --level 4` обновляет только [эталонный перевод](../crates/remains-logic/src/level_four/mod.rs).

| Блок | Подсистема | Всего | Основной код | Только перевод | Частично | Без кода |
|---|---|---:|---:|---:|---:|---:|
| [4.01](#block-1) | Меню и текст | 3 | 3 | 0 | 0 | 0 |
| [4.02](#block-2) | Графика | 3 | 3 | 0 | 0 | 0 |
| [4.03](#block-3) | Внешность и управление | 5 | 5 | 0 | 0 | 0 |
| [4.04](#block-4) | Интерфейс | 10 | 10 | 0 | 0 | 0 |
| [4.05](#block-5) | Прицеливание и стенд | 5 | 5 | 0 | 0 | 0 |
| [4.06](#block-6) | Локации | 4 | 4 | 0 | 0 | 0 |
| [4.07](#block-7) | Экипировка | 2 | 2 | 0 | 0 | 0 |
| [4.08](#block-8) | Базовый персонаж | 6 | 6 | 0 | 0 | 0 |
| [4.09](#block-9) | Противники | 7 | 7 | 0 | 0 | 0 |
| [4.10](#block-10) | Способности | 8 | 8 | 0 | 0 | 0 |
| [4.11](#block-11) | Отображение | 5 | 5 | 0 | 0 | 0 |
| [4.12](#block-12) | Игрок | 4 | 4 | 0 | 0 | 0 |
| [4.13](#block-13) | Оружие | 7 | 7 | 0 | 0 | 0 |
| | **Итого** | 69 | 69 | 0 | 0 | 0 |

<a id="block-1"></a>

## 4.01 · Меню и текст

Подсказки и локализация.

- [x] `fe.MainMenu.infoOpt`
- [x] `fe.Res.guiText`
- [x] `fe.Res.pipText`

<a id="block-2"></a>

## 4.02 · Графика

Загрузка и частицы.

- [x] `fe.graph.Emitter.cast`
- [x] `fe.graph.GrLoader.funLoaded`
- [x] `fe.graph.Part.step`

<a id="block-3"></a>

## 4.03 · Внешность и управление

Цвета и привязки клавиш.

- [x] `fe.inter.Appear.chColor`
- [x] `fe.inter.Appear.changeHandler`
- [x] `fe.inter.Appear.load`
- [x] `fe.inter.Appear.openHandler`
- [x] `fe.inter.Ctr.Ctr`

<a id="block-4"></a>

## 4.04 · Интерфейс

Панели и страницы.

- [x] `fe.inter.GUI.infoEffText`
- [x] `fe.inter.GUI.infoText`
- [x] `fe.inter.GUI.setItems`
- [x] `fe.inter.GUI.setTopText`
- [x] `fe.inter.PipBuck.setPage`
- [x] `fe.inter.PipPage.page2Click`
- [x] `fe.inter.PipPage.selCatEvent`
- [x] `fe.inter.PipPage.setTopText`
- [x] `fe.inter.PipPageOpt.setStatus`
- [x] `fe.inter.PipPageStat.gotoDef`

<a id="block-5"></a>

## 4.05 · Прицеливание и стенд

Очередь действий и списки предметов.

- [x] `fe.inter.Sats.act`
- [x] `fe.inter.Sats.clearAll`
- [x] `fe.inter.Stand.createArmorList`
- [x] `fe.inter.Stand.createArtList`
- [x] `fe.inter.Stand.createWeaponLists`

<a id="block-6"></a>

## 4.06 · Локации

Комнаты и параметры ловушек.

- [x] `fe.loc.Area.Area`
- [x] `fe.loc.Location.Location`
- [x] `fe.loc.Location.rebuild`
- [x] `fe.loc.Trap.getXmlParam`

<a id="block-7"></a>

## 4.07 · Экипировка

Броня и заклинания.

- [x] `fe.unit.Armor.getXmlParam`
- [x] `fe.unit.Spell.Spell`

<a id="block-8"></a>

## 4.08 · Базовый персонаж

Параметры, тревога, цель и позиция.

- [x] `fe.unit.Unit.alarma`
- [x] `fe.unit.Unit.findCel`
- [x] `fe.unit.Unit.getXmlParam`
- [x] `fe.unit.Unit.initBurn`
- [x] `fe.unit.Unit.outLoc`
- [x] `fe.unit.Unit.setPos`

<a id="block-9"></a>

## 4.09 · Противники

Настройка героев.

- [x] `fe.unit.UnitAIRobot.setHero`
- [x] `fe.unit.UnitAnt.setHero`
- [x] `fe.unit.UnitBat.setHero`
- [x] `fe.unit.UnitBloat.setHero`
- [x] `fe.unit.UnitFish.setHero`
- [x] `fe.unit.UnitMonstrik.setHero`
- [x] `fe.unit.UnitZombie.setHero`

<a id="block-10"></a>

## 4.10 · Способности

Поиск целей, атаки и барьеры.

- [x] `fe.unit.UnitAlicorn.castShit`
- [x] `fe.unit.UnitAlicorn.telepat`
- [x] `fe.unit.UnitMWall.control`
- [x] `fe.unit.UnitMWall.setNull`
- [x] `fe.unit.UnitNPC.findCel`
- [x] `fe.unit.UnitPet.atk`
- [x] `fe.unit.UnitPet.findCel`
- [x] `fe.unit.VirtualUnit.die`

<a id="block-11"></a>

## 4.11 · Отображение

Визуальные компоненты и анимация.

- [x] `fe.unit.UnitEncl.addVisual`
- [x] `fe.unit.UnitMerc.addVisual`
- [x] `fe.unit.UnitMerc.remVisual`
- [x] `fe.unit.UnitMerc.setWeaponPos`
- [x] `fe.unit.UnitZebra.animate`

<a id="block-12"></a>

## 4.12 · Игрок

Оружие, управление и отображение.

- [x] `fe.unit.UnitPlayer.addVisual`
- [x] `fe.unit.UnitPlayer.changeWeaponNow`
- [x] `fe.unit.UnitPlayer.controlOff`
- [x] `fe.unit.UnitPlayer.setNull`

<a id="block-13"></a>

## 4.13 · Оружие

Параметры, трассировка и перезарядка.

- [x] `fe.weapon.WClub.setPers`
- [x] `fe.weapon.WMagic.setPers`
- [x] `fe.weapon.WPaint.setPaint`
- [x] `fe.weapon.WThrow.setTrass`
- [x] `fe.weapon.Weapon.getXmlParam`
- [x] `fe.weapon.Weapon.reloadWeapon`
- [x] `fe.weapon.Weapon.setTrass`
