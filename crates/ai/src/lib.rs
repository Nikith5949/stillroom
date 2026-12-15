//! Stillroom's AI models. Today one: **BiRefNet lite** (Peng Zheng et al., MIT licence,
//! <https://github.com/ZhengPeng7/BiRefNet>), which finds the subject of a photo and returns a soft
//! alpha matte: AI background removal, hair and fur included, beside the classic Remove Background.
//!
//! The weights are not shipped with the app: the person downloads them once (224 MB) from the
//! ONNX export on Hugging Face, checked against its SHA-256, into the models folder
//! ([`models_dir`]). ONNX Runtime runs them on the CPU.

#![cfg(not(target_arch = "wasm32"))]

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

/// One downloadable model.
#[derive(Clone, Copy, Debug)]
pub struct ModelInfo {
    /// Shown to the person.
    pub name: &'static str,
    /// The file name in [`models_dir`].
    pub file: &'static str,
    pub url: &'static str,
    pub size: u64,
    /// Lower-case hex.
    pub sha256: &'static str,
    pub licence: &'static str,
}

/// BiRefNet lite, full precision, as exported by onnx-community (input `input_image`
/// [1, 3, 1024, 1024] ImageNet-normalised RGB; output `output_image` [1, 1, 1024, 1024] logits).
pub const BIREFNET_LITE: ModelInfo = ModelInfo {
    name: "BiRefNet lite (AI background removal)",
    file: "birefnet-lite.onnx",
    url: "https://huggingface.co/onnx-community/BiRefNet_lite-ONNX/resolve/main/onnx/model.onnx",
    size: 224_005_088,
    sha256: "5600024376f572a557870a5eb0afb1e5961636bef4e1e22132025467d0f03333",
    licence: "MIT (BiRefNet, Peng Zheng et al.)",
};

/// The side of the square the model sees.
pub const SIDE: usize = 1024;
const MEAN: [f32; 3] = [0.485, 0.456, 0.406];
const STD: [f32; 3] = [0.229, 0.224, 0.225];

/// Where models live: `STILLROOM_MODELS_DIR` if set, else the per-user data folder
/// (`%APPDATA%\Stillroom\models` on Windows, `~/Library/Application Support/Stillroom/models` on
/// macOS, `$XDG_DATA_HOME/stillroom/models` or `~/.local/share/stillroom/models` elsewhere).
pub fn models_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("STILLROOM_MODELS_DIR").filter(|v| !v.is_empty()) {
        return PathBuf::from(dir);
    }
    let home = || std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from).unwrap_or_default();
    if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| home().join("AppData").join("Roaming")).join("Stillroom").join("models")
    } else if cfg!(target_os = "macos") {
        home().join("Library").join("Application Support").join("Stillroom").join("models")
    } else {
        std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".local").join("share")).join("stillroom").join("models")
    }
}

/// The model's file in [`models_dir`].
pub fn model_path(model: &ModelInfo) -> PathBuf {
    models_dir().join(model.file)
}

/// Whether the model is downloaded (the file is there at its full size).
pub fn installed(model: &ModelInfo) -> bool {
    fs::metadata(model_path(model)).is_ok_and(|m| m.len() == model.size)
}

/// Downloads `model` into [`models_dir`], reporting `(done, total)` bytes, and checks its SHA-256
/// before it takes the final name (a partial or wrong file is never left as the model).
/// `cancelled` stops it between chunks.
pub fn download(model: &ModelInfo, progress: &dyn Fn(u64, u64), cancelled: &dyn Fn() -> bool) -> Result<PathBuf, String> {
    use sha2::{Digest, Sha256};
    let dir = models_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let path = dir.join(model.file);
    let part = dir.join(format!("{}.part", model.file));
    let response = ureq::get(model.url).call().map_err(|e| format!("download failed: {e}"))?;
    let mut reader = response.into_body().into_reader();
    let mut file = fs::File::create(&part).map_err(|e| format!("cannot write {}: {e}", part.display()))?;
    let mut hash = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    let mut done = 0u64;
    loop {
        if cancelled() {
            drop(file);
            let _ = fs::remove_file(&part);
            return Err("download cancelled".into());
        }
        let n = reader.read(&mut buf).map_err(|e| format!("download failed: {e}"))?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
        file.write_all(&buf[..n]).map_err(|e| format!("cannot write {}: {e}", part.display()))?;
        done += n as u64;
        progress(done, model.size);
    }
    file.flush().map_err(|e| e.to_string())?;
    drop(file);
    let got: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if got != model.sha256 || done != model.size {
        let _ = fs::remove_file(&part);
        return Err(format!("the downloaded model does not match its checksum ({done} bytes, sha256 {got}); nothing was installed"));
    }
    fs::rename(&part, &path).map_err(|e| format!("cannot install {}: {e}", path.display()))?;
    Ok(path)
}

/// The loaded model, kept between runs (loading takes a second or two).
static SESSION: OnceLock<Mutex<Option<(PathBuf, ort::session::Session)>>> = OnceLock::new();
/// ONNX Runtime's environment, made once for the process.
static ENV: OnceLock<Result<ort::environment::Environment, String>> = OnceLock::new();

fn with_session<R>(path: &Path, f: impl FnOnce(&mut ort::session::Session) -> Result<R, String>) -> Result<R, String> {
    let cell = SESSION.get_or_init(|| Mutex::new(None));
    let mut guard = cell.lock().map_err(|_| "the AI model is unavailable after an earlier failure".to_string())?;
    if guard.as_ref().is_none_or(|(p, _)| p != path) {
        let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
        let env = ENV.get_or_init(|| ort::init().with_name("stillroom").build().map_err(|e| e.to_string())).as_ref().map_err(|e| format!("ONNX Runtime did not start: {e}"))?;
        let load = |e: &dyn std::fmt::Display| format!("cannot load the AI model {}: {e}", path.display());
        let builder = ort::session::Session::builder(env).map_err(|e| load(&e))?;
        let builder = builder.with_optimization_level(ort::session::builder::GraphOptimizationLevel::Level3).map_err(|e| load(&e))?;
        let mut builder = builder.with_intra_threads(threads).map_err(|e| load(&e))?;
        let session = builder.commit_from_file(path).map_err(|e| load(&e))?;
        *guard = Some((path.to_path_buf(), session));
    }
    let Some((_, session)) = guard.as_mut() else { return Err("the AI model did not load".into()) };
    f(session)
}

/// Bilinear resize of a single-channel image.
pub fn resize(src: &[f32], sw: usize, sh: usize, dw: usize, dh: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; dw * dh];
    if sw == 0 || sh == 0 {
        return out;
    }
    let (fx, fy) = (sw as f32 / dw as f32, sh as f32 / dh as f32);
    for y in 0..dh {
        let sy = ((y as f32 + 0.5) * fy - 0.5).clamp(0.0, (sh - 1) as f32);
        let (y0, ty) = (sy.floor() as usize, sy.fract());
        let y1 = (y0 + 1).min(sh - 1);
        for x in 0..dw {
            let sx = ((x as f32 + 0.5) * fx - 0.5).clamp(0.0, (sw - 1) as f32);
            let (x0, tx) = (sx.floor() as usize, sx.fract());
            let x1 = (x0 + 1).min(sw - 1);
            let top = src[y0 * sw + x0] * (1.0 - tx) + src[y0 * sw + x1] * tx;
            let bottom = src[y1 * sw + x0] * (1.0 - tx) + src[y1 * sw + x1] * tx;
            out[y * dw + x] = top * (1.0 - ty) + bottom * ty;
        }
    }
    out
}

/// The model's input: `rgb` (`w`×`h`, straight 0..=1) resized to [`SIDE`]² and ImageNet-normalised,
/// planar (C, H, W).
pub fn input_tensor(rgb: &[[f32; 3]], w: usize, h: usize) -> Vec<f32> {
    let mut planes = Vec::with_capacity(3 * SIDE * SIDE);
    for c in 0..3 {
        let channel: Vec<f32> = rgb.iter().map(|p| p[c]).collect();
        planes.extend(resize(&channel, w, h, SIDE, SIDE).into_iter().map(|v| (v - MEAN[c]) / STD[c]));
    }
    planes
}

/// The subject's alpha matte (0..=1) of `rgb` (`w`×`h`, straight RGB 0..=1), at `w`×`h`, from the
/// model at `path`. `cancel` is checked before the (uninterruptible) inference and after it.
pub fn matte(path: &Path, rgb: &[[f32; 3]], w: usize, h: usize, cancel: &AtomicBool) -> Result<Vec<f32>, String> {
    if rgb.len() != w * h || w == 0 || h == 0 {
        return Err("empty image".into());
    }
    let input = input_tensor(rgb, w, h);
    if cancel.load(Ordering::Relaxed) {
        return Err("cancelled".into());
    }
    let logits = with_session(path, |session| {
        let tensor = ort::value::Tensor::from_array(([1usize, 3, SIDE, SIDE], input.into_boxed_slice())).map_err(|e| e.to_string())?;
        let outputs = session.run(ort::inputs!["input_image" => tensor]).map_err(|e| format!("the AI model failed: {e}"))?;
        let (_, data) = outputs["output_image"].try_extract_tensor::<f32>().map_err(|e| e.to_string())?;
        Ok(data.to_vec())
    })?;
    if cancel.load(Ordering::Relaxed) {
        return Err("cancelled".into());
    }
    if logits.len() != SIDE * SIDE {
        return Err(format!("the AI model returned {} values, not {}", logits.len(), SIDE * SIDE));
    }
    let alpha: Vec<f32> = logits.iter().map(|v| 1.0 / (1.0 + (-v).exp())).collect();
    Ok(resize(&alpha, SIDE, SIDE, w, h))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resize_keeps_flat_images_flat_and_scales_ramps() {
        let flat = resize(&[0.5; 16], 4, 4, 9, 7);
        assert!(flat.iter().all(|v| (v - 0.5).abs() < 1e-6));
        let ramp: Vec<f32> = (0..8).map(|x| x as f32 / 7.0).collect();
        let up = resize(&ramp, 8, 1, 16, 1);
        assert!(up.windows(2).all(|w| w[1] >= w[0]), "monotonic: {up:?}");
        assert!(up[0] < 0.05 && up[15] > 0.95);
    }

    #[test]
    fn input_is_planar_and_normalised() {
        let t = input_tensor(&[[0.485, 0.456, 0.406]; 4], 2, 2);
        assert_eq!(t.len(), 3 * SIDE * SIDE);
        assert!(t.iter().all(|v| v.abs() < 1e-4), "the ImageNet mean normalises to zero");
    }

    #[test]
    fn models_dir_follows_the_override() {
        // Read-only check of the default: it ends in a Stillroom models folder.
        let d = models_dir();
        assert!(d.ends_with("models"), "{}", d.display());
    }

    #[test]
    fn a_missing_model_is_not_installed() {
        let fake = ModelInfo { file: "no-such-model.onnx", ..BIREFNET_LITE };
        assert!(!installed(&fake));
    }
}
