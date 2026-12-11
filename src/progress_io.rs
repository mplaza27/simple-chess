//! # progress_io.rs — browser glue for "Download / Restore progress"
//!
//! Everything that touches the DOM lives here, behind `cfg(target_arch = "wasm32")`, so native
//! `cargo test` still compiles (the stubs below never run). The file format and validation are
//! pure and live in `trainer.rs` (`wrap_progress`, `unwrap_progress`).

#[cfg(target_arch = "wasm32")]
mod imp {
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::JsFuture;

    use crate::trainer::{ImportError, MAX_IMPORT_BYTES};

    /// The file chosen in a file input.
    pub type PickedFile = web_sys::File;

    /// Starts a browser download of `text` named `name`.
    pub fn download_text(name: &str, text: &str) {
        let go = || -> Option<()> {
            let parts = js_sys::Array::new();
            parts.push(&JsValue::from_str(text));
            let bag = web_sys::BlobPropertyBag::new();
            bag.set_type("application/json");
            let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &bag).ok()?;
            let url = web_sys::Url::create_object_url_with_blob(&blob).ok()?;
            let doc = web_sys::window()?.document()?;
            let a: web_sys::HtmlAnchorElement = doc.create_element("a").ok()?.dyn_into().ok()?;
            a.set_href(&url);
            a.set_download(name);
            a.click();
            let _ = web_sys::Url::revoke_object_url(&url);
            Some(())
        };
        let _ = go();
    }

    /// The first file of the `change` event's file input, if any. Also clears the input, so
    /// choosing the same file again fires `change` again.
    pub fn take_selected_file(ev: &web_sys::Event) -> Option<PickedFile> {
        let input: web_sys::HtmlInputElement = ev.target()?.dyn_into().ok()?;
        let file = input.files()?.get(0);
        input.set_value("");
        file
    }

    /// Reads the file as text. Refuses oversized files before reading them.
    pub async fn read_text(file: PickedFile) -> Result<String, ImportError> {
        if file.size() > MAX_IMPORT_BYTES as f64 {
            return Err(ImportError::TooLarge);
        }
        let v = JsFuture::from(file.text()).await.map_err(|_| ImportError::NotJson)?;
        v.as_string().ok_or(ImportError::NotJson)
    }


    /// Copies `text` to the clipboard. Uses `navigator.clipboard.writeText`; when that is missing
    /// or refuses (insecure origin, no permission) it falls back to a hidden textarea and
    /// `document.execCommand("copy")`. Returns whether either worked.
    pub async fn copy_text(text: &str) -> bool {
        use js_sys::Reflect;
        let Some(win) = web_sys::window() else { return false };
        let win_v: JsValue = win.clone().into();
        if let Ok(nav) = Reflect::get(&win_v, &JsValue::from_str("navigator")) {
            if let Ok(cb) = Reflect::get(&nav, &JsValue::from_str("clipboard")) {
                if !cb.is_undefined() && !cb.is_null() {
                    if let Ok(f) = Reflect::get(&cb, &JsValue::from_str("writeText")) {
                        if let Ok(f) = f.dyn_into::<js_sys::Function>() {
                            if let Ok(p) = f.call1(&cb, &JsValue::from_str(text)) {
                                if let Ok(p) = p.dyn_into::<js_sys::Promise>() {
                                    if JsFuture::from(p).await.is_ok() {
                                        return true;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        let go = || -> Option<bool> {
            let doc = win.document()?;
            let body = doc.body()?;
            let ta = doc.create_element("textarea").ok()?;
            ta.set_attribute("style", "position:fixed;left:-9999px;top:0;opacity:0;").ok()?;
            ta.set_attribute("readonly", "").ok()?;
            ta.set_attribute("aria-hidden", "true").ok()?;
            let tav: JsValue = ta.clone().into();
            Reflect::set(&tav, &JsValue::from_str("value"), &JsValue::from_str(text)).ok()?;
            body.append_child(&ta).ok()?;
            let sel = Reflect::get(&tav, &JsValue::from_str("select")).ok()?.dyn_into::<js_sys::Function>().ok()?;
            let _ = sel.call0(&tav);
            let dv: JsValue = doc.into();
            let exec = Reflect::get(&dv, &JsValue::from_str("execCommand")).ok()?.dyn_into::<js_sys::Function>().ok()?;
            let ok = exec.call1(&dv, &JsValue::from_str("copy")).ok()?.as_bool().unwrap_or(false);
            let _ = body.remove_child(&ta);
            Some(ok)
        };
        go().unwrap_or(false)
    }

    /// Local, human-readable date and time for a JS millisecond timestamp.
    pub fn format_time(ms: f64) -> String {
        let d = js_sys::Date::new(&JsValue::from_f64(ms));
        String::from(d.to_locale_string("default", &JsValue::UNDEFINED))
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use crate::trainer::ImportError;

    pub type PickedFile = ();

    pub fn download_text(_name: &str, _text: &str) {}

    pub fn take_selected_file(_ev: &leptos::ev::Event) -> Option<PickedFile> {
        None
    }

    pub async fn read_text(_file: PickedFile) -> Result<String, ImportError> {
        Err(ImportError::NotJson)
    }

    pub async fn copy_text(_text: &str) -> bool {
        false
    }

    pub fn format_time(ms: f64) -> String {
        format!("{ms}")
    }
}

pub use imp::*;
