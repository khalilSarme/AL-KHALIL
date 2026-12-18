//! AL KHALIL Manager — Rust/WASM PWA.
//!
//! `model` is pure logic (native `cargo test`); `app` + `github` are the
//! browser-only Yew UI and GitHub Contents API client.

mod model;

#[cfg(target_arch = "wasm32")]
mod app;
#[cfg(target_arch = "wasm32")]
mod github;

#[cfg(target_arch = "wasm32")]
fn main() {
    let document = web_sys::window()
        .and_then(|w| w.document())
        .expect("browser document");
    let root = document
        .get_element_by_id("app")
        .expect("#app mount point in index.html");
    yew::Renderer::<app::App>::with_root(root).render();
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    // Native binary exists only so `cargo test` can exercise `model`.
    println!("al-khalil-manager is a WebAssembly PWA; build it with `trunk build --release`.");
}
