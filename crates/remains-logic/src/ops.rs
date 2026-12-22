use super::*;
impl Runtime {
    pub fn text(&self, v: V) -> String {
        match v {
            Null => "null".into(),
            U => "undefined".into(),
            B(b) => b.to_string(),
            N(0.) => "0".into(),
            N(n) if n.is_infinite() => if n > 0. { "Infinity" } else { "-Infinity" }.into(),
            N(n) => n.to_string(),
            S(s) => s,
            Id(i) => {
                let class = self.class_name(Id(i));
                match class.as_str() {
                    "XML" => self.rows.borrow()[i]
                        .props
                        .get("#text")
                        .and_then(|v| match v {
                            S(s) => Some(s.clone()),
                            _ => None,
                        })
                        .unwrap_or_default(),
                    "XMLList" | "Array" => self
                        .items(Id(i), true)
                        .unwrap_or_default()
                        .into_iter()
                        .map(|x| self.text(x))
                        .collect::<Vec<_>>()
                        .join(if class == "Array" { "," } else { "" }),
                    _ => format!("[object {class}]"),
                }
            }
            MethodRef(_, key) => key,
            Resource(key) => key.into(),
        }
    }
    pub fn num(&self, v: V) -> f64 {
        match v {
            Null => 0.,
            B(b) => f64::from(b),
            N(n) => n,
            U => f64::NAN,
            _ => {
                let text = self.text(v);
                let value = text.trim();
                if value.is_empty() {
                    0.
                } else if let Some(hex) = value
                    .strip_prefix("0x")
                    .or_else(|| value.strip_prefix("0X"))
                {
                    u64::from_str_radix(hex, 16).map_or(f64::NAN, |x| x as f64)
                } else {
                    value.parse().unwrap_or(f64::NAN)
                }
            }
        }
    }
    pub fn truth(&self, v: V) -> bool {
        match v {
            Null | U => false,
            B(b) => b,
            N(n) => n != 0. && !n.is_nan(),
            S(s) => !s.is_empty(),
            _ => true,
        }
    }
    pub(super) fn coerce(&self, v: V, ty: &str) -> V {
        match ty {
            "Boolean" => B(self.truth(v)),
            "Number" => N(self.num(v)),
            "int" => N((self.num(v).trunc() % 4294967296.) as i64 as i32 as f64),
            "uint" => N((self.num(v).trunc() % 4294967296.) as i64 as u32 as f64),
            "String" => {
                if matches!(v, Null | U) {
                    Null
                } else {
                    S(self.text(v))
                }
            }
            "void" => U,
            _ => v,
        }
    }
    pub(super) fn cast(&self, v: V, ty: &str, test: bool) -> V {
        if matches!(v, S(_) | N(_) | B(_)) {
            let yes = ty == "Object"
                || matches!(
                    (&v, ty),
                    (S(_), "String") | (N(_), "Number") | (B(_), "Boolean")
                );
            return if test {
                B(yes)
            } else if yes {
                v
            } else {
                Null
            };
        }
        let mut name = self.class_name(v.clone());
        let mut yes = matches!(v, Id(_))
            && (ty == "Object"
                || (ty == "Class" && matches!(v,Id(i) if self.rows.borrow()[i].shared)));
        while !yes && !name.is_empty() {
            if ty == name {
                yes = true;
                break;
            }
            // The extracted fe.* inventory ends at the Flash display classes.
            let Some(parent) = generated::parent(&name).or(match name.as_str() {
                "MovieClip" => Some("Sprite"),
                "Sprite" => Some("DisplayObjectContainer"),
                "DisplayObjectContainer" | "TextField" => Some("InteractiveObject"),
                "InteractiveObject" | "Bitmap" | "Shape" => Some("DisplayObject"),
                "DisplayObject" => Some("EventDispatcher"),
                _ => None,
            }) else {
                break;
            };
            name = parent.into();
        }
        if test {
            B(yes)
        } else if yes {
            v
        } else {
            Null
        }
    }
    fn primitive(&self, v: V) -> V {
        if let Id(i) = v
            && matches!(
                self.rows.borrow()[i].class.as_str(),
                "XML" | "XMLList" | "Array"
            )
        {
            return S(self.text(v));
        }
        v
    }
    pub(super) fn equal(&self, left: V, right: V) -> bool {
        if matches!(left, Null | U) || matches!(right, Null | U) {
            return matches!(left, Null | U) && matches!(right, Null | U);
        }
        if let (Id(a), Id(b)) = (&left, &right)
            && a == b
        {
            return true;
        }
        let (a, b) = (self.primitive(left), self.primitive(right));
        if matches!(
            (&a, &b),
            (S(_), S(_)) | (Id(_), Id(_)) | (MethodRef(..), MethodRef(..))
        ) {
            return a == b;
        }
        self.num(a) == self.num(b)
    }
    pub(super) fn bin(&self, op: &str, left: V, right: V) -> V {
        if op == "==" || op == "!=" {
            return B(self.equal(left, right) == (op == "=="));
        }
        let (a, b) = (self.primitive(left), self.primitive(right));
        if op == "+" && (matches!(a, S(_)) || matches!(b, S(_))) {
            return S(self.text(a) + &self.text(b));
        }
        if let (S(x), S(y)) = (&a, &b) {
            match op {
                "<" => return B(x < y),
                ">" => return B(x > y),
                "<=" => return B(x <= y),
                ">=" => return B(x >= y),
                _ => {}
            }
        }
        let (x, y) = (self.num(a), self.num(b));
        match op {
            "+" => N(x + y),
            "-" => N(x - y),
            "*" => N(x * y),
            "/" => N(x / y),
            "%" => N(x % y),
            "<" => B(x < y),
            ">" => B(x > y),
            "<=" => B(x <= y),
            ">=" => B(x >= y),
            _ => unreachable!("unknown generated operator {op}"),
        }
    }
}
