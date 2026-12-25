//! Rust implementations of AS3 methods with shared object identity. No scripts are loaded at runtime.
//! One Runtime owns one session. Host callbacks implement platform operations.
pub use V::*;
pub use native::{collision_unit_grid, color_filter};
use remains_data::classes;
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
};
mod generated;
mod host;
#[cfg(feature = "level-five-reference")]
mod level_five;
#[cfg(feature = "level-four-reference")]
mod level_four;
#[cfg(feature = "level-three-reference")]
mod level_three;
#[cfg(feature = "level-two-reference")]
mod level_two;
mod native;
mod ops;
mod scene;
mod upper;
mod xml;

#[derive(Clone, Debug, PartialEq, Default)]
pub enum V {
    #[default]
    U,
    Null,
    B(bool),
    N(f64),
    S(String),
    Id(usize),
    MethodRef(usize, String),
    Resource(&'static str),
}
impl From<&str> for V {
    fn from(x: &str) -> V {
        s(x)
    }
}
impl From<String> for V {
    fn from(x: String) -> V {
        S(x)
    }
}
impl From<f64> for V {
    fn from(x: f64) -> V {
        N(x)
    }
}
impl From<i32> for V {
    fn from(x: i32) -> V {
        N(x.into())
    }
}
impl From<u32> for V {
    fn from(x: u32) -> V {
        N(x.into())
    }
}
impl From<bool> for V {
    fn from(x: bool) -> V {
        B(x)
    }
}
impl From<Option<String>> for V {
    fn from(x: Option<String>) -> V {
        x.map_or(Null, S)
    }
}
fn s(x: &str) -> V {
    S(x.into())
}

#[derive(Debug)]
pub enum Flow {
    Error(String),
    Return(V),
    Unbound(String),
    Limit,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostEvent {
    Unbound {
        target: String,
        method: String,
        args: usize,
    },
    Trace(String),
}
pub type Result<T> = std::result::Result<T, Flow>;
type Method = fn(&Runtime, V, &[V]) -> Result<V>;
pub type Host = fn(&Runtime, V, &str, &[V]) -> Result<V>;
#[derive(Default)]
struct Row {
    children: Vec<usize>,
    pixels: Vec<u32>,
    class: String,
    shared: bool,
    props: BTreeMap<String, V>,
    order: Vec<String>,
    types: BTreeMap<&'static str, &'static str>,
    length: usize,
}
impl Row {
    fn put(&mut self, key: &str, v: V) {
        if !self.props.contains_key(key) {
            self.order.push(key.into());
        }
        if let Ok(i) = key.parse::<u32>() {
            self.length = self.length.max(i as usize + 1);
        }
        self.props.insert(key.into(), v);
    }
}

pub struct Runtime {
    rows: RefCell<Vec<Row>>,
    globals: RefCell<BTreeMap<String, V>>,
    resources: RefCell<BTreeMap<String, V>>,
    host_events: RefCell<Vec<HostEvent>>,
    seed: Cell<u64>,
    remaining: Cell<usize>,
    depth: Cell<usize>,
    host: Host,
    record_trace: Cell<bool>,
    pub elapsed_ms: Cell<f64>,
    pub unix_ms: Cell<f64>,
    /// Minutes east of UTC for the timestamp being formatted. Defaults to UTC for replay.
    pub local_offset_minutes: Cell<i32>,
}
impl Default for Runtime {
    fn default() -> Self {
        Self::new(1, |c, obj, name, _| {
            Err(Flow::Unbound(format!("{}.{}", c.class_name(obj), name)))
        })
    }
}
impl Runtime {
    pub fn new(seed: u64, host: Host) -> Self {
        Self {
            rows: Default::default(),
            globals: Default::default(),
            resources: Default::default(),
            host_events: Default::default(),
            seed: Cell::new(seed.max(1)),
            remaining: Cell::new(1_000_000),
            depth: Cell::new(0),
            host,
            record_trace: Cell::new(false),
            elapsed_ms: Cell::new(0.),
            unix_ms: Cell::new(0.),
            local_offset_minutes: Cell::new(0),
        }
    }
    /// Session runtime that records unbound platform calls and trace messages instead of aborting.
    pub fn new_recording(seed: u64) -> Self {
        let rt = Self::new(seed, |c, obj, name, args| {
            let target = c.class_name(obj);
            c.push_host_event(HostEvent::Unbound {
                target,
                method: name.into(),
                args: args.len(),
            });
            Ok(U)
        });
        rt.record_trace.set(true);
        rt
    }
    pub fn push_host_event(&self, event: HostEvent) {
        self.host_events.borrow_mut().push(event);
    }
    pub fn drain_host_events(&self) -> Vec<HostEvent> {
        std::mem::take(&mut *self.host_events.borrow_mut())
    }
    pub fn host_events(&self) -> Vec<HostEvent> {
        self.host_events.borrow().clone()
    }
    pub fn random(&self) -> f64 {
        let mut x = self.seed.get();
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.seed.set(x);
        (x >> 11) as f64 / 9007199254740992.
    }
    fn tick(&self) -> Result<()> {
        self.remaining
            .set(self.remaining.get().checked_sub(1).ok_or(Flow::Limit)?);
        Ok(())
    }
    fn alloc(&self, name: &str, shared: bool) -> usize {
        let mut rows = self.rows.borrow_mut();
        let id = rows.len();
        rows.push(Row {
            class: name.into(),
            shared,
            ..Default::default()
        });
        id
    }
    pub fn class(&self, name: &str) -> V {
        if let Some(v) = self.globals.borrow().get(name) {
            return v.clone();
        }
        let id = self.alloc(name, true);
        self.globals.borrow_mut().insert(name.into(), Id(id));
        generated::seed(self, id, name, true);
        if name == "Res" {
            let tags = self.array(["n", "info", "mess", "help"].into_iter().map(s).collect());
            for (key, tag) in [
                ("u", "unit"),
                ("w", "weapon"),
                ("a", "armor"),
                ("o", "obj"),
                ("i", "item"),
                ("e", "eff"),
                ("f", "info"),
                ("p", "pip"),
                ("k", "key"),
                ("g", "gui"),
                ("m", "map"),
            ] {
                self.set(tags.clone(), key, s(tag)).unwrap();
            }
            self.set(Id(id), "clob", tags).unwrap();
        }
        Id(id)
    }
    pub fn class_name(&self, obj: V) -> String {
        match obj {
            Id(i) => self
                .rows
                .borrow()
                .get(i)
                .map(|r| r.class.clone())
                .unwrap_or_default(),
            S(s) => s,
            _ => String::new(),
        }
    }
    pub fn instance(&self, name: &str) -> V {
        let id = self.alloc(name, false);
        self.seed_instance(id, name);
        if name == "Ctr" {
            let keys = self
                .xml(include_str!("keys.xml"))
                .expect("embedded control bindings");
            self.set(Id(id), "keyXML", keys).unwrap();
        }
        Id(id)
    }
    fn seed_instance(&self, id: usize, name: &str) {
        if let Some(base) = generated::parent(name) {
            self.seed_instance(id, base);
        }
        generated::seed(self, id, name, false);
    }
    fn init(&self, id: usize, key: &'static str, ty: &'static str, value: impl Initial) {
        let val = value.initial(self);
        let mut rows = self.rows.borrow_mut();
        rows[id].types.insert(key, ty);
        rows[id].put(key, val);
    }
    pub fn bind_resource(&self, key: &str, value: V) {
        self.resources.borrow_mut().insert(key.into(), value);
    }
    pub fn object(&self, pairs: &[(&str, V)]) -> V {
        let id = self.alloc("Object", false);
        for (k, v) in pairs {
            self.rows.borrow_mut()[id].put(k, v.clone());
        }
        Id(id)
    }
    pub fn array(&self, items: Vec<V>) -> V {
        let id = self.alloc("Array", false);
        for (i, v) in items.into_iter().enumerate() {
            self.rows.borrow_mut()[id].put(&i.to_string(), v);
        }
        Id(id)
    }
    fn resolve(&self, obj: V) -> V {
        if let Resource(k) = obj {
            self.resources.borrow().get(k).cloned().unwrap_or(obj)
        } else {
            obj
        }
    }
    pub fn get(&self, obj: V, key: &str) -> Result<V> {
        match self.resolve(obj) {
            S(v) if key == "length" => Ok(N(v.encode_utf16().count() as f64)),
            S(v) => Ok(key
                .parse::<usize>()
                .ok()
                .and_then(|i| v.chars().nth(i))
                .map_or(U, |ch| S(ch.to_string()))),
            Id(i) => {
                let rows = self.rows.borrow();
                let row = rows
                    .get(i)
                    .ok_or_else(|| Flow::Error("invalid object handle".into()))?;
                if let Some(v) = row.props.get(key) {
                    return Ok(self.resolve(v.clone()));
                }
                if row.class == "Array" && key == "length" {
                    return Ok(N(row.length as f64));
                }
                if row.class == "XML" || row.class == "XMLList" {
                    drop(rows);
                    return self.xml_property(i, key);
                }
                if let Some((_, shared)) = lookup(&row.class, key)
                    && row.shared == shared
                {
                    return Ok(MethodRef(i, key.into()));
                }
                if row.shared
                    && let Some(v) = host::constant(&row.class, key)
                {
                    return Ok(v);
                }
                Ok(U)
            }
            Resource(k) => Err(Flow::Unbound(k.into())),
            U | Null => Err(Flow::Error(format!("missing receiver for {key}"))),
            _ => Ok(U),
        }
    }
    fn delete(&self, obj: V, key: &str) -> Result<()> {
        let Id(i) = self.resolve(obj) else {
            return Err(Flow::Error(format!("no object for {key}")));
        };
        let mut rows = self.rows.borrow_mut();
        let row = rows
            .get_mut(i)
            .ok_or_else(|| Flow::Error("invalid object handle".into()))?;
        if !row.types.contains_key(key) && row.props.remove(key).is_some() {
            row.order.retain(|name| name != key);
        }
        Ok(())
    }
    pub fn set(&self, obj: V, key: &str, value: V) -> Result<V> {
        let Id(i) = self.resolve(obj) else {
            return Err(Flow::Error(format!("no object for {key}")));
        };
        let ty = self
            .rows
            .borrow()
            .get(i)
            .ok_or_else(|| Flow::Error("invalid object handle".into()))?
            .types
            .get(key)
            .copied();
        let value = if let Some(ty) = ty {
            self.coerce(value, ty)
        } else {
            value
        };
        // Flash stores display alpha as a fixed-point multiplier.
        let value = if key == "alpha"
            && matches!(
                self.rows.borrow()[i].class.as_str(),
                "Sprite" | "MovieClip" | "Bitmap"
            ) {
            N((self.num(value) * 256.).trunc() / 256.)
        } else {
            value
        };
        let len = if key == "length" {
            Some(self.num(value.clone()) as usize)
        } else {
            None
        };
        let mut rows = self.rows.borrow_mut();
        let r = &mut rows[i];
        if r.class == "Array"
            && let Some(n) = len
        {
            r.length = n;
            let keep = |k: &String| k.parse::<usize>().map_or(true, |idx| idx < n);
            r.order.retain(keep);
            r.props.retain(|k, _| keep(k));
        } else {
            r.put(key, value.clone());
        }
        Ok(value)
    }
    /// Snapshot of enumerable property names, including associative Array keys.
    pub fn keys(&self, obj: V) -> Result<Vec<String>> {
        Ok(self
            .items(obj, false)?
            .into_iter()
            .map(|k| self.text(k))
            .collect())
    }

    fn items(&self, obj: V, values: bool) -> Result<Vec<V>> {
        let Id(i) = self.resolve(obj) else {
            return Ok(vec![]);
        };
        let rows = self.rows.borrow();
        let r = &rows[i];
        let mut keys = r.order.clone();
        if r.class == "Array" || r.class == "XMLList" {
            keys.sort_by_key(|s| s.parse::<usize>().unwrap_or(usize::MAX));
        }
        Ok(keys
            .into_iter()
            .map(|k| if values { r.props[&k].clone() } else { S(k) })
            .collect())
    }

    /// Calls dispatch to the most specific implementation before delegating to the host.
    pub fn call(&self, obj: V, name: &str, args: Vec<V>) -> Result<V> {
        self.call_frame(|| self.dispatch(self.resolve(obj), name, &args))
    }

    // Start lookup above the declaring class, keeping the original receiver
    // for virtual calls made by the base implementation.
    fn call_super(&self, obj: V, owner: &str, name: &str, args: Vec<V>) -> Result<V> {
        let Some((method, false)) = generated::parent(owner).and_then(|base| lookup(base, name))
        else {
            return Err(Flow::Unbound(format!("{owner}.super.{name}")));
        };
        self.call_frame(|| method(self, obj, &args))
    }

    // Invoke the nearest ancestor constructor when chaining `super(...)` from upper levels.
    fn call_super_ctor(&self, obj: V, owner: &str, args: Vec<V>) -> Result<V> {
        let mut current = generated::parent(owner);
        while let Some(base) = current {
            if let Some((method, false)) = lookup(base, base) {
                return self.call_frame(|| method(self, obj, &args));
            }
            current = generated::parent(base);
        }
        Ok(U)
    }

    fn call_frame(&self, invoke: impl FnOnce() -> Result<V>) -> Result<V> {
        let depth = self.depth.get();
        if depth == 0 {
            self.remaining.set(1_000_000);
        }
        if depth > 96 {
            return Err(Flow::Limit);
        }
        self.depth.set(depth + 1);
        let result = invoke();
        self.depth.set(depth);
        match result {
            Err(Flow::Return(v)) => Ok(v),
            r => r,
        }
    }
    fn dispatch(&self, obj: V, name: &str, args: &[V]) -> Result<V> {
        if let Id(id) = obj {
            let (class, shared) = {
                let rows = self.rows.borrow();
                let r = rows
                    .get(id)
                    .ok_or_else(|| Flow::Error("invalid handle".into()))?;
                (r.class.clone(), r.shared)
            };
            if let Some((f, static_method)) = lookup(&class, name) {
                let receiver = if static_method {
                    self.class(&class)
                } else if shared {
                    return Err(Flow::Error(format!("{class}.{name} requires an instance")));
                } else {
                    obj
                };
                return f(self, receiver, args);
            }
            let callback = self.rows.borrow()[id].props.get(name).cloned();
            if let Some(MethodRef(i, method)) = callback {
                return self.call(Id(i), &method, args.to_vec());
            }
        }
        self.builtin(obj, name, args)
    }
}
fn lookup(class: &str, name: &str) -> Option<(Method, bool)> {
    let mut current = Some(class);
    while let Some(owner) = current {
        let found = native::lookup(owner, name);
        #[cfg(feature = "level-two-reference")]
        let found = found.or_else(|| level_two::lookup(owner, name));
        #[cfg(feature = "level-three-reference")]
        let found = found.or_else(|| level_three::lookup(owner, name));
        #[cfg(feature = "level-four-reference")]
        let found = found.or_else(|| level_four::lookup(owner, name));
        #[cfg(feature = "level-five-reference")]
        let found = found.or_else(|| level_five::lookup(owner, name));
        if let Some(found) = found
            .or_else(|| generated::lookup(owner, name))
            .or_else(|| upper::lookup(owner, name))
        {
            return Some(found);
        }
        current = generated::parent(owner);
    }
    None
}

trait Initial {
    fn initial(self, c: &Runtime) -> V;
}
impl<T: Into<V>> Initial for T {
    fn initial(self, _: &Runtime) -> V {
        self.into()
    }
}
impl Initial for classes::Value {
    fn initial(self, c: &Runtime) -> V {
        use classes::Value as D;
        match self {
            D::Null => Null,
            D::Undefined => U,
            D::Number(v) => N(v),
            D::Text(v) => S(v),
            D::Bool(v) => B(v),
            D::Array(v) => c.array(v.into_iter().map(|e| e.initial(c)).collect()),
            D::Object(m) => {
                let o = c.object(&[]);
                for (key, v) in m {
                    let _ = c.set(o.clone(), &key, v.initial(c));
                }
                o
            }
            D::Resource(k) => Resource(k),
            D::Native(name, args) => {
                c.native(name, args.into_iter().map(|e| e.initial(c)).collect())
            }
            D::Handle(_) | D::Xml(_) => U,
        }
    }
}

#[cfg(test)]
mod tests;
