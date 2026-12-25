use super::*;

pub(super) fn constant(class: &str, key: &str) -> Option<V> {
    Some(match (class, key) {
        ("Math", "PI") => N(std::f64::consts::PI),
        ("ProgressEvent", "PROGRESS") => s("progress"),
        ("Array", "NUMERIC") => N(16.),
        ("BitmapDataChannel", "GREEN") => N(2.),
        ("BitmapDataChannel", "ALPHA") => N(8.),
        ("Keyboard", k) => N(match k {
            "CAPS_LOCK" => 20,
            "CONTROL" => 17,
            "DELETE" => 46,
            "END" => 35,
            "ESCAPE" => 27,
            "HOME" => 36,
            "INSERT" => 45,
            "TAB" => 9,
            "NUMBER_0" => 48,
            "NUMBER_9" => 57,
            "NUMPAD_0" => 96,
            "NUMPAD_9" => 105,
            "F1" => 112,
            "F12" => 123,
            "UP" => 38,
            "DOWN" => 40,
            "LEFT" => 37,
            "RIGHT" => 39,
            "SPACE" => 32,
            "ENTER" => 13,
            "PAGE_DOWN" => 34,
            "PAGE_UP" => 33,
            "BACKSPACE" => 8,
            "SHIFT" => 16,
            "ALTERNATE" => 18,
            "COMMA" => 188,
            "MINUS" => 189,
            "EQUAL" => 187,
            "SLASH" => 191,
            "QUOTE" => 222,
            "SEMICOLON" => 186,
            "PERIOD" => 190,
            "BACKQUOTE" => 192,
            "BACKSLASH" => 220,
            "LEFTBRACKET" => 219,
            "RIGHTBRACKET" => 221,
            "NUMPAD_ADD" => 107,
            "NUMPAD_DECIMAL" => 110,
            "NUMPAD_DIVIDE" => 111,
            "NUMPAD_MULTIPLY" => 106,
            "NUMPAD_SUBTRACT" => 109,
            "NUMPAD_ENTER" => 108,
            _ if k.len() == 1 => k.as_bytes()[0] as i32,
            _ => return None,
        } as f64),
        ("MouseEvent", "MIDDLE_MOUSE_DOWN") => s("middleMouseDown"),
        ("MouseEvent", "MIDDLE_MOUSE_UP") => s("middleMouseUp"),
        ("MouseEvent", "RIGHT_MOUSE_DOWN") => s("rightMouseDown"),
        ("MouseEvent", "RIGHT_MOUSE_UP") => s("rightMouseUp"),
        ("MouseEvent", "MOUSE_DOWN") => s("mouseDown"),
        ("MouseEvent", "MOUSE_UP") => s("mouseUp"),
        ("MouseEvent", "MOUSE_MOVE") => s("mouseMove"),
        ("MouseEvent", "MOUSE_WHEEL") => s("mouseWheel"),
        ("KeyboardEvent", "KEY_DOWN") => s("keyDown"),
        ("KeyboardEvent", "KEY_UP") => s("keyUp"),
        ("Event" | "MouseEvent" | "IOErrorEvent" | "ColorPickerEvent" | "SliderEvent", k) => {
            s(match k {
                "CHANGE" => "change",
                "COMPLETE" => "complete",
                "OPEN" => "open",
                "SELECT" => "select",
                "IO_ERROR" => "ioError",
                "CLICK" => "click",
                "MOUSE_OUT" => "mouseOut",
                "MOUSE_OVER" => "mouseOver",
                "RIGHT_CLICK" => "rightClick",
                "THUMB_DRAG" => "thumbDrag",
                _ => return None,
            })
        }
        _ => return None,
    })
}

impl Runtime {
    pub(super) fn global(&self, name: &str, args: Vec<V>) -> Result<V> {
        match name{
            "getTimer"=>Ok(N(self.elapsed_ms.get())),
            "getDefinitionByName" if self.record_trace.get() => {
                let raw = self.text(args.first().cloned().unwrap_or(U));
                let short = raw.rsplit('.').next().unwrap_or(&raw);
                if short.is_empty() {
                    Ok(Null)
                } else {
                    Ok(self.class(short))
                }
            }
            "defaultLanguages"=>self.xml("<all><lang id='ru' file='text_ru.xml'>Русский</lang><lang id='en' file='text_en.xml'>English</lang></all>"),
            "trace" => {
                if self.record_trace.get() {
                    let msg = args
                        .iter()
                        .map(|v| self.text(v.clone()))
                        .collect::<Vec<_>>()
                        .join(" ");
                    self.push_host_event(HostEvent::Trace(msg));
                }
                Ok(U)
            }
            _=>(self.host)(self,U,name,&args)
        }
    }

    pub(super) fn native(&self, name: &str, args: Vec<V>) -> V {
        let obj = self.instance(name);
        let keys: &[&str] = match name {
            "Point" => &["x", "y"],
            "Matrix" => &["a", "b", "c", "d", "tx", "ty"],
            "Rectangle" => &["x", "y", "width", "height"],
            "ColorTransform" => &[
                "redMultiplier",
                "greenMultiplier",
                "blueMultiplier",
                "alphaMultiplier",
                "redOffset",
                "greenOffset",
                "blueOffset",
                "alphaOffset",
            ],
            "SoundTransform" => &["volume", "pan"],
            "BitmapData" => &["width", "height", "transparent", "fillColor"],
            "URLRequest" => &["url"],
            "ColorMatrixFilter" => &["matrix"],
            "BlurFilter" => &["blurX", "blurY", "quality"],
            "GlowFilter" => &[
                "color", "alpha", "blurX", "blurY", "strength", "quality", "inner", "knockout",
            ],
            "DropShadowFilter" => &[
                "distance",
                "angle",
                "color",
                "alpha",
                "blurX",
                "blurY",
                "strength",
                "quality",
                "inner",
                "knockout",
                "hideObject",
            ],
            "TextFormat" => &["font", "size", "color", "bold", "italic", "underline"],
            "Bitmap" => &["bitmapData", "pixelSnapping", "smoothing"],
            _ => &[],
        };
        for (i, key) in keys.iter().enumerate() {
            let default = if key.ends_with("Multiplier") || matches!(*key, "a" | "d" | "volume") {
                1.
            } else {
                0.
            };
            let _ = self.set(obj.clone(), key, args.get(i).cloned().unwrap_or(N(default)));
        }
        let _ = self.set(obj.clone(), "$args", self.array(args));
        obj
    }

    pub(super) fn create(&self, name: &str, args: Vec<V>) -> Result<V> {
        match name {
            "Array" => {
                if let [N(n)] = args.as_slice() {
                    let a = self.array(vec![]);
                    self.set(a.clone(), "length", N(*n))?;
                    Ok(a)
                } else {
                    Ok(self.array(args))
                }
            }
            "FileFilter" => {
                let filter = self.instance(name);
                for (field, value) in ["description", "extension", "macType"]
                    .into_iter()
                    .zip(args)
                {
                    self.set(filter.clone(), field, value)?;
                }
                Ok(filter)
            }
            "Tile" => {
                let tile = self.instance("Tile");
                let coord = |i| self.num(args.get(i).cloned().unwrap_or(N(0.))) as i32;
                let data = remains_data::classes::Tile::new(coord(0), coord(1));
                for (field, value) in [
                    ("X", f64::from(data.X)),
                    ("Y", f64::from(data.Y)),
                    ("phX1", data.phX1),
                    ("phX2", data.phX2),
                    ("phY1", data.phY1),
                    ("phY2", data.phY2),
                ] {
                    self.set(tile.clone(), field, N(value))?;
                }
                Ok(tile)
            }
            "Object" => Ok(self.object(&[])),
            "XML" => self.xml(&self.text(args.first().cloned().unwrap_or(U))),
            _ if lookup(name, name).is_some() => {
                let obj = self.instance(name);
                self.call(obj.clone(), name, args)?;
                Ok(obj)
            }
            "BitmapData" => self.bitmap(
                self.num(args[0].clone()) as usize,
                self.num(args[1].clone()) as usize,
                args.get(3)
                    .map_or(0xffffffff, |v| self.num(v.clone()) as i64 as u32),
            ),
            "Date" => {
                let ms = args
                    .first()
                    .map_or(self.unix_ms.get(), |v| self.num(v.clone()));
                let dt = (ms / 60000.).floor() as i64 + i64::from(self.local_offset_minutes.get());
                let days = dt.div_euclid(1440) + 719468;
                let era = days.div_euclid(146097);
                let d = days.rem_euclid(146097);
                let y = (d - d / 1460 + d / 36524 - d / 146096) / 365;
                let day = d - 365 * y - y / 4 + y / 100;
                let m = (5 * day + 2) / 153;
                let date = day - (153 * m + 2) / 5 + 1;
                let obj = self.instance("Date");
                for (key, n) in [
                    ("fullYear", y + era * 400 + i64::from(m >= 10)),
                    ("month", (m + 2) % 12),
                    ("date", date),
                    ("hours", dt.div_euclid(60).rem_euclid(24)),
                    ("minutes", dt.rem_euclid(60)),
                ] {
                    self.set(obj.clone(), key, N(n as f64))?;
                }
                self.set(obj.clone(), "time", N(ms))?;
                Ok(obj)
            }
            "Point" | "Rectangle" | "Matrix" | "ColorTransform" | "ColorMatrixFilter"
            | "BlurFilter" | "GlowFilter" | "DropShadowFilter" | "SoundTransform"
            | "URLRequest" | "URLLoader" | "FileReference" | "ByteArray" | "TextFormat"
            | "Bitmap" | "StyleSheet" | "MovieClip" | "Sprite" | "MouseCursorData" => {
                Ok(self.native(name, args))
            }
            _ if name.starts_with("visual")
                || name.starts_with("vis")
                || name.starts_with("tile")
                || name.starts_with("ThunderHead") =>
            {
                Ok(self.native(name, args))
            }
            _ => (self.host)(self, self.class(name), "new", &args),
        }
    }

    pub(super) fn builtin(&self, obj: V, name: &str, args: &[V]) -> Result<V> {
        let at = |i: usize| args.get(i).cloned().unwrap_or(U);
        let n = |i| self.num(at(i));
        let class = self.class_name(obj.clone());
        if class == "String" && name == "fromCharCode" {
            let units: Vec<_> = args
                .iter()
                .map(|v| self.num(v.clone()) as i32 as u16)
                .collect();
            return Ok(String::from_utf16_lossy(&units).into());
        }
        if class == "Math" {
            return Ok(N(match name {
                "random" => self.random(),
                "abs" => n(0).abs(),
                "atan2" => n(0).atan2(n(1)),
                "sin" => n(0).sin(),
                "cos" => n(0).cos(),
                "ceil" => n(0).ceil(),
                "floor" => n(0).floor(),
                "round" => (n(0) + 0.5).floor(),
                "sqrt" => n(0).sqrt(),
                "max" => args.iter().fold(f64::NEG_INFINITY, |a, v| {
                    let b = self.num(v.clone());
                    if a.is_nan() || b.is_nan() {
                        f64::NAN
                    } else {
                        a.max(b)
                    }
                }),
                "min" => args.iter().fold(f64::INFINITY, |a, v| {
                    let b = self.num(v.clone());
                    if a.is_nan() || b.is_nan() {
                        f64::NAN
                    } else {
                        a.min(b)
                    }
                }),
                _ => return Err(Flow::Unbound(format!("Math.{name}"))),
            }));
        }
        if matches!(obj, Null | U) {
            return Err(Flow::Error(format!("missing receiver for {name}")));
        }
        if name == "toString" {
            return Ok(S(self.text(obj)));
        }
        if let N(value) = obj
            && name == "toFixed"
        {
            let digits = n(0).trunc();
            if !(0.0..=20.0).contains(&digits) {
                return Err(Flow::Error("invalid toFixed precision".into()));
            }
            return Ok(S(format!("{:.*}", digits as usize, value)));
        }
        if name == "attribute" {
            return self.get(obj, &format!("@{}", self.text(at(0))));
        }
        if name == "length" {
            return Ok(N(if class == "XML" {
                1.
            } else if let Id(i) = obj {
                self.rows.borrow()[i].length as f64
            } else {
                self.text(obj).encode_utf16().count() as f64
            }));
        }
        if let S(ref text) = obj {
            let key = self.text(at(0));
            let size = text.chars().count();
            let pos = |x: usize| n(x).max(0.) as usize;
            return Ok(match name {
                "replaceAll" => S(text.replace(&key, &self.text(at(1)))),
                "getStackTrace" => obj.clone(),
                "stripDialogControls" => S(text.replace(['\u{8}', '\r', '\t'], "")),
                "charCodeAt" => N(if n(0) < 0. {
                    f64::NAN
                } else {
                    text.encode_utf16().nth(pos(0)).map_or(f64::NAN, f64::from)
                }),
                "replace" => S(if key == "\r\n" || key == "@lp" {
                    text.replace(&key, &self.text(at(1)))
                } else {
                    text.replacen(&key, &self.text(at(1)), 1)
                }),
                "charAt" => S(text
                    .chars()
                    .nth(pos(0))
                    .map_or_else(String::new, |v| v.to_string())),
                "split" => self.array(if key.is_empty() {
                    text.chars().map(|ch| S(ch.to_string())).collect()
                } else {
                    text.split(&key).map(s).collect()
                }),
                "indexOf" | "search" | "lastIndexOf" => {
                    let index = if name == "lastIndexOf" {
                        text.rfind(&key)
                    } else {
                        text.find(&key)
                    };
                    N(index.map_or(-1., |i| text[..i].encode_utf16().count() as f64))
                }
                "substr" | "substring" => {
                    let mut start = pos(0).min(size);
                    let mut end = if args.len() < 2 {
                        size
                    } else {
                        pos(1).min(size)
                    };
                    if name == "substr" {
                        if n(0) < 0. {
                            start = size.saturating_sub((-n(0)) as usize);
                        }
                        end += start;
                    } else if end < start {
                        std::mem::swap(&mut start, &mut end);
                    }
                    S(text.chars().skip(start).take(end - start).collect())
                }
                _ => return (self.host)(self, obj, name, args),
            });
        }
        if let Id(i) = obj {
            match name {
                "sortOn"
                    if class == "Array" && args.len() == 2 && self.num(args[1].clone()) == 16.0 =>
                {
                    let field = self.text(args[0].clone());
                    let len = self.rows.borrow()[i].length;
                    let mut entries = Vec::with_capacity(len);
                    for index in 0..len {
                        let item = self.get(obj.clone(), &index.to_string())?;
                        entries.push((self.num(self.get(item.clone(), &field)?), item));
                    }
                    entries.sort_by(|a, b| a.0.total_cmp(&b.0));
                    for (index, (_, item)) in entries.into_iter().enumerate() {
                        self.set(obj.clone(), &index.to_string(), item)?;
                    }
                    return Ok(obj);
                }
                "attributes" if class == "XML" => {
                    let attrs = {
                        let rows = self.rows.borrow();
                        let row = &rows[i];
                        row.order
                            .iter()
                            .filter_map(|key| {
                                Some((key.strip_prefix('@')?.to_owned(), row.props[key].clone()))
                            })
                            .collect::<Vec<_>>()
                    };
                    let mut nodes = Vec::new();
                    for (key, value) in attrs {
                        let node = self.instance("XML");
                        self.set(node.clone(), "#name", S(key))?;
                        self.set(node.clone(), "#text", S(self.text(value)))?;
                        nodes.push(node);
                    }
                    return Ok(self.array(nodes));
                }
                "name" if class == "XML" => return self.get(obj, "#name"),
                "shift" if class == "Array" => {
                    let removed = self.call(obj, "splice", vec![N(0.), N(1.)])?;
                    return self.get(removed, "0");
                }
                "splice" if class == "Array" => {
                    let len = self.rows.borrow()[i].length;
                    let index = n(0) as isize;
                    let start = if index < 0 {
                        len.saturating_sub(index.unsigned_abs())
                    } else {
                        len.min(index as usize)
                    };
                    let count = if args.len() < 2 {
                        len - start
                    } else {
                        (n(1) as usize).min(len - start)
                    };
                    let mut tail = (start..len)
                        .map(|k| self.get(obj.clone(), &k.to_string()))
                        .collect::<Result<Vec<_>>>()?;
                    let removed = tail.splice(..count, args.iter().skip(2).cloned()).collect();
                    self.set(obj.clone(), "length", N(start as f64))?;
                    for (offset, value) in tail.into_iter().enumerate() {
                        self.set(obj.clone(), &(start + offset).to_string(), value)?;
                    }
                    return Ok(self.array(removed));
                }
                "getChildIndex" => {
                    let child = at(0);
                    let index = self.rows.borrow()[i]
                        .children
                        .iter()
                        .position(|&id| Id(id) == child)
                        .ok_or_else(|| Flow::Error("not a child".into()))?;
                    return Ok(N(index as f64));
                }
                "addChildAt" => {
                    let index = native::to_i32(n(1)) as usize;
                    if index > self.rows.borrow()[i].children.len() {
                        return Err(Flow::Error("invalid child index".into()));
                    }
                    let child = self.child_op(i, "addChild", at(0))?;
                    let children = &mut self.rows.borrow_mut()[i].children;
                    let id = children.pop().unwrap();
                    children.insert(index.min(children.len()), id);
                    return Ok(child);
                }
                "getChildAt" | "getChildByName" | "addChild" | "removeChild" | "contains" => {
                    return self.child_op(i, name, at(0));
                }
                "stopPropagation" => {
                    self.set(obj, "$stopped", B(true))?;
                    return Ok(U);
                }
                "lock" | "unlock" => {
                    self.set(obj, "locked", B(name == "lock"))?;
                    return Ok(U);
                }
                "copyPixels" if class == "BitmapData" => return Ok(U),
                "setPixel" | "setPixel32" => {
                    self.write_pixel(
                        i,
                        n(0) as i32,
                        n(1) as i32,
                        n(2) as i64 as u32,
                        name == "setPixel32",
                    );
                    return Ok(U);
                }
                "updVisi" if class == "Tile" => {
                    let current = self.num(self.get(obj.clone(), "visi")?);
                    let target = self.num(self.get(obj.clone(), "t_visi")?);
                    return self.set(obj, "visi", N((current + 0.1).min(target)));
                }
                "setStyle" => {
                    let copy = self.object(&[]);
                    if let Id(source) = at(1) {
                        let props = self.rows.borrow()[source].props.clone();
                        for (key, val) in props {
                            self.set(copy.clone(), &key, val)?;
                        }
                    }
                    self.set(obj, &self.text(at(0)), copy)?;
                    return Ok(U);
                }
                "getTime" => return self.get(obj, "time"),
                "hasOwnProperty" => {
                    return Ok(B(self.rows.borrow()[i]
                        .props
                        .contains_key(&self.text(at(0)))));
                }
                "push" => {
                    let mut rows = self.rows.borrow_mut();
                    let row = &mut rows[i];
                    for a in args {
                        row.put(&row.length.to_string(), a.clone());
                    }
                    return Ok(N(row.length as f64));
                }
                "pop" if class == "Array" => {
                    let len = self.rows.borrow()[i].length;
                    if len == 0 {
                        return Ok(U);
                    }
                    let removed = self.call(obj, "splice", vec![N((len - 1) as f64), N(1.)])?;
                    return self.get(removed, "0");
                }
                "unshift" if class == "Array" => {
                    let mut splice_args = Vec::with_capacity(args.len() + 2);
                    splice_args.push(N(0.));
                    splice_args.push(N(0.));
                    splice_args.extend(args.iter().cloned());
                    self.call(obj.clone(), "splice", splice_args)?;
                    return Ok(N(self.rows.borrow()[i].length as f64));
                }
                "concat" => {
                    let mut values = self.items(obj, true)?;
                    for v in args {
                        if self.class_name(v.clone()) == "Array" {
                            values.extend(self.items(v.clone(), true)?);
                        } else {
                            values.push(v.clone());
                        }
                    }
                    return Ok(self.array(values));
                }
                "filter" => {
                    let MethodRef(receiver, method) = at(0) else {
                        return Err(Flow::Error("invalid filter".into()));
                    };
                    let mut kept = Vec::new();
                    for (idx, item) in self.items(obj.clone(), true)?.into_iter().enumerate() {
                        if self.truth(self.call(
                            Id(receiver),
                            &method,
                            vec![item.clone(), N(idx as f64), obj.clone()],
                        )?) {
                            kept.push(item);
                        }
                    }
                    return Ok(self.array(kept));
                }
                "gotoAndPlay" | "gotoAndStop" => {
                    self.set(obj.clone(), "currentFrame", at(0))?;
                    self.set(obj, "playing", B(name == "gotoAndPlay"))?;
                    return Ok(U);
                }
                "stop" | "play"
                    if matches!(class.as_str(), "MovieClip" | "Sprite")
                        || class.starts_with("vis")
                        || class.starts_with("tile")
                        || class.starts_with("ThunderHead") =>
                {
                    self.set(obj, "playing", B(name == "play"))?;
                    return Ok(U);
                }
                "addEventListener" | "removeEventListener" | "hasEventListener" => {
                    let key = format!("$event:{}", self.text(at(0)));
                    let entries = self.get(obj.clone(), &key)?;
                    let mut v = self.items(entries, true)?;
                    if name == "hasEventListener" {
                        return Ok(B(!v.is_empty()));
                    }
                    if name == "addEventListener" {
                        if !v.contains(&at(1)) {
                            v.push(at(1));
                        }
                    } else {
                        v.retain(|e| *e != at(1));
                    }
                    self.set(obj, &key, self.array(v))?;
                    return Ok(U);
                }
                _ => {}
            }
        }
        (self.host)(self, obj, name, args)
    }
}
