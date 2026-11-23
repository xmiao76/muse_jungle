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

/// The Arena catalog title, built from the identity parts verbatim:
/// `Jungle — <model> · <code-agent>` plus ` · <model-platform>` whenever
/// the platform is non-empty (`official` included). Never hand-typed.
pub fn title() -> String {
    compose_title(MODEL, CODE_AGENT, MODEL_PLATFORM)
}

fn compose_title(model: &str, code_agent: &str, model_platform: &str) -> String {
    let platform = model_platform.trim();
    if platform.is_empty() {
        format!("Jungle — {} · {}", model.trim(), code_agent.trim())
    } else {
        format!(
            "Jungle — {} · {} · {}",
            model.trim(),
            code_agent.trim(),
            platform
        )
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

/// `jungle-<model>-<code-agent>[-<model-platform>]-<version>.wasm`, built
/// from the identity constants; the platform segment appears only when the
/// platform slug is non-empty, and the version keeps its dots.
pub fn release_filename() -> String {
    release_filename_for(MODEL, CODE_AGENT, MODEL_PLATFORM, GAME_VERSION)
}

fn release_filename_for(model: &str, code_agent: &str, model_platform: &str, version: &str) -> String {
    let mut parts = vec![
        "jungle".to_string(),
        slugify_segment(model),
        slugify_segment(code_agent),
    ];
    let platform = slugify_segment(model_platform);
    if !platform.is_empty() {
        parts.push(platform);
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
            "Jungle — muse-wonder-full-1.0-contributor · DeepSeek Harness · official"
        );
        assert_eq!(
            release_filename(),
            format!(
                "jungle-muse-wonder-full-1-0-contributor-deepseek-harness-official-{GAME_VERSION}.wasm"
            )
        );
        for field in [MODEL, CODE_AGENT, MODEL_PLATFORM, GITHUB_URL, RUNTIME] {
            assert!(!field.is_empty() && field.chars().count() <= 160, "{field}");
        }
        assert!(title().chars().count() <= 160);
    }

    #[test]
    fn title_and_filename_omit_empty_platform() {
        assert_eq!(
            compose_title("Model X", "Agent Y", ""),
            "Jungle — Model X · Agent Y"
        );
        assert_eq!(
            compose_title("Model X", "Agent Y", "  official "),
            "Jungle — Model X · Agent Y · official"
        );
        assert_eq!(
            release_filename_for("Model X", "Agent Y", "", "1.2.0"),
            "jungle-model-x-agent-y-1.2.0.wasm"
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
            "jungle-claude-opus-5-5-claudecode-official-1.1.0.wasm"
        );
    }
}
