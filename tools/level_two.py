"""Dependency level 2. Keep every class in exactly one work block."""

BLOCKS = [
    ("Музыка и фоновые звуки", "Snd", "Приоритет боя, громкость, смена трека и затухание каналов."),
    ("Текст и загрузка", "Res TextLoader World GrLoader", "Подстановки клавиш, сообщения, завершение и ошибки загрузки."),
    ("Меню и ввод", "MainMenu Consol Ctr", "Выбор сложности, отмена действий, размер меню, привязки и события мыши."),
    ("Игровой интерфейс", "GUI", "Здоровье, мана, оружие, избранное, питомец, диалоги и видимость HUD."),
    ("PipBuck", "PipBuck PipPage PipPageInfo PipPageStat PipPageVault", "Категории, прокрутка, масштабирование, статистика и обновление страниц."),
    ("S.A.T.S.", "Sats SatsCel", "Создание цели и расчёт точности."),
    ("Графика", "BackObj Emitter Grafon Material Appear", "Материалы, цвет, курсоры, фон, частицы и вода."),
    ("Кампания и комнаты", "Game CheckPoint Land LandLoader Probation", "Время, сохранение, сложность, загрузка комнат и проверка волн."),
    ("Локация", "Location Area Tile Trap", "Объекты, двери, лифты, тайлы, видимость, освещение и карта."),
    ("Объекты и добыча", "Obj Box Loot Bonus", "Столкновения, движение, состояние дверей, отображение и сохранение."),
    ("Взаимодействия", "Desintegr Interact NPC Script Vendor", "Условия действий, реплики, сценарии и сохранение торговца."),
    ("Характеристики", "Pers", "Навыки, перки, броня, опыт, взлом и сохранение параметров."),
    ("Предметы и эффекты", "Armor Coord Effect Invent Mine Spell", "Ремонт, инвентарь, мины, заклинания и создание эффектов."),
    ("Базовый персонаж", "Unit VirtualUnit", "Силы, лестницы, столкновения, урон, эффекты, звук и сохранение."),
    ("Пони и игрок", "UnitPon UnitPlayer", "Поза, силы, прицел, крепление оружия, шаги и приземление."),
    ("Оружие", "Bullet Trasser WClub WPaint WThrow Weapon", "Линия прицела, атаки, снаряды, анимация и сброс оружия."),
    ("Боссы", "UnitBossAlicorn UnitBossDron UnitBossEncl UnitBossNecr UnitBossRaider UnitBossUltra", "Масштабирование, защита, телекинез и анимации."),
    ("Противники и механизмы", "UnitAlicorn UnitAnt UnitBloat UnitEncl UnitGutsy UnitHellhound UnitMerc UnitMonstrik UnitNecros UnitRaider UnitSentinel UnitSlime UnitThunderHead UnitThunderTurret UnitTransmitter UnitZebra UnitZombie", "Уровни, выбор цели, прыжки, лестницы и специальные действия."),
    ("Спутники", "UnitPet UnitPhoenix", "Выбор точки полёта, перемещение и анимация."),
]


def plan(levels, states):
    groups = {}
    for key, level in levels.items():
        if level == 2:
            groups.setdefault(key.split(".")[-2], []).append(key)
    out = ["# Уровень 2 · план переноса", "",
           "[Зависимости](porting-levels.md#level-2) · [Код](porting-map.md) · [Порядок блоков](../tools/level_two.py)", "",
           "[Отчёт по каждому методу](level-2-air.md) · [Как повторить сверку](level-2-results.md)", "",
           "Флажок означает наличие реализации. Для каждого метода приводится наиболее полный статус из карты. "
           "При сверке проверяются только наблюдения из отчёта. Частичные реализации отдельных подсистем клиента остаются в карте.", "",
           "Обычная сборка использует [основные реализации](../crates/remains-logic/src/native/stage_two/mod.rs), "
           "музыку и освещение из `native`. Для сравнения с первоначальным переводом используется функция Cargo "
           "`level-two-reference`. Команда `python tools/lower_level_one.py --level 2` обновляет только [эталонный перевод](../crates/remains-logic/src/level_two/mod.rs).", "",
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
        block = f"2.{i:02}"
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
