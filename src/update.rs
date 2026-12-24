//! Whether a newer RSC is out, asked of GitHub at each start unless the settings turn it off, and
//! when the user clicks "Check for updates". The request is one GET of the latest release; reading
//! its answer and comparing the versions are apart from it, and tested without a network.

use std::time::Duration;

use serde::Deserialize;

/// The latest release of RSC, as GitHub's API gives it: drafts and pre-releases left out.
pub const LATEST: &str = "https://api.github.com/repos/zetaSoftTeam/rsc/releases/latest";

/// The page of the latest release, where a newer version is downloaded. Written here, never taken
/// from the answer: RSC opens no address that the network gave it.
pub const PAGE: &str = "https://github.com/zetaSoftTeam/rsc/releases/latest";

/// The longest wait for GitHub, from the request to the end of its answer.
pub const DEADLINE: Duration = Duration::from_secs(10);

/// The largest answer read: the latest release, its notes included, is a few kilobytes.
const LARGEST: u64 = 1 << 20;

/// The longest message of GitHub shown, in characters.
const LONGEST_MESSAGE: usize = 120;

/// What a check found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// No newer version than this one: `latest` is the one published.
    UpToDate {
        latest: String,
    },
    /// `latest` is newer than this one.
    Newer {
        latest: String,
    },
    Failed(Failure),
}

/// Why a check found nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// No answer within the deadline.
    Timeout,
    /// GitHub could not be reached: no network, no name, a refused connection.
    Unreachable(String),
    /// Too many checks from this address: 60 an hour without an account.
    Limited,
    /// Another answer than the release: its status and GitHub's message.
    Status(u16, String),
    /// An answer that does not give a version.
    Unreadable,
}

/// Asks GitHub for the latest release and reads its answer against the version `current`. One
/// request, over HTTPS only, within `DEADLINE`, through the proxy the system's variables name if
/// any; it sends RSC's version as its user agent, nothing else. It waits for GitHub: call it apart
/// from the window.
pub fn check(current: &str) -> Outcome {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(true)
        .timeout_global(Some(DEADLINE))
        .http_status_as_error(false)
        .user_agent(concat!("RSC/", env!("CARGO_PKG_VERSION")))
        .build()
        .into();
    let asked =
        agent.get(LATEST).header("Accept", "application/vnd.github+json").header("X-GitHub-Api-Version", "2022-11-28").call().and_then(|mut response| {
            let status = response.status().as_u16();
            Ok((status, response.body_mut().with_config().limit(LARGEST).read_to_string()?))
        });
    match asked {
        Ok((status, body)) => read(status, &body, current),
        Err(ureq::Error::Timeout(_)) => Outcome::Failed(Failure::Timeout),
        Err(ureq::Error::BodyExceedsLimit(_)) => Outcome::Failed(Failure::Unreadable),
        Err(error) => Outcome::Failed(Failure::Unreachable(error.to_string())),
    }
}

/// A version's three numbers, from "0.1.10" or a tag "v0.1.10". What follows a "-" or a "+" (a
/// pre-release, a build) is not compared.
pub fn numbers(version: &str) -> Option<[u64; 3]> {
    let version = version.trim();
    let core = version.strip_prefix('v').unwrap_or(version).split(['-', '+']).next()?;
    let mut parts = core.split('.').map(|part| if part.bytes().all(|byte| byte.is_ascii_digit()) { part.parse::<u64>().ok() } else { None });
    let found = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(found)
}

/// The answer of GitHub, its status and its body, against the version `current`.
pub fn read(status: u16, body: &str, current: &str) -> Outcome {
    #[derive(Deserialize)]
    struct Release {
        tag_name: String,
    }
    #[derive(Deserialize)]
    struct Problem {
        message: String,
    }
    if status != 200 {
        let message = serde_json::from_str::<Problem>(body).map(|problem| problem.message).unwrap_or_default();
        if matches!(status, 403 | 429) && message.to_lowercase().contains("rate limit") {
            return Outcome::Failed(Failure::Limited);
        }
        return Outcome::Failed(Failure::Status(status, first_sentence(&message)));
    }
    let Some(latest) = serde_json::from_str::<Release>(body).ok().and_then(|release| numbers(&release.tag_name)) else {
        return Outcome::Failed(Failure::Unreadable);
    };
    let shown = format!("{}.{}.{}", latest[0], latest[1], latest[2]);
    if numbers(current).is_some_and(|current| latest > current) { Outcome::Newer { latest: shown } } else { Outcome::UpToDate { latest: shown } }
}

/// The first sentence of a message, without its control characters, at most `LONGEST_MESSAGE`
/// characters long.
fn first_sentence(message: &str) -> String {
    let sentence = message.split(". ").next().unwrap_or_default();
    let clean: String = sentence.chars().filter(|c| !c.is_control()).collect();
    if clean.chars().count() > LONGEST_MESSAGE { format!("{}…", clean.chars().take(LONGEST_MESSAGE).collect::<String>()) } else { clean }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// GitHub's answer for the latest release, cut to the fields around the tag (the release
    /// v0.1.1 of zetaSoftTeam/rsc, 24/11/2026).
    const RELEASE: &str = r#"{"url":"https://api.github.com/repos/zetaSoftTeam/rsc/releases/1","html_url":"https://github.com/zetaSoftTeam/rsc/releases/tag/v0.1.1","tag_name":"v0.1.1","target_commitish":"main","name":"RSC 0.1.1","draft":false,"prerelease":false,"assets":[],"body":"Notes."}"#;

    #[test]
    fn a_version_is_three_numbers_with_or_without_its_v() {
        assert_eq!(numbers("0.1.10"), Some([0, 1, 10]));
        assert_eq!(numbers("v0.2.0"), Some([0, 2, 0]));
        assert_eq!(numbers("v1.0.0-rc.1"), Some([1, 0, 0]));
        assert_eq!(numbers("1.2.3+build.5"), Some([1, 2, 3]));
        for wrong in ["", "v", "1.2", "1.2.3.4", "1.x.3", "1..3", " -1.2.3", "+1.2.3", "1.2.+3"] {
            assert_eq!(numbers(wrong), None, "{wrong:?}");
        }
    }

    #[test]
    fn versions_compare_as_numbers_not_as_text() {
        assert!(numbers("0.1.10") > numbers("0.1.9"));
        assert!(numbers("0.10.0") > numbers("0.9.9"));
        assert!(numbers("1.0.0") > numbers("0.99.99"));
    }

    #[test]
    fn the_latest_release_is_read_against_this_version() {
        assert_eq!(read(200, RELEASE, "0.1.1"), Outcome::UpToDate { latest: "0.1.1".into() });
        assert_eq!(read(200, RELEASE, "0.1.0"), Outcome::Newer { latest: "0.1.1".into() });
        // A version built ahead of the one published is up to date.
        assert_eq!(read(200, RELEASE, "0.2.0"), Outcome::UpToDate { latest: "0.1.1".into() });
        assert_eq!(read(200, &RELEASE.replace("v0.1.1\",\"target", "v0.1.10\",\"target"), "0.1.9"), Outcome::Newer { latest: "0.1.10".into() });
    }

    #[test]
    fn an_answer_without_a_version_is_unreadable() {
        for body in ["", "not json", "{}", r#"{"tag_name":"latest"}"#, r#"{"tag_name":7}"#] {
            assert_eq!(read(200, body, "0.1.1"), Outcome::Failed(Failure::Unreadable), "{body}");
        }
    }

    /// The real request, run by hand: it needs the network and GitHub.
    #[test]
    #[ignore = "asks GitHub over the network"]
    fn github_gives_the_latest_release() {
        let found = check(env!("CARGO_PKG_VERSION"));
        println!("{found:?}");
        assert!(matches!(found, Outcome::UpToDate { .. } | Outcome::Newer { .. }), "{found:?}");
    }

    #[test]
    fn github_s_refusals_are_told() {
        let limited = r#"{"message":"API rate limit exceeded for 203.0.113.7. (But here's the good news: Authenticated requests get a higher rate limit.)","documentation_url":"https://docs.github.com/rest"}"#;
        assert_eq!(read(403, limited, "0.1.1"), Outcome::Failed(Failure::Limited));
        assert_eq!(read(429, limited, "0.1.1"), Outcome::Failed(Failure::Limited));
        assert_eq!(read(404, r#"{"message":"Not Found","status":"404"}"#, "0.1.1"), Outcome::Failed(Failure::Status(404, "Not Found".into())));
        assert_eq!(read(502, "<html>Bad gateway</html>", "0.1.1"), Outcome::Failed(Failure::Status(502, String::new())));
        // A long message, with a line break in it: one line, cut.
        let long = format!(r#"{{"message":"{}\n{}"}}"#, "a".repeat(100), "b".repeat(100));
        let Outcome::Failed(Failure::Status(500, shown)) = read(500, &long, "0.1.1") else { panic!("a status") };
        assert_eq!(shown, format!("{}{}…", "a".repeat(100), "b".repeat(20)));
    }
}
