//! The DOM handles only canvas sizing, gestures and frame scheduling.
use crate::{
    gpu::{Gpu, Renderer, extent},
    model::Polytope,
    starlight::Starlight,
};
use glam::vec2;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

#[wasm_bindgen]
pub struct Sky {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
    model: Polytope,
    animation: Starlight,
}

#[wasm_bindgen]
pub async fn start(canvas: HtmlCanvasElement, seed: u32) -> Result<Sky, JsValue> {
    std::panic::set_hook(Box::new(|msg| {
        web_sys::console::error_1(&msg.to_string().into())
    }));
    let instance = wgpu::util::new_instance_with_webgpu_detection(
        wgpu::InstanceDescriptor::new_without_display_handle(),
    )
    .await;
    let (w, h) = (canvas.width().max(1), canvas.height().max(1));
    let surface = instance
        .create_surface(wgpu::SurfaceTarget::Canvas(canvas))
        .map_err(|e| JsValue::from_str(&e.to_string()))?;
    let gpu = Gpu::new(&instance, &surface).await;
    let config = surface
        .get_default_config(&gpu.adapter, w, h)
        .ok_or_else(|| JsValue::from_str("This browser cannot configure the canvas"))?;
    surface.configure(&gpu.device, &config);
    let renderer = Renderer::new(gpu, extent(w, h), config.format);
    Ok(Sky {
        surface,
        config,
        renderer,
        model: Polytope::new(),
        animation: Starlight::new(seed),
    })
}

#[wasm_bindgen]
impl Sky {
    pub fn trigger(&mut self) {
        self.animation.trigger();
    }

    pub fn frame(&mut self, dt: f32, width: u32, height: u32) -> Result<(), JsValue> {
        use wgpu::CurrentSurfaceTexture::*;
        if width == 0 || height == 0 {
            return Ok(());
        }
        if (width, height) != (self.config.width, self.config.height) {
            self.config.width = width;
            self.config.height = height;
            self.surface
                .configure(&self.renderer.gpu.device, &self.config);
            self.renderer.resize(extent(width, height));
        }
        let (texture, refresh) = match self.surface.get_current_texture() {
            Success(t) => (t, false),
            Suboptimal(t) => (t, true),
            Timeout | Occluded => return Ok(()),
            Outdated => {
                self.surface
                    .configure(&self.renderer.gpu.device, &self.config);
                return Ok(());
            }
            Lost | Validation => return Err(JsValue::from_str("The canvas context was lost")),
        };
        self.animation.tick(dt.clamp(0., 0.10));
        let dst = texture.texture.create_view(&Default::default());
        let (view, frame, material) = self
            .animation
            .compose(vec2(width as f32, height as f32), &self.model);
        self.renderer.render(&dst, view, material, &frame);
        self.renderer.gpu.queue.present(texture);
        if refresh {
            self.surface
                .configure(&self.renderer.gpu.device, &self.config);
        }
        Ok(())
    }
}
