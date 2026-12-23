BLOCKS = [
    ('Меню и мир', 'MainMenu World', 'Меню, загрузка, выход и сообщения.'),
    ('Графика и камера', 'Emitter Grafon Camera', 'Частицы, объекты и масштаб.'),
    ('Внешность', 'Appear', 'Настройки, язык и сохранение.'),
    ('Интерфейс', 'GUI PipBuck', 'HUD, выбор цели и страницы.'),
    ('Справка', 'PipPage PipPageInfo', 'Тексты, задания, статистика и уязвимости.'),
    ('Инвентарь и медицина', 'PipPageInv PipPageMed PipPageStat', 'Предметы, состояние и навыки.'),
    ('Настройки', 'PipPageOpt', 'Клавиши и сохранения.'),
    ('Торговля и мастерская', 'PipPageVend PipPageWork', 'Выбор покупки и схемы.'),
    ('SATS', 'Sats', 'Цели и траектория.'),
    ('Мир и взаимодействия', 'Land Probation Trap Interact Item', 'Создание локации, испытания, ловушки и предметы.'),
    ('Экипировка', 'Armor Invent', 'Броня, ремонт и масса.'),
    ('Персонаж', 'Pers Unit UnitPet', 'Навыки, травмы и лечение.'),
    ('Противники', 'UnitAIRobot UnitAlicorn UnitAnt UnitBloat UnitDamager UnitDron UnitHellhound UnitProtect UnitRaider UnitSpriteBot UnitTrigger UnitTurret UnitVortex UnitZombie', 'Тревога, параметры и позиция.'),
    ('Игрок', 'UnitPlayer', 'Лечение, смена оружия и заклинания, вход в комнату.'),
    ('Оружие', 'WThrow Weapon', 'Создание, атака, варианты и боеприпасы.'),
]

def plan(levels, states):
    groups = {}
    for key, level in levels.items():
        if level == 5:
            groups.setdefault(key.split(".")[-2], []).append(key)
    out = ["# Уровень 5 · план переноса", "",
           "[Зависимости](porting-levels.md#level-5) · [Код](porting-map.md) · [Порядок блоков](../tools/level_five.py)", "",
           "[Отчёт по каждому методу](level-5-air.md) · [Как повторить сверку](level-5-results.md)", "",
           "Флажок означает наличие реализации. Для каждого метода приводится наиболее полный статус из карты. "
           "При сверке проверяются только наблюдения из отчёта. Частичные реализации отдельных подсистем клиента остаются в карте.", "",
           "Обычная сборка использует [основные реализации](../crates/remains-logic/src/native/stage_five/mod.rs). "
           "Для сравнения с первоначальным переводом включите флаг Cargo "
           "`level-five-reference`. Команда `python tools/lower_level_one.py --level 5` обновляет только [эталонный перевод](../crates/remains-logic/src/level_five/mod.rs).", "",
           "| Блок | Подсистема | Всего | Основной код | Только перевод | Частично | Без кода |",
           "|---|---|---:|---:|---:|---:|---:|"]
    details = []
    totals = [0] * 5
    for i, (title, names, scope) in enumerate(BLOCKS, 1):
        keys = [k for name in names.split() for k in sorted(groups.pop(name))]
        done = sum(states.get(k) in ("ported", "verified") for k in keys)
        partial = sum(states.get(k) == "partial" for k in keys)
        translated = sum(states.get(k) == "generated" for k in keys)
        counts = [len(keys), done, translated, partial, len(keys) - done - translated - partial]
        totals = [a + b for a, b in zip(totals, counts)]
        block = f"5.{i:02}"
        out.append(f"| [{block}](#block-{i}) | {title} | " + " | ".join(map(str, counts)) + " |")
        details.extend(["", f'<a id="block-{i}"></a>', "", f"## {block} · {title}", "", scope, ""])
        for key in keys:
            mark = states.get(key)
            check = "x" if mark in ("ported", "verified", "generated") else " "
            suffix = {"generated": " — перевод", "partial": " — частично", "verified": " — сверено"}.get(mark, "")
            details.append(f"- [{check}] `{key}`{suffix}")
    if groups:
        raise ValueError(f"Unassigned classes: {list(groups)}")
    out.append("| | **Итого** | " + " | ".join(map(str, totals)) + " |")
    return "\n".join(out + details) + "\n"
