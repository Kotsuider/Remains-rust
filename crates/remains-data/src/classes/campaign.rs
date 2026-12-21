//! Persistent game state. Quest restoration and travel read the same trigger table.
use super::*;
use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct LandSave {
    pub cp: Option<String>,
    pub st: Option<i32>,
    pub access: Option<bool>,
    pub visited: Option<bool>,
    pub passed: Option<bool>,
}

impl LandAct {
    // @as3 ported fe.loc.LandAct.save | Checkpoint, land stage and progress flags.
    pub fn save(&self) -> LandSave {
        LandSave {
            cp: self.lastCpCode.clone(),
            st: Some(self.landStage),
            access: Some(self.access),
            visited: Some(self.visited),
            passed: Some(self.passed),
        }
    }

    // @as3 ported fe.loc.LandAct.load | Restore present fields without revoking access granted by the map.
    pub fn load<'a>(&mut self, data: &'a LandSave) -> &'a LandSave {
        if let Some(cp) = &data.cp {
            self.lastCpCode = Some(cp.clone());
        }
        self.landStage = data.st.unwrap_or(self.landStage);
        self.access |= data.access.unwrap_or(false);
        self.visited = data.visited.unwrap_or(self.visited);
        self.passed = data.passed.unwrap_or(self.passed);
        data
    }

    // @as3 ported fe.loc.LandAct.calcProbs | A defined trigger counts even when its value is zero.
    pub fn count_trials(&mut self, triggers: &BTreeMap<String, Value>) {
        self.kolAllProb = 0;
        self.kolClosedProb = 0;
        if let Value::Xml(node) = &self.xmlland {
            for id in &node.trials {
                self.kolAllProb += 1;
                if !matches!(
                    triggers.get(&format!("prob_{id}")),
                    None | Some(Value::Null | Value::Undefined)
                ) {
                    self.kolClosedProb += 1;
                }
            }
        }
    }
}

impl QuestLog {
    fn children(&self, index: usize) -> Vec<usize> {
        let Value::Array(children) = &self.entries[index].subs else {
            return vec![];
        };
        children
            .iter()
            .filter_map(|v| match v {
                Value::Handle(i) => Some(*i as usize),
                _ => None,
            })
            .collect()
    }

    // @as3 ported fe.loc.Quest.inc | Apply signed item changes to the task and each matching child.
    pub fn increment(&mut self, index: usize, item: &str, amount: i32) {
        let q = &mut self.entries[index];
        if q.collect.as_deref() == Some(item) {
            q.est = q.est.wrapping_add(amount);
        }
        if !q.sub {
            for i in self.children(index) {
                self.increment(i, item, amount);
            }
        }
    }

    // @as3 ported fe.loc.Quest.isResult | Reveal result steps only after all preceding steps finish.
    pub fn reveal_results(&mut self, index: usize) {
        for i in self.children(index) {
            let q = &mut self.entries[i];
            if q.result {
                q.invis = false;
            }
            if q.state < 2 {
                break;
            }
        }
    }

    // @as3 ported fe.loc.Quest.showSub | Ignore absent or empty child identifiers.
    pub fn show_child(&mut self, index: usize, id: Option<&str>) {
        let Some(id) = id.filter(|s| !s.is_empty()) else {
            return;
        };
        let Value::Object(ids) = &self.entries[index].subsId else {
            return;
        };
        if let Some(&Value::Handle(child)) = ids.get(id) {
            self.entries[child as usize].invis = false;
        }
    }

    // @as3 ported fe.loc.Quest.save | Preserve child progress by identifier for QuestLog::add.
    pub fn save(&self, index: usize) -> QuestSave {
        let q = &self.entries[index];
        QuestSave {
            id: q.id.clone(),
            state: q.state,
            est: q.est,
            gived: q.gived,
            invis: Some(q.invis),
            subs: self
                .children(index)
                .into_iter()
                .map(|i| (self.entries[i].id.clone().unwrap_or_default(), self.save(i)))
                .collect(),
        }
    }
}

impl Value {
    fn truthy(&self) -> bool {
        match self {
            Self::Null | Self::Undefined => false,
            Self::Bool(b) => *b,
            Self::Number(n) => *n != 0. && !n.is_nan(),
            Self::Text(s) => !s.is_empty(),
            _ => true,
        }
    }
    pub(super) fn numeric(&self) -> f64 {
        match self {
            Self::Null => 0.,
            Self::Bool(b) => f64::from(*b),
            Self::Number(n) => *n,
            Self::Text(s) => super::world::number(s),
            _ => f64::NAN,
        }
    }
}

impl Game {
    // @as3 ported fe.loc.Game.Game | Build independent land and trial indexes and attach loaded room banks.
    pub fn new(lands: impl IntoIterator<Item = Node>, banks: &HashMap<String, Value>) -> Self {
        let mut game = Self::default();
        for node in lands {
            let mut land = LandAct::new(node);
            let id = land.id.clone().unwrap_or_default();
            if let Some(bank) = banks.get(&id).filter(|b| b.truthy()) {
                land.loaded = true;
                land.allroom = bank.clone();
            }
            let dest = if land.prob == 0 {
                &mut game.lands
            } else {
                &mut game.probs
            };
            dest.insert(id, land);
        }
        game
    }

    // @as3 ported fe.loc.Game.beginGame | The original hook has an empty body.
    pub fn begin_game(&mut self) {}

    // @as3 ported fe.loc.Game.setTrigger | Preserve dynamic trigger values.
    pub fn set_trigger(&mut self, key: &str, value: Value) {
        self.triggers.insert(key.to_owned(), value);
    }

    // @as3 ported fe.loc.Game.addNote | Suppress duplicate notes using their trigger.
    pub fn add_note(&mut self, id: &str) {
        let key = format!("note_{id}");
        if self.triggers.get(&key).is_some_and(Value::truthy) {
            return;
        }
        self.set_trigger(&key, Value::Number(1.));
        self.notes.push(id.to_owned());
    }

    // @as3 ported fe.loc.Game.addLimit | Select a temporary or persistent counter.
    pub fn add_limit(&mut self, id: &str, kind: i32) {
        let table = match kind {
            1 => &mut self.limits,
            2 => &mut self.triggers,
            _ => return,
        };
        let value = table.entry(id.to_owned()).or_insert(Value::Null);
        *value = Value::Number(if value.truthy() {
            value.numeric() + 1.
        } else {
            1.
        });
    }

    // @as3 ported fe.loc.Game.getLimit | Lazily cache the trigger value for a missing or zero limit.
    pub fn limit(&mut self, id: &str) -> i32 {
        let value = self.limits.entry(id.to_owned()).or_insert(Value::Null);
        if !value.truthy() {
            *value = self
                .triggers
                .get(id)
                .filter(|v| v.truthy())
                .cloned()
                .unwrap_or(Value::Number(0.));
        }
        (value.numeric().trunc() % 4294967296.) as i64 as i32
    }

    // @as3 ported fe.loc.Game.Encounter | Redirect initial encounters and storm stages.
    pub fn encounter(&mut self) {
        let trigger = |name: &str| self.triggers.get(name).map_or(f64::NAN, Value::numeric);
        let id = match self.curLandId.as_deref() {
            Some("random_canter") if trigger("encounter_way") <= 0. => "way",
            Some("random_encl") if trigger("encounter_post") <= 0. => "post",
            Some("stable_pi") if trigger("storm") == 4. => "stable_pi_atk",
            Some("stable_pi") if trigger("storm") == 5. => "stable_pi_surf",
            _ => return,
        };
        self.curLandId = Some(id.into());
    }

    // @as3 ported fe.loc.Game.checkTravel | Grave lock and destination restrictions for each ending.
    pub fn can_travel(&self, id: &str) -> bool {
        if self.curLandId.as_deref() == Some("grave") {
            return false;
        }
        let Some(fin) = self.triggers.get("fin") else {
            return true;
        };
        let stage = fin.numeric();
        let dest = self.lands.get(id).map(|land| land.fin);
        match stage {
            1. => matches!(dest, Some(0 | 1)),
            2. => matches!(dest, Some(0 | 2)),
            3. => dest == Some(2),
            _ => true,
        }
    }

    // @as3 ported fe.loc.Game.upLandLevel | Advance the active land at most once until its flag resets.
    pub fn advance_land(&mut self) {
        let Some(id) = self.curLandId.as_ref() else {
            return;
        };
        if let Some(land) = self.lands.get_mut(id).or_else(|| self.probs.get_mut(id)) {
            if !land.upStage {
                land.landStage = land.landStage.wrapping_add(1);
            }
            land.upStage = true;
        }
    }
}
