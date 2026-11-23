use std::{
    path::Path,
    time::{Duration, SystemTime},
};

use helix_core::diagnostic::Severity;
use helix_view::doc;

use super::*;

/// Rewrites `path` like another program would. The modification time is moved
/// forward explicitly so the change is detected even on file systems with a
/// coarse timestamp resolution.
fn change_on_disk(path: &Path, content: &str) -> anyhow::Result<()> {
    let before = std::fs::metadata(path)?.modified()?;
    std::fs::write(path, content)?;
    let file = std::fs::OpenOptions::new().write(true).open(path)?;
    file.set_modified(before.max(SystemTime::now()) + Duration::from_secs(2))?;
    Ok(())
}

fn auto_reload_config(enable: bool) -> Config {
    let mut config = test_config();
    config.editor.auto_reload.enable = enable;
    config
}

#[tokio::test(flavor = "multi_thread")]
async fn auto_reload_document_without_changes() -> anyhow::Result<()> {
    let file = helpers::temp_file_with_contents("old\n")?;
    let mut app = helpers::AppBuilder::new()
        .with_config(auto_reload_config(true))
        .with_file(file.path(), None)
        .build()?;

    change_on_disk(file.path(), "new\n")?;
    app.handle_auto_reload().await;

    test_key_sequence(
        &mut app,
        None,
        Some(&|app| {
            let doc = doc!(app.editor);
            assert_eq!(doc.text().to_string(), "new\n");
            assert!(!doc.is_modified());
            let (status, severity) = app.editor.get_status().unwrap();
            assert!(status.contains("Reloaded"), "{status}");
            assert_eq!(*severity, Severity::Info);
        }),
        false,
    )
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn auto_reload_keeps_unsaved_changes() -> anyhow::Result<()> {
    let file = helpers::temp_file_with_contents("old\n")?;
    // replacing the text marks the document as modified
    let mut app = helpers::AppBuilder::new()
        .with_config(auto_reload_config(true))
        .with_file(file.path(), None)
        .with_input_text("#[e|]#dited\n")
        .build()?;

    change_on_disk(file.path(), "new\n")?;
    app.handle_auto_reload().await;
    {
        let (status, severity) = app.editor.get_status().unwrap();
        assert!(status.contains("unsaved changes"), "{status}");
        assert_eq!(*severity, Severity::Warning);
    }

    // the same external change is only reported once
    app.editor.status_msg = None;
    app.handle_auto_reload().await;
    assert!(app.editor.get_status().is_none());

    test_key_sequence(
        &mut app,
        None,
        Some(&|app| {
            let doc = doc!(app.editor);
            assert_eq!(doc.text().to_string(), "edited\n");
            assert!(doc.is_modified());
        }),
        false,
    )
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn auto_reload_disabled() -> anyhow::Result<()> {
    let file = helpers::temp_file_with_contents("old\n")?;
    let mut app = helpers::AppBuilder::new()
        .with_config(auto_reload_config(false))
        .with_file(file.path(), None)
        .build()?;

    change_on_disk(file.path(), "new\n")?;
    app.handle_auto_reload().await;

    test_key_sequence(
        &mut app,
        None,
        Some(&|app| {
            assert_eq!(doc!(app.editor).text().to_string(), "old\n");
        }),
        false,
    )
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn auto_reload_ignores_own_writes() -> anyhow::Result<()> {
    let file = helpers::temp_file_with_contents("old\n")?;
    let mut app = helpers::AppBuilder::new()
        .with_config(auto_reload_config(true))
        .with_file(file.path(), None)
        .with_input_text("#[e|]#dited\n")
        .build()?;

    // write the document from Helix and let the save finish
    let doc_id = doc!(app.editor).id();
    app.editor.save::<std::path::PathBuf>(doc_id, None, false)?;
    helpers::run_event_loop_until_idle(&mut app).await;
    assert_eq!(app.editor.write_count, 0);

    // nothing changed outside of Helix: no reload and no warning.
    // The text set by `with_input_text` is not committed to the history so the
    // document still counts as modified; if the save looked like an external
    // change, the "unsaved changes" warning would show up here.
    app.editor.status_msg = None;
    app.handle_auto_reload().await;
    assert!(app.editor.get_status().is_none());

    test_key_sequence(
        &mut app,
        None,
        Some(&|app| {
            assert_eq!(doc!(app.editor).text().to_string(), "edited\n");
        }),
        false,
    )
    .await
}
