"""Build matched, isolated method cases from the local AS3 inventory."""
import re
import sys

from lower_level_one import sources, SCRIPTS, ROOT, inventory

LEVEL = 5 if "--level5" in sys.argv else 4 if "--level4" in sys.argv else 3 if '--level3' in sys.argv else 2 if '--level2' in sys.argv else 1
MULTI = LEVEL > 1
COUNT = {1:461, 2:191, 3:104, 4:69, 5:107}[LEVEL]
suffix = str(LEVEL) if MULTI else ''
DIR = ROOT/f'extracted/matrix{suffix}'
CASES = ROOT/f'tools/air_cases{suffix}.txt'
FLASH = dict(MovieClip="flash.display.MovieClip", Sprite="flash.display.Sprite", TextField="flash.text.TextField", Point="flash.geom.Point", Rectangle="flash.geom.Rectangle")
FLASH.update(visPipInv="visPipInv",visualGUI="visualGUI",visualPlayer="visualPlayer",visCurArrow="visCurArrow")
FLASH["Bitmap"]="flash.display.Bitmap"
FLASH.update(URLLoader="flash.net.URLLoader",ProgressEvent="flash.events.ProgressEvent")
FLASH.update(Color="fl.motion.Color", ColorTransform="flash.geom.ColorTransform", Matrix="flash.geom.Matrix",
             GlowFilter="flash.filters.GlowFilter", FileReference="flash.net.FileReference", DisplacementMapFilter="flash.filters.DisplacementMapFilter")
WORLD="W=@World;w=+World;W.w=w"
POS="me.X=120;me.Y=220;me.scX=30;me.scY=50;me.storona=1"
VIS="me.vis=+MovieClip;me.vis.x=120;me.vis.y=220;me.vis.osn=+MovieClip"
GRID="me.spaceX=1;me.spaceY=1;me.space=[];me.space.0=[];t=+Tile;me.space.0.0=t;t.phis=1;t.place=true"
def preset(owner, name, args, watch, text):
    if owner.startswith("Unit"):
        if name=="jump":
            return "me.stay=true;me.dx=2;me.dy=1;me.accel=2;me.storona=1;me.jumpdy=12;me.isLaz=1" if owner!="UnitFish" else "me.stay=false;me.dx=2;me.dy=1", "" if owner=="UnitFish" else "0.75", "me.dx,me.dy,me.isFly,me.isLaz"
        if name=="setWeaponPos":
            setup=POS+";"+VIS
            if "wPos" in text:
                setup+=";me.visBmp=+Bitmap;me.visBmp.x=4;me.visBmp.y=3;me.anims=[];me.animState='a;me.anims.a={};me.anims.a.id=0;me.anims.a.f=0;me.wPos=[];me.wPos.0=[];p={};p.x=1;p.y=2;p.r=3;me.wPos.0.0=p"
            return setup,args,"me.weaponX,me.weaponY"
        if name=="setPunchWeaponPos":
            return POS+";p=+WPunch","p","p.X,p.Y,p.rot"
        if name=="setVisPos":
            extra=";me.currentWeapon=+Weapon;me.currentWeapon.vis=+MovieClip" if owner=="UnitThunderTurret" else ""
            return POS+";"+VIS+";me.vis.x=0;me.vis.y=0"+extra,args,"me.vis.x,me.vis.y"
        if name=="setHpbarPos":
            return POS+";me.hpbar=+MovieClip",args,"me.hpbar.x,me.hpbar.y"
        if name=="setVis":
            return VIS,args,"me.vis.visible,me.vis.alpha"
        if name=="command" and "controlOn" in text:
            return "me.controlOn=true;me.walk=1","'off","me.controlOn,me.walk"
        if name=="setLevel" and text!="{ }":
            extra=";me.inter=+Interact" if owner=="UnitTrigger" else ";me.currentWeapon=+Weapon" if owner=="UnitTurret" else ""
            return WORLD+";w.game=+Game;w.game.globalDif=3;me.level=0;me.hp=100;me.maxhp=120"+extra,"2","me.level,me.hp,me.maxhp"
        if name=="animate" and text!="{ }":
            return VIS+";me.dx=2;me.storona=1;me.animState='stay;me.stay=true",args,"me.animState,me.vis.osn.rotation"
    if name=="checkShelf":
        return "me.loc=+Location;me.loc.objs=[]",args,"ret"
    if name=="isrnd":
        return "","1","ret"
    if name=="getTile" or name=="getAbsTile":
        return GRID,"0,0","ret.phis"
    if owner=="Ctr" and name in ("onMouseUp1","onRightMouseUp1","onMiddleMouseUp1"):
        button={"onMouseUp1":"lmb","onRightMouseUp1":"rmb","onMiddleMouseUp1":"mmb"}[name]
        return "me.keys=[];k={};k.id='keyLeft;me.keys."+button+"=k;me.keyLeft=true","mouse","me.keyLeft"
    if owner=="PipBuck" and name in ("helpShow","massShow","helpUnshow","massUnshow"):
        return "me.vishelp=+MovieClip;me.vishelp.txt={};me.vishelp.visible="+("true" if "Unshow" in name else "false"),args,"me.vishelp.visible"
    return "",args,watch

def clips(text, root):
    """Create only clip paths reached from this root in the test scene."""
    nodes={root:None}
    for path in re.findall(r'\bthis\.'+root+r'((?:\.\w+)+)',text):
        prefix=root
        for field in path.split('.')[1:-1]:
            prefix+='.'+field
            nodes[prefix]=None
    return ';'.join('me.'+key+'=+MovieClip' for key in nodes)
def build():
    classes, lines = inventory()
    paths = {k.split('.')[-1]: k for k in classes}
    paths.update(FLASH)
    src = {k.split('.')[-1]: SCRIPTS.joinpath(*k.split('.')).with_suffix('.as').read_text(encoding="utf-8-sig") for k in classes}
    overrides = {}
    for line in CASES.read_text(encoding="utf8").splitlines():
        if line and not line.startswith('#'):
            name, *case = line.split('|')
            assert len(case)==3 and name not in overrides, line
            overrides[name] = case
    records=[]
    details=[]
    for block,full,owner,p in sources(LEVEL, include_manual=True):
        key=owner+'.'+p.name
        body=src[owner].splitlines()[lines[full]-1:]
        text=' '.join(s.strip() for s in body[1:body.index('      }')+1])
        details.append(f"{block} {key} {text}")
        args=[]
        for a,b in p.args:
            if b!=('id','undefined'):break
            typ=p.types[a]
            token={'Number':'2','int':'2','uint':'2','String':"'test",'Boolean':'true','XML':'<x/>','Array':'[]','Object':'{}','*':'2'}.get(typ, '+'+typ if typ in paths else 'null')
            args.append(token)
        init=''
        fields=[]
        for member in re.findall(r'\bthis\.(\w+)\s*(?:[+*/-]?=(?!=)|\+\+|--)',text):
            if member not in fields:fields.append(member)
        observe=','.join(['me.'+s for s in fields[:5]]) or 'ret'
        params=','.join(args)
        if not MULTI: init,params,observe=preset(owner,p.name,params,observe,text)
        if key in overrides:
            init,params,observe=overrides.pop(key)
            init=init.replace("$W",WORLD).replace("$P",POS).replace("$V",VIS).replace("$G",GRID)
            init=re.sub(r'~(\w+)',lambda m:clips(text,m[1]),init)
        if MULTI:
            init=init.replace("$L","me.loc=+Location;me.loc.otstoy=+Tile;me.loc.otstoy.visi=1")
            if p.name=="setLevel" and not init:
                init=WORLD+";w.game=+Game;w.game.globalDif=2;me.level=0;me.currentWeapon=+Weapon"
                params="2"
                observe="me.level,me.hp,me.maxhp"
            if p.name=="animate" and owner.startswith("Unit") and not init:
                init=VIS+";me.animState='stay;me.stay=true;me.storona=1"
                init+=";me.anims=[];a=+BlitAnim;a.st=true;me.anims.stay=a;me.anims.jump=a;me.anims.fly=a;me.animState2='stay"
                init+=";a.f=0;a.firstf=0;a.df=1;a.maxf=4;a.id=0"
                if owner=="UnitMerc":
                    init+=";me.wPos=[];me.wPos.0=[];me.wPos.0.1=+Point;me.arm=+MovieClip;me.visBmp=+Bitmap"
                if owner=="UnitNecros":
                    init+=";me.blitRect=+Rectangle;me.blitPoint=+Point;me.visData=bitmap;me.blitData=bitmap;me.blitX=5;me.blitY=4"
                observe="me.animState,a.f"
        head='me='+('@' if p.static else '+')+paths[owner]
        if MULTI and p.name == owner:
            head = "me=@" + paths[owner]
        if LEVEL == 3 and not p.static and p.name != owner and owner in ("Pers","Grafon"):
            head = WORLD+";w.game=+Game;D=@AllData;D.d=<all/>;graphFixture=true;g=@Grafon;g.texUrl=[];"+head
        if LEVEL in (4, 5):
            head = head.replace("+fe.loc.Location", "room")
            params = params.replace("blankRoom", "<room>" + "<a>_</a>" * 25 + "</room>")
        row='|'.join([key,head+(';' if init else '')+init,params,observe])
        row=re.sub(r"(?<=[=,|])([+@])(\w+)(?=[;,|])",lambda m:m[1]+paths[m[2]],row)
        records.append(row)
    assert not overrides and len(records)==len(set(x.split('|')[0] for x in records))==COUNT, overrides
    if LEVEL == 5:
        # Run constructors in a second AIR process. Other cases need bare receivers.
        def constructor(pair):
            owner, method = pair[0].split('|')[0].split('.')
            return owner == method or pair[0].startswith("Land.newLoc|")
        pairs = sorted(zip(records, details), key=constructor)
        records, details = zip(*pairs)
    validate_inventory({row.split('|')[0] for row in records})
    DIR.mkdir(exist_ok=True,parents=True)
    (DIR/'cases.txt').write_bytes(('\n'.join(records)+'\n').encode())
    (DIR/'methods.txt').write_bytes(('\n'.join(details)+'\n').encode())

def validate_inventory(keys):
    """Reject missing native entries even if the VM could fall back to generated code."""
    src = ROOT / "crates/remains-logic/src"
    def dispatch(folder):
        table = (src / folder / "mod.rs").read_text(encoding="utf8")
        return {f"{c}.{m}" for c, m in re.findall(r'\("(\w+)", "(\w+)"\)\s*=>', table)}

    if LEVEL in (3, 4, 5):
        suffix = "five" if LEVEL == 5 else "four" if LEVEL == 4 else "three"
        if len(keys) != COUNT or keys != dispatch("level_" + suffix) or keys != {
            owner + "." + p.name for _, _, owner, p in sources(LEVEL, True)
        }:
            raise ValueError(f"Invalid level {LEVEL} inventory")
        if "compare" in sys.argv and "--reference" in sys.argv and keys != dispatch("native/stage_" + suffix):
            raise ValueError(f"Level {LEVEL} native dispatch mismatch")
        return
    if MULTI:
        if len(keys) != COUNT or keys != {owner+'.'+p.name for _,_,owner,p in sources(LEVEL, True)}:
            raise ValueError("Invalid level 2 inventory")
        manual = keys & dispatch("native")
        if len(manual) != 5:
            raise ValueError(f"Unexpected manual methods: {sorted(manual)}")
        for folder in ("level_two", "native/stage_two"):
            if dispatch(folder) & keys != keys - manual:
                raise ValueError(f"Level 2 dispatch mismatch in {folder}")
        return
    if len(keys) != 461 or keys != dispatch("generated"):
        raise ValueError("Inventory differs from the original 461 translations")
    missing = keys - dispatch("native")
    if missing:
        raise ValueError(f"No native dispatch for {sorted(missing)}")


def compare():
    from collections import Counter

    def read(path, tag):
        lines = path.read_text(encoding="utf-8-sig").splitlines()
        values = {}
        for line in lines:
            if line.startswith(tag + " "):
                _, key, value = line.split(" ", 2)
                if key in values:
                    raise ValueError(f"Duplicate observation for {key}")
                values[key] = value
        return lines, values

    air_log, air = read(DIR / "air/air.log", "A")
    rust_log, rust = read(DIR / "rust.log", "R")
    cases = (DIR / "cases.txt").read_text(encoding="utf8").splitlines()
    keys = [line.split("|")[0] for line in cases]
    validate_inventory(set(keys))
    calls = [line[5:] for line in air_log if line.startswith("CALL ")]
    errors = []
    if MULTI and "--reference" in sys.argv:
        ref_log, reference = read(DIR / "reference.log", "R")
        if list(reference) != keys or ref_log.count(f"AVM2 {COUNT}") != 1:
            errors.append("Incomplete reference capture")
        for key in keys:
            if reference.get(key) != rust.get(key):
                errors.append(f"{key} reference={reference.get(key)!r}, native={rust.get(key)!r}")
    if len(keys) != COUNT or calls != keys or list(rust) != keys or list(air) != keys:
        errors.append("Missing, duplicate, reordered or unexpected method")
    if air_log.count("DONE") != (2 if LEVEL == 5 else 1) or rust_log.count(f"AVM2 {COUNT}") != 1:
        errors.append("Incomplete capture or missing bytecode verification")
    for log in (air_log, rust_log):
        files = [line for line in log if line.startswith("FILE ")]
        size = (DIR / "air/sample.txt").stat().st_size
        if files != [f"FILE sample.txt {size}"] * (0 if MULTI else 2):
            errors.append(f"Unexpected file completions {files}")
        # The invalid save fixture must report exactly one handled failure.
        if LEVEL == 5 and log is air_log:
            events = [line for line in log if line]
            expected = ["CALL PipPageOpt.completeHandler", "Error load", "A PipPageOpt.completeHandler 150"]
            if events.count("Error load") == 1 and any(events[i:i+3] == expected for i in range(len(events))):
                log = [line for line in log if line != "Error load"]
            else:
                errors.append("Unexpected invalid-save trace")
        errors.extend(line for line in log if re.match(r"^(\w*Error[: ]|ERROR)", line))

    counts = Counter()
    report = []
    rows = []
    details = (DIR / "methods.txt").read_text(encoding="utf8").splitlines()
    for line, detail in zip(cases, details, strict=True):
        key, _, _, obs = line.split("|")
        block, name, body = detail.split(" ", 2)
        if name != key:
            raise ValueError(f"Stale method metadata for {key}")
        a, r = air.get(key, "!missing"), rust.get(key, "!missing")
        if a.startswith("!") or r.startswith("!") or a != r or "NaN" in a.split("|"):
            errors.append(f"{key} AIR={a!r}, Rust={r!r}")
            status = "FAIL"
        elif body == "{ }":
            status = "empty"
        elif r in ("undefined", "null"):
            status = r
        else:
            status = "value"
        counts[status] += 1
        report.append(f"{status} {key} {a!r}" + (f" / {r!r}" if a != r else ""))
        rows.append((int(block), key, obs, status))

    print(dict(counts))
    (DIR / "report.txt").write_bytes(("\n".join(report + errors) + "\n").encode())
    if errors:
        raise SystemExit("\n".join(errors[:20]))
    print(f"{COUNT}/{COUNT} AIR cases matched Rust")
    if "--docs" in sys.argv:
        if MULTI and "--reference" not in sys.argv:
            raise SystemExit("Multi-build report requires --reference")
        write_report(rows)


def write_report(rows):
    lines = ["# Уровень 1 · сравнение 461 метода с AIR", "",
             "[Результаты и ограничения](level-1-results.md) · [Сценарии](../tools/air_cases.txt) · "
             "[Генератор](../tools/air_matrix.py)", "",
             "Одна строка соответствует одному совпавшему сценарию. "
             "В столбце наблюдений ret означает результат вызова, me — получатель. "
             "Для объектов без выбранных полей проверяется имя класса. "
             "Пустое тело означает, что в AS3 метод не содержит инструкций исходного кода. "
             "Для undefined проверено завершение вызова, дополнительные эффекты не подтверждены.", ""]
    if MULTI:
        lines[:3] = [f"# Уровень {LEVEL} · сравнение с AIR", "", f"[Сценарии](../tools/air_cases{LEVEL}.txt) · [План](level-{LEVEL}.md) · [Методика и ограничения](level-{LEVEL}-results.md)"]
    if MULTI:
        lines[4] = ("Одна строка соответствует одному совпавшему сценарию AIR, основного Rust-кода и эталонной сборки. "
                    "Поле `me` обозначает получателя, `ret` — результат вызова. "
                    "Значения в последнем столбце следуют порядку полей. Строки имеют префикс `s:`, "
                    "знак `@` перед именем класса означает проверку только типа объекта. "
                    "Для `undefined` без иных полей подтверждено только завершение вызова.")
        values = {k:v for _, k, v in (line.split(" ", 2) for line in
                  (DIR / "rust.log").read_text(encoding="utf-8-sig").splitlines() if line.startswith("R "))}
    last = None
    for block, key, obs, status in sorted(rows):
        if block != last:
            lines += [f"## Блок {LEVEL}.{block:02}", "", "| Метод | Наблюдения |", "|---|---|"]
            if MULTI:
                lines[-2:] = ["| Метод | Наблюдения | Результат |", "|---|---|---|"]
            last = block
        label = {"empty":"пустое тело", "undefined":"undefined", "null":"null"}.get(status,obs)
        if key == "World.time___metr":
            label = "d1 = d2 в интервале измерения"
        elif key.endswith(".selectHandler"):
            label = "имя файла и число прочитанных байтов"
        if MULTI:
            value = values[key].replace("|", " · ")
            lines.append(f"| `{key}` | `{obs}` | `{value}` |")
        else:
            lines.append(f"| {key} | {label} |")
        if not any(b == block and k > key for b, k, _, _ in rows):
            lines.append("")
    (ROOT/f"Docs/level-{LEVEL}-air.md").write_bytes(("\n".join(lines)).encode())


if __name__ == "__main__":
    if "compare" in sys.argv:
        compare()
    else:
        build()

