//! Read the static AllData XML literal from the base FWS/DoABC string pool.
//! No AVM instructions are executed.
use super::Result;

pub(crate) struct Cursor<'a>(pub(crate) &'a [u8]);
impl<'a> Cursor<'a> {
    pub(crate) fn take(&mut self, len: usize) -> Result<&'a [u8]> {
        let (value, rest) = self
            .0
            .split_at_checked(len)
            .ok_or("Неполные данные SWF/ABC")?;
        self.0 = rest;
        Ok(value)
    }
    pub(crate) fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into()?))
    }
    pub(crate) fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into()?))
    }
    fn varint(&mut self) -> Result<usize> {
        let mut value = 0usize;
        for shift in (0..35).step_by(7) {
            let byte = self.take(1)?[0];
            value |= usize::from(byte & 127) << shift;
            if byte < 128 {
                return Ok(value);
            }
        }
        Err("Некорректное число ABC".into())
    }
}

fn table_in_abc(data: &[u8]) -> Result<Option<&str>> {
    xml_in_abc(data, b"<all>", &["<mat ", "<unit ", "<weapon "])
}

fn xml_in_abc<'a>(data: &'a [u8], prefix: &[u8], required: &[&str]) -> Result<Option<&'a str>> {
    let mut c = Cursor(data);
    c.take(4)?; // flags
    let name_len = c.0.iter().position(|&x| x == 0).ok_or("Нет имени DoABC")?;
    c.take(name_len + 1)?;
    c.take(4)?; // minor, major
    for _ in 0..2 {
        for _ in 1..c.varint()? {
            c.varint()?;
        }
    }
    let doubles = c.varint()?.saturating_sub(1);
    c.take(doubles.checked_mul(8).ok_or("Слишком много double")?)?;
    for _ in 1..c.varint()? {
        let len = c.varint()?;
        let bytes = c.take(len)?;
        if bytes.starts_with(prefix) {
            let text = std::str::from_utf8(bytes)?;
            if required.iter().all(|pattern| text.contains(pattern)) {
                return Ok(Some(text));
            }
        }
    }
    Ok(None)
}

pub fn all_data(swf: &[u8]) -> Result<&str> {
    find_table(swf, "AllData", table_in_abc)
}

pub fn game_data(swf: &[u8]) -> Result<&str> {
    find_table(swf, "GameData", |tag| {
        xml_in_abc(tag, b"<game>", &["<land ", "<quest "])
    })
}

fn find_table<'a>(
    swf: &'a [u8],
    name: &str,
    parse: impl Fn(&'a [u8]) -> Result<Option<&'a str>>,
) -> Result<&'a str> {
    let mut c = Cursor(swf);
    if c.take(3)? != b"FWS" {
        return Err("Для pfe.swf требуется профиль FWS".into());
    }
    c.take(1)?;
    if c.u32()? as usize != swf.len() {
        return Err("Размер SWF не совпадает с заголовком".into());
    }
    let mut table = None;
    visit_tags(c.0, |kind, tag| {
        if kind == 82 && table.is_none() {
            table = parse(tag)?;
        }
        Ok(())
    })?;
    table.ok_or_else(|| format!("Таблица {name} не найдена в DoABC").into())
}

pub(crate) fn visit_tags<'a>(
    body: &'a [u8],
    mut visit: impl FnMut(u16, &'a [u8]) -> Result<()>,
) -> Result<()> {
    let mut c = Cursor(body);
    let bits = usize::from(*c.0.first().ok_or("Нет RECT")? >> 3);
    c.take((5 + 4 * bits).div_ceil(8) + 4)?;
    loop {
        let header = c.u16()?;
        let mut len = usize::from(header & 63);
        if len == 63 {
            len = c.u32()? as usize;
        }
        let tag = c.take(len)?;
        let kind = header >> 6;
        if kind == 0 {
            return Ok(());
        }
        visit(kind, tag)?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_truncated_data() {
        assert!(all_data(b"FWS").is_err());
        assert!(Cursor(&[128; 5]).varint().is_err());
        assert!(table_in_abc(&[0; 6]).is_err());
    }
}
