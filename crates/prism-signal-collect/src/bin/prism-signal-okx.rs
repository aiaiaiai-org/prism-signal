// © 2026 aiaiaiai · aiaiaiai.org
// SPDX-License-Identifier: Apache-2.0

//! One public OKX position snapshot for a Hub-scheduled observation.
//!
//! ```text
//! prism-signal-okx <trader-code> <current|history>
//! ```
//!
//! stdout carries one `prism-signal.okx-position-page.v1` JSON object: the trader, the kind, when
//! the page was read (`observed_at`, UTC) and the rows. For `current`, `complete` is false when the
//! page is full, so positions may be missing: partial evidence. For `history`, OKX lists the newest
//! closes first, so a full page only means `older_available`. Absence from either page never
//! confirms a close.
//!
//! Rows are passed on as OKX gave them; only the trader and the position ids are checked here.
//! The consumer validates every other field it reads.
//!
//! OKX limits requests per IP and this binary keeps no state between runs: the scheduler spaces
//! the calls, together with any other reader of OKX on the same host.
//!
//! On failure stderr carries one JSON object (`error`, and `okx_code` when OKX gave one; never
//! OKX's message) and the exit code says what the scheduler can do:
//! 64 usage, 65 the page cannot be trusted, 69 OKX refused for good (such as a trader that no
//! longer exists), 75 try later (rate limit, timeout, OKX unavailable).

use std::collections::BTreeSet;
use std::process::ExitCode;
use std::time::Duration;

use serde_json::{Value, json};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

const MAX_ROWS: usize = 100;
const MAX_BYTES: usize = 1_048_576;
/// OKX codes that a later attempt can clear: rate limit, service unavailable, timeout, busy, system error.
const TRANSIENT_OKX: [&str; 5] = ["50011", "50001", "50004", "50013", "50026"];

#[derive(Debug, PartialEq, Eq)]
enum Failure {
    Usage(&'static str),
    Untrusted(&'static str),
    Refused {
        okx_code: Option<String>,
    },
    Later {
        reason: &'static str,
        okx_code: Option<String>,
    },
}

impl Failure {
    fn exit(&self) -> u8 {
        match self {
            Self::Usage(_) => 64,
            Self::Untrusted(_) => 65,
            Self::Refused { .. } => 69,
            Self::Later { .. } => 75,
        }
    }

    fn report(&self) -> Value {
        match self {
            Self::Usage(reason) | Self::Untrusted(reason) => json!({ "error": reason }),
            Self::Refused { okx_code } => json!({ "error": "okx_refused", "okx_code": okx_code }),
            Self::Later { reason, okx_code } => json!({ "error": reason, "okx_code": okx_code }),
        }
    }
}

fn valid_code(code: &str) -> bool {
    code.len() == 16 && code.bytes().all(|b| b.is_ascii_alphanumeric())
        || code.len() == 18 && code.bytes().all(|b| b.is_ascii_digit())
}

fn snapshot(code: &str, kind: &str, document: &Value, observed_at: &str) -> Result<Value, Failure> {
    let okx_code = document["code"]
        .as_str()
        .ok_or(Failure::Untrusted("missing_okx_code"))?;
    if okx_code != "0" {
        let okx_code = Some(okx_code.to_owned())
            .filter(|c| c.len() <= 8 && c.bytes().all(|b| b.is_ascii_digit()));
        return Err(match okx_code.as_deref() {
            Some(c) if TRANSIENT_OKX.contains(&c) => Failure::Later {
                reason: "okx_unavailable",
                okx_code,
            },
            _ => Failure::Refused { okx_code },
        });
    }
    let rows = document["data"]
        .as_array()
        .ok_or(Failure::Untrusted("missing_position_list"))?;
    if rows.len() > MAX_ROWS {
        return Err(Failure::Untrusted("oversized_position_list"));
    }
    let mut ids = BTreeSet::new();
    for row in rows {
        let id = row["subPosId"]
            .as_str()
            .ok_or(Failure::Untrusted("missing_position_id"))?;
        if row["uniqueCode"] != code
            || id.is_empty()
            || id.len() > 24
            || !id.bytes().all(|b| b.is_ascii_digit())
            || !ids.insert(id)
        {
            return Err(Failure::Untrusted("inconsistent_position_list"));
        }
    }
    let full = rows.len() == MAX_ROWS;
    let mut page = json!({
        "schema": "prism-signal.okx-position-page.v1",
        "trader": code, "kind": kind, "observed_at": observed_at, "rows": rows
    });
    if kind == "history" {
        page["older_available"] = json!(full);
    } else {
        page["complete"] = json!(!full);
    }
    Ok(page)
}

async fn read(code: &str, kind: &str) -> Result<Value, Failure> {
    let path = match kind {
        "current" => "public-current-subpositions",
        "history" => "public-subpositions-history",
        _ => return Err(Failure::Usage("expected_current_or_history")),
    };
    let later = |reason| Failure::Later {
        reason,
        okx_code: None,
    };
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(concat!("prism-signal/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| Failure::Usage("http_client_unavailable"))?;
    let mut response = client
        .get(format!("https://www.okx.com/api/v5/copytrading/{path}"))
        .query(&[("instType", "SWAP"), ("uniqueCode", code), ("limit", "100")])
        .send()
        .await
        .map_err(|_| later("okx_unreachable"))?;
    let status = response.status();
    if status.as_u16() == 429 || status.is_server_error() {
        return Err(later(if status.as_u16() == 429 {
            "rate_limited"
        } else {
            "okx_unavailable"
        }));
    }
    if !status.is_success() {
        return Err(Failure::Refused { okx_code: None });
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| later("okx_unreachable"))?
    {
        if bytes.len() + chunk.len() > MAX_BYTES {
            return Err(Failure::Untrusted("oversized_okx_response"));
        }
        bytes.extend_from_slice(&chunk);
    }
    // The page was read now; the time is taken before parsing so the scheduler adds nothing to it.
    let observed_at = OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .map_err(|_| Failure::Untrusted("clock"))?;
    let document: Value =
        serde_json::from_slice(&bytes).map_err(|_| Failure::Untrusted("invalid_okx_json"))?;
    snapshot(code, kind, &document, &observed_at)
}

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let result = match args.as_slice() {
        [code, kind] if valid_code(code) => read(code, kind).await,
        [_, _] => Err(Failure::Usage("invalid_trader_code")),
        _ => Err(Failure::Usage("expected_trader_code_and_kind")),
    };
    match result {
        Ok(page) => {
            println!("{page}");
            ExitCode::SUCCESS
        }
        Err(failure) => {
            eprintln!("{}", failure.report());
            ExitCode::from(failure.exit())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CODE: &str = "B43249AE7107E26C";
    const AT: &str = "2026-12-08T12:00:00.123456Z";

    fn page(rows: Vec<Value>) -> Value {
        json!({"code": "0", "data": rows})
    }

    fn rows(n: usize) -> Vec<Value> {
        (1..=n)
            .map(|i| json!({"uniqueCode": CODE, "subPosId": i.to_string()}))
            .collect()
    }

    #[test]
    fn a_short_current_page_is_complete_and_carries_when_it_was_read() {
        let out = snapshot(CODE, "current", &page(rows(2)), AT).unwrap();
        assert_eq!(out["complete"], true);
        assert_eq!(out["observed_at"], AT);
        assert_eq!(out["rows"].as_array().unwrap().len(), 2);
        assert!(out.get("older_available").is_none());
    }

    #[test]
    fn a_full_page_is_partial_for_current_and_only_older_for_history() {
        assert_eq!(
            snapshot(CODE, "current", &page(rows(100)), AT).unwrap()["complete"],
            false
        );
        let history = snapshot(CODE, "history", &page(rows(100)), AT).unwrap();
        assert_eq!(history["older_available"], true);
        assert!(history.get("complete").is_none());
        assert_eq!(
            snapshot(CODE, "history", &page(rows(3)), AT).unwrap()["older_available"],
            false
        );
    }

    #[test]
    fn a_page_that_cannot_be_trusted_is_refused() {
        let mut duplicate = rows(3);
        duplicate[1]["subPosId"] = json!("1");
        let mut foreign = rows(2);
        foreign[0]["uniqueCode"] = json!("C5FD2B0E0F8D90FC");
        let mut lettered = rows(2);
        lettered[0]["subPosId"] = json!("12a");
        for bad in [
            page(duplicate),
            page(foreign),
            page(lettered),
            page(rows(101)),
            json!({"code": 0, "data": []}),
        ] {
            let failure = snapshot(CODE, "current", &bad, AT).unwrap_err();
            assert_eq!(failure.exit(), 65, "{failure:?}");
        }
    }

    #[test]
    fn okx_refusals_say_whether_to_stop_or_try_later_without_the_message() {
        let gone = snapshot(
            CODE,
            "current",
            &json!({"code": "59269", "msg": "doesn't exist", "data": []}),
            AT,
        )
        .unwrap_err();
        assert_eq!(
            gone,
            Failure::Refused {
                okx_code: Some("59269".into())
            }
        );
        assert_eq!(gone.exit(), 69);
        assert!(!gone.report().to_string().contains("exist"));
        let limited =
            snapshot(CODE, "current", &json!({"code": "50011", "data": []}), AT).unwrap_err();
        assert_eq!(limited.exit(), 75);
        let odd = snapshot(
            CODE,
            "current",
            &json!({"code": "<script>", "data": []}),
            AT,
        )
        .unwrap_err();
        assert_eq!(odd, Failure::Refused { okx_code: None });
    }

    #[test]
    fn trader_codes_are_okx_shaped() {
        assert!(valid_code(CODE));
        assert!(valid_code("123456789012345678"));
        assert!(!valid_code("baliangjiadi"));
        assert!(!valid_code("B43249AE7107E26C/"));
    }
}
