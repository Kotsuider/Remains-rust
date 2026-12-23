"""Generate the tracking document from the local FFDec export and Rust comments."""
import argparse
from collections import Counter, defaultdict
from pathlib import Path
if __package__:
    from .level_one import plan
    from .level_three import plan as plan_three
    from .level_four import plan as plan_four
    from .level_five import plan as plan_five
    from .level_two import plan as plan_two
else:
    from level_one import plan
    from level_three import plan as plan_three
    from level_four import plan as plan_four
    from level_five import plan as plan_five
    from level_two import plan as plan_two
import re

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "Docs/porting-map.md"
SCRIPTS = ROOT / "extracted/pfe/scripts"
STATES = {"generated": "Сгенерировано", "partial": "Частично", "ported": "Перенесено", "verified": "Сверено"}
STATE_RANK = {"partial": 0, "generated": 1, "ported": 2, "verified": 3}
NEXT = {
    "fe.unit.UnitPlayer.changeArmor": "Выбор слоёв экипировки",
    "fe.loc.Location.setObjects": "Объекты и триггеры комнаты",
}
METHOD = re.compile(r"^\s*(?:(?:public|private|internal|protected|static|final|override)\s+)+"
                    r"function\s+((?:(?:get|set)\s+)?[\w$]+)\s*\(")
FUNCTION = re.compile(r"\s*(?:pub(?:\(\w+\))? )?fn (\w+)")
MARK = re.compile(r"\s*// @as3 (\w+) (.+?) \| (.+)")


def inventory():
    paths = sorted((SCRIPTS / "fe").rglob("*.as"), key=lambda p: p.as_posix())
    if not paths:
        raise SystemExit("Missing extracted/pfe/scripts/fe. See Docs/extraction.md.")
    classes, methods = {}, {}
    for p in paths + [SCRIPTS / "visualPlayer.as"]:
        name = ".".join(p.relative_to(SCRIPTS).with_suffix("").parts)
        classes[name] = []
        for line, text in enumerate(p.read_text(encoding="utf-8-sig").splitlines(), 1):
            if match := METHOD.match(text):
                method = match[1].replace(" ", "_")
                key = f"{name}.{method}"
                if key in methods:
                    raise SystemExit(f"Duplicate AS3 method {key}")
                methods[key] = line
                classes[name].append(method)
    return classes, methods


def mappings(methods):
    result = defaultdict(list)
    for path in sorted((ROOT / "crates").rglob("*.rs"), key=lambda p: p.as_posix()):
        lines = path.read_text(encoding="utf-8").splitlines()
        for i, line in enumerate(lines):
            if "// @as3" not in line:
                continue
            mark = MARK.fullmatch(line)
            fn = FUNCTION.match(lines[i+1]) if i+1 < len(lines) else None
            if not mark or not fn or mark[1] not in STATES:
                raise SystemExit(f"Invalid annotation at {path}:{i+1}")
            rel = path.relative_to(ROOT).as_posix()
            link = f"[{rel.split('/')[1][8:]}::{fn[1]}](../{rel}#L{i+2})"
            for key in mark[2].split():
                if key not in methods or key in NEXT:
                    raise SystemExit(f"Unknown or still planned AS3 method {key}")
                result[key].append((mark[1], link, mark[3]))
    return result


# Restrict resolution to declarations in this export. Never infer calls by
# matching a method name alone across unrelated classes.
STRINGS = re.compile(r"""//[^\n]*|/\*.*?\*/|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'""", re.S)
TYPE = re.compile(r"\b([\w$]+)\s*:\s*([\w$.]+)")
CALL = re.compile(r"(?<![\w$.])(?:(new)\s+)?([\w$]+(?:\.[\w$]+)*)\s*\(")


def graph(classes, methods):
    short = defaultdict(list)
    fields, parents, chunks = {}, {}, {}
    for owner in classes:
        short[owner.split(".")[-1]].append(owner)

    def resolve(name):
        if name in classes:
            return name
        choices = short.get(name, [])
        return choices[0] if len(choices) == 1 else None

    for owner, names in classes.items():
        path = SCRIPTS.joinpath(*owner.split(".")).with_suffix(".as")
        lines = path.read_text(encoding="utf-8-sig").splitlines()
        bounds = [methods[f"{owner}.{m}"] - 1 for m in names] + [len(lines)]
        header = "\n".join(lines[:bounds[0]])
        base = re.search(r"\bextends\s+([\w.]+)", header)
        parents[owner] = resolve(base[1]) if base else None
        fields[owner] = {n: resolve(t) for n, t in TYPE.findall(header)}
        for i, name in enumerate(names):
            body = "\n".join(lines[bounds[i]:bounds[i+1]])
            chunks[f"{owner}.{name}"] = STRINGS.sub(" ", body)

    def lookup(owner, name, member=False):
        while owner:
            if member and name in fields[owner]:
                return fields[owner][name]
            if not member and f"{owner}.{name}" in methods:
                return f"{owner}.{name}"
            owner = parents[owner]
        return None

    edges = {k: set() for k in methods}
    for key, text in chunks.items():
        owner, name = key.rsplit(".", 1)
        local = {n: resolve(t) for n, t in TYPE.findall(text)}
        for ctor, chain in CALL.findall(text.partition("{")[2]):
            parts = chain.split(".")
            method = parts.pop()
            if ctor or chain == "super":
                target = resolve(chain) if ctor else parents[owner]
                if not target:
                    continue
                dest = f"{target}.{target.split('.')[-1]}"
            else:
                target = owner
                if parts:
                    root = parts.pop(0)
                    if root == "super":
                        target = parents[owner]
                    elif root != "this":
                        target = local.get(root, lookup(owner, root, True) or resolve(root))
                    for prop in parts:
                        target = lookup(target, prop, True)
                dest = lookup(target, method)
            if dest in methods and dest != key:
                edges[key].add(dest)
    return edges


def tiers(edges):
    # Tarjan SCCs are emitted after their dependencies.
    seen, low, stack, active, groups = {}, {}, [], set(), []
    def visit(node):
        seen[node] = low[node] = len(seen)
        active.add(node)
        stack.append(node)
        for child in sorted(edges[node]):
            if child not in seen:
                visit(child)
                low[node] = min(low[node], low[child])
            elif child in active:
                low[node] = min(low[node], seen[child])
        if low[node] == seen[node]:
            group = []
            while True:
                child = stack.pop()
                active.remove(child)
                group.append(child)
                if child == node:
                    break
            groups.append(sorted(group))
    for key in sorted(edges):
        if key not in seen:
            visit(key)
    levels, cycles = {}, {}
    for group in groups:
        deps = set().union(*(edges[k] for k in group)).difference(group)
        base = 0 if all(k.split(".")[-2] == k.split(".")[-1] for k in group) else 1
        level = max((levels[k]+1 for k in deps), default=base)
        for k in group:
            levels[k] = level
            if len(group) > 1:
                cycles[k] = group[0]
    return levels, cycles


def write_layers(classes, methods, states):
    edges = graph(classes, methods)
    levels, cycles = tiers(edges)
    by_level = defaultdict(list)
    for key, level in levels.items():
        by_level[level].append(key)
    out = ["# Уровни переноса AS3", "",
        "[Статусы и ссылки на Rust](porting-map.md) · [Генератор](../tools/porting_map.py)", "",
        "[Реализация уровня 0 и порядок работы](port.md#уровень-0) · [Генератор полей](../tools/class_fields.py)", "",
        "Начинайте с уровня 0. На нём находятся описания классов, поля и конструкторы "
        "без обнаруженных вызовов. Остальные методы без зависимостей попадают на уровень 1. "
        "Каждый следующий уровень выше самой глубокой прямой зависимости на единицу. "
        "Тело конструктора с вызовами располагается рядом с логикой своего уровня.", "",
        "Генератор разбирает явные вызовы, конструкторы, наследование, поля и типизированные "
        "локальные переменные. Динамические свойства, события, код кадров, вызовы через XML "
        "и часть цепочек объектов требуют ручной сверки. Уровень задаёт порядок работы, "
        "статус отражает уже перенесённые части.", "",
        "| Уровень | Методов | Есть код Rust | Из плана |", "|---:|---:|---:|---:|"]
    for level, keys in sorted(by_level.items()):
        out.append(f"| [{level}](#level-{level}) | {len(keys)} | "
                   f"{sum(k in states for k in keys)} | {sum(k in NEXT for k in keys)} |")
    out += ["", "## Связанные группы", "",
            "Методы внутри группы связаны циклом. Их удобно переносить одним блоком. "
            "В таблицах группы отмечены буквой G.", ""]
    labels = {k: i for i, k in enumerate(sorted(set(cycles.values())), 1)}
    for root, i in labels.items():
        members = sorted(k for k in cycles if cycles[k] == root)
        out += [f"<details><summary>G{i} · уровень {levels[root]} · {len(members)} методов · {root}</summary>",
                "", ", ".join(f"`{k}`" for k in members), "", "</details>", ""]
    for level, keys in sorted(by_level.items()):
        out.extend([f'<a id="level-{level}"></a>', "", f"## Уровень {level}", ""])
        if level in (1, 2, 3, 4, 5):
            out.extend([f"[План переноса по подсистемам](level-{level}.md)", ""])
        if level == 0:
            out.extend(["<details><summary>Описания классов и полей</summary>", "",
                        ", ".join(f"`{k}`" for k in sorted(classes)), "", "</details>", ""])
        out += ["| Метод AS3 | Статус | Прямые зависимости |", "|---|---|---|"]
        for k in sorted(keys):
            status = STATES.get(states.get(k), "В плане" if k in NEXT else "—")
            group = f" G{labels[cycles[k]]}" if k in cycles else ""
            refs = ", ".join(f"`{d}` ({levels[d]})" for d in sorted(edges[k])) or "—"
            out.append(f"| `{k}` L{methods[k]}{group} | {status} | {refs} |")
        out.append("")
    return levels, "\n".join(out)


def metrics(levels, mapped, states):
    """Count distinct AS3 keys. A partial client hit stays partial even if another port exists."""
    hits = {}
    for row in OUTPUT.with_name("client-hits.txt").read_text(encoding="utf8").splitlines():
        status, *keys = row.split()
        for key in keys:
            if not any(s == status for s, _, _ in mapped.get(key, [])):
                raise ValueError(f"Stale integration record {key}, rerun tools/client_hits.py")
            if key not in hits or STATE_RANK[status] > STATE_RANK[hits[key]]:
                hits[key] = status

    out = ["# Перенос логики и вызовы в клиенте", "",
           "[Карта кода](porting-map.md) · [Иерархия](porting-levels.md) · [Запись запуска](client-hits.txt)", "",
           "Каждый метод AS3 учитывается один раз в каждом столбце. Основной код имеет отметку "
           "`ported` или `verified`. Столбец AIR учитывает только индивидуальные строки опубликованных "
           "отчётов, включая null и завершение без результата. Прочерк означает отсутствие такого отчёта. "
           "Проверки полей уровня 0 и отдельные тесты вне матрицы сюда не входят.", "",
           "Два последних столбца показывают вход в функции Rust во время запуска клиента и десяти сценариев "
           "F1–F4, F7–F11 и G. Разделение определяется отметкой вызванной функции. Если одна функция реализует "
           "несколько методов AS3, учитываются все её отметки. Вызов не подтверждает прохождение каждой ветки. "
           "Ноль означает отсутствие наблюдений в этом запуске.", "",
           "| Уровень | Методов | Основной код | Только перевод | Только часть | AIR | Вызван основной код | Вызвана только часть |",
           "|---|---:|---:|---:|---:|---:|---:|---:|"]
    reports = 0
    for level in sorted(set(levels.values())):
        keys = [k for k in levels if levels[k] == level]
        code = Counter(states.get(k) for k in keys)
        used = Counter(hits.get(k) for k in keys)
        report = OUTPUT.with_name(f"level-{level}-air.md")
        air = "—"
        if report.exists():
            names = re.findall(r"^\| `?(\w+\.\w+)`? \|", report.read_text(encoding="utf8"), re.M)
            available = {".".join(k.split(".")[-2:]) for k in keys}
            if not names or len(set(names)) != len(names) or not set(names) <= available:
                raise ValueError(f"Check AIR inventory in {report}")
            reports += len(names)
            air = f"[{len(names)}]({report.name})"
        out.append(f"| {level} | {len(keys)} | {code['ported']+code['verified']} | "
                   f"{code['generated']} | {code['partial']} | {air} | "
                   f"{used['ported']+used['verified']+used['generated']} | {used['partial']} |")
    code = Counter(states.values())
    used = Counter(hits.values())
    out.append(f"| **Всего** | {len(levels)} | {code['ported']+code['verified']} | "
               f"{code['generated']} | {code['partial']} | {reports} | "
               f"{used['ported']+used['verified']+used['generated']} | {used['partial']} |")
    links_file = ROOT / "Docs/client-links.txt"
    if links_file.exists():
        links = set(links_file.read_text(encoding="utf8").splitlines())
        direct = sum(line.startswith("client -> ") for line in links)
        out += ["", "## Связи в игровой сессии", "",
                f"[Запись вызовов](client-links.txt) содержит {direct} прямых вызовов из клиента "
                f"и {len(links)-direct} вложенных связей между методами. "
                "Каждая пара учитывается один раз за все сцены. Указан класс получателя. "
                "Считаются успешные вызовы через Runtime.dispatch. "
                "Прямые вызовы функций Rust и переходы через super в эту метрику не входят."]
    out += ["", "## Как обновить", "",
            "Запустите `python tools/client_hits.py C:\\Remains`, затем `python tools/porting_map.py`. "
            "Скрипт собирает временную копию клиента с отметками входа в функции. "
            "Завершите остальные команды Cargo перед запуском, поскольку сборки используют общий каталог target. "
            "Список обновляется после успешного прохождения всех десяти сцен. "
            "Журнал остаётся в `target/integration.log`. Для новой сверки AIR обновите отчёт нужного уровня отдельно.", ""]
    return "\n".join(out)


def generate():
    classes, methods = inventory()
    if missing := NEXT.keys() - methods.keys():
        raise SystemExit(f"Unknown methods {missing}")
    mapped = mappings(methods)
    states = {k: max((r[0] for r in rows), key=STATE_RANK.get)
              for k, rows in mapped.items()}
    counts = Counter(states.values())
    levels, layers = write_layers(classes, methods, states)
    out = [
        "# Карта переноса AS3 → Rust", "",
        "[Метрики переноса и интеграции](metrics.md) · "
        "[Порядок переноса по уровням и прямые вызовы](porting-levels.md)", "",
        "Включены классы пакета `fe` и `visualPlayer` из базового `pfe.swf`. "
        "Сгенерированные клипы `pfe_fla`, Flash UI, DLC и вариант pfe60 вне реестра. "
        "Номер строки относится к локальной выгрузке `extracted/pfe/scripts`. "
        "Точки в имени класса соответствуют каталогам.", "",
        f"Всего классов **{len(classes)}**, методов и конструкторов **{len(methods)}**. "
        "Счётчики отражают разметку, а объём работы у методов разный.", "",
        "| Состояние | Методов | Критерий |", "|---|---:|---|",
        f"| Сверено | {counts['verified']} | Есть проверка поведения против AIR |",
        f"| Перенесено | {counts['ported']} | Все известные ветки реализованы |",
        f"| Сгенерировано | {counts['generated']} | Есть перевод тела на Rust. Подключение зависимостей и сверка учитываются отдельно |",
        f"| Частично | {counts['partial']} | Перенесена часть поведения |",
        f"| В плане | {len(NEXT)} | Ближайшие задачи |",
        f"| Без отметки | {len(methods)-len(mapped)-len(NEXT)} | Соответствие пока не указано |",
        "", "## Реализация", "",
        "Сводный статус выбирается по самой полной реализации (идиоматичная реализация приоритетнее эталонного машинного перевода в `generated/`). В таблице ниже сохранены все аннотированные реализации, включая эталоны.",
        "", "| Уровень | AS3 | Статус | Rust | Что охвачено |", "|---|---|---|---|---|",
    ]
    for k in sorted(mapped, key=lambda k: (levels[k], k)):
        for state, link, note in mapped[k]:
            out.append(f"| {levels[k]} | `{k}` L{methods[k]} | {STATES[state]} | {link} | {note} |")
    out.extend(["", "## В плане", ""])
    out.extend(f"- Уровень {levels[k]} · `{k}` L{methods[k]} — {NEXT[k]}" for k in sorted(NEXT, key=lambda k: (levels[k], k)))
    out.extend(["", "## Обновление", "",
        "Над функцией Rust поставьте строку вида "
        "`// @as3 partial fe.unit.Unit.run | Player motion only.` "
        "Имена методов разделяются пробелами. Допустимы `partial`, `ported`, `verified`. Статус `generated` выставляет генератор уровней 1–5. "
        "Для `verified` укажите проверку в комментарии. Перенесённые задачи удалите из NEXT в генераторе.",
        "", "После `cargo fmt` запустите `python tools/porting_map.py`. "
        "Опция `--check` проверяет актуальность без записи. Требуются Python 3.9+ и "
        "[локальная выгрузка FFDec](extraction.md). Для сборки клиента они не нужны.",
        "", "## Указатель классов", "",
        "В скобках указано число методов с реализацией в Rust и общее число методов. "
        "Раскройте класс для поиска оставшихся методов.", ""])
    for name, names in sorted(classes.items()):
        tracked = sum(f"{name}.{m}" in mapped for m in names)
        out.extend([f"<details><summary>{name} ({tracked}/{len(names)})</summary>", ""])
        for state, title in [*STATES.items(), ("next", "В плане"), ("", "Без отметки")]:
            group = []
            for m in names:
                k = f"{name}.{m}"
                if states.get(k, "next" if k in NEXT else "") == state:
                    group.append(f"`{m}`")
            if group:
                out.append(f"- **{title}** — " + ", ".join(group))
        out.extend(["", "</details>", ""])
    return {OUTPUT: "\n".join(out), OUTPUT.with_name("porting-levels.md"): layers,
            OUTPUT.with_name("level-1.md"): plan(levels, states),
            OUTPUT.with_name("level-2.md"): plan_two(levels, states),
            OUTPUT.with_name("level-3.md"): plan_three(levels, states),
            OUTPUT.with_name("level-4.md"): plan_four(levels, states),
            OUTPUT.with_name("level-5.md"): plan_five(levels, states),
            OUTPUT.with_name("metrics.md"): metrics(levels, mapped, states)}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    check = parser.parse_args().check
    for path, text in generate().items():
        if check:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                raise SystemExit(f"Stale {path.name}. Run python tools/porting_map.py")
        else:
            path.write_bytes(text.encode("utf-8"))
