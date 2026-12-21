use super::*;
use std::collections::HashMap;

pub type Attributes = HashMap<String, String>;

#[derive(Clone, Debug, Default)]
pub struct Node {
    pub attrs: Attributes,
    pub options: Attributes,
    pub quests: Vec<Node>,
    pub trials: Vec<String>,
}

// E4X converts attribute text through Number before assigning an int.
pub(super) fn number(text: &str) -> f64 {
    let v = text.trim();
    if v.is_empty() {
        return 0.;
    }
    if let Some(hex) = v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) {
        return u64::from_str_radix(hex, 16).map_or(f64::NAN, |x| x as f64);
    }
    v.parse().unwrap_or(f64::NAN)
}

trait AttributeNumber {
    fn from_attr(text: &str) -> Self;
}
impl AttributeNumber for f64 {
    fn from_attr(text: &str) -> Self {
        number(text)
    }
}
impl AttributeNumber for i32 {
    fn from_attr(text: &str) -> Self {
        (number(text).trunc() % 4294967296.) as i64 as i32
    }
}

macro_rules! numbers {
    ($obj:ident, $a:ident, $($field:ident: $key:literal),+) => {
        $(if let Some(v) = $a.get($key) {
            $obj.$field = AttributeNumber::from_attr(v);
        })+
    };
}
macro_rules! strings {
    ($obj:ident, $a:ident, $($field:ident: $key:literal),+) => {
        $(if let Some(v) = $a.get($key) { $obj.$field = Some(v.clone()); })+
    };
}

impl Tile {
    // @as3 verified fe.loc.Tile.Tile | AIR -Level0, sampled cases. Grid coordinates and physical cell bounds.
    pub fn new(x: i32, y: i32) -> Self {
        let left = f64::from(x) * crate::CELL;
        let top = f64::from(y) * crate::CELL;
        Self {
            X: x,
            Y: y,
            phX1: left,
            phY1: top,
            phX2: left + crate::CELL,
            phY2: top + crate::CELL,
            ..Self::default()
        }
    }
}

impl Form {
    // @as3 verified fe.loc.Form.Form | AIR -Level0, sampled cases. Optional definition, positive durability, geometry and layer flags.
    pub fn new(attrs: Option<&Attributes>) -> Self {
        let mut f = Self::default();
        let Some(a) = attrs else { return f };
        f.id = Some(a.get("id").cloned().unwrap_or_default());
        strings!(f,a,idMirror:"m",back:"back");
        numbers!(f,a,tip:"ed",vid:"vid",mat:"mat",lurk:"lurk",hp:"hp",thre:"thre",phis:"phis",diagon:"diagon",stair:"stair");
        f.rear = a.contains_key("rear");
        f.shelf = a.contains_key("shelf");
        f.hp = f.hp.max(0);
        f.thre = f.thre.max(0);
        f.indestruct = a
            .get("indestruct")
            .map(|s| number(s))
            .is_some_and(|v| v > 0.);
        if f.vid <= 0 {
            f.vid = 0;
            f.front = f.id.clone();
        }
        f
    }
}

impl Room {
    // @as3 verified fe.loc.Room.Room | AIR -Level0, sampled cases. Template coordinates, selection rules and test overrides.
    pub fn new(node: Node) -> Self {
        let mut r = Self::default();
        let a = &node.attrs;
        let o = &node.options;
        r.id = Some(a.get("name").cloned().unwrap_or_default());
        numbers!(r,a,rx:"x",ry:"y",rz:"z");
        strings!(r,o,tip:"tip",back:"back");
        numbers!(r,o,lvl:"level");
        if r.tip.as_deref() == Some("uniq") || o.contains_key("uniq") {
            r.kol = Value::Number(1.);
        }
        r.rnd = !o.contains_key("nornd")
            && !matches!(
                r.tip.as_deref(),
                Some("beg0" | "back" | "roof" | "pass" | "passroof" | "roofpass" | "vert" | "surf")
            );
        if o.contains_key("test") {
            r.kol = Value::Number(4.);
            r.lvl = 0;
        }
        r.xml = Value::Xml(std::boxed::Box::new(node));
        r
    }
}

impl LandAct {
    // @as3 verified fe.loc.LandAct.LandAct | AIR -Level0, sampled cases. Land metadata, access, environment and water options.
    pub fn new(node: Node) -> Self {
        let mut l = Self::default();
        let a = &node.attrs;
        let o = &node.options;
        l.id = Some(a.get("id").cloned().unwrap_or_default());
        strings!(l,a,tip:"tip",exitProb:"exit");
        numbers!(l,a,dif:"dif",biom:"biom",conf:"conf",gameStage:"stage",lootLimit:"limit",fin:"fin",prob:"prob",list:"list",begLocX:"locx",begLocY:"locy",mLocX:"mx",mLocY:"my",loadScr:"loadscr");
        l.rnd = a.contains_key("rnd");
        l.test = a.contains_key("test");
        l.autoLevel = a.contains_key("autolevel");
        l.access = a.contains_key("acc");
        strings!(l,o,color:"color",backwall:"backwall",border:"border",fon:"fon",sndMusic:"music",artFire:"art");
        numbers!(l,o,xp:"xp",rad:"rad",wrad:"wrad",tipWater:"wtip",opacWater:"wopac",wdam:"wdam",wtipdam:"wtipdam",visMult:"vis",darkness:"darkness");
        l.postMusic = o.contains_key("postmusic");
        l.xmlland = Value::Xml(std::boxed::Box::new(node));
        l
    }
}

impl BlitAnim {
    // @as3 verified fe.serv.BlitAnim.BlitAnim | AIR -Level0, sampled cases. Sprite row, frame range, restart, speed and flags.
    pub fn new(a: &Attributes) -> Self {
        let mut b = Self::default();
        numbers!(b,a,id:"y",maxf:"len",firstf:"ff",retf:"rf",df:"df");
        b.replay = a.contains_key("rep");
        b.stab = a.contains_key("stab");
        b.f = f64::from(b.firstf);
        b
    }
}

#[derive(Clone, Debug, Default)]
pub struct QuestSave {
    pub id: Option<String>,
    pub state: i32,
    pub est: i32,
    pub gived: i32,
    pub invis: Option<bool>,
    pub subs: HashMap<String, QuestSave>,
}

#[derive(Clone, Debug, Default)]
pub struct QuestText {
    pub name: Option<String>,
    pub info: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct QuestLog {
    pub entries: Vec<Quest>,
    pub localized: HashMap<String, QuestText>,
    pub fallback: HashMap<String, QuestText>,
}

impl QuestLog {
    // @as3 verified fe.loc.Quest.Quest | AIR -Level0, sampled cases. Saved progress, triggers, localized text and indexed children.
    pub fn add(
        &mut self,
        triggers: &mut BTreeMap<String, Value>,
        node: &Node,
        save: Option<&QuestSave>,
        parent: Option<(usize, i32)>,
    ) -> usize {
        let a = &node.attrs;
        let id = a.get("id").cloned().unwrap_or_default();
        let mut q = Quest {
            xml: Value::Xml(std::boxed::Box::new(node.clone())),
            id: Some(id.clone()),
            state: 1,
            ..Default::default()
        };
        if let Some(s) = save {
            q.state = s.state;
            q.est = s.est;
            q.gived = s.gived;
        }
        strings!(q,a,empl:"empl",begDial:"begdial",endDial:"enddial",endScript:"endscr",collect:"collect",give:"give",report:"report",trigger:"trigger");
        numbers!(q,a,pay:"pay",kol:"kol",sp:"sp",xp:"xp",rep:"rep");
        q.nn = a.contains_key("nn");
        q.canBeUse = a.contains_key("us");
        q.hidden = a.contains_key("hidden");
        q.invis = save
            .and_then(|s| s.invis)
            .unwrap_or_else(|| a.contains_key("invis"));
        q.result = a.contains_key("result");
        q.isCheck = q.collect.is_some();
        if q.isCheck {
            q.isDel = a.contains_key("del");
            numbers!(q,a,colTip:"coltip");
        }
        if let Some(key) = &q.trigger {
            let v = a.get("triggerset").cloned().unwrap_or_else(|| "1".into());
            if q.state == 2 {
                let slot = triggers.entry(key.clone()).or_insert(Value::Null);
                if matches!(slot, Value::Null | Value::Undefined) {
                    *slot = Value::Text(v.clone());
                }
            }
            q.triggerSet = Some(v);
        }
        let pid = if let Some((index, n)) = parent {
            q.sub = true;
            q.par = Value::Handle(index as u64);
            q.nsub = n;
            let p = &mut self.entries[index];
            p.result |= q.result;
            p.isCheck |= q.isCheck;
            format!("{}{id}", p.id.as_deref().unwrap_or_default())
        } else {
            id.clone()
        };
        let text = self.localized.get(&pid).or_else(|| self.fallback.get(&pid));
        q.nazv = Some(
            text.and_then(|t| t.name.clone())
                .unwrap_or_else(|| format!("[{id}]")),
        );
        if parent.is_none() {
            q.info = Some(
                text.and_then(|t| t.info.clone())
                    .unwrap_or_else(|| "---".into()),
            );
            q.main = a.contains_key("main");
        }
        let index = self.entries.len();
        self.entries.push(q);
        if parent.is_none() {
            let mut list = Vec::new();
            let mut by_id = BTreeMap::new();
            for (i, child) in node.quests.iter().enumerate() {
                let key = child.attrs.get("id").cloned().unwrap_or_default();
                let n = self.add(
                    triggers,
                    child,
                    save.and_then(|s| s.subs.get(&key)),
                    Some((index, i as i32 + 1)),
                );
                list.push(Value::Handle(n as u64));
                by_id.insert(key, Value::Handle(n as u64));
            }
            self.entries[index].subs = Value::Array(list);
            self.entries[index].subsId = Value::Object(by_id);
        }
        index
    }
}
