"""Lower level-one and level-two FFDec methods to Rust control flow. No bytecode or source interpreter."""
from pathlib import Path
import ast
import subprocess
import json
import re
from collections import Counter
from porting_map import ROOT, SCRIPTS, inventory, graph, tiers
from level_one import BLOCKS
from level_four import BLOCKS as LEVEL_FOUR
from level_five import BLOCKS as LEVEL_FIVE
from level_three import BLOCKS as LEVEL_THREE
from level_two import BLOCKS as LEVEL_TWO

OUT = ROOT / "crates/remains-logic/src/generated"
LEX = re.compile(r'''\s+|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|\d+(?:\.\d+)?(?:[eE][+-]?\d+)?|[\w$]+|[+*/!<>=-]=|\+\+|--|&&|\|\||.''')
OPS = {a: i for i, group in enumerate(["= += -= *= /=", "?", "||", "&&", "== !=", "< > >= <= is as", "+ -", "* / %"]) for a in group.split()}
quote = lambda s: json.dumps(s, ensure_ascii=False)
ident = re.compile(r'^[A-Za-z_$][\w$]*$')
EXTERNAL = Counter()


class Parser:
    def __init__(self, source):
        source = source.replace("Vector.<BitmapData>", "Array").replace("§default§", "default")
        source = source.replace(r'/\r\n/g', r'"\r\n"').replace('/@lp/g', '"@lp"')
        source = re.sub(r'<all>.*?</all>', 'defaultLanguages()', source, flags=re.S)
        # These global expressions contain only literal text or a character set.
        for pattern, literal in [(r'/&lp/g', '&lp'), (r'/\[/g', '['), (r'/\]/g', ']'), (r'/\[br\]/g', '[br]')]:
            source = source.replace('.replace(' + pattern + ',', '.replaceAll(' + quote(literal) + ',')
        source = source.replace(r'.replace(/[\b\r\t]/g,"")', '.stripDialogControls()')
        source = re.sub(r"Vector\.<(String|Boolean)>", r"\1Vector", source)
        if "_loc3_ = /@/g;" in source:
            source = source.replace('/@/g', '"@"').replace('.replace(_loc3_,', '.replaceAll(_loc3_,')
        source = re.sub(r'<scr act="(?:inform|dialog)" val="id"/>',
                        lambda m: 'new XML(' + quote(m[0]) + ')', source)
        self.tokens = [s for s in LEX.findall(source) if not s.isspace()] + ["EOF"]
        self.pos = 0
        self.types = {}
        self.args = []
        self.static = 'static ' in source.split('\n')[0]
        while self.take() != "function":
            pass
        self.name = self.take()
        self.need("(")
        while not self.eat(")"):
            name = self.declare()
            self.args.append((name, self.expr() if self.eat("=") else ("id", "undefined")))
            if self.peek() != ")":
                self.need(",")
        self.result = self.take() if self.eat(":") else "*"
        self.tree = self.block()
        self.need("EOF")

    def peek(self):
        return self.tokens[self.pos]

    def take(self):
        self.pos += 1
        return self.tokens[self.pos-1]

    def eat(self, key):
        if self.peek() == key:
            self.pos += 1
            return True
        return False

    def need(self, key):
        if not self.eat(key):
            raise ValueError(f"expected {key} at {self.tokens[self.pos-5:self.pos+6]}")

    def declare(self):
        name = self.take()
        self.types[name] = self.take() if self.eat(":") else "*"
        return name

    def seq(self, end):
        items = []
        if not self.eat(end):
            items.append(self.expr())
            while self.eat(","):
                items.append(self.expr())
            self.need(end)
        return items

    def expr(self, prec=0):
        tok = self.take()
        if tok == "(":
            node = self.expr()
            self.need(")")
        elif tok == "[":
            node = ("array", self.seq("]"))
        elif tok == "{":
            pairs = []
            while not self.eat("}"):
                key = self.take().strip('"')
                self.need(":")
                pairs.append((key, self.expr()))
                if self.peek() != "}":
                    self.need(",")
            node = ("object", pairs)
        elif tok in ("-", "!", "++", "--", "+"):
            node = ("prefix", tok, self.expr(8))
        elif tok == "new":
            base = ("id", self.take())
            while self.eat("."):
                base = ("prop", base, self.take())
            self.need("(")
            node = ("new", base, self.seq(")"))
        elif tok == "function":
            self.need("(")
            saved_types = dict(self.types)
            params = []
            while not self.eat(")"):
                name = self.declare()
                params.append(name)
                if self.peek() != ")":
                    self.need(",")
            ret = self.take() if self.eat(":") else "*"
            body = self.block()
            self.types = saved_types
            node = ("closure", params, ret, body)
        elif tok == "<":
            tag = self.take()
            attrs = []
            while self.peek() not in ("/", ">"):
                attr = self.take()
                self.need("=")
                if self.eat("{"):
                    val = self.expr()
                    self.need("}")
                else:
                    val_tok = self.take()
                    val = ("s", ast.literal_eval(val_tok))
                attrs.append((attr, val))
            if self.eat("/"):
                self.need(">")
                body = None
            else:
                self.need(">")
                if self.eat("{"):
                    body = self.expr()
                    self.need("}")
                else:
                    parts = []
                    while self.peek() != "<":
                        parts.append(self.take())
                    body = ("s", " ".join(parts)) if parts else None
                self.need("<")
                self.need("/")
                self.need(tag)
                self.need(">")
            node = ("xml", tag, attrs, body)
        elif tok == "@":
            node = ("prop", ("id","$node"), "@"+self.take())
        elif tok[0] in '"\'':
            node = ("s", ast.literal_eval(tok))
        elif tok[0].isdigit():
            node = ("n", tok)
        elif ident.match(tok):
            node = ("id", tok)
        else:
            raise ValueError(self.tokens[self.pos-4:self.pos+5])
        while True:
            if self.eat("."):
                if self.eat("("):
                    node = ("filter", node, self.expr())
                    self.need(")")
                elif self.eat("["):
                    node = ("index",node,self.expr())
                    self.need("]")
                else:
                    node = ("prop", node, ("@" if self.eat("@") else "")+self.take())
            elif self.eat("["):
                node = ("index", node, self.expr())
                self.need("]")
            elif self.eat("("):
                node = ("call", node, self.seq(")"))
            elif self.peek() in ("++", "--"):
                node = ("postfix", self.take(), node)
            elif OPS.get(self.peek(), -1) >= prec:
                op = self.take()
                if op == "?":
                    yes = self.expr()
                    self.need(":")
                    node = ("if", node, yes, self.expr(1))
                else:
                    p = OPS[op]
                    node = ("binary", op, node, self.expr(p+1 if p else 0))
            else:
                return node

    def parens(self):
        self.need("(")
        e = self.expr()
        self.need(")")
        return e

    def block(self):
        self.need("{")
        items = []
        while not self.eat("}"):
            items.append(self.stmt())
        return items

    def stmt(self):
        if self.eat("delete"):
            node = self.expr()
            self.need(";")
            return "delete", node
        if self.eat("if"):
            cond = self.parens()
            yes = self.block()
            no = []
            if self.eat("else"):
                no = self.block() if self.peek()=="{" else [self.stmt()]
            return "if",cond,yes,no
        if self.eat("while"):
            return "while", self.parens(),self.block()
        if self.eat("for"):
            each = self.eat("each")
            self.need("(")
            if not each:
                if self.eat(";"):
                    init = None
                else:
                    saved = self.pos
                    if self.eat("var"):
                        name = self.declare()
                        init = ("var", name, self.expr() if self.eat("=") else None)
                        self.need(";")
                    else:
                        first = self.expr()
                        if self.eat(";"):
                            init = ("expr", first)
                        else:
                            self.pos = saved
                            var = self.take()
                            self.need("in")
                            source = self.expr()
                            self.need(")")
                            return "for", False, var, source, self.block()
                cond = ("id", "true") if self.peek() == ";" else self.expr()
                self.need(";")
                step = None if self.peek() == ")" else self.expr()
                self.need(")")
                return "counted", cond, step, self.block(), init
            var = self.take()
            self.need("in")
            source = self.expr()
            self.need(")")
            return "for",each,var,source,self.block()
        if self.eat("switch"):
            value = self.parens()
            self.need("{")
            cases = []
            while not self.eat("}"):
                if self.eat("case"):
                    key = self.expr()
                else:
                    self.need("default")
                    key = None
                self.need(":")
                items=[]
                while self.peek() not in ("case","default","}"):
                    items.append(self.stmt())
                cases.append((key,items))
            return "switch", value, cases
        if self.eat("try"):
            items = self.block()
            self.need("catch")
            self.need("(")
            name = self.declare()
            self.need(")")
            return "try",items,name,self.block()
        if self.eat("var"):
            name = self.declare()
            s = ("var",name,self.expr() if self.eat("=") else None)
        elif self.eat("return"):
            s = ("return",self.expr() if self.peek()!=";" else ("id","undefined"))
        elif self.eat("continue"):
            lbl = self.take() if self.peek() != ";" and ident.match(self.peek()) else None
            s = ("continue", lbl)
        elif self.eat("break"):
            lbl = self.take() if self.peek() != ";" and ident.match(self.peek()) else None
            s = ("break", lbl)
        elif ident.match(self.peek()) and self.tokens[self.pos + 1] == ":" and self.peek() not in ("case", "default"):
            lbl = self.take()
            self.need(":")
            return "label", lbl, self.stmt()
        else:
            s = ("expr",self.expr())
        self.need(";")
        return s


def sources(level=1, include_manual=False):
    classes, lines = inventory()
    levels, _ = tiers(graph(classes, lines))
    order = BLOCKS if level == 1 else LEVEL_TWO if level == 2 else LEVEL_THREE if level == 3 else LEVEL_FOUR if level == 4 else LEVEL_FIVE
    blocks = {name:i for i,(_,group,_) in enumerate(order,1) for name in group.split()}
    adapters = {"Pt": "addVisual remVisual setNull", "Obj": "bindMove locout", "Bonus": "setSize", "Tile": "setZForm", "BlitAnim":"step restart setStab", "Land":"saveObjs", "Location":"setKolEn"}
    for owner, names in classes.items():
        name = owner.split(".")[-1]
        if level == 1 and blocks.get(name,0) < 5:
            continue
        src = SCRIPTS.joinpath(*owner.split(".")).with_suffix(".as").read_text(encoding="utf-8-sig").splitlines()
        for method in names:
            key = owner+"."+method
            adapter = level == 2 and not include_manual and method in adapters.get(name, "").split()
            if not adapter and levels[key] != level or key == "fe.loc.Location.colorFilter":
                continue
            if level == 2 and not include_manual and (name == "Snd" or key == "fe.loc.Location.lighting"):
                continue
            body = src[lines[key]-1:]
            text = "\n".join(l.strip() for l in body[:body.index("      }")+1] if l.strip())
            try:
                parser = Parser(text)
            except Exception as err:
                raise ValueError(f"{key}: {err}") from err
            yield (0 if adapter else blocks[name]), key, name, parser

def symbol(name):
    return 'local_' + name.strip('_')


class Rust:
    def __init__(self, owner, parser, statics, upper=False):
        self.p = parser
        self.owner = owner
        self.statics = statics
        self.upper = upper
        self.indent = 1
        self.lines = []
        self.calls = set()

    def line(self, text):
        self.lines.append("    "*self.indent+text)

    def target(self, node):
        if node[0]=="id":
            key = node[1]
            host = self.statics.get(key)
            return (f'c.class({quote(host)})' if host else 'me.clone()', quote(key))
        if node[0]=="prop":
            return self.expr(node[1]), quote(node[2])
        if node[0]=="index":
            return self.expr(node[1]), f'&c.text({self.expr(node[2])})'
        raise ValueError(node)

    def assign(self,node,op,rhs,post=False):
        if node[0]=="id" and node[1] in self.p.types:
            name = symbol(node[1])
            ty = quote(self.p.types[node[1]])
            val = rhs if op=='=' else f'c.bin("{op[0]}",old.clone(),{rhs})'
            before = f'let old={name}.clone();' if op!='=' else ''
            return f'{{{before}{name}=c.coerce({val},{ty});'+('old}' if post else name+'.clone()}')
        obj,key = self.target(node)
        if op=='=':
            return f'c.set({obj},{key},{rhs})?'
        return ('{let target='+obj+';let key='+key+'.to_string();let old=c.get(target.clone(),&key)?;'
                +'c.set(target,&key,c.bin("'+op[0]+'",old.clone(),'+rhs+'))?'
                +(';old}' if post else '}')).replace('let key=&c.text','let key=c.text')

    def expr(self, node):
        tag,*a=node
        x=self.expr
        if tag=='n':
            return 'N('+repr(float(a[0]))+')'
        if tag=='s':
            return 's('+quote(a[0])+')'
        if tag=='id':
            name=a[0]
            literals={'this':'me.clone()','true':'B(true)','false':'B(false)','null':'Null','undefined':'U','NaN':'N(f64::NAN)','$node':'candidate.clone()'}
            if name == "global" and name not in self.p.types:
                return 'c.class("$global")'
            if name in literals:
                return literals[name]
            if name in self.p.types:
                return symbol(name)+'.clone()'
            if name in ("visPipInv", "vistrapspikes") or name.startswith("visCur") or name[0].isupper() and name not in ("X","Y","X1","X2","Y1","Y2") and '_' not in name:
                return f'c.class({quote(name)})'
        if tag in ('id','prop','index'):
            obj,key=self.target(node)
            return f'c.get({obj},{key})?'
        if tag in ('prefix','postfix'):
            op,item=a
            if op in ('++','--'):
                return self.assign(item,op[0]+'=',"N(1.)",tag=='postfix')
            if op=='!':
                return f'B(!c.truth({x(item)}))'
            return 'N('+('-' if op=='-' else '')+'c.num('+x(item)+'))'
        if tag=='binary':
            op,left,right=a
            if OPS[op]==0:
                return self.assign(left,op,x(right))
            lhs=x(left)
            if op in ('as','is'):
                return f'c.cast({lhs},{quote(right[1])},{str(op=="is").lower()})'
            if op in ('&&','||'):
                cond="!" if op=="||" else ""
                return '{let lhs='+lhs+';if '+cond+'c.truth(lhs.clone()){'+x(right)+'}else{lhs}}'
            return f'c.bin({quote(op)},{lhs},{x(right)})'
        if tag=='if':
            return f'if c.truth({x(a[0])}){{{x(a[1])}}}else{{{x(a[2])}}}'
        if tag=='filter':
            return 'c.select('+x(a[0])+',|candidate| Ok(c.truth('+x(a[1])+')))?'
        if tag=='array':
            return 'c.array(vec!['+','.join(map(x,a[0]))+'])'
        if tag=='object':
            return 'c.object(&['+','.join('('+quote(k)+','+x(v)+')' for k,v in a[0])+'])'
        if tag=='closure':
            return 'U'
        if tag=='xml':
            xml_tag, attrs, body = a
            pairs = ','.join('(' + quote(k) + ',' + x(v) + ')' for k, v in attrs)
            text = f'Some({x(body)})' if body is not None else 'None'
            return f'c.xml_element({quote(xml_tag)},&[{pairs}],{text})?'
        if tag in ('call','new'):
            callee,args=a
            argv='vec!['+','.join(map(x,args))+']'
            if tag=='new':
                if callee in (('id','StringVector'), ('id','BooleanVector')):
                    # AIR leaves both vectors' untouched entries null.
                    return f'c.array(vec![Null; c.num({x(args[0])}) as usize])'
                name=quote(callee[1]) if callee[0]=='id' and callee[1] not in self.p.types else '&c.class_name('+x(callee)+')'
                return f'c.create({name},{argv})?'
            if callee[0]=='id':
                fn=callee[1]
                if fn=='isNaN':
                    return f'B(c.num({x(args[0])}).is_nan())'
                if fn=='super':
                    if self.upper:
                        return f'c.call_super_ctor(me.clone(),{quote(self.owner)},{argv})?'
                    return 'U'  # Pt() initializes fields through the generated base layout.
                if fn in ('int','Number','Boolean','Class'):
                    return f'c.coerce({x(args[0])},{quote(fn)})'
                if fn in ('getTimer','trace','getDefinitionByName','defaultLanguages'):
                    return f'c.global({quote(fn)},{argv})?'
            if callee[0] == "prop" and callee[1] == ("id", "super"):
                return f'c.call_super(me.clone(),{quote(self.owner)},{quote(callee[2])},{argv})?'
            obj,key=self.target(callee)
            self.calls.add(key.strip('"'))
            return f'c.call({obj},{key},{argv})?'
        raise ValueError(node)

    def sub(self,code):
        self.indent+=1
        self.emit(code)
        self.indent-=1

    def emit(self,code,loop_label=None):
        x=self.expr
        line=self.line
        for tag,*a in code:
            if tag=='delete':
                obj, key = self.target(a[0])
                line(f'c.delete({obj},{key})?;')
            elif tag=='return':
                line(f'return Err(Flow::Return(c.coerce({x(a[0])},{quote(self.p.result)})));')
            elif tag=='expr':
                line('let _ = '+x(a[0])+';')
            elif tag=='var':
                if a[1]:
                    line('let _ = '+self.assign(('id',a[0]),'=',x(a[1]))+';')
            elif tag=='continue':
                line(f"continue '{a[0]};" if a[0] else 'continue;')
            elif tag=='label':
                lbl, inner = a
                if inner[0] in ('while', 'for', 'counted'):
                    self.emit([inner], loop_label=lbl)
                else:
                    line(f"'{lbl}: {{")
                    self.sub([inner])
                    line('}')
            elif tag=='counted':
                # Run the increment before each subsequent condition, including after continue.
                init = a[3] if len(a) > 3 else None
                if init is not None:
                    self.emit([init])
                line('let mut first_iteration=true;')
                line((f"'{loop_label}: " if loop_label else '') + 'loop {')
                if a[1] is not None:
                    line('    if !first_iteration { let _ = '+x(a[1])+'; }')
                line('    first_iteration=false;')
                line('    if !c.truth('+x(a[0])+'){break;}')
                line('    c.tick()?;')
                self.sub(a[2])
                line('}')
            elif tag=='break':
                line(f"break '{a[0]};" if a[0] else 'break;')
            elif tag=='if':
                line('if c.truth('+x(a[0])+'){')
                self.sub(a[1])
                if a[2]:
                    line('}else{')
                    self.sub(a[2])
                line('}')
            elif tag=='while':
                line((f"'{loop_label}: " if loop_label else '') + 'while c.truth('+x(a[0])+'){')
                line('    c.tick()?;')
                self.sub(a[1])
                line('}')
            elif tag=='for':
                line((f"'{loop_label}: " if loop_label else '') + f'for item in c.items({x(a[2])},{str(a[0]).lower()})? {{')
                line(f'    {symbol(a[1])}=c.coerce(item,{quote(self.p.types[a[1]])});')
                self.sub(a[3])
                line('}')
            elif tag=='try':
                line('match (|| -> Result<()> {')
                self.sub(a[0])
                line('    Ok(())')
                line('})() {')
                line('    Ok(())=>{}, Err(Flow::Error(message))=>{')
                line(f'    {symbol(a[1])}=S(message);')
                self.sub(a[2])
                line('    }, Err(other)=>return Err(other),')
                line('}')
            elif tag=='switch':
                line('let choice='+x(a[0])+';')
                line('let mut matched=false;')
                line('loop {')
                for key,stmts in a[1]:
                    if key is not None:
                        line('if matched || c.equal(choice.clone(),'+x(key)+'){')
                        line('    matched=true;')
                    self.sub(stmts)
                    if key is not None:
                        line('}')
                line('break; }')
            else:
                raise ValueError(tag)

    def method(self,key):
        p=self.p
        ident=self.owner+'_'+p.name
        for name in p.types:
            self.line('let mut '+symbol(name)+'=U;')
        for idx,(name,default) in enumerate(p.args):
            arg='args.first()' if idx==0 else f'args.get({idx})'
            self.line(f'{symbol(name)}=c.coerce({arg}.cloned().unwrap_or({self.expr(default)}),{quote(p.types[name])});')
        self.emit(p.tree)
        self.line('Ok(U)')
        return (f'// @as3 generated {key} | Native control flow with dynamic properties.\n'
                f'pub(super) fn {ident}(c:&Runtime,me:V,args:&[V])->Result<V>{{\n'
                +'\n'.join(self.lines)+'\n}\n')

def generate(level=1):
    out = OUT if level == 1 else OUT.with_name("level_two" if level == 2 else "level_three" if level == 3 else "level_four" if level == 4 else "level_five")
    out.mkdir(exist_ok=True)
    from class_fields import FIELD, KEYWORDS, GAME_FIELDS, LAND_FIELDS
    classes, _ = inventory()
    short = {n.split('.')[-1] for n in classes}
    base, statics, seed = {}, {}, []
    for owner in classes:
        name = owner.split('.')[-1]
        src = SCRIPTS.joinpath(*owner.split('.')).with_suffix('.as').read_text(encoding="utf-8-sig")
        match = re.search(r'\bclass\s+'+name+r'\s+extends\s+(\w+)', src)
        if match:
            base[name] = match[1]
        statics[name]={}
        for static in (False,True):
            rows=[]
            for flags, _, key, ty, _ in FIELD.findall(src):
                if ("static" in flags)!=static:
                    continue
                if static:
                    statics[name][key]=name
                field=key+'_' if key in KEYWORDS else key
                if (name=='Game' and key in GAME_FIELDS or name=='Land' and key in LAND_FIELDS
                        or name=='Rooms' and key.startswith('l_')):
                    continue
                rows.append(f'c.init(id,{quote(key)},{quote(ty)},d.{field});')
            if rows:
                typ=name+('Statics' if static else '')
                seed.append(f'("{name}",{str(static).lower()})=>{{let d=classes::{typ}::with_rng(&mut ||c.random());\n'+'\n'.join(rows)+'\n},')
        for f in re.findall(r'\bstatic function (\w+)',src):
            statics[name][f]=name
    modules={}
    funcs=[]
    for i,key,name,p in sources(level):
        fields={}
        here=name
        while here in short:
            fields={**statics[here],**fields}
            here=base.get(here)
        rust=Rust(name,p,fields)
        modules.setdefault(i,[]).append(rust.method(key))
        funcs.append(f'("{name}","{p.name}")=>Some((block_{i:02}::{name}_{p.name},{str(p.static).lower()})),')
        EXTERNAL.update(rust.calls)
    header='// Generated by tools/lower_level_one.py from the local game. Do not edit by hand.\n'
    mod=[header,'#![allow(non_snake_case,unused_assignments,unused_variables,unused_mut,unreachable_code,unused_braces,clippy::collapsible_if,clippy::never_loop,clippy::needless_ifs,clippy::redundant_closure_call)]','use super::*;']
    for i,items in modules.items():
        name=f'block_{i:02}'
        mod.append(f'mod {name};')
        (out/(name+'.rs')).write_bytes((header+'use super::*;\n\n'+'\n'.join(items)).encode())
    if level == 1:
        mod+=['pub(super) fn parent(name:&str)->Option<&\'static str>{match name{',
              *[f'"{k}"=>Some("{v}"),' for k,v in base.items()],'_=>None}}']
    mod+=['pub(super) fn lookup(name:&str,method:&str)->Option<(Method,bool)>{match (name,method){',*funcs,'_=>None}}']
    if level == 1:
        mod+=['pub(super) fn seed(c:&Runtime,id:usize,name:&str,shared:bool){match (name,shared){',*seed,'_=>{}}}']
    (out/'mod.rs').write_bytes(('\n'.join(mod)+'\n').encode())
    subprocess.run(["rustfmt", "--edition", "2024", str(out/"mod.rs")], check=True)
    print(len(funcs),'Rust methods in',len(modules),'blocks')
    print('Member calls:', ' '.join(sorted(EXTERNAL)))


def generate_upper():
    out = OUT.with_name("upper")
    out.mkdir(exist_ok=True)
    from class_fields import FIELD
    classes, lines = inventory()
    levels, _ = tiers(graph(classes, lines))
    short = {n.split('.')[-1] for n in classes}
    base, statics = {}, {}
    for owner in classes:
        name = owner.split('.')[-1]
        src = SCRIPTS.joinpath(*owner.split('.')).with_suffix('.as').read_text(encoding="utf-8-sig")
        match = re.search(r'\bclass\s+'+name+r'\s+extends\s+(\w+)', src)
        if match:
            base[name] = match[1]
        statics[name] = {}
        for flags, _, key, _, _ in FIELD.findall(src):
            if "static" in flags:
                statics[name][key] = name
        for f in re.findall(r'\bstatic function (\w+)', src):
            statics[name][f] = name
    modules = {}
    funcs = []
    for owner, names in classes.items():
        name = owner.split('.')[-1]
        fields = {}
        here = name
        while here in short:
            fields = {**statics[here], **fields}
            here = base.get(here)
        src = SCRIPTS.joinpath(*owner.split('.')).with_suffix('.as').read_text(encoding="utf-8-sig").splitlines()
        for method in names:
            key = owner + "." + method
            lvl = levels[key]
            if lvl < 6:
                continue
            body = src[lines[key]-1:]
            text = "\n".join(l.strip() for l in body[:body.index("      }")+1] if l.strip())
            try:
                p = Parser(text)
            except Exception as err:
                raise ValueError(f"{key}: {err}") from err
            rust = Rust(name, p, fields, upper=True)
            modules.setdefault(lvl, []).append(rust.method(key))
            funcs.append(f'("{name}","{p.name}")=>Some((level_{lvl:02}::{name}_{p.name},{str(p.static).lower()})),')
            EXTERNAL.update(rust.calls)
    header = '// Generated by tools/lower_level_one.py --upper from the local game. Do not edit by hand.\n'
    mod = [header, '#![allow(non_snake_case,unused_assignments,unused_variables,unused_mut,unreachable_code,unused_braces,unused_labels,clippy::collapsible_if,clippy::never_loop,clippy::needless_ifs,clippy::redundant_closure_call,clippy::type_complexity,clippy::approx_constant)]', 'use super::*;']
    for lvl in sorted(modules):
        name = f'level_{lvl:02}'
        mod.append(f'mod {name};')
        (out/(name+'.rs')).write_bytes((header+'use super::*;\n\n'+'\n'.join(modules[lvl])).encode())
    mod += ['pub(super) fn lookup(name:&str,method:&str)->Option<(Method,bool)>{match (name,method){', *funcs, '_=>None}}']
    (out/'mod.rs').write_bytes(('\n'.join(mod)+'\n').encode())
    subprocess.run(["rustfmt", "--edition", "2024", str(out/"mod.rs")], check=True)
    print(len(funcs), 'upper Rust methods in', len(modules), 'level modules')
    print('Member calls:', len(EXTERNAL))


if __name__=="__main__":
    import argparse
    parser = argparse.ArgumentParser()
    parser.add_argument("--level", type=int, choices=(1, 2, 3, 4, 5), default=1)
    parser.add_argument("--upper", action="store_true")
    parsed = parser.parse_args()
    if parsed.upper:
        generate_upper()
    else:
        generate(parsed.level)
