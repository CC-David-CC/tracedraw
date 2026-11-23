//! The editor side of the WebOS Files bridge.

use crate::{Shell, app::App};
use std::cell::{Cell, RefCell};
use wasm_bindgen::prelude::*;

thread_local! {
    static HOSTED: bool = web_sys::window()
        .and_then(|window| window.location().search().ok())
        .is_some_and(|search| search == "?webos");
    static RUNNER: RefCell<Option<eframe::WebRunner>> = const { RefCell::new(None) };
    static FILE_REQUEST: Cell<Option<&'static str>> = const { Cell::new(None) };
}

pub(crate) fn enabled() -> bool {
    HOSTED.with(|hosted| *hosted)
}

pub(crate) fn connect(runner: eframe::WebRunner) {
    if enabled() {
        RUNNER.with(|slot| *slot.borrow_mut() = Some(runner));
    }
}

pub(crate) fn request_file(action: &'static str) -> bool {
    if enabled() {
        FILE_REQUEST.with(|request| request.set(Some(action)));
        return true;
    }
    false
}

fn with_editor<T>(edit: impl FnOnce(&mut App) -> T) -> Option<T> {
    RUNNER.with(|slot| {
        let runner = slot.borrow();
        let mut shell = runner.as_ref()?.app_mut::<Shell>()?;
        shell.app.as_mut().map(edit)
    })
}

#[wasm_bindgen]
pub fn workspace_ready() -> bool {
    with_editor(|_| ()).is_some()
}

#[wasm_bindgen]
pub fn take_file_request() -> Option<String> {
    FILE_REQUEST.with(|request| request.take().map(str::to_owned))
}

#[wasm_bindgen]
pub fn project_identity() -> Option<String> {
    with_editor(|app| {
        app.has_document()
            .then(|| app.engine.instance().to_string())
    })
    .flatten()
}

#[wasm_bindgen]
pub fn project_dirty() -> bool {
    with_editor(|app| app.has_unsaved()).unwrap_or(false)
}

fn revision(app: &App) -> String {
    format!("{}:{}", app.engine.instance(), app.engine.revision())
}

#[wasm_bindgen]
pub fn open_project(_name: &str, bytes: &[u8]) -> bool {
    use tracedraw_core::{Document, document};

    let Ok(json) = document::tdraw_text(bytes) else {
        return false;
    };
    let version = document::tdraw_text_version(&json).min(document::TDRAW_FORMAT_VERSION);
    let Ok(document) = Document::from_json(&json) else {
        return false;
    };
    let opened = with_editor(|app| {
        app.open_document(document, None);
        app.tdraw_version = Some(version);
        app.check_missing_fonts();
    })
    .is_some();
    crate::web::request_repaint();
    opened
}

#[wasm_bindgen]
pub fn project_snapshot() -> Result<js_sys::Object, JsValue> {
    let (bytes, revision) = with_editor(|app| {
        if !app.has_document() {
            return Err(JsValue::from_str("Create or open a drawing first."));
        }
        app.end_transient_editing();
        let mut bytes = Vec::new();
        app.write_tdraw_for_save(&mut bytes)
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        Ok((bytes, revision(app)))
    })
    .ok_or_else(|| JsValue::from_str("TraceDraw is starting."))??;

    let snapshot = js_sys::Object::new();
    js_sys::Reflect::set(
        &snapshot,
        &"bytes".into(),
        &js_sys::Uint8Array::from(bytes.as_slice()),
    )?;
    js_sys::Reflect::set(&snapshot, &"revision".into(), &revision.into())?;
    Ok(snapshot)
}

#[wasm_bindgen]
pub fn project_saved(saved_revision: &str, _name: &str) -> bool {
    let saved = with_editor(|app| {
        if revision(app) != saved_revision {
            return false;
        }
        app.engine.mark_saved();
        true
    })
    .unwrap_or(false);
    crate::web::request_repaint();
    saved
}
