// © 2026 aiaiaiai · aiaiaiai.org
// SPDX-License-Identifier: Apache-2.0

//! One public OKX position snapshot for a Hub-scheduled observation.
//! Usage: prism-signal-okx <trader-code> <current|history>
//! A full page is partial evidence. Absence from either page never confirms a close.

use std::collections::BTreeSet;
use std::time::Duration;

use serde_json::{Value, json};

fn snapshot(code: &str, kind: &str, document: &Value) -> Result<Value, &'static str> {
    if document["code"] != "0" {
        return Err("OKX refused the observation");
    }
    let rows = document["data"].as_array().ok_or("missing position list")?;
    if rows.len() > 100 {
        return Err("oversized position list");
    }
    let mut ids = BTreeSet::new();
    for row in rows {
        let id = row["subPosId"].as_str().ok_or("missing position id")?;
        if row["uniqueCode"] != code
            || id.is_empty()
            || id.len() > 24
            || !id.bytes().all(|b| b.is_ascii_digit())
            || !ids.insert(id)
        {
            return Err("inconsistent position list");
        }
    }
    Ok(json!({
        "schema": "prism-signal.okx-position-page.v1",
        "trader": code, "kind": kind, "complete": rows.len() < 100, "rows": rows
    }))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [code, kind] = args.as_slice() else {
        return Err("expected trader code and current or history".into());
    };
    if !(code.len() == 16 && code.bytes().all(|b| b.is_ascii_alphanumeric())
        || code.len() == 18 && code.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err("invalid trader code".into());
    }
    let path = match kind.as_str() {
        "current" => "public-current-subpositions",
        "history" => "public-subpositions-history",
        _ => return Err("expected current or history".into()),
    };
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    let mut response = client
        .get(format!("https://www.okx.com/api/v5/copytrading/{path}"))
        .query(&[
            ("instType", "SWAP"),
            ("uniqueCode", code.as_str()),
            ("limit", "100"),
        ])
        .send()
        .await?
        .error_for_status()?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        if bytes.len() + chunk.len() > 1_048_576 {
            return Err("oversized OKX response".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    let document = serde_json::from_slice(&bytes)?;
    println!("{}", snapshot(code, kind, &document)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_and_duplicate_pages_are_distinguished() {
        let rows: Vec<_> = (1..=100)
            .map(|i| json!({"uniqueCode":"a","subPosId":i.to_string()}))
            .collect();
        let mut page = json!({"code":"0","data":rows});
        assert_eq!(snapshot("a", "current", &page).unwrap()["complete"], false);
        page["data"][1]["subPosId"] = json!("1");
        assert!(snapshot("a", "current", &page).is_err());
    }
}
