use super::*;
use quick_xml::{Reader, events::Event};

impl Runtime {
    fn list(&self, items: Vec<V>) -> V {
        let id = self.alloc("XMLList", false);
        let mut rows = self.rows.borrow_mut();
        for (i, v) in items.into_iter().enumerate() {
            rows[id].put(&i.to_string(), v);
        }
        Id(id)
    }
    pub(super) fn xml_property(&self, id: usize, key: &str) -> Result<V> {
        let class = self.class_name(Id(id));
        if key.parse::<usize>().is_ok() {
            return Ok(if key == "0" && class == "XML" {
                Id(id)
            } else {
                U
            });
        }
        let mut out = Vec::new();
        if class == "XMLList" {
            for item in self.items(Id(id), true)? {
                let value = self.get(item, key)?;
                if self.class_name(value.clone()) == "XMLList" {
                    out.extend(self.items(value, true)?);
                } else if !matches!(value, U | Null) {
                    out.push(value);
                }
            }
        }
        Ok(self.list(out))
    }
    pub(super) fn select(
        &self,
        source: V,
        mut matches: impl FnMut(V) -> Result<bool>,
    ) -> Result<V> {
        let mut selected = vec![];
        for item in self.items(source, true)? {
            if matches(item.clone())? {
                selected.push(item);
            }
        }
        Ok(self.list(selected))
    }
    /// Build an XML element directly from evaluated E4X literal parts.
    pub(super) fn xml_element(&self, tag: &str, attrs: &[(&str, V)], text: Option<V>) -> Result<V> {
        let id = self.alloc("XML", false);
        for (name, value) in attrs {
            let list = self.list(vec![S(self.text(value.clone()))]);
            self.rows.borrow_mut()[id].put(&format!("@{name}"), list);
        }
        self.rows.borrow_mut()[id].put("#name", s(tag));
        if let Some(body) = text {
            self.rows.borrow_mut()[id].put("#text", S(self.text(body)));
        }
        Ok(Id(id))
    }
    /// Convert local XML to indexed child lists with distinct attribute presence.
    pub fn xml(&self, text: &str) -> Result<V> {
        let mut reader = Reader::from_str(text);
        let mut root = None;
        let mut stack: Vec<usize> = vec![];
        let error = |msg: &str| Flow::Error(msg.to_owned());
        loop {
            let event = reader.read_event().map_err(|e| error(&e.to_string()))?;
            match &event {
                Event::Start(tag) | Event::Empty(tag) => {
                    let id = self.alloc("XML", false);
                    let name = String::from_utf8_lossy(tag.name().as_ref()).into_owned();
                    for a in tag.attributes() {
                        let a = a.map_err(|e| error(&e.to_string()))?;
                        let key = format!("@{}", String::from_utf8_lossy(a.key.as_ref()));
                        let value = S(a
                            .unescape_value()
                            .map_err(|e| error(&e.to_string()))?
                            .into_owned());
                        let list = self.list(vec![value]);
                        self.rows.borrow_mut()[id].put(&key, list);
                    }
                    if let Some(&parent) = stack.last() {
                        let entry = self.rows.borrow()[parent].props.get(&name).cloned();
                        if let Some(Id(list)) = entry {
                            let mut rows = self.rows.borrow_mut();
                            let next = rows[list].length;
                            rows[list].put(&next.to_string(), Id(id));
                        } else {
                            let first = self.list(vec![Id(id)]);
                            self.rows.borrow_mut()[parent].put(&name, first);
                        }
                    } else if root.replace(Id(id)).is_some() {
                        return Err(error("multiple XML roots"));
                    }
                    if matches!(event, Event::Start(_)) {
                        stack.push(id);
                    }
                }
                Event::End(_) => {
                    stack.pop();
                }
                Event::Eof => break,
                Event::Text(_) | Event::CData(_) | Event::GeneralRef(_) if !stack.is_empty() => {
                    let part = match event {
                        Event::Text(t) => {
                            t.decode().map_err(|e| error(&e.to_string()))?.into_owned()
                        }
                        Event::CData(t) => {
                            t.decode().map_err(|e| error(&e.to_string()))?.into_owned()
                        }
                        Event::GeneralRef(t) => quick_xml::escape::unescape(&format!(
                            "&{};",
                            String::from_utf8_lossy(t.as_ref())
                        ))
                        .map_err(|e| error(&e.to_string()))?
                        .into_owned(),
                        _ => unreachable!(),
                    };
                    let mut rows = self.rows.borrow_mut();
                    let row = &mut rows[*stack.last().unwrap()];
                    if let S(value) = row.props.entry("#text".into()).or_insert_with(|| s("")) {
                        value.push_str(&part);
                    }
                }
                _ => {}
            }
        }
        if !stack.is_empty() {
            return Err(error("unclosed XML element"));
        }
        root.ok_or_else(|| error("missing XML root"))
    }
}
