//! Display-list operations used by level-one methods. Pixel colors are ARGB.
use super::*;

impl Runtime {
    pub fn collision_unit(
        &self,
        grid: &remains_data::Grid,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    ) -> Result<bool> {
        use remains_data::{HEIGHT, WIDTH};
        let loc = self.instance("Location");
        let mut tiles = BTreeMap::new();
        let columns = (0..WIDTH)
            .map(|col| {
                self.array(
                    (0..HEIGHT)
                        .map(|row| {
                            let code = grid.at(col, row).phis;
                            tiles
                                .entry(code)
                                .or_insert_with(|| self.object(&[("phis", N(code.into()))]))
                                .clone()
                        })
                        .collect(),
                )
            })
            .collect();
        self.set(loc.clone(), "spaceX", N(WIDTH as f64))?;
        self.set(loc.clone(), "spaceY", N(HEIGHT as f64))?;
        self.set(loc.clone(), "space", self.array(columns))?;
        Ok(self.truth(self.call(loc, "collisionUnit", vec![N(x), N(y), N(width), N(height)])?))
    }

    pub fn location(&self, grid: &remains_data::Grid) -> Result<V> {
        let loc = self.instance("Location");
        self.set(loc.clone(), "spaceX", N(remains_data::WIDTH as f64))?;
        self.set(loc.clone(), "spaceY", N(remains_data::HEIGHT as f64))?;
        let mut columns = vec![];
        for x in 0..remains_data::WIDTH {
            let mut col = vec![];
            for y in 0..remains_data::HEIGHT {
                let cell = grid.at(x, y);
                let tile = self.instance("Tile");
                let size = remains_data::CELL;
                for (key, n) in [
                    ("X", x as f64),
                    ("Y", y as f64),
                    ("phX1", x as f64 * size),
                    ("phX2", (x + 1) as f64 * size),
                    ("phY1", cell.top(y)),
                    ("phY2", (y + 1) as f64 * size),
                    ("phis", cell.phis.into()),
                    ("diagon", cell.slope.into()),
                    ("water", f64::from(cell.water)),
                    ("stair", cell.stair.into()),
                    ("mat", cell.material.into()),
                    ("zForm", cell.quarter.into()),
                    ("thre", cell.threshold.into()),
                    ("hp", cell.hp.into()),
                ] {
                    self.set(tile.clone(), key, N(n))?;
                }
                self.set(tile.clone(), "shelf", B(cell.shelf))?;
                self.set(tile.clone(), "indestruct", B(cell.indestructible))?;
                self.set(
                    tile.clone(),
                    "back",
                    S(cell.back.map(|v| v.to_string()).unwrap_or_default()),
                )?;
                self.set(
                    tile.clone(),
                    "front",
                    S(cell.front.map(|v| v.to_string()).unwrap_or_default()),
                )?;
                col.push(tile);
            }
            columns.push(self.array(col));
        }
        self.set(loc.clone(), "space", self.array(columns))?;
        self.set(loc.clone(), "otstoy", self.instance("Tile"))?;
        for key in ["units", "grenades", "objs", "signposts", "enspawn"] {
            self.set(loc.clone(), key, self.array(vec![]))?;
        }
        Ok(loc)
    }

    pub fn bitmap(&self, width: usize, height: usize, color: u32) -> Result<V> {
        let n = width
            .checked_mul(height)
            .filter(|n| *n <= 16_777_216)
            .ok_or(Flow::Limit)?;
        let id = self.alloc("BitmapData", false);
        self.set(Id(id), "width", N(width as f64))?;
        self.set(Id(id), "height", N(height as f64))?;
        self.set(
            Id(id),
            "rect",
            self.native(
                "Rectangle",
                vec![N(0.), N(0.), N(width as f64), N(height as f64)],
            ),
        )?;
        self.rows.borrow_mut()[id].pixels = vec![color; n];
        Ok(Id(id))
    }
    pub fn pixels(&self, image: &V) -> Option<Vec<u32>> {
        let Id(id) = image else { return None };
        self.rows
            .borrow()
            .get(*id)
            .filter(|r| r.class == "BitmapData")
            .map(|r| r.pixels.clone())
    }
    pub(super) fn write_pixel(&self, id: usize, x: i32, y: i32, value: u32, alpha: bool) {
        let mut rows = self.rows.borrow_mut();
        let image = &mut rows[id];
        let Some(N(width)) = image.props.get("width") else {
            return;
        };
        if x < 0 || y < 0 || x as f64 >= *width {
            return;
        }
        if let Some(pixel) = image
            .pixels
            .get_mut(y as usize * *width as usize + x as usize)
        {
            *pixel = if alpha {
                value
            } else {
                *pixel & 0xff000000 | value & 0xffffff
            };
        }
    }

    pub fn emit(&self, obj: V, event: &str, data: V) -> Result<()> {
        let listeners = self.get(obj, &format!("$event:{event}"))?;
        for listener in self.items(listeners, true)? {
            if let MethodRef(id, method) = listener {
                self.call(Id(id), &method, vec![data.clone()])?;
                if matches!(data, Id(_)) && self.get(data.clone(), "$stopped")? == B(true) {
                    break;
                }
            }
        }
        Ok(())
    }

    pub(super) fn child_op(&self, id: usize, name: &str, arg: V) -> Result<V> {
        let children = self.rows.borrow()[id].children.clone();
        match name {
            "getChildAt" => children
                .get(self.num(arg) as usize)
                .copied()
                .map(Id)
                .ok_or_else(|| Flow::Error("invalid child index".into())),
            "getChildByName" => {
                for child in children {
                    if self.get(Id(child), "name")? == arg {
                        return Ok(Id(child));
                    }
                }
                Ok(Null)
            }
            "contains" => {
                let mut current = arg;
                while let Id(i) = current {
                    if i == id {
                        return Ok(B(true));
                    }
                    current = self.get(current, "parent")?;
                    self.tick()?;
                }
                Ok(B(false))
            }
            _ => {
                let Id(child) = arg else {
                    return Err(Flow::Error("expected display object".into()));
                };
                let parent = self.get(arg.clone(), "parent")?;
                if name == "removeChild" && parent != Id(id) {
                    return Err(Flow::Error("not a child".into()));
                }
                if name == "addChild" && self.child_op(child, "contains", Id(id))? == B(true) {
                    return Err(Flow::Error("cyclic display list".into()));
                }
                let mut rows = self.rows.borrow_mut();
                if let Id(old) = parent {
                    rows[old].children.retain(|v| *v != child);
                    let n = rows[old].children.len();
                    rows[old].put("numChildren", N(n as f64));
                }
                if name == "addChild" {
                    rows[id].children.push(child);
                    let n = rows[id].children.len();
                    rows[id].put("numChildren", N(n as f64));
                    rows[child].put("parent", Id(id));
                } else {
                    rows[child].put("parent", Null);
                }
                Ok(arg)
            }
        }
    }
}
