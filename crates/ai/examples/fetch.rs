//! Downloads the AI background-removal model into Stillroom's models folder (or `STILLROOM_MODELS_DIR`).
//!
//!     cargo run -p photocraft-ai --example fetch

fn main() {
    let model = photocraft_ai::BIREFNET_LITE;
    if photocraft_ai::installed(&model) {
        println!("already installed: {}", photocraft_ai::model_path(&model).display());
        return;
    }
    let last = std::cell::Cell::new(0u64);
    let progress = |done: u64, total: u64| {
        let pct = done * 100 / total.max(1);
        if pct >= last.get() + 10 {
            last.set(pct);
            println!("{pct}%");
        }
    };
    match photocraft_ai::download(&model, &progress, &|| false) {
        Ok(path) => println!("installed: {}", path.display()),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
