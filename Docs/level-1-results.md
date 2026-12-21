# Уровень 1 · результаты и границы переноса

[План по 22 блокам](level-1.md) · [Реализации по методам](porting-map.md) · [Иерархия](porting-levels.md#level-1)

В 22 блоках 525 методов. Все 525 имеют ручную, идиоматичную реализацию на Rust: 64 метода в блоках 1.01–1.05 (`remains-data`, `remains-import`, `remains-sim`) и 461 метод в блоках 1.05–1.22 ([remains-logic::native](../crates/remains-logic/src/native/mod.rs)). Исходный машинный перевод в [generated/](../crates/remains-logic/src/generated/mod.rs) сохранён как эталон для дифференциальных тестов эквивалентности. В одном методе могут сочетаться эталонный перевод и переписанная реализация — обе ссылки видны в карте. Счётчик методов характеризует наличие кода. Результаты проверок приведены отдельно.

## Устройство

Все 18 сгенерированных блоков (`block_05.rs`–`block_22.rs`) переписаны в отдельные читаемые модули с `snake_case`-именами, без `#![allow(...)]`, `local_param*` и `local_loc*`:

| Блок | Модуль | Методов |
|---|---|---:|
| 1.05 | [location.rs](../crates/remains-logic/src/native/location.rs) | 26 |
| 1.06 | [box_obj.rs](../crates/remains-logic/src/native/box_obj.rs) | 14 |
| 1.07 | [items.rs](../crates/remains-logic/src/native/items.rs) | 20 |
| 1.08 | [stats.rs](../crates/remains-logic/src/native/stats.rs) | 28 |
| 1.09 | [units.rs](../crates/remains-logic/src/native/units.rs) | 30 |
| 1.10 | [player.rs](../crates/remains-logic/src/native/player.rs) | 26 |
| 1.11 | [weapons.rs](../crates/remains-logic/src/native/weapons.rs) | 20 |
| 1.12 | [projectiles.rs](../crates/remains-logic/src/native/projectiles.rs) | 19 |
| 1.13 | [creatures.rs](../crates/remains-logic/src/native/creatures.rs) | 36 |
| 1.14 | [robots.rs](../crates/remains-logic/src/native/robots.rs) | 39 |
| 1.15 | [bosses.rs](../crates/remains-logic/src/native/bosses.rs) | 39 |
| 1.16 | [resources.rs](../crates/remains-logic/src/native/resources.rs) | 24 |
| 1.17 | [graphics.rs](../crates/remains-logic/src/native/graphics.rs) | 18 |
| 1.18 | [input.rs](../crates/remains-logic/src/native/input.rs) | 18 |
| 1.19 | [ui.rs](../crates/remains-logic/src/native/ui.rs) | 31 |
| 1.20 | [pipbuck.rs](../crates/remains-logic/src/native/pipbuck.rs) | 29 |
| 1.21 | [pipbuck_pages.rs](../crates/remains-logic/src/native/pipbuck_pages.rs) | 17 |
| 1.22 | [world.rs](../crates/remains-logic/src/native/world.rs) | 27 |

[Runtime](../crates/remains-logic/src/lib.rs) владеет объектами одного сеанса. Вызов по имени сначала проверяет `native::lookup`, а затем `generated::lookup` (выбирая реализацию подкласса, затем базового класса). Для запуска готовой сборки не нужны FFDec, Python и файлы AS3.

- **Оптимизации переписывания:**
  - Выход из комнаты в [travel.rs](../crates/remains-sim/src/travel.rs) и [scene.rs](../crates/remains-logic/src/scene.rs) использует прямой `collision_unit_grid(&Grid, x, y, w, h) -> bool` без создания `Runtime` и 1 200 объектов `Tile`.
  - В `Grafon.setLight` кэшируются `loc`/`space`/колонки, пиксели карты света пишутся напрямую через `write_pixel`.
  - Кэшированы повторяющиеся `c.get`, заменены `c.bin`/`c.coerce` на нативную арифметику и сравнения, `Math.*` — на `c.random()` / `std::f64::consts::PI` / `.floor()` / `.atan2()`, `Err(Flow::Return(...))` — на `return Ok(...)`. Убраны лишние аллокации `XMLList`, `Array`, `Date` и цепочки вложенных `c.set`.
  - Чистые формулы (урон, точность, скорость, XP, UI-вёрстка, панорама звука, цвета, коллизии) вынесены в типизированные функции без `Runtime`.
- **Расхождения, найденные и исправленные дифференциальными тестами:** `Snd.pshum` (ранний выход возвращает `Null`, а не `U`), `Location.randomUnit` (неизвестный тип и `null` возвращают `""`, а не `Null`), `World.getSave` (`c.coerce(data, "Object")` пропускает примитивы/строки как есть, а не `as_instance`).
- [Операции со значениями](../crates/remains-logic/src/ops.rs) и [XML](../crates/remains-logic/src/xml.rs) обслуживают свойства, преобразования, массивы, списки и фильтры. Импортёр через `bind_game_data` передаёт локальные таблицы `AllData` и `GameData`.
- [Сцена](../crates/remains-logic/src/scene.rs) хранит иерархию клипов, координаты тайлов, события и пиксели карты света.
- [Операции платформы](../crates/remains-logic/src/host.rs) частично реализованы в памяти. Остальные получают обработчик через `Runtime::new`. Без обработчика неизвестный вызов возвращает `Flow::Unbound`. В частности, оконному клиенту ещё нужны привязки звуковых каналов, асинхронных загрузчиков, части графических операций и методов следующих уровней. Состояние объектов модели не синхронизируется автоматически с `wgpu`.
- [Генератор](../tools/lower_level_one.py) остаётся для воспроизведения эталона `generated/` из локальной выгрузки FFDec.

## Что проверено

| Проверка | Результат |
|---|---|
| `cargo fmt --all -- --check` | Чисто |
| `cargo clippy --workspace --all-targets --release --locked -- -D warnings` | 0 ошибок, 0 предупреждений |
| `cargo test --workspace --release --locked` | **261 / 261** прошли (8 ignored, требуют `REMAINS_GAME`) |
| `remains-logic` (дифференциальные и модульные тесты `native/` vs `generated/`) | **224 / 224** прошли |
| `remains-sim` / `remains-import` / `remains-client` / `remains-replay` | 25 / 6 / 5 / 1 прошли |
| Покрытие таблицы диспетчеризации `native::lookup` | **461 / 461** (0 пропусков, 0 лишних) |
| Сборка Windows x64 (`+crt-static`) | `RemainsRust.exe`, `7 051 776` байт, SHA-256 `d4403567bd789de102de1fa04987a01a06d9e7ebfed3b56ac1ea41834a68f558` |

Ранее (до переписывания в `native/`) на локальной установке также были проверены 52 теста с `--include-ignored`, 9 smoke-сценариев оконного клиента, 171 наблюдение уровня 1 и 408 наблюдений уровня 0 против AIR, а также 2 900 тиков движения персонажа, 640 тиков ящиков, 120 тиков совместного движения и 117 начальных расстановок. Повторные прогоны с `--include-ignored`, smoke-тест клиента и сверка с AIR после переписывания в `native/` в этой сессии не запускались.

[Проба AIR](../tools/level1.as.in) и [сравнение в Rust](../crates/remains-import/examples/level1.rs) проверяют выбранные значения (в 171 наблюдение входят идентификатор стартовой комнаты и 91 код клавиши). Полное прохождение, фактическое воспроизведение звука, отрисовка всех экранов PipBuck и все ветви 525 методов не проверены.

## Повторение

Из корня проекта в PowerShell 7 с установленными Rust, Java и FFDec выполните команды ниже. AIR-проба работает в отдельной копии со своим идентификатором приложения.

```powershell
$env:REMAINS_GAME = 'C:\Remains'
./tools/build.ps1
cargo test --workspace --release --locked -- --include-ignored
./tools/trace-air.ps1 -Level1
./tools/trace-air.ps1 -Level0
./tools/trace-air.ps1
./dist/RemainsRust.exe --game-dir $env:REMAINS_GAME --smoke-test
```

При изменении аннотаций, генератора или [локальной выгрузки](extraction.md) обновите карту и проверьте сборку:

```powershell
python tools/class_fields.py
python tools/lower_level_one.py
cargo fmt --all
python tools/porting_map.py
python tools/porting_map.py --check
cargo check --workspace --all-targets
```
