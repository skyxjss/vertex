//! Minimaler Parser für Valves KeyValues-Textformat (VDF/ACF).

use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub enum Value {
    Str(String),
    Obj(BTreeMap<String, Value>),
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            // Schlüssel sind in VDF case-insensitive ("AppState" vs "appstate").
            Value::Obj(map) => map
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(key))
                .map(|(_, v)| v),
            Value::Str(_) => None,
        }
    }

    pub fn str(&self, key: &str) -> Option<&str> {
        match self.get(key)? {
            Value::Str(s) => Some(s),
            Value::Obj(_) => None,
        }
    }

    pub fn entries(&self) -> impl Iterator<Item = (&String, &Value)> {
        let map = match self {
            Value::Obj(map) => Some(map),
            Value::Str(_) => None,
        };
        map.into_iter().flat_map(|m| m.iter())
    }
}

enum Token {
    Str(String),
    Open,
    Close,
}

fn tokenize(src: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut chars = src.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' => out.push(Token::Open),
            '}' => out.push(Token::Close),
            '"' => {
                let mut s = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some('n') => s.push('\n'),
                            Some('t') => s.push('\t'),
                            Some(other) => s.push(other),
                            None => break,
                        },
                        _ => s.push(c),
                    }
                }
                out.push(Token::Str(s));
            }
            '/' if chars.peek() == Some(&'/') => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
            }
            c if c.is_whitespace() => {}
            // Unquotierte Tokens (selten, aber erlaubt).
            _ => {
                let mut s = String::from(c);
                while let Some(&n) = chars.peek() {
                    if n.is_whitespace() || n == '{' || n == '}' || n == '"' {
                        break;
                    }
                    s.push(n);
                    chars.next();
                }
                out.push(Token::Str(s));
            }
        }
    }
    out
}

fn parse_obj(tokens: &mut std::vec::IntoIter<Token>) -> BTreeMap<String, Value> {
    let mut map = BTreeMap::new();
    while let Some(tok) = tokens.next() {
        let key = match tok {
            Token::Str(k) => k,
            Token::Close => break,
            Token::Open => continue,
        };
        match tokens.next() {
            Some(Token::Str(v)) => {
                map.insert(key, Value::Str(v));
            }
            Some(Token::Open) => {
                map.insert(key, Value::Obj(parse_obj(tokens)));
            }
            Some(Token::Close) | None => break,
        }
    }
    map
}

/// Parst ein VDF-Dokument; die Wurzel ist ein Objekt mit dem Top-Level-Schlüssel.
pub fn parse(src: &str) -> Value {
    let src = src.trim_start_matches('\u{feff}');
    Value::Obj(parse_obj(&mut tokenize(src).into_iter()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_library_folders() {
        let doc = parse(
            r#""libraryfolders"
{
    "0"
    {
        "path"		"C:\\Program Files (x86)\\Steam"
        "apps" { "228980" "123" }
    }
    "1"	"D:\\SteamLibrary"
}"#,
        );
        let lf = doc.get("LibraryFolders").unwrap();
        assert_eq!(lf.get("0").unwrap().str("path"), Some(r"C:\Program Files (x86)\Steam"));
        assert_eq!(lf.str("1"), Some(r"D:\SteamLibrary"));
    }
}
