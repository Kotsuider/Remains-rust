BLOCKS = [
    ('Ресурсы и меню', 'MainMenu Obj Pt Res Snd', 'Новая игра, сообщения, текст и звук.'),
    ('Графика', 'Emitter Grafon Part Appear', 'Загрузка, частицы и внешность.'),
    ('Интерфейс', 'GUI PipBuck PipPage PipPageOpt SatsCel', 'Панели, прокрутка, клавиши и цели.'),
    ('Мир', 'Box CheckPoint Game Land Location Trap', 'Комнаты, ловушки, освещение и вода.'),
    ('Взаимодействия', 'Interact NPC Coord Effect Mine', 'Действия, эффекты и сохранение мин.'),
    ('Характеристики', 'Pers', 'Создание персонажа, травмы и инвентарь.'),
    ('Базовый персонаж', 'Unit', 'Отображение, цели и выход из приседа.'),
    ('Сохранение', 'UnitAIRobot UnitBloat UnitBossRaider UnitBossUltra UnitCaptive UnitDamager UnitPonPon UnitTrap UnitTrigger UnitTurret UnitZombie', 'Состояние персонажей и зомби.'),
    ('Аликорны', 'UnitAlicorn UnitBossAlicorn', 'Поиск объектов, оружие и графика.'),
    ('Движение', 'UnitDron UnitGutsy UnitNecros UnitPet UnitSpectre UnitSpriteBot UnitVortex', 'Силы, команды и питомцы.'),
    ('Анимация', 'UnitEncl UnitEqd UnitHellhound UnitProtect UnitRaider UnitRanger', 'Анимации и оружие противников.'),
    ('Игрок', 'UnitPlayer', 'Анимации, телекинез, видимость и звуки.'),
    ('Оружие', 'Bullet MagSymbol Trasser WClub WThrow Weapon', 'Трассировка, удары и боеприпасы.'),
]

def plan(levels, states):
    groups = {}
    for key, level in levels.items():
        if level == 3:
            groups.setdefault(key.split(".")[-2], []).append(key)
    out = ["# Уровень 3 · план переноса", "",
           "[Зависимости](porting-levels.md#level-3) · [Код](porting-map.md) · [Порядок блоков](../tools/level_three.py)", "",
           "[Отчёт по каждому методу](level-3-air.md) · [Как повторить сверку](level-3-results.md)", "",
           "Флажок означает наличие реализации. Для каждого метода приводится наиболее полный статус из карты. "
           "При сверке проверяются только наблюдения из отчёта. Частичные реализации отдельных подсистем клиента остаются в карте.", "",
           "Обычная сборка использует [основные реализации](../crates/remains-logic/src/native/stage_three/mod.rs). "
           "Для сравнения с первоначальным переводом используется функция Cargo "
           "`level-three-reference`. Команда `python tools/lower_level_one.py --level 3` обновляет только [эталонный перевод](../crates/remains-logic/src/level_three/mod.rs).", "",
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
        block = f"3.{i:02}"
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
