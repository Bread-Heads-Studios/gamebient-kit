//! Source checks a game runs over its own `src/`, through
//! [`display_tests!`](crate::display_tests). Test support: nothing in a
//! shipping build calls these.

fn rust_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    let entries = std::fs::read_dir(dir).unwrap_or_else(|e| {
        panic!(
            "cannot read {}: {e}; a game with no src/game/ lists its sim .rs files, one per line, in sim-sources.txt at the crate root ",
            dir.display()
        )
    });
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Directory, relative to the crate root, whose `.rs` files must not
/// read display state. Games with a flat `src/` layout (no `src/game/`)
/// list their sim files in `sim-sources.txt` instead (see
/// `SIM_SOURCES_FILE`).
const SIM_SOURCE_DIR: &str = "src/game";

/// File, relative to the crate root, that replaces `SIM_SOURCE_DIR` when it
/// exists: one `.rs` path per line (relative to the crate root), `#`
/// comments and blank lines allowed. For a flat `src/` layout, where the
/// sim files sit beside `src/display.rs` and no directory holds only them.
const SIM_SOURCES_FILE: &str = "sim-sources.txt";

/// Lines naming display state in the sim sources of the crate at `root`:
/// the files listed in `sim-sources.txt` when it exists, else every `.rs`
/// file under `SIM_SOURCE_DIR`.
pub fn display_reads(root: &std::path::Path) -> Vec<String> {
    let needles = ["GameViewport", "FrameInsets", "display::"];
    let mut files = Vec::new();
    match std::fs::read_to_string(root.join(SIM_SOURCES_FILE)) {
        Ok(list) => {
            for line in list.lines() {
                let line = line.trim();
                if !line.is_empty() && !line.starts_with('#') {
                    files.push(root.join(line));
                }
            }
        }
        Err(_) => rust_files(&root.join(SIM_SOURCE_DIR), &mut files),
    }
    let mut hits = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", file.display()));
        for (n, line) in text.lines().enumerate() {
            let code = line.trim_start();
            if code.starts_with("//") || line.contains("allow-display") {
                continue;
            }
            for needle in needles {
                if code.contains(needle) {
                    hits.push(format!("{}:{}: {}", file.display(), n + 1, code.trim()));
                }
            }
        }
    }
    hits
}

/// The camera queries under `src` that could match the frame camera.
///
/// Every camera query outside `src/frame/` and `src/display.rs` must
/// exclude the frame camera, or a second `Camera2d` breaks `.single()`
/// and moves the bezel along with the game camera.
///
/// The scan is literal, not a parser; the rule is in
/// `camera_query_flagged`. Limits: it cannot see a query type split over
/// more than four lines, a camera type behind an alias, or a query built
/// in a macro.
pub fn camera_query_offenders(src: &std::path::Path) -> Vec<String> {
    let mut files = Vec::new();
    rust_files(src, &mut files);
    let mut offenders = Vec::new();
    for path in files {
        let rel = path.strip_prefix(src).unwrap();
        if rel.starts_with("frame") || rel == std::path::Path::new("display.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            if camera_query_flagged(&lines, i) {
                offenders.push(format!("{}:{}: {}", rel.display(), i + 1, line.trim()));
            }
        }
    }
    offenders
}

/// The camera-query scan's rule for line `i` of `lines`. A line is
/// flagged when it is a camera query that could match the frame's
/// `Camera2d` with no other required marker, and neither the line nor
/// the two after it name `FrameCamera`:
/// - it has `With<Camera2d>` or `With<Camera>`, or
/// - it has `&Camera` or `&mut Camera` (followed by `,`, `)` or `>`) and
///   the `Query<...>`/`Single<...>`/`Populated<...>` that holds it has no
///   `With<` naming some other type (`With<Camera3d>`, a game's own
///   marker). Only a `With<` inside that same query counts: one in the
///   next parameter's query does not narrow this one.
///
/// A query keyword (`Query<`, `Single<`, `Populated<`) must appear on the
/// line or the three before. Comment lines and lines carrying
/// `// frame-camera-ok: <reason>` are never flagged.
fn camera_query_flagged(lines: &[&str], i: usize) -> bool {
    const KEYWORDS: [&str; 3] = ["Query<", "Single<", "Populated<"];
    let line = lines[i];
    if line.trim_start().starts_with("//") || line.contains("frame-camera-ok:") {
        return false;
    }
    let end = (i + 2).min(lines.len() - 1);
    let near = &lines[i..=end];
    let direct = line.contains("With<Camera2d>") || line.contains("With<Camera>");

    // The lines from three before to four after, joined, and where line
    // `i` starts in them.
    let start = i.saturating_sub(3);
    let window = lines[start..=(i + 4).min(lines.len() - 1)].join("\n");
    let line_at: usize = lines[start..i].iter().map(|l| l.len() + 1).sum();
    // Whether the query holding the camera type at `pos` has a `With<`
    // naming another type: scan from its opening `<` to its closing `>`.
    let narrowed_at = |pos: usize| -> bool {
        let Some(open) = KEYWORDS
            .iter()
            .filter_map(|k| window[..pos].rfind(k).map(|p| p + k.len()))
            .max()
        else {
            return false;
        };
        let mut depth = 1usize;
        for (at, c) in window[open..].char_indices() {
            let at = open + at;
            match c {
                '<' => {
                    depth += 1;
                    let rest = &window[at + 1..];
                    if window[..at].ends_with("With")
                        && !(rest.starts_with("Camera>") || rest.starts_with("Camera2d>"))
                    {
                        return true;
                    }
                }
                '>' => {
                    depth -= 1;
                    if depth == 0 {
                        return false;
                    }
                }
                _ => {}
            }
        }
        false
    };
    let by_ref = ["&Camera", "&mut Camera"].iter().any(|needle| {
        line.match_indices(needle).any(|(at, _)| {
            matches!(
                line[at + needle.len()..].chars().next(),
                Some(',' | ')' | '>')
            ) && !narrowed_at(line_at + at)
        })
    });
    if !(direct || by_ref) {
        return false;
    }
    let in_query = lines[start..=i]
        .iter()
        .any(|l| KEYWORDS.iter().any(|k| l.contains(k)));
    let excluded = near.iter().any(|l| l.contains("FrameCamera"));
    in_query && !excluded
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether line 0 of `src` is flagged by the camera-query scan.
    fn flagged(src: &str) -> bool {
        let lines: Vec<&str> = src.lines().collect();
        camera_query_flagged(&lines, 0)
    }

    /// Whether line `n` of `src` is flagged by the camera-query scan.
    fn flagged_at(src: &str, n: usize) -> bool {
        let lines: Vec<&str> = src.lines().collect();
        camera_query_flagged(&lines, n)
    }

    /// Pizza Pinball's `position_labels`: a bare camera query, then an
    /// unrelated query with a `With<>` of its own two lines later.
    #[test]
    fn a_with_in_the_next_query_does_not_narrow_a_bare_camera_query() {
        let src = "pub fn position_labels(\n    camera_q: Query<(&Camera, &GlobalTransform)>,\n    ui_scale: Res<UiScale>,\n    items: Query<&GlobalTransform, With<Spin>>,\n) {}";
        assert!(flagged_at(src, 1));
        // The same filter inside the camera's own multi-line query narrows it.
        let own = "fn f(\n    c: Query<\n        (&Camera, &GlobalTransform),\n        With<MainCamera>,\n    >,\n    items: Query<&GlobalTransform, With<Spin>>,\n) {}";
        assert!(!flagged_at(own, 2));
        // And a tuple filter on the same line.
        assert!(!flagged_at(
            "fn f(c: Query<&Camera, (With<A>, Without<B>)>) {}",
            0
        ));
    }

    #[test]
    fn the_scan_flags_only_queries_that_can_match_the_frame_camera() {
        assert!(flagged(
            "fn f(c: Single<&mut Transform, With<Camera2d>>) {}"
        ));
        assert!(flagged("fn f(c: Query<(&Camera, &GlobalTransform)>) {}"));
        assert!(flagged("fn f(c: Single<&Camera>) {}"));
        assert!(flagged("fn f(c: Single<&mut Camera>) {}"));
        assert!(flagged("fn f(c: Query<Entity, With<Camera>>) {}"));
        assert!(!flagged(
            "fn f(c: Query<&mut Transform, With<Camera3d>>) {}"
        ));
        assert!(!flagged(
            "fn f(c: Query<(&Camera, &GlobalTransform), With<MainCamera>>) {}"
        ));
        assert!(!flagged(
            "fn f(c: Query<(&Camera, &GlobalTransform),\n    With<MainCamera>>) {}"
        ));
        assert!(!flagged("fn f(c: Query<&CameraRig, With<Foo>>) {}"));
        assert!(!flagged(
            "fn f(c: Single<&mut Transform, With<Camera2d>>) {} // frame-camera-ok: shakes all"
        ));
        assert!(!flagged("// Single<&mut Transform, With<Camera2d>>"));
        assert!(!flagged(
            "fn f(c: Single<&mut Transform, With<Camera2d>>\n    Without<FrameCamera>) {}"
        ));
        assert!(!flagged(
            "fn f(c: Query<(&Camera, &GlobalTransform)>,\n    Without<FrameCamera>) {}"
        ));
    }

    #[test]
    fn sim_sources_file_replaces_the_directory() {
        let root = std::env::temp_dir().join(format!("display-scan-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        // No src/game/ here: reading the directory would panic. Only the
        // listed file is scanned; the unlisted one names display state too.
        std::fs::write(
            root.join("sim.rs"),
            "fn tick() {\n    let w = display::GAME_WIDTH;\n}\n",
        )
        .unwrap();
        std::fs::write(root.join("ui.rs"), "use crate::display::GameViewport;\n").unwrap();
        std::fs::write(root.join(SIM_SOURCES_FILE), "# sim files\n\nsim.rs\n").unwrap();
        let hits = display_reads(&root);
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(hits.len(), 1, "{hits:?}");
        assert!(hits[0].contains("sim.rs:2"), "{hits:?}");
    }
}
