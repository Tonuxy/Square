use super::*;
use semver::Version;
use std::time::{Duration, Instant};

const ENDPOINT: &str = "https://api.github.com/repos/Tonuxy/Square/releases/latest";
const RELEASES: &str = "https://github.com/Tonuxy/Square/releases/tag/";
/// Slightly under the window's six-hour timer, so its checks are never skipped.
const EVERY: Duration = Duration::from_secs(6 * 3600 - 300);
static LAST: Mutex<Option<Instant>> = Mutex::new(None);

fn stable(tag: &str) -> Result<Version> {
    let v = Version::parse(tag.strip_prefix('v').unwrap_or(tag))?;
    ensure!(
        v.pre.is_empty() && v.build.is_empty(),
        "Expected a stable version"
    );
    Ok(v)
}

fn parse_release(body: &Value, current: &Version) -> Result<Value> {
    ensure!(
        body["draft"] == false && body["prerelease"] == false,
        "Not a published release"
    );
    let tag = body["tag_name"]
        .as_str()
        .ok_or_else(|| anyhow!("Missing version"))?;
    let latest = stable(tag)?;
    let installer = [
        format!("Square-v{latest}-Setup.exe"),
        "Square-Setup.exe".into(),
    ]
    .into_iter()
    .find(|name| {
        body["assets"].as_array().is_some_and(|files| {
            files
                .iter()
                .any(|a| a["name"] == *name && a["state"] == "uploaded")
        })
    });
    let notes: String = body["body"]
        .as_str()
        .unwrap_or("")
        .trim()
        .chars()
        .take(1200)
        .collect();
    Ok(
        json!({"tag":tag, "latest":latest.to_string(), "available": latest > *current, "notes": notes,"installer":installer}),
    )
}
fn fetch(current: &Version) -> Result<Value> {
    let response = ureq::AgentBuilder::new()
        .redirects(0)
        .timeout(Duration::from_secs(10))
        .build()
        .get(ENDPOINT)
        .set("User-Agent", &format!("Square-Windows/{current}"))
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| match e {
            ureq::Error::Status(403 | 429, _) => {
                anyhow!("GitHub is limiting update checks. Try again later.")
            }
            ureq::Error::Status(404, _) => anyhow!("No public Square release is available."),
            _ => anyhow!("Could not reach GitHub. Check your connection and try again."),
        })?;
    ensure!(response.status() == 200, "Unexpected GitHub response");
    let body: Value = response
        .into_json()
        .map_err(|_| anyhow!("Could not read the GitHub release."))?;
    parse_release(&body, current)
        .map_err(|_| anyhow!("The latest GitHub release has no valid stable version."))
}

// Only paths for this repository and an exact version are ever handed to Windows.
fn address(tag: &str, asset: Option<&str>) -> Result<String> {
    let v = stable(tag)?;
    if let Some(name) = asset {
        ensure!(
            name == "Square-Setup.exe" || name == format!("Square-v{v}-Setup.exe"),
            "Invalid Square installer"
        );
        Ok(format!(
            "https://github.com/Tonuxy/Square/releases/download/{tag}/{name}"
        ))
    } else {
        Ok(format!("{RELEASES}{tag}"))
    }
}

pub fn action(app: &tauri::AppHandle, op: &str, a: &Value) -> Result<Value> {
    let state = app.state::<State>();
    let current = &app.package_info().version;
    match op {
        "updates.check" => {
            let manual = a["manual"] == true;
            {
                let mut last = LAST
                    .lock()
                    .map_err(|_| anyhow!("Update check unavailable"))?;
                if !manual && last.is_some_and(|t| t.elapsed() < EVERY) {
                    return Ok(Value::Null);
                }
                *last = Some(Instant::now());
            }
            let result = fetch(current).inspect_err(|_| {
                // A failed check should not postpone the next one.
                if let Ok(mut last) = LAST.lock() {
                    *last = None
                }
            })?;
            if !manual
                && (result["available"] != true
                    || state.lock()?.get_doc("updates.skipped")? == result["latest"])
            {
                return Ok(Value::Null);
            }
            Ok(result)
        }
        "updates.skip" => {
            let v = stable(a["tag"].as_str().unwrap_or_default())?;
            ensure!(v > *current, "Invalid update");
            state
                .lock()?
                .put_doc("updates.skipped", &json!(v.to_string()))?;
            Ok(Value::Null)
        }
        "updates.open" => {
            let link = address(a["tag"].as_str().unwrap_or_default(), a["asset"].as_str())?;
            games::shell(&link, None)?;
            Ok(Value::Null)
        }
        _ => Err(anyhow!("Unknown update action")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_release_order() {
        let current = stable("1.1.0").unwrap();
        for (tag, expected) in [
            ("1.0.0", false),
            ("v1.1.0", false),
            ("1.1.1", true),
            ("v1.10.0", true),
            ("2.0.0", true),
        ] {
            let r = parse_release(
                &json!({"tag_name":tag,"draft":false,"prerelease":false}),
                &current,
            )
            .unwrap();
            assert_eq!(r["available"], expected);
        }
        for bad in [
            "latest",
            "1.2",
            "1.2.0-beta.1",
            "v1.2.0/../../other",
            "1.2.0+build",
        ] {
            assert!(stable(bad).is_err());
        }
        for bad in [
            json!({"tag_name":"2.0.0","draft":true,"prerelease":false}),
            json!({"tag_name":"2.0.0","draft":false,"prerelease":true}),
        ] {
            assert!(parse_release(&bad, &current).is_err());
        }
    }
    #[test]
    fn fixed_release_paths() {
        let r=parse_release(&json!({"tag_name":"v1.2.0","draft":false,"prerelease":false,"assets":[{"name":"unrelated.exe","state":"uploaded"},{"name":"Square-v1.2.0-Setup.exe","state":"uploaded"}]}),&stable("1.1.0").unwrap()).unwrap();
        assert_eq!(r["installer"], "Square-v1.2.0-Setup.exe");
        assert_eq!(
            address("v1.2.0", r["installer"].as_str()).unwrap(),
            "https://github.com/Tonuxy/Square/releases/download/v1.2.0/Square-v1.2.0-Setup.exe"
        );
        assert!(address("1.2.0", Some("https://example.com")).is_err());
        assert!(address("../other", None).is_err());
    }
    #[test]
    #[ignore = "Contacts the public GitHub release API"]
    fn live_release() {
        let r = fetch(&stable("0.0.0").unwrap()).unwrap();
        assert_eq!(r["available"], true);
        println!("Latest stable release {}", r["latest"]);
    }
}
