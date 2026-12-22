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
| Тесты рабочего пространства с ресурсами и `--include-ignored` | **278 из 278**, пропусков нет |
| `remains-logic` / `remains-sim` / `remains-import` / `remains-client` / `remains-replay` | 227 / 29 / 10 / 11 / 1 |
| Изолированные вызовы AIR и Rust | **461 из 461** |
| Дополнительные наблюдения после запуска новой игры в AIR | **3 126 из 3 126** |

### Сверка всех переписанных методов

[Реестр по методам](level-1-air.md) охватывает исходные 461 перевода в 18 блоках 1.05–1.22. Каждому методу соответствует отдельный сценарий. Список сверяется с таблицами `generated` и `native`. В него не входят 64 метода, изначально написанные вручную, и добавленный позже `Location.lighting`. Метод `Location.lighting2` входит.

| Результат сравнения | Методов |
|---|---:|
| Совпали выбранные поля, результаты, тип объекта или проверяемое условие | 416 |
| Обе реализации вернули `null` | 4 |
| Исходное тело метода пустое, обе реализации вернули `undefined` | 31 |
| Обе реализации завершились с `undefined`, внешние эффекты подтверждены лишь частично | 10 |

[Стенд](../tools/trace-matrix.ps1) работает с отдельной копией SWF и собственным идентификатором AIR. SHA-256 исходного `pfe.swf` в этом прогоне — `EE2599B0E518750C454B6D099FB28AFEA1E74507CAA59C9454D2F75DE97E30DD`. В копии заменяется точка входа MainFE, открывается доступ к непубличным членам и упрощаются конструкторы классов fe для создания изолированных объектов. Для `Part.Part` сохраняется исходный конструктор. [Проверяющая программа](../crates/remains-import/examples/air_matrix.rs) сверяет байты инструкций каждого из 461 методов с оригиналом перед запуском. Константы, видимость и окружение могут отличаться.

[Генератор](../tools/air_matrix.py) и [настройки сценариев](../tools/air_cases.txt) задают входы для [AIR](../tools/matrix.as.in) и Rust. Числа, строки и XML сравниваются раздельно. Для объектов проверяются явно выбранные поля или имя класса. Для часов проверяется синхронизация полей с таймером каждой среды. Для двух обработчиков выбора файла проверяются имя и завершение чтения тестового файла длиной 15 байт. Для карты проверяется запись пикселя, для двух обработчиков щелчка — остановка распространения события.

В Rust для теста применены заменители платформенных вызовов, включая операции рисования, загрузку, управление клипами и курсором. В AIR статические поля разделяются внутри прогона, в Rust каждый сценарий получает новый Runtime. Не проверены все ветви, последовательности случайных чисел, содержание всех кадров, воспроизведение звука и работа клиента целиком. В частности, десять проверок завершения перечислены в реестре как `undefined`.

По результатам сверки исправлено приведение MovieClip к DisplayObject в обработчике Appear.chBut. Для Res.getDate и объекта Date добавлено смещение местного времени. Стенд берёт смещение для тестовой даты из Windows. Вне стенда Runtime по умолчанию использует UTC, пока вызывающий код не задаст `local_offset_minutes`.

После запуска полный протокол находится в `extracted/matrix/report.txt`, записи в `air/air.log` и `rust.log`, контрольные суммы в `hashes.json`. Повторный запуск обновляет эти файлы.

### Сверка после запуска новой игры в AIR
[Проба AIR](../tools/level1.as.in) и [сравнение в Rust](../crates/remains-import/examples/level1.rs) дали 3 126 совпадений без пропусков. В число входят прежние 171 наблюдение. Для старых записей без ключа `timeout` остаётся исходный набор.

Проба охватывает все 18 переписанных блоков, выборочно проверяя методы в каждом. В частности, 1 428 позиций сверяются с обоими путями `collisionUnit`, 1 128 пикселей с `Grafon.setLight`, 240 значений с результатами прыжков 15 классов. Для рыбы исключён случайный прыжок с земли. Проверены также формулы урона и точности, навыки, доступ к замкам, форматирование времени и центрирование карты PipBuck. Число наблюдений не означает проверку всех 461 методов или полноты графического интерфейса.

В первом прогоне `Pers.getLockTip(4)` дважды дал 1 в AIR и 0 в Rust. После `newGame` в AIR поле `repair` равно 1, у `Runtime::instance("Pers")` начальное значение поля равно 0. Проба задаёт одинаковые значения 0–6 и проверяет результат при каждом. Полный процесс инициализации новой игры остаётся за пределами этой проверки.

## Повторение

Из корня проекта в PowerShell 7 с установленными Rust, Python, Java и FFDec и [локальной выгрузкой AS3](extraction.md) выполните команды ниже. AIR-проба работает в отдельной копии со своим идентификатором приложения.

```powershell
$env:REMAINS_GAME = 'C:\Remains'
./tools/build.ps1
cargo test --workspace --release --locked -- --include-ignored
./tools/trace-matrix.ps1
python tools/air_matrix.py compare --docs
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
