//! AS3 field layouts for incremental migration. Keep source names searchable.
//! Default uses zero draws. Use with_rng for runtime instances with random fields.
#![allow(non_snake_case, non_camel_case_types)]
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub enum Value {
    Xml(std::boxed::Box<Node>),
    Native(&'static str, Vec<Value>),
    Undefined,
    Null,
    Number(f64),
    Bool(bool),
    Text(String),
    Array(Vec<Value>),
    Object(BTreeMap<String, Value>),
    /// Identity of a scene object, including shared and cyclic links.
    Handle(u64),
    /// Local resource key, never the contents of the game's XML or art.
    Resource(&'static str),
}

macro_rules! layout {
    ($name:ident, $rng:ident, { $($key:ident: $ty:ty = $value:expr,)* }) => {
        #[derive(Clone, Debug)]
        pub struct $name { $(pub $key: $ty,)* }
        impl $name {
            pub fn with_rng($rng: &mut impl FnMut() -> f64) -> Self {
                let _ = &$rng;
                Self { $($key: $value,)* }
            }
        }
        impl Default for $name {
            fn default() -> Self { Self::with_rng(&mut || 0.0) }
        }
    };
}

include!("layouts.rs");
mod display;
mod world;
pub use display::*;
pub use world::*;
mod campaign;
pub use campaign::*;
mod objects;
mod playback;
pub use objects::*;
mod terrain;
pub use terrain::*;
