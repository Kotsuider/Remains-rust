# Уровень 2 · план переноса

[Зависимости](porting-levels.md#level-2) · [Код](porting-map.md) · [Порядок блоков](../tools/level_two.py)

[Отчёт по каждому методу](level-2-air.md) · [Как повторить сверку](level-2-results.md)

Флажок означает наличие реализации. Для каждого метода приводится наиболее полный статус из карты. При сверке проверяются только наблюдения из отчёта. Частичные реализации отдельных подсистем клиента остаются в карте.

Обычная сборка использует [основные реализации](../crates/remains-logic/src/native/stage_two/mod.rs), музыку и освещение из `native`. Для сравнения с первоначальным переводом используется функция Cargo `level-two-reference`. Команда `python tools/lower_level_one.py --level 2` обновляет только [эталонный перевод](../crates/remains-logic/src/level_two/mod.rs).

| Блок | Подсистема | Всего | Основной код | Только перевод | Частично | Без кода |
|---|---|---:|---:|---:|---:|---:|
| [2.01](#block-1) | Музыка и фоновые звуки | 4 | 4 | 0 | 0 | 0 |
| [2.02](#block-2) | Текст и загрузка | 7 | 7 | 0 | 0 | 0 |
| [2.03](#block-3) | Меню и ввод | 13 | 13 | 0 | 0 | 0 |
| [2.04](#block-4) | Игровой интерфейс | 10 | 10 | 0 | 0 | 0 |
| [2.05](#block-5) | PipBuck | 15 | 15 | 0 | 0 | 0 |
| [2.06](#block-6) | S.A.T.S. | 2 | 2 | 0 | 0 | 0 |
| [2.07](#block-7) | Графика | 10 | 10 | 0 | 0 | 0 |
| [2.08](#block-8) | Кампания и комнаты | 8 | 8 | 0 | 0 | 0 |
| [2.09](#block-9) | Локация | 15 | 15 | 0 | 0 | 0 |
| [2.10](#block-10) | Объекты и добыча | 12 | 12 | 0 | 0 | 0 |
| [2.11](#block-11) | Взаимодействия | 8 | 8 | 0 | 0 | 0 |
| [2.12](#block-12) | Характеристики | 9 | 9 | 0 | 0 | 0 |
| [2.13](#block-13) | Предметы и эффекты | 7 | 7 | 0 | 0 | 0 |
| [2.14](#block-14) | Базовый персонаж | 15 | 15 | 0 | 0 | 0 |
| [2.15](#block-15) | Пони и игрок | 9 | 9 | 0 | 0 | 0 |
| [2.16](#block-16) | Оружие | 10 | 10 | 0 | 0 | 0 |
| [2.17](#block-17) | Боссы | 9 | 9 | 0 | 0 | 0 |
| [2.18](#block-18) | Противники и механизмы | 24 | 24 | 0 | 0 | 0 |
| [2.19](#block-19) | Спутники | 4 | 4 | 0 | 0 | 0 |
| | **Итого** | 191 | 191 | 0 | 0 | 0 |

<a id="block-1"></a>

## 2.01 · Музыка и фоновые звуки

Приоритет боя, громкость, смена трека и затухание каналов.

- [x] `fe.Snd.combatMusic`
- [x] `fe.Snd.mmLoaded`
- [x] `fe.Snd.step`
- [x] `fe.Snd.updateMusicVol`

<a id="block-2"></a>

## 2.02 · Текст и загрузка

Подстановки клавиш, сообщения, завершение и ошибки загрузки.

- [x] `fe.Res.addKeys`
- [x] `fe.Res.messText`
- [x] `fe.TextLoader.onCompleteLoadText`
- [x] `fe.TextLoader.onErrorLoadText`
- [x] `fe.World.onCompleteLoadLang`
- [x] `fe.World.onErrorLoadLang`
- [x] `fe.graph.GrLoader.funProgress`

<a id="block-3"></a>

## 2.03 · Меню и ввод

Выбор сложности, отмена действий, размер меню, привязки и события мыши.

- [x] `fe.MainMenu.funAdv`
- [x] `fe.MainMenu.funAdvR`
- [x] `fe.MainMenu.funLoadCancel`
- [x] `fe.MainMenu.funNewCancel`
- [x] `fe.MainMenu.funNewDif`
- [x] `fe.MainMenu.mainNewOn`
- [x] `fe.MainMenu.setMenuSize`
- [x] `fe.inter.Consol.onButClose`
- [x] `fe.inter.Ctr.load`
- [x] `fe.inter.Ctr.onMiddleMouseDown1`
- [x] `fe.inter.Ctr.onMouseDown1`
- [x] `fe.inter.Ctr.onMouseWheel1`
- [x] `fe.inter.Ctr.onRightMouseDown1`

<a id="block-4"></a>

## 2.04 · Игровой интерфейс

Здоровье, мана, оружие, избранное, питомец, диалоги и видимость HUD.

- [x] `fe.inter.GUI.critHP`
- [x] `fe.inter.GUI.dialText`
- [x] `fe.inter.GUI.dif`
- [x] `fe.inter.GUI.impMess`
- [x] `fe.inter.GUI.setFavs`
- [x] `fe.inter.GUI.setMana`
- [x] `fe.inter.GUI.setPet`
- [x] `fe.inter.GUI.setSelector`
- [x] `fe.inter.GUI.setVisibility`
- [x] `fe.inter.GUI.setWeapon`

<a id="block-5"></a>

## 2.05 · PipBuck

Категории, прокрутка, масштабирование, статистика и обновление страниц.

- [x] `fe.inter.PipBuck.ritem1`
- [x] `fe.inter.PipBuck.ritem2`
- [x] `fe.inter.PipBuck.snd`
- [x] `fe.inter.PipBuck.step`
- [x] `fe.inter.PipPage.initCats`
- [x] `fe.inter.PipPage.onMouseWheel1`
- [x] `fe.inter.PipPage.setCats`
- [x] `fe.inter.PipPage.setIco`
- [x] `fe.inter.PipPage.setStatItems`
- [x] `fe.inter.PipPageInfo.funZoomM`
- [x] `fe.inter.PipPageInfo.funZoomP`
- [x] `fe.inter.PipPageInfo.onMouseUp`
- [x] `fe.inter.PipPageInfo.scroll`
- [x] `fe.inter.PipPageStat.setSigns`
- [x] `fe.inter.PipPageVault.setStatItem`

<a id="block-6"></a>

## 2.06 · S.A.T.S.

Создание цели и расчёт точности.

- [x] `fe.inter.Sats.getPrec`
- [x] `fe.inter.SatsCel.SatsCel`

<a id="block-7"></a>

## 2.07 · Графика

Материалы, цвет, курсоры, фон, частицы и вода.

- [x] `fe.graph.BackObj.BackObj`
- [x] `fe.graph.Emitter.Emitter`
- [x] `fe.graph.Grafon.createCursors`
- [x] `fe.graph.Grafon.drawBackWall`
- [x] `fe.graph.Grafon.drawFon`
- [x] `fe.graph.Grafon.drawKusok`
- [x] `fe.graph.Grafon.drawWater`
- [x] `fe.graph.Grafon.getSpriteList`
- [x] `fe.graph.Material.Material`
- [x] `fe.inter.Appear.colorToTransform`

<a id="block-8"></a>

## 2.08 · Кампания и комнаты

Время, сохранение, сложность, загрузка комнат и проверка волн.

- [x] `fe.loc.Game.gameTime`
- [x] `fe.loc.Game.save`
- [x] `fe.loc.CheckPoint.save`
- [x] `fe.loc.Land.artBabah`
- [x] `fe.loc.Land.setLocDif`
- [x] `fe.loc.LandLoader.LandLoader`
- [x] `fe.loc.LandLoader.onCompleteLoadRooms`
- [x] `fe.loc.Probation.checkWave`

<a id="block-9"></a>

## 2.09 · Локация

Объекты, двери, лифты, тайлы, видимость, освещение и карта.

- [x] `fe.loc.Location.addObj`
- [x] `fe.loc.Location.allAct`
- [x] `fe.loc.Location.drawMap`
- [x] `fe.loc.Location.earthQuake`
- [x] `fe.loc.Location.getDist`
- [x] `fe.loc.Location.isLine`
- [x] `fe.loc.Location.lighting`
- [x] `fe.loc.Location.remObj`
- [x] `fe.loc.Location.saveObjs`
- [x] `fe.loc.Location.setDoor`
- [x] `fe.loc.Location.tileKontur`
- [x] `fe.loc.Area.setLift`
- [x] `fe.loc.Tile.dec`
- [x] `fe.loc.Tile.die`
- [x] `fe.loc.Trap.bindTile`

<a id="block-10"></a>

## 2.10 · Объекты и добыча

Столкновения, движение, состояние дверей, отображение и сохранение.

- [x] `fe.Obj.ggModum`
- [x] `fe.Obj.remVisual`
- [x] `fe.loc.Box.bindMove`
- [x] `fe.loc.Box.collisionAll`
- [x] `fe.loc.Box.initDoor`
- [x] `fe.loc.Box.save`
- [x] `fe.loc.Box.setNull`
- [x] `fe.loc.Box.setVisState`
- [x] `fe.loc.Box.sound`
- [x] `fe.loc.Loot.addVisual`
- [x] `fe.loc.Loot.checkStay`
- [x] `fe.loc.Bonus.Bonus`

<a id="block-11"></a>

## 2.11 · Взаимодействия

Условия действий, реплики, сценарии и сохранение торговца.

- [x] `fe.serv.Desintegr.Desintegr`
- [x] `fe.serv.Interact.beginAct`
- [x] `fe.serv.Interact.needRuna`
- [x] `fe.serv.Interact.robocellFail`
- [x] `fe.serv.Interact.sound`
- [x] `fe.serv.NPC.refresh`
- [x] `fe.serv.Script.Script`
- [x] `fe.serv.Vendor.save`

<a id="block-12"></a>

## 2.12 · Характеристики

Навыки, перки, броня, опыт, взлом и сохранение параметров.

- [x] `fe.unit.Pers.armorParameters`
- [x] `fe.unit.Pers.getLockPickTime`
- [x] `fe.unit.Pers.getSkillLevel`
- [x] `fe.unit.Pers.getWeapLevel`
- [x] `fe.unit.Pers.perkPoss`
- [x] `fe.unit.Pers.recalcXP`
- [x] `fe.unit.Pers.save`
- [x] `fe.unit.Pers.setForcLevel`
- [x] `fe.unit.Pers.setSkillParam`

<a id="block-13"></a>

## 2.13 · Предметы и эффекты

Ремонт, инвентарь, мины, заклинания и создание эффектов.

- [x] `fe.unit.Armor.repair`
- [x] `fe.unit.Coord.Coord`
- [x] `fe.unit.Effect.Effect`
- [x] `fe.unit.Invent.plus`
- [x] `fe.unit.Mine.activate`
- [x] `fe.unit.Mine.setLevel`
- [x] `fe.unit.Spell.cast_kdash`

<a id="block-14"></a>

## 2.14 · Базовый персонаж

Силы, лестницы, столкновения, урон, эффекты, звук и сохранение.

- [x] `fe.unit.Unit.checkDiagon`
- [x] `fe.unit.Unit.checkStairs`
- [x] `fe.unit.Unit.collisionAll`
- [x] `fe.unit.Unit.forces`
- [x] `fe.unit.Unit.getName`
- [x] `fe.unit.Unit.getTileVisi`
- [x] `fe.unit.Unit.initIcos`
- [x] `fe.unit.Unit.look`
- [x] `fe.unit.Unit.save`
- [x] `fe.unit.Unit.setEffParams`
- [x] `fe.unit.Unit.sndRunPlay`
- [x] `fe.unit.Unit.sound`
- [x] `fe.unit.Unit.visDetails`
- [x] `fe.unit.VirtualUnit.damage`
- [x] `fe.unit.VirtualUnit.udarBullet`

<a id="block-15"></a>

## 2.15 · Пони и игрок

Поза, силы, прицел, крепление оружия, шаги и приземление.

- [x] `fe.unit.UnitPon.setWeaponPos`
- [x] `fe.unit.UnitPon.sndFall`
- [x] `fe.unit.UnitPon.sndStep`
- [x] `fe.unit.UnitPlayer.checkPort`
- [x] `fe.unit.UnitPlayer.forces`
- [x] `fe.unit.UnitPlayer.lineCel`
- [x] `fe.unit.UnitPlayer.otherVisual`
- [x] `fe.unit.UnitPlayer.sit`
- [x] `fe.unit.UnitPlayer.visDetails`

<a id="block-16"></a>

## 2.16 · Оружие

Линия прицела, атаки, снаряды, анимация и сброс оружия.

- [x] `fe.weapon.Bullet.sound`
- [x] `fe.weapon.Trasser.run`
- [x] `fe.weapon.WClub.lineCel`
- [x] `fe.weapon.WClub.shoot`
- [x] `fe.weapon.WPaint.actions`
- [x] `fe.weapon.WPaint.attack`
- [x] `fe.weapon.WPaint.lineCel`
- [x] `fe.weapon.WThrow.animate`
- [x] `fe.weapon.Weapon.addVisual`
- [x] `fe.weapon.Weapon.setNull`

<a id="block-17"></a>

## 2.17 · Боссы

Масштабирование, защита, телекинез и анимации.

- [x] `fe.unit.UnitBossAlicorn.setLevel`
- [x] `fe.unit.UnitBossAlicorn.throwTele`
- [x] `fe.unit.UnitBossDron.setLevel`
- [x] `fe.unit.UnitBossEncl.animate`
- [x] `fe.unit.UnitBossEncl.setLevel`
- [x] `fe.unit.UnitBossNecr.resetProtect`
- [x] `fe.unit.UnitBossNecr.setLevel`
- [x] `fe.unit.UnitBossRaider.setLevel`
- [x] `fe.unit.UnitBossUltra.setLevel`

<a id="block-18"></a>

## 2.18 · Противники и механизмы

Уровни, выбор цели, прыжки, лестницы и специальные действия.

- [x] `fe.unit.UnitAlicorn.setLevel`
- [x] `fe.unit.UnitAlicorn.throwTele`
- [x] `fe.unit.UnitAnt.animate`
- [x] `fe.unit.UnitAnt.checkStairs`
- [x] `fe.unit.UnitBloat.incStat`
- [x] `fe.unit.UnitBloat.otbros`
- [x] `fe.unit.UnitEncl.setLevel`
- [x] `fe.unit.UnitGutsy.animate`
- [x] `fe.unit.UnitGutsy.setLevel`
- [x] `fe.unit.UnitHellhound.checkJump`
- [x] `fe.unit.UnitHellhound.checkStairs`
- [x] `fe.unit.UnitMerc.animate`
- [x] `fe.unit.UnitMonstrik.animate`
- [x] `fe.unit.UnitNecros.animate`
- [x] `fe.unit.UnitRaider.checkJump`
- [x] `fe.unit.UnitSentinel.setLevel`
- [x] `fe.unit.UnitSlime.setCel`
- [x] `fe.unit.UnitThunderHead.animate`
- [x] `fe.unit.UnitThunderTurret.run`
- [x] `fe.unit.UnitTransmitter.locout`
- [x] `fe.unit.UnitZebra.showThis`
- [x] `fe.unit.UnitZombie.checkJump`
- [x] `fe.unit.UnitZombie.findSuper`
- [x] `fe.unit.UnitZombie.setLevel`

<a id="block-19"></a>

## 2.19 · Спутники

Выбор точки полёта, перемещение и анимация.

- [x] `fe.unit.UnitPet.animate`
- [x] `fe.unit.UnitPet.getFlyPoint`
- [x] `fe.unit.UnitPet.goto`
- [x] `fe.unit.UnitPhoenix.animate`
