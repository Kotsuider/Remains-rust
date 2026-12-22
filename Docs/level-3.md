# Уровень 3 · план переноса

[Зависимости](porting-levels.md#level-3) · [Код](porting-map.md) · [Порядок блоков](../tools/level_three.py)

[Отчёт по каждому методу](level-3-air.md) · [Как повторить сверку](level-3-results.md)

Флажок означает наличие реализации. Для каждого метода приводится наиболее полный статус из карты. При сверке проверяются только наблюдения из отчёта. Частичные реализации отдельных подсистем клиента остаются в карте.

Обычная сборка использует [основные реализации](../crates/remains-logic/src/native/stage_three/mod.rs). Для сравнения с первоначальным переводом используется функция Cargo `level-three-reference`. Команда `python tools/lower_level_one.py --level 3` обновляет только [эталонный перевод](../crates/remains-logic/src/level_three/mod.rs).

| Блок | Подсистема | Всего | Основной код | Только перевод | Частично | Без кода |
|---|---|---:|---:|---:|---:|---:|
| [3.01](#block-1) | Ресурсы и меню | 5 | 5 | 0 | 0 | 0 |
| [3.02](#block-2) | Графика | 7 | 7 | 0 | 0 | 0 |
| [3.03](#block-3) | Интерфейс | 8 | 8 | 0 | 0 | 0 |
| [3.04](#block-4) | Мир | 10 | 10 | 0 | 0 | 0 |
| [3.05](#block-5) | Взаимодействия | 5 | 5 | 0 | 0 | 0 |
| [3.06](#block-6) | Характеристики | 3 | 3 | 0 | 0 | 0 |
| [3.07](#block-7) | Базовый персонаж | 10 | 10 | 0 | 0 | 0 |
| [3.08](#block-8) | Сохранение | 12 | 12 | 0 | 0 | 0 |
| [3.09](#block-9) | Аликорны | 5 | 5 | 0 | 0 | 0 |
| [3.10](#block-10) | Движение | 11 | 11 | 0 | 0 | 0 |
| [3.11](#block-11) | Анимация | 9 | 9 | 0 | 0 | 0 |
| [3.12](#block-12) | Игрок | 6 | 6 | 0 | 0 | 0 |
| [3.13](#block-13) | Оружие | 13 | 13 | 0 | 0 | 0 |
| | **Итого** | 104 | 104 | 0 | 0 | 0 |

<a id="block-1"></a>

## 3.01 · Ресурсы и меню

Новая игра, сообщения, текст и звук.

- [x] `fe.MainMenu.funNewGame`
- [x] `fe.Obj.err`
- [x] `fe.Pt.err`
- [x] `fe.Res.txt`
- [x] `fe.Snd.load`

<a id="block-2"></a>

## 3.02 · Графика

Загрузка, частицы и внешность.

- [x] `fe.graph.Emitter.init`
- [x] `fe.graph.Grafon.Grafon`
- [x] `fe.graph.Grafon.checkLoaded`
- [x] `fe.graph.Part.initBlit`
- [x] `fe.graph.Part.setNull`
- [x] `fe.inter.Appear.setColor`
- [x] `fe.inter.Appear.setTransforms`

<a id="block-3"></a>

## 3.03 · Интерфейс

Панели, прокрутка, клавиши и цели.

- [x] `fe.inter.GUI.messText`
- [x] `fe.inter.GUI.showPortCel`
- [x] `fe.inter.PipBuck.setRPanel`
- [x] `fe.inter.PipPage.setStatus`
- [x] `fe.inter.PipPage.statScroll`
- [x] `fe.inter.PipPageOpt.optScroll`
- [x] `fe.inter.PipPageOpt.unshowSetKey`
- [x] `fe.inter.SatsCel.remove`

<a id="block-4"></a>

## 3.04 · Мир

Комнаты, ловушки, освещение и вода.

- [x] `fe.loc.Box.setDoor`
- [x] `fe.loc.CheckPoint.remVisual`
- [x] `fe.loc.Game.getScript`
- [x] `fe.loc.Land.artStep`
- [x] `fe.loc.Location.buildLoc`
- [x] `fe.loc.Location.createHealBonus`
- [x] `fe.loc.Location.lightAll`
- [x] `fe.loc.Location.recalcWater`
- [x] `fe.loc.Trap.die`
- [x] `fe.loc.Trap.remVisual`

<a id="block-5"></a>

## 3.05 · Взаимодействия

Действия, эффекты и сохранение мин.

- [x] `fe.serv.Interact.move`
- [x] `fe.serv.NPC.init`
- [x] `fe.unit.Coord.step`
- [x] `fe.unit.Effect.checkT`
- [x] `fe.unit.Mine.save`

<a id="block-6"></a>

## 3.06 · Характеристики

Создание персонажа, травмы и инвентарь.

- [x] `fe.unit.Pers.Pers`
- [x] `fe.unit.Pers.setInvParameters`
- [x] `fe.unit.Pers.traumaParameters`

<a id="block-7"></a>

## 3.07 · Базовый персонаж

Отображение, цели и выход из приседа.

- [x] `fe.unit.Unit.addVisual`
- [x] `fe.unit.Unit.exterminate`
- [x] `fe.unit.Unit.findGrenades`
- [x] `fe.unit.Unit.findLevit`
- [x] `fe.unit.Unit.initBlit`
- [x] `fe.unit.Unit.initIco`
- [x] `fe.unit.Unit.remVisual`
- [x] `fe.unit.Unit.setCel`
- [x] `fe.unit.Unit.setHero`
- [x] `fe.unit.Unit.unsit`

<a id="block-8"></a>

## 3.08 · Сохранение

Состояние персонажей и зомби.

- [x] `fe.unit.UnitAIRobot.save`
- [x] `fe.unit.UnitBloat.save`
- [x] `fe.unit.UnitBossRaider.save`
- [x] `fe.unit.UnitBossUltra.save`
- [x] `fe.unit.UnitCaptive.save`
- [x] `fe.unit.UnitDamager.save`
- [x] `fe.unit.UnitPonPon.save`
- [x] `fe.unit.UnitTrap.save`
- [x] `fe.unit.UnitTrigger.save`
- [x] `fe.unit.UnitTurret.save`
- [x] `fe.unit.UnitZombie.save`
- [x] `fe.unit.UnitZombie.vykop`

<a id="block-9"></a>

## 3.09 · Аликорны

Поиск объектов, оружие и графика.

- [x] `fe.unit.UnitAlicorn.findBox`
- [x] `fe.unit.UnitAlicorn.save`
- [x] `fe.unit.UnitAlicorn.visDetails`
- [x] `fe.unit.UnitBossAlicorn.findBox`
- [x] `fe.unit.UnitBossAlicorn.setWeaponPos`

<a id="block-10"></a>

## 3.10 · Движение

Силы, команды и питомцы.

- [x] `fe.unit.UnitDron.forces`
- [x] `fe.unit.UnitDron.save`
- [x] `fe.unit.UnitGutsy.forces`
- [x] `fe.unit.UnitNecros.forces`
- [x] `fe.unit.UnitPet.forces`
- [x] `fe.unit.UnitPet.visCelUnit`
- [x] `fe.unit.UnitPet.visDetails`
- [x] `fe.unit.UnitSpectre.command`
- [x] `fe.unit.UnitSpectre.forces`
- [x] `fe.unit.UnitSpriteBot.forces`
- [x] `fe.unit.UnitVortex.forces`

<a id="block-11"></a>

## 3.11 · Анимация

Анимации и оружие противников.

- [x] `fe.unit.UnitEncl.animate`
- [x] `fe.unit.UnitEqd.animate`
- [x] `fe.unit.UnitHellhound.animate`
- [x] `fe.unit.UnitHellhound.look`
- [x] `fe.unit.UnitProtect.animate`
- [x] `fe.unit.UnitRaider.animate`
- [x] `fe.unit.UnitRaider.save`
- [x] `fe.unit.UnitRaider.setWeaponPos`
- [x] `fe.unit.UnitRanger.animate`

<a id="block-12"></a>

## 3.12 · Игрок

Анимации, телекинез, видимость и звуки.

- [x] `fe.unit.UnitPlayer.anim`
- [x] `fe.unit.UnitPlayer.dropTeleObj`
- [x] `fe.unit.UnitPlayer.lookInvis`
- [x] `fe.unit.UnitPlayer.setWeaponPos`
- [x] `fe.unit.UnitPlayer.sndFall`
- [x] `fe.unit.UnitPlayer.sndStep`

<a id="block-13"></a>

## 3.13 · Оружие

Трассировка, удары и боеприпасы.

- [x] `fe.weapon.Bullet.err`
- [x] `fe.weapon.Bullet.setNull`
- [x] `fe.weapon.MagSymbol.err`
- [x] `fe.weapon.MagSymbol.setNull`
- [x] `fe.weapon.Trasser.trass`
- [x] `fe.weapon.WClub.addVisual`
- [x] `fe.weapon.WClub.crash`
- [x] `fe.weapon.WClub.remVisual`
- [x] `fe.weapon.WClub.weaponAttack`
- [x] `fe.weapon.WThrow.setNull`
- [x] `fe.weapon.Weapon.isLine`
- [x] `fe.weapon.Weapon.setAmmo`
- [x] `fe.weapon.Weapon.setPers`
