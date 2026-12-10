//! Typst `wasm-minimal-protocol` entrypoint for `liquid-glass`.
//!
//! Exports:
//! - `load_backdrop(img_bytes, fit_bytes)` — stateful `plugin.transition` decoder (PNG/JPEG/WebP)
//! - `load_procedural(spec_bytes)` — stateful `plugin.transition` procedural/solid/gradient backdrop
//! - `render_card(params_and_shape_bytes)` — single shape (VectorClip SVG or Raster PNG)
//! - `render_group(params_and_shapes_bytes)` — multi-shape `smin` fusion group (Raster PNG)

use lg_core::params::{BinReader, GlassParams, ShapeSpec};
use lg_core::{render_card as core_render_card, render_group as core_render_group, Backdrop, FitMode};
use std::cell::RefCell;

#[cfg(target_arch = "wasm32")]
use wasm_minimal_protocol::*;

#[cfg(target_arch = "wasm32")]
initiate_protocol!();

thread_local! {
    static LOADED_BACKDROP: RefCell<Option<Backdrop>> = const { RefCell::new(None) };
}

/// Stateful transition: decode PNG/JPEG/WebP backdrop ONCE into WASM linear memory.
/// Usage in Typst: `plugin.transition(lg.load_backdrop, img-bytes, bytes((fit-id,)))`
#[cfg_attr(target_arch = "wasm32", wasm_func)]
pub fn load_backdrop(img_bytes: &[u8], fit_bytes: &[u8]) -> Result<Vec<u8>, String> {
    let fit = FitMode::from_u8(fit_bytes.first().copied().unwrap_or(0));
    let bd = Backdrop::from_image_bytes(img_bytes, fit)?;
    LOADED_BACKDROP.with(|cell| {
        *cell.borrow_mut() = Some(bd);
    });
    Ok(Vec::new())
}

/// Stateful transition: configure a procedural/solid/gradient backdrop.
/// Usage in Typst: `plugin.transition(lg.load_procedural, spec-bytes)`
#[cfg_attr(target_arch = "wasm32", wasm_func)]
pub fn load_procedural(spec_bytes: &[u8]) -> Result<Vec<u8>, String> {
    let bd = Backdrop::from_procedural_bytes(spec_bytes)?;
    LOADED_BACKDROP.with(|cell| {
        *cell.borrow_mut() = Some(bd);
    });
    Ok(Vec::new())
}

/// Render a single glass shape using the currently loaded backdrop snapshot.
/// Input layout: 144-byte GlassParams + 25-byte ShapeSpec = 169 bytes.
#[cfg_attr(target_arch = "wasm32", wasm_func)]
pub fn render_card(payload: &[u8]) -> Result<Vec<u8>, String> {
    let mut r = BinReader::new(payload);
    let params = GlassParams::decode(&mut r)?;
    let shape = ShapeSpec::decode(&mut r)?;
    Ok(LOADED_BACKDROP.with(|cell| {
        let borrow = cell.borrow();
        core_render_card(&params, &shape, borrow.as_ref())
    }))
}

/// Render a multi-shape `smin` liquid fusion group using the currently loaded backdrop snapshot.
/// Input layout: 144-byte GlassParams + u16 shape_count (LE) + N × 25-byte ShapeSpec.
#[cfg_attr(target_arch = "wasm32", wasm_func)]
pub fn render_group(payload: &[u8]) -> Result<Vec<u8>, String> {
    let mut r = BinReader::new(payload);
    let params = GlassParams::decode(&mut r)?;
    let lo = r.read_u8()? as usize;
    let hi = r.read_u8()? as usize;
    let count = lo | (hi << 8);
    if count == 0 || count > 64 {
        return Err(format!("invalid shape count: {count} (expected 1..=64)"));
    }
    let mut shapes = Vec::with_capacity(count);
    for _ in 0..count {
        shapes.push(ShapeSpec::decode(&mut r)?);
    }
    Ok(LOADED_BACKDROP.with(|cell| {
        let borrow = cell.borrow();
        core_render_group(&params, &shapes, borrow.as_ref())
    }))
}
