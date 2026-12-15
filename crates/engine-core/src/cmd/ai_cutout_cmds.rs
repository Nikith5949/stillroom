//! Remove Background (AI): the subject found by an AI model (BiRefNet lite, MIT, run by ONNX
//! Runtime, see `photocraft-ai`) turned into a layer mask, in one history step. A separate command
//! beside the classic Remove Background (`cutout_cmds`), which stays as it is: same layer rules,
//! same non-destructive result (the pixels stay; the mask hides the background, and the
//! Background layer becomes a normal layer first), but a soft AI matte that keeps hair and fur.
//! The model is downloaded by the person once; without it the command says how to get it.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use photocraft_doc::LayerMask;
use photocraft_geom::Rect;
use photocraft_color::PixelFormat;
use photocraft_raster::Surface;
use serde_json::{Value, json};

use crate::commands::{CommandSpec, layer_param};
use crate::cutout_cmds::{check, subject_area, target_new_mask};
use crate::smartselect_cmds::with_doc_sampler;
use crate::{EngineError, Result, Session};

const CMD: &str = "layer.removeBackgroundAI";

/// The message when the model is not downloaded yet.
pub const NO_MODEL: &str = "The AI background-removal model is not downloaded yet (BiRefNet lite, 224 MB). Choose Layer › Remove Background (AI), or the AI button under the image, to download it.";

fn enabled(s: &Session) -> std::result::Result<(), String> {
    let d = s.active().ok_or("no document open")?;
    check(&d.doc, crate::active_layer_of(s)?)
}

/// The model file to use: `"model"` when given, else the downloaded BiRefNet lite.
fn model(p: &Value) -> std::result::Result<PathBuf, String> {
    let path = match p.get("model").and_then(Value::as_str) {
        Some(m) => PathBuf::from(m),
        None => photocraft_ai::model_path(&photocraft_ai::BIREFNET_LITE),
    };
    if path.is_file() { Ok(path) } else { Err(NO_MODEL.to_string()) }
}

/// Below this the matte is background, above [`SOLID`] subject: the model's faint values far from
/// the subject would otherwise stretch the mask's bounds over the whole layer.
const CLEAR: f32 = 0.02;
const SOLID: f32 = 0.98;

/// The alpha matte over `area` (row-major, 0..=255): the model reads the area box-downsampled so its
/// longer side is about the model's input, and its matte is scaled back up to the area.
fn matte_bytes(alpha_small: &[f32], sw: usize, sh: usize, area: Rect) -> Vec<u8> {
    let (w, h) = (area.width() as usize, area.height() as usize);
    photocraft_ai::resize(alpha_small, sw, sh, w, h).into_iter().map(|a| if a < CLEAR { 0 } else if a > SOLID { 255 } else { (a * 255.0).round() as u8 }).collect()
}

fn run(s: &mut Session, p: &Value) -> Result<Value> {
    let id = layer_param(s, p)?;
    let doc = &s.active().ok_or(EngineError::NoDocument)?.doc;
    let layer = doc.layer(id).ok_or(EngineError::NoLayer(id))?;
    check(doc, layer).map_err(EngineError::Other)?;
    let path = model(p).map_err(EngineError::Other)?;
    let sample_all = p.get("sampleAllLayers").and_then(Value::as_bool).unwrap_or(false);
    let canvas = doc.bounds();
    let area = subject_area(layer, canvas, sample_all);
    if area.is_empty() {
        return Err(EngineError::Other("the layer is empty".into()));
    }
    let view_before = crate::channel_cmds::view_before_step(s);
    crate::jobs::edit_job_then(
        s,
        "Remove Background (AI)",
        move |doc, _, ctx| {
            let longer = area.width().max(area.height()) as usize;
            let step = longer.div_ceil(photocraft_ai::SIDE).max(1);
            let small = ctx.stage(0.05, 0.2, "Reading the layer", |_| with_doc_sampler(doc, Some(id), sample_all, |smp, _| smp.rgb_scaled(area, step)));
            if ctx.cancelled() {
                return Err(EngineError::Cancelled);
            }
            // The model runs in one call: Cancel is honoured before and after it.
            let alpha = ctx
                .stage(0.2, 0.85, "Finding the subject (AI)", |_| photocraft_ai::matte(&path, &small.px, small.w, small.h, &AtomicBool::new(false)))
                .map_err(EngineError::Other)?;
            if ctx.cancelled() {
                return Err(EngineError::Cancelled);
            }
            let bytes = ctx.stage(0.85, 0.95, "Building the mask", |_| matte_bytes(&alpha, small.w, small.h, area));
            if !bytes.iter().any(|&a| a >= 128) {
                return Err(EngineError::Other("no subject found".into()));
            }
            let mut surface = Surface::from_interleaved(PixelFormat::GRAY8, area, &bytes);
            surface.prune();
            crate::extra_cmds::background_to_layer_for_mask(doc, id);
            let mask = crate::commands::mask_at_depth(LayerMask { surface: surface.clone(), ..LayerMask::reveal_all() }, doc.depth)?;
            doc.layer_mut(id).ok_or(EngineError::NoLayer(id))?.mask = Some(mask);
            doc.selection = None;
            let b = surface.content_bounds();
            Ok([b.x0, b.y0, b.width() as i32, b.height() as i32])
        },
        move |s, bounds| {
            target_new_mask(s, id, view_before);
            Ok(json!({ "layer": id.0, "bounds": bounds, "model": photocraft_ai::BIREFNET_LITE.name }))
        },
    )
}

/// Whether the AI model is downloaded, where it goes, and its size: for the app's download prompt.
fn status(_s: &mut Session, _p: &Value) -> Result<Value> {
    let m = photocraft_ai::BIREFNET_LITE;
    Ok(json!({
        "installed": photocraft_ai::installed(&m),
        "name": m.name,
        "path": photocraft_ai::model_path(&m).display().to_string(),
        "size": m.size,
        "licence": m.licence,
    }))
}

/// Downloads the AI model as a background job (progress and Cancel in the app's job bar), checked
/// against its SHA-256 before it is installed.
fn download(s: &mut Session, _p: &Value) -> Result<Value> {
    let m = photocraft_ai::BIREFNET_LITE;
    if photocraft_ai::installed(&m) {
        return Ok(json!({ "path": photocraft_ai::model_path(&m).display().to_string(), "downloaded": false }));
    }
    crate::jobs::run(
        s,
        "Download AI Model",
        false,
        move |ctx| {
            let progress = |done: u64, total: u64| ctx.progress(done as f32 / total.max(1) as f32, "Downloading the AI model");
            photocraft_ai::download(&m, &progress, &|| ctx.cancelled()).map_err(|e| if ctx.cancelled() { EngineError::Cancelled } else { EngineError::Other(e) })
        },
        |_s, path| Ok(json!({ "path": path.display().to_string(), "downloaded": true })),
    )
}

fn always(_s: &Session) -> std::result::Result<(), String> {
    Ok(())
}

/// Remove Background (AI) and its model status.
pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec {
            id: CMD,
            label: "Remove Background (AI)",
            menu: &["Layer"],
            shortcut: None,
            params: r##"{"layer":id?,"sampleAllLayers":bool=false,"model":path?} → {layer,bounds,model} (adds a layer mask from an AI matte, BiRefNet lite; the Background becomes a normal layer; needs the model, see ai.model.status)"##,
            enabled,
            run,
            journal: true,
        },
        CommandSpec {
            id: "ai.model.download",
            label: "Download AI Model",
            menu: &[],
            shortcut: None,
            params: r##"{} → {path,downloaded} (downloads BiRefNet lite, 224 MB, MIT, for Remove Background (AI); a background job)"##,
            enabled: always,
            run: download,
            journal: false,
        },
        CommandSpec {
            id: "ai.model.status",
            label: "AI Model Status",
            menu: &[],
            shortcut: None,
            params: r##"{} → {installed,name,path,size,licence} (the AI background-removal model)"##,
            enabled: always,
            run: status,
            journal: false,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_matte_scales_to_the_area_as_bytes() {
        let bytes = matte_bytes(&[0.0, 1.0, 0.0, 1.0], 2, 2, Rect::new(10, 10, 14, 12));
        assert_eq!(bytes.len(), 8);
        assert!(bytes[0] < 64 && bytes[3] > 192, "{bytes:?}");
    }

    #[test]
    fn a_missing_model_says_how_to_get_it() {
        let e = model(&json!({"model": "D:/no/such/model.onnx"})).unwrap_err();
        assert!(e.contains("Remove Background (AI)"), "{e}");
    }

    #[test]
    fn the_status_names_the_model() {
        let mut s = Session::new();
        let v = status(&mut s, &json!({})).unwrap();
        assert_eq!(v["size"], 224_005_088u64);
        assert!(v["path"].as_str().unwrap().ends_with("birefnet-lite.onnx"));
    }
}
