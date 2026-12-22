BLOCKS = [
    ('Меню и текст', 'MainMenu Res', 'Подсказки и локализация.'),
    ('Графика', 'Emitter GrLoader Part', 'Загрузка и частицы.'),
    ('Внешность и управление', 'Appear Ctr', 'Цвета и привязки клавиш.'),
    ('Интерфейс', 'GUI PipBuck PipPage PipPageOpt PipPageStat', 'Панели и страницы.'),
    ('Прицеливание и стенд', 'Sats Stand', 'Очередь действий и списки предметов.'),
    ('Локации', 'Area Location Trap', 'Комнаты и параметры ловушек.'),
    ('Экипировка', 'Armor Spell', 'Броня и заклинания.'),
    ('Базовый персонаж', 'Unit', 'Параметры, тревога, цель и позиция.'),
    ('Противники', 'UnitAIRobot UnitAnt UnitBat UnitBloat UnitFish UnitMonstrik UnitZombie', 'Настройка героев.'),
    ('Способности', 'UnitAlicorn UnitMWall UnitNPC UnitPet VirtualUnit', 'Поиск целей, атаки и барьеры.'),
    ('Отображение', 'UnitEncl UnitMerc UnitZebra', 'Визуальные компоненты и анимация.'),
    ('Игрок', 'UnitPlayer', 'Оружие, управление и отображение.'),
    ('Оружие', 'WClub WMagic WPaint WThrow Weapon', 'Параметры, трассировка и перезарядка.'),
]

def plan(levels, states):
    groups = {}
    for key, level in levels.items():
        if level == 4:
            groups.setdefault(key.split(".")[-2], []).append(key)
    out = ["# Уровень 4 · план переноса", "",
           "[Зависимости](porting-levels.md#level-4) · [Код](porting-map.md) · [Порядок блоков](../tools/level_four.py)", "",
           "[Отчёт по каждому методу](level-4-air.md) · [Как повторить сверку](level-4-results.md)", "",
           "Флажок означает наличие реализации. Для каждого метода приводится наиболее полный статус из карты. "
           "При сверке проверяются только наблюдения из отчёта. Частичные реализации отдельных подсистем клиента остаются в карте.", "",
           "Обычная сборка использует [основные реализации](../crates/remains-logic/src/native/stage_four/mod.rs). "
           "Для сравнения с первоначальным переводом включите флаг Cargo "
           "`level-four-reference`. Команда `python tools/lower_level_one.py --level 4` обновляет только [эталонный перевод](../crates/remains-logic/src/level_four/mod.rs).", "",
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
        block = f"4.{i:02}"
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
