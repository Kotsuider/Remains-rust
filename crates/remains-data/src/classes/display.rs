use super::*;

impl Camera {
    // @as3 ported fe.inter.Camera.Camera | Associate the camera with the owning world.
    pub fn new(world: u64) -> Self {
        Self {
            w: Value::Handle(world),
            ..Self::default()
        }
    }
}

impl visualPlayer {
    // @as3 ported visualPlayer.visualPlayer | Bind named children from the first frame of the local symbol.
    pub fn new(mut find: impl FnMut(&[u8]) -> Option<u16>) -> Self {
        let mut child = |name: &[u8]| find(name).map_or(Value::Null, |id| Value::Handle(id.into()));
        Self {
            cryst: child(b"cryst"),
            fetter: child(b"fetter"),
            inh: child(b"inh"),
            osn: child(b"osn"),
            rat: child(b"rat"),
            shit: child(b"shit"),
            svet: child(b"svet"),
        }
    }
}

#[derive(Clone, Debug)]
pub enum LoadKind {
    Text,
    Graphics(i32),
}
#[derive(Clone, Debug)]
pub struct Request {
    pub url: String,
    pub kind: LoadKind,
    pub on_error: bool,
}
/// The host must dispatch progress and completion for each pending request.
#[derive(Default)]
pub struct Loads {
    pub pending: Vec<Request>,
    pub graphics: GrLoaderStatics,
}
impl Loads {
    // @as3 ported fe.TextLoader.TextLoader | Queue text load with optional plugin cache key and error callback.
    pub fn text(
        &mut self,
        mut file: String,
        default_language: bool,
        plugin_random: Option<f64>,
    ) -> TextLoader {
        if let Some(draw) = plugin_random {
            file.push_str(&format!("?u={draw:.5}"));
        }
        let handle = Value::Handle(self.pending.len() as u64);
        self.pending.push(Request {
            url: file.clone(),
            kind: LoadKind::Text,
            on_error: true,
        });
        TextLoader {
            def: default_language,
            textFile: Some(file),
            request: handle.clone(),
            loader_text: handle,
            ..Default::default()
        }
    }

    // @as3 ported fe.graph.GrLoader.GrLoader | Count and queue a graphics request for the owning renderer.
    pub fn graphics(&mut self, id: i32, url: String, renderer: u64) -> GrLoader {
        self.graphics.kol += 1;
        let loader = Value::Handle(self.pending.len() as u64);
        self.pending.push(Request {
            url,
            kind: LoadKind::Graphics(id),
            on_error: false,
        });
        GrLoader {
            id,
            gr: Value::Handle(renderer),
            loader,
            ..Default::default()
        }
    }
}

#[derive(Clone, Debug)]
pub enum Action {
    KeyDown,
    Enter,
    Close,
}
#[derive(Clone, Debug, Default)]
pub struct Clip {
    pub frame: i32,
    pub tint: Option<Value>,
    pub visible: bool,
    pub children: Vec<u64>,
    pub text: String,
    pub actions: Vec<Action>,
    pub cached: bool,
    pub screen_blend: bool,
    pub mask: Option<u64>,
}
#[derive(Default)]
pub struct Scene {
    pub clips: Vec<Clip>,
}
impl Scene {
    pub fn clip(&mut self) -> u64 {
        let id = self.clips.len() as u64;
        self.clips.push(Clip {
            visible: true,
            frame: 1,
            ..Default::default()
        });
        id
    }
    // @as3 ported fe.inter.Sats.Sats | Hide the view, attach tracer and radius in order and initialize queues.
    pub fn sats(&mut self, view: u64) -> Sats {
        let tracer = self.clip();
        let radius = self.clip();
        let root = &mut self.clips[view as usize];
        root.visible = false;
        root.children.extend([tracer, radius]);
        Sats {
            vis: Value::Handle(view),
            trasser: Value::Handle(tracer),
            radius: Value::Handle(radius),
            que: Value::Array(vec![]),
            units: Value::Array(vec![]),
            ..Default::default()
        }
    }

    // @as3 ported fe.inter.Consol.Consol | History, input actions and hidden help and item lists.
    pub fn console(
        &mut self,
        ui: ConsoleViews,
        initial: Option<String>,
        data: &ConsoleData,
    ) -> Consol {
        self.clips[ui.root as usize].visible = false;
        for (id, event) in [
            (ui.input, Action::KeyDown),
            (ui.enter, Action::Enter),
            (ui.close, Action::Close),
        ] {
            self.clips[id as usize].actions.push(event);
        }
        let help = &mut self.clips[ui.help as usize];
        help.visible = false;
        for line in &data.help {
            help.text.push_str(line);
            help.text.push('\n');
        }
        for (id, rows) in [
            (ui.weapons, &data.weapons),
            (ui.items, &data.items),
            (ui.items, &data.ammo),
        ] {
            let list = &mut self.clips[id as usize];
            list.visible = false;
            for (key, name) in rows {
                list.text.push_str(&format!("{key} \t{name}\n"));
            }
        }
        Consol {
            vis: Value::Handle(ui.root),
            ist: Value::Array(initial.into_iter().map(Value::Text).collect()),
            ..Default::default()
        }
    }
}

pub struct ConsoleViews {
    pub root: u64,
    pub input: u64,
    pub enter: u64,
    pub close: u64,
    pub help: u64,
    pub weapons: u64,
    pub items: u64,
}
#[derive(Default)]
pub struct ConsoleData {
    pub help: Vec<String>,
    pub weapons: Vec<(String, String)>,
    pub items: Vec<(String, String)>,
    pub ammo: Vec<(String, String)>,
}

pub struct Menu {
    pub root: u64,
    pub target: [f64; 2],
    pub origin: [f64; 2],
    pub pistol: [f64; 2],
}
pub struct Clouds {
    pub root: u64,
    pub image: u64,
    pub mask: u64,
}
pub struct Wave {
    pub clip: u64,
    pub position: [f64; 2],
    pub scale: [f64; 2],
}
pub struct Displacement {
    pub state: Displ,
    pub pixels: Vec<u32>,
    pub offset: [f64; 2],
    pub waves: Vec<Wave>,
    /// Both filters sample the red channel and fill out-of-bounds pixels with black.
    pub scales: [[f64; 2]; 2],
}
impl Scene {
    // @as3 ported fe.graph.Displ.Displ | Menu displacement bitmap, filters, wave sprites and optional masked clouds.
    pub fn displacement(
        &mut self,
        menu: Menu,
        clouds: Option<Clouds>,
        mut draw: impl FnMut() -> f64,
    ) -> Displacement {
        let stamp = self.clip();
        let mut state = Displ {
            mm: Value::Handle(menu.root),
            displStamp: Value::Handle(stamp),
            p_x: menu.pistol[0],
            p_y: menu.pistol[1],
            ..Default::default()
        };
        let mut waves = Vec::new();
        for _ in 0..state.wavKol {
            let clip = self.clip();
            self.clips[stamp as usize].children.push(clip);
            waves.push(Wave {
                clip,
                position: [draw() * 400. - 200., draw() * 500. - 250.],
                scale: [draw() + 2., 3.],
            });
        }
        let gray = self.clip();
        self.clips[stamp as usize].children.push(gray);
        state.wavArr = Value::Array(waves.iter().map(|w| Value::Handle(w.clip)).collect());
        if let Some(c) = clouds {
            state.gr = Value::Handle(c.root);
            self.clips[c.mask as usize].cached = true;
            let image = &mut self.clips[c.image as usize];
            image.cached = true;
            image.screen_blend = true;
            image.mask = Some(c.mask);
        }
        let scales = [[state.displX, state.displY], [0., 5.]];
        let offset = [
            menu.target[0] - menu.origin[0],
            menu.target[1] - menu.origin[1],
        ];
        state.displMatrix = Value::Native(
            "Matrix",
            vec![
                Value::Number(1.),
                Value::Number(0.),
                Value::Number(0.),
                Value::Number(1.),
                Value::Number(offset[0]),
                Value::Number(offset[1]),
            ],
        );
        state.displBmpd = Value::Handle(0);
        state.displFilter1 = Value::Handle(0);
        state.displFilter2 = Value::Handle(1);
        Displacement {
            state,
            pixels: vec![0xff7f7f7f; 240 * 300],
            offset,
            waves,
            scales,
        }
    }
}
