//! Kurzinfos zu einem Spiel aus dem öffentlichen Steam-Store (ohne Konto oder Key).
//! Gesendet wird nur die App-ID.

use std::time::Duration;

use serde::Serialize;
use serde_json::Value;

#[derive(Serialize, Default, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppDetails {
    pub description: String,
    pub developers: Vec<String>,
    pub publishers: Vec<String>,
    pub genres: Vec<String>,
    pub release: String,
    pub metacritic: Option<u32>,
    pub website: String,
}

pub fn app_details(app_id: &str) -> Result<AppDetails, String> {
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .build()
        .new_agent();
    let mut res = agent
        .get("https://store.steampowered.com/api/appdetails")
        .query("appids", app_id)
        .query("l", "english")
        .call()
        .map_err(|_| "Steam-Store nicht erreichbar.".to_string())?;
    let body: Value = res.body_mut().read_json().map_err(|_| "Unerwartete Antwort vom Steam-Store.".to_string())?;
    parse(&body, app_id).ok_or_else(|| "Keine Store-Infos für dieses Spiel.".to_string())
}

fn parse(body: &Value, app_id: &str) -> Option<AppDetails> {
    let entry = body.get(app_id)?;
    if !entry.get("success")?.as_bool()? {
        return None;
    }
    let d = entry.get("data")?;
    let text = |k: &str| d.get(k).and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let list = |k: &str| -> Vec<String> {
        d.get(k)
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
            .unwrap_or_default()
    };
    Some(AppDetails {
        description: html_unescape(&text("short_description")),
        developers: list("developers"),
        publishers: list("publishers"),
        genres: d
            .get("genres")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|g| g.get("description")?.as_str().map(str::to_string)).collect())
            .unwrap_or_default(),
        release: d
            .pointer("/release_date/date")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        metacritic: d.pointer("/metacritic/score").and_then(Value::as_u64).map(|n| n as u32),
        website: text("website"),
    })
}

/// short_description enthält ab und zu HTML-Entities.
fn html_unescape(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_store_response() {
        let body: Value = serde_json::from_str(
            r#"{"730":{"success":true,"data":{"short_description":"Fast &amp; tactical.","developers":["Valve"],
            "publishers":["Valve"],"genres":[{"id":"1","description":"Action"}],"release_date":{"date":"21 Aug, 2012"},
            "metacritic":{"score":83},"website":"http://counter-strike.net"}}}"#,
        )
        .unwrap();
        let d = parse(&body, "730").unwrap();
        assert_eq!(d.description, "Fast & tactical.");
        assert_eq!(d.genres, vec!["Action"]);
        assert_eq!(d.release, "21 Aug, 2012");
        assert_eq!(d.metacritic, Some(83));
        assert!(parse(&serde_json::json!({"730":{"success":false}}), "730").is_none());
    }
}
