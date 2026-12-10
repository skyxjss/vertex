//! Leser für Steams binären App-Cache (appcache/appinfo.vdf, Format 28 und 29).
//! Liefert Name und Typ ("game", "dlc", "tool" …) für ausgewählte App-IDs.

use std::collections::{BTreeMap, HashMap, HashSet};

use super::vdf::Value;

const MAGIC_28: u32 = 0x0756_4428;
const MAGIC_29: u32 = 0x0756_4429;
/// Felder nach `size` bis zum Beginn der KeyValues: info_state, last_updated,
/// pics_token, sha1, change_number, binary_sha1.
const ENTRY_HEADER: usize = 4 + 4 + 8 + 20 + 4 + 20;

pub struct AppMeta {
    pub name: String,
    pub kind: String,
    /// Bild-URLs aus "library_assets_full"; neuere Spiele haben keine festen Pfade mehr.
    pub cover: Option<String>,
    pub header: Option<String>,
    pub hero: Option<String>,
    pub logo: Option<String>,
    /// Kleines quadratisches App-Icon (32x32).
    pub icon: Option<String>,
}

const ICON_CDN: &str = "https://cdn.cloudflare.steamstatic.com/steamcommunity/public/images/apps";
const ASSET_CDN: &str = "https://shared.akamai.steamstatic.com/store_item_assets/steam/apps";

/// Pfad eines Bildes in der bevorzugten Sprache (Englisch, sonst die erste vorhandene).
fn localized(v: &Value) -> Option<&str> {
    v.str("english")
        .or_else(|| v.entries().find_map(|(_, x)| if let Value::Str(s) = x { Some(s.as_str()) } else { None }))
        .filter(|s| !s.is_empty())
}

fn asset(appid: u32, common: &Value, key: &str, size: &str) -> Option<String> {
    let entry = common.get("library_assets_full")?.get(key)?;
    let path = entry.get(size).or_else(|| entry.get("image")).and_then(localized)?;
    Some(format!("{ASSET_CDN}/{appid}/{path}"))
}

struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let s = self.buf.get(self.pos..self.pos.checked_add(n)?)?;
        self.pos += n;
        Some(s)
    }
    fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    fn cstr(&mut self) -> Option<String> {
        let rest = self.buf.get(self.pos..)?;
        let len = rest.iter().position(|&b| b == 0)?;
        let s = String::from_utf8_lossy(&rest[..len]).into_owned();
        self.pos += len + 1;
        Some(s)
    }
}

/// Liest Name und Typ für die gewünschten App-IDs; unbekannte Formate ergeben eine leere Map.
pub fn read(data: &[u8], wanted: &HashSet<u32>) -> HashMap<u32, AppMeta> {
    parse(data, wanted).unwrap_or_default()
}

fn parse(data: &[u8], wanted: &HashSet<u32>) -> Option<HashMap<u32, AppMeta>> {
    let mut r = Reader { buf: data, pos: 0 };
    let magic = r.u32()?;
    let _universe = r.u32()?;

    // Ab Format 29 stehen Schlüssel als Index in einer Stringtabelle am Dateiende.
    let strings = if magic == MAGIC_29 {
        let offset = usize::try_from(r.u64()?).ok()?;
        let mut t = Reader { buf: data, pos: offset };
        let count = t.u32()? as usize;
        let mut table = Vec::with_capacity(count.min(1 << 20));
        for _ in 0..count {
            table.push(t.cstr()?);
        }
        Some(table)
    } else if magic == MAGIC_28 {
        None
    } else {
        return None;
    };

    let mut out = HashMap::new();
    loop {
        let appid = r.u32()?;
        if appid == 0 {
            break;
        }
        let size = r.u32()? as usize;
        let end = r.pos.checked_add(size)?;
        if wanted.contains(&appid) && size > ENTRY_HEADER {
            let mut kv = Reader { buf: data.get(..end)?, pos: r.pos + ENTRY_HEADER };
            if let Some(root) = read_object(&mut kv, strings.as_deref(), 0) {
                let common = root.get("appinfo").and_then(|a| a.get("common"));
                if let Some(common) = common {
                    let name = common.str("name").unwrap_or_default().trim().to_string();
                    let kind = common.str("type").unwrap_or_default().to_lowercase();
                    if !name.is_empty() {
                        // Cover 600x900 = "image2x" der Kapsel; Header in doppelter Größe; Hero normal (1920 px).
                        let header = asset(appid, common, "library_header", "image2x").or_else(|| {
                            let path = common.get("header_image").and_then(localized)?;
                            Some(format!("{ASSET_CDN}/{appid}/{path}"))
                        });
                        out.insert(
                            appid,
                            AppMeta {
                                name,
                                kind,
                                cover: asset(appid, common, "library_capsule", "image2x"),
                                header,
                                hero: asset(appid, common, "library_hero", "image"),
                                logo: asset(appid, common, "library_logo", "image"),
                                icon: common
                                    .str("icon")
                                    .filter(|h| h.len() == 40 && h.chars().all(|c| c.is_ascii_hexdigit()))
                                    .map(|h| format!("{ICON_CDN}/{appid}/{h}.jpg")),
                            },
                        );
                    }
                }
            }
        }
        r.pos = end;
    }
    Some(out)
}

fn read_object(r: &mut Reader, strings: Option<&[String]>, depth: u8) -> Option<Value> {
    if depth > 32 {
        return None;
    }
    let mut map = BTreeMap::new();
    loop {
        let ty = r.u8()?;
        if ty == 0x08 {
            return Some(Value::Obj(map));
        }
        let key = match strings {
            Some(table) => table.get(r.u32()? as usize)?.clone(),
            None => r.cstr()?,
        };
        let value = match ty {
            0x00 => read_object(r, strings, depth + 1)?,
            0x01 => Value::Str(r.cstr()?),
            0x02 | 0x03 | 0x04 | 0x06 => Value::Str(u32::from_le_bytes(r.take(4)?.try_into().ok()?).to_string()),
            0x07 | 0x0A => Value::Str(r.u64()?.to_string()),
            _ => return None,
        };
        map.insert(key, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Baut eine minimale appinfo.vdf im Format 29 mit einer App.
    fn sample(appid: u32, name: &str, kind: &str) -> Vec<u8> {
        let table = ["appinfo", "common", "name", "type", "appid"];
        let mut kv = Vec::new();
        let key = |kv: &mut Vec<u8>, ty: u8, idx: u32| {
            kv.push(ty);
            kv.extend(idx.to_le_bytes());
        };
        key(&mut kv, 0x00, 0); // appinfo {
        key(&mut kv, 0x02, 4); // appid (int)
        kv.extend(appid.to_le_bytes());
        key(&mut kv, 0x00, 1); // common {
        key(&mut kv, 0x01, 2);
        kv.extend(name.as_bytes());
        kv.push(0);
        key(&mut kv, 0x01, 3);
        kv.extend(kind.as_bytes());
        kv.push(0);
        kv.extend([0x08, 0x08, 0x08]); // } } Ende

        let mut entry = vec![0u8; ENTRY_HEADER];
        entry.extend(&kv);

        let mut out = Vec::new();
        out.extend(MAGIC_29.to_le_bytes());
        out.extend(1u32.to_le_bytes());
        let table_offset_pos = out.len();
        out.extend(0u64.to_le_bytes());
        out.extend(appid.to_le_bytes());
        out.extend((entry.len() as u32).to_le_bytes());
        out.extend(entry);
        out.extend(0u32.to_le_bytes()); // Ende der Einträge
        let offset = out.len() as u64;
        out[table_offset_pos..table_offset_pos + 8].copy_from_slice(&offset.to_le_bytes());
        out.extend((table.len() as u32).to_le_bytes());
        for s in table {
            out.extend(s.as_bytes());
            out.push(0);
        }
        out
    }

    #[test]
    fn reads_name_and_type() {
        let data = sample(620, "Portal 2", "Game");
        let meta = read(&data, &HashSet::from([620]));
        let m = meta.get(&620).expect("app 620");
        assert_eq!(m.name, "Portal 2");
        assert_eq!(m.kind, "game");
    }

    #[test]
    fn skips_unwanted_and_garbage() {
        let data = sample(620, "Portal 2", "Game");
        assert!(read(&data, &HashSet::from([1])).is_empty());
        assert!(read(&data[..20], &HashSet::from([620])).is_empty());
        assert!(read(b"not an appinfo file", &HashSet::from([620])).is_empty());
    }
}
