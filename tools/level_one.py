"""Work order for AS3 dependency level 1. Each class must have a single owner."""
from collections import defaultdict

# Explicit membership keeps new classes from silently drifting into the wrong batch.
BLOCKS = [
    ("Кампания и задания", "Game LandAct Quest", "Состояние мира, переходы, триггеры, счётчики и сохранение заданий."),
    ("Кадры, камера и загрузка", "BlitAnim Camera TextLoader LandLoader", "Кадры анимации, экранные координаты, прогресс и ошибки загрузки."),
    ("Базовые объекты", "Pt Obj Area Bonus", "Координаты, границы, видимость и состояние объектов."),
    ("Тайлы и комнаты", "Rooms Form Tile Land", "Шаблоны, формы, карта, освещение тайлов и сохранение объектов."),
    ("Локации", "Location", "Доступ к клеткам, размещение, столкновения, освещение и события комнаты."),
    ("Объекты локации", "Box CheckPoint Loot Probation Trap", "Опоры, двери, добыча, контрольные точки и волны."),
    ("Предметы и торговля", "Item LootGen Vendor Interact NPC Script", "Цены, шансы, условия взаимодействий, выдача и сохранение."),
    ("Инвентарь и характеристики", "Invent Armor Pers Coord", "Количество предметов, броня, навыки, опыт и здоровье."),
    ("Общая логика юнитов", "Unit VirtualUnit", "Столкновения, состояния, уровень, эффекты и точки крепления."),
    ("Игрок и способности", "UnitPlayer UnitPon UnitPonPon Effect Spell Mine", "Управление, движение, эффекты, магия и мины."),
    ("Оружие", "Weapon", "Параметры, боеприпасы, износ, урон, точность и темп стрельбы."),
    ("Снаряды и специальные атаки", "Bullet SmartBullet WClub WKick WMagic WPaint WPunch WThrow", "Попадания, броски, ближний бой и специальные режимы."),
    ("Персонажи и существа", "UnitAlicorn UnitAnt UnitBat UnitBloat UnitBloatEmitter UnitCaptive UnitFish UnitHellhound UnitMerc UnitMonstrik UnitMsp UnitNPC UnitPet UnitRaider UnitSlime UnitSpectre UnitZombie", "Прыжки, анимация, укрытия и особенности видов."),
    ("Роботы и механизмы", "UnitAIRobot UnitDamager UnitDestr UnitDron UnitEqd UnitGutsy UnitMWall UnitProtect UnitRobobrain UnitRoller UnitScythe UnitSentinel UnitSpriteBot UnitTransmitter UnitTrap UnitTrigger UnitTurret UnitVortex", "Ориентация, поиск цели, движение и механизмы."),
    ("Боссы и поезд", "UnitBossAlicorn UnitBossDron UnitBossEncl UnitBossNecr UnitBossRaider UnitBossUltra UnitThunderHead UnitThunderTurret UnitTrain", "Команды, фазы, части составных противников и атаки."),
    ("Ресурсы и звук", "Res Snd", "Тексты, форматирование, звук и музыка."),
    ("Графика", "Grafon BackObj Displ Part", "Фон, свет, эффекты, частицы и отрисовка."),
    ("Ввод и консоль", "Ctr Consol", "Клавиши, мышь, привязки и состояние ввода."),
    ("Интерфейс и SATS", "GUI Sats SatsCel Stand Appear", "Индикаторы, прицеливание, экипировка и внешность."),
    ("PipBuck", "PipBuck PipPage", "Страницы, вкладки, прокрутка, подсказки и выбор предметов."),
    ("Разделы PipBuck", "PipPageInfo PipPageInv PipPageMed PipPageOpt PipPageStat PipPageVault PipPageVend PipPageWork", "Карта, настройки, медицина, склад, торговля и мастерская."),
    ("Меню и мир", "MainMenu World", "Старт, загрузка, язык, меню, системные события и переход к игре."),
]


def plan(levels, states):
    groups = defaultdict(list)
    for key, level in levels.items():
        if level == 1:
            groups[key.split(".")[-2]].append(key)
    out = ["# Уровень 1 · план переноса", "",
           "[Карта методов](porting-levels.md#level-1) · [Реализации](porting-map.md) · [План блоков](../tools/level_one.py)", "",
           "Флажок означает наличие реализации. Все 525 методов уровня 1 перенесены в идиоматичный Rust "
           "(64 в `remains-data`/`remains-import`/`remains-sim`, 461 в [remains-logic::native](../crates/remains-logic/src/native/mod.rs)). "
           "Модуль `generated/` сохранён как эталон для дифференциальных тестов эквивалентности. "
           "Обращения к платформе и классам следующих уровней требуют обработчика. В клиенте часть методов имеет отдельную реализацию.", "",
           "Для всех 525 методов есть Rust-код. Подробности подключения и границы проверки приведены в "
           "[отчёте по уровню 1](level-1-results.md). Номер блока определяет порядок работы внутри уровня.", "",
           "| Блок | Подсистема | Всего | Вручную | Сгенерировано | Частично | Без кода |",
           "|---|---|---:|---:|---:|---:|---:|"]
    details = []
    total = [0]*5
    for i, (title, names, goal) in enumerate(BLOCKS, 1):
        block = f"1.{i:02}"
        keys = [k for name in names.split() for k in sorted(groups.pop(name))]
        done = sum(states.get(k) in ("ported", "verified") for k in keys)
        partial = sum(states.get(k) == "partial" for k in keys)
        generated = sum(states.get(k) == "generated" for k in keys)
        counts = [len(keys), done, generated, partial, len(keys)-done-generated-partial]
        total = [a+b for a,b in zip(total, counts)]
        out.append(f"| [{block}](#block-{i}) | {title} | " + " | ".join(map(str,counts)) + " |")
        details.extend([f'<a id="block-{i}"></a>', "", f"## {block} · {title}", "", goal, ""])
        for key in keys:
            mark = states.get(key)
            status = "x" if mark in ("ported","verified") else " "
            if mark == "generated":
                status = "x"
            suffix = " — сгенерировано" if mark=="generated" else " — частично" if mark == "partial" else ""
            details.append(f"- [{status}] `{key}`{suffix}")
        details.append("")
    if groups:
        raise ValueError(f"Unassigned classes: {list(groups)}")
    out.extend(["| | **Итого** | "+" | ".join(map(str,total))+" |", "",
                "После переноса проверяем рабочую область и сценарии клиента. В AIR сравниваем начальные данные, "
                "изменения состояния, события и результаты сохранения по блокам. Для случайных веток задаём одинаковые входные значения. "
                "Проверки отрисовки и звука фиксируем отдельно от проверок логики.", ""])
    return "\n".join(out+details)
