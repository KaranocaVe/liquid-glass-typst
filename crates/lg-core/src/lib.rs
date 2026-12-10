//! Pure-Rust optical engine porting Apple Liquid Glass (liquid-glass-studio)
//! for Typst WASM and native rendering.

pub mod backdrop;
pub mod blur;
pub mod color;
pub mod geometry;
pub mod params;
pub mod png_fast;
pub mod renderer;

pub use backdrop::{Backdrop, BackdropSource, FitMode, GradientStop};
pub use params::{EdgeMode, GlassParams, ShapeKind, ShapeSpec};
pub use renderer::{render_card, render_group};
