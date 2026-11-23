//! The one identity constants module for this release (jungle_prompt.md,
//! "Identity — agree these before writing code"). `info()` metadata, the
//! composed game title, the release filename and the standalone menu (via
//! generated arena-info.json) all read these values, so they cannot
//! disagree. Build tooling parses the plain one-line string constants
//! below (tools/arena/artifact.mjs); keep them simple literals.

pub const MODEL: &str = "muse-wonder-full-1.0-contributor";
pub const CODE_AGENT: &str = "DeepSeek Harness";
pub const MODEL_PLATFORM: &str = "official";
pub const GITHUB_URL: &str = "https://github.com/xmiao76/muse_jungle";
pub const RUNTIME: &str = "Rust (wasm32-unknown-unknown) + wit-bindgen";

/// Game version reported by `info()` (the arena crate version).
pub const GAME_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The platform named in the title/filename, if any: an empty platform
/// and the literal `official` both append no segment (the metadata field
/// itself still stores `official` verbatim).
fn named_platform(model_platform: &str) -> Option<&str> {
    let platform = model_platform.trim();
    if platform.is_empty() || platform == "official" {
        None
    } else {
        Some(platform)
    }
}

/// The Arena catalog title, built from the identity parts verbatim with
/// no `Jungle` prefix: `<model> · <code-agent>` plus ` · <platform>` only
/// for a named (non-`official`) platform. Never hand-typed.
pub fn title() -> String {
    compose_title(MODEL, CODE_AGENT, MODEL_PLATFORM)
}

fn compose_title(model: &str, code_agent: &str, model_platform: &str) -> String {
    match named_platform(model_platform) {
        None => format!("{} · {}", model.trim(), code_agent.trim()),
        Some(platform) => format!(
            "{} · {} · {}",
            model.trim(),
            code_agent.trim(),
            platform
        ),
    }
}

/// Slugify one filename segment per the brief: lowercased, every run of
/// characters outside `a-z0-9` collapsed to one hyphen, hyphens trimmed.
pub fn slugify_segment(segment: &str) -> String {
    let mut out = String::new();
    let mut pending_hyphen = false;
    for ch in segment.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            if pending_hyphen && !out.is_empty() {
                out.push('-');
            }
            pending_hyphen = false;
            out.push(ch.to_ascii_lowercase());
        } else {
            pending_hyphen = true;
        }
    }
    out
}

/// `<model>-<code-agent>[-<model-platform>]-<version>.wasm` (no `jungle`
/// prefix), built from the identity constants; the platform segment
/// follows the title rule (absent for empty/`official`), and the version
/// keeps its dots.
pub fn release_filename() -> String {
    release_filename_for(MODEL, CODE_AGENT, MODEL_PLATFORM, GAME_VERSION)
}

fn release_filename_for(model: &str, code_agent: &str, model_platform: &str, version: &str) -> String {
    let mut parts = vec![slugify_segment(model), slugify_segment(code_agent)];
    if let Some(platform) = named_platform(model_platform) {
        parts.push(slugify_segment(platform));
    }
    parts.retain(|p| !p.is_empty());
    format!("{}-{version}.wasm", parts.join("-"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_identity_title_and_filename() {
        assert_eq!(
            title(),
            "muse-wonder-full-1.0-contributor · DeepSeek Harness"
        );
        assert_eq!(MODEL_PLATFORM, "official", "metadata still stores official");
        assert_eq!(
            release_filename(),
            format!(
                "muse-wonder-full-1-0-contributor-deepseek-harness-{GAME_VERSION}.wasm"
            )
        );
        for field in [MODEL, CODE_AGENT, MODEL_PLATFORM, GITHUB_URL, RUNTIME] {
            assert!(!field.is_empty() && field.chars().count() <= 160, "{field}");
        }
        assert!(title().chars().count() <= 160);
    }

    #[test]
    fn title_and_filename_omit_empty_and_official_platform() {
        assert_eq!(compose_title("Model X", "Agent Y", ""), "Model X · Agent Y");
        assert_eq!(
            compose_title("Model X", "Agent Y", "  official "),
            "Model X · Agent Y"
        );
        assert_eq!(
            compose_title("Model X", "Agent Y", "SomeProvider"),
            "Model X · Agent Y · SomeProvider"
        );
        assert_eq!(
            release_filename_for("Model X", "Agent Y", "", "1.2.0"),
            "model-x-agent-y-1.2.0.wasm"
        );
        assert_eq!(
            release_filename_for("Model X", "Agent Y", "official", "1.2.0"),
            "model-x-agent-y-1.2.0.wasm"
        );
        assert_eq!(
            release_filename_for("Model X", "Agent Y", "SomeProvider", "1.2.0"),
            "model-x-agent-y-someprovider-1.2.0.wasm"
        );
    }

    #[test]
    fn slugify_collapses_runs_and_trims() {
        assert_eq!(slugify_segment(" Claude-Opus-5.5 "), "claude-opus-5-5");
        assert_eq!(slugify_segment("A + B/C__D"), "a-b-c-d");
        assert_eq!(slugify_segment("--1050--"), "1050");
        assert_eq!(slugify_segment(" + "), "");
        assert_eq!(
            release_filename_for("Claude-Opus-5.5", "ClaudeCode", "official", "1.1.0"),
            "claude-opus-5-5-claudecode-1.1.0.wasm"
        );
        assert_eq!(
            release_filename_for("Claude-Opus-5.5", "ClaudeCode", "SomeProvider", "1.1.0"),
            "claude-opus-5-5-claudecode-someprovider-1.1.0.wasm"
        );
    }
}
