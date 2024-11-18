use cosmic_text::{Attrs, Buffer, Color, FontSystem, Metrics, Shaping, SwashCache};
use winit::dpi::PhysicalSize;

use crate::render::{Mesh, MeshBuilder};

#[derive(Debug)]
pub struct TextRenderer {
    font_system: FontSystem,
    swash_cache: SwashCache,
    metrics: Metrics,
}

impl TextRenderer {
    pub fn new() -> Self {
        let font_system = FontSystem::new();
        let swash_cache = SwashCache::new();
        let metrics = Metrics::new(16.0, 18.0);

        Self {
            font_system,
            swash_cache,
            metrics,
        }
    }

    pub fn draw_text(
        &mut self,
        device: &wgpu::Device,
        size: PhysicalSize<u32>,
        text: &str,
    ) -> Mesh {
        let mut buffer = Buffer::new(&mut self.font_system, self.metrics);
        let mut buffer = buffer.borrow_with(&mut self.font_system);
        buffer.set_size(Some(size.width as f32), Some(size.height as f32));

        let attrs = Attrs::new().family(cosmic_text::Family::Name("JetBrains Mono"));
        buffer.set_text(text, attrs, Shaping::Advanced);
        buffer.shape_until_scroll(true);
        let text_color = Color::rgb(0xFF, 0xFF, 0xFF);
        let width = size.width as f32 / 2.0;
        let height = size.height as f32 / 2.0;

        let mut mesh = MeshBuilder::default();
        buffer.draw(&mut self.swash_cache, text_color, |x, y, w, h, color| {
            let x = (x as f32 / width) - 1.0;
            let y = 1.0 - (y as f32 / height);
            let w = w as f32 / width;
            let h = h as f32 / height;
            let color = wgpu::Color {
                r: color.r() as f64 / 256.0,
                g: color.g() as f64 / 256.0,
                b: color.b() as f64 / 256.0,
                a: color.a() as f64 / 256.0,
            };
            mesh.add_quad(x, y, w, h, color);
        });

        mesh.build(device)
    }
}
