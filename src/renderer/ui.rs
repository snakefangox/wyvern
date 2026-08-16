use std::sync::Arc;

use cosmic_text::{fontdb, Attrs, Buffer, Color, FontSystem, Metrics, Shaping, SwashCache};
use taffy::prelude::*;
use winit::dpi::PhysicalSize;

use crate::renderer::{Mesh, MeshBuilder};

#[derive(Debug)]
pub struct UIRenderer {
    font_system: FontSystem,
    swash_cache: SwashCache,
    metrics: Metrics,
    tree: TaffyTree<Node>,
    root: NodeId,
}

#[derive(Debug)]
pub struct Node {
    buffer: Buffer,
    background: Option<Color>,
}

impl UIRenderer {
    pub fn new() -> Self {
        let font_system = FontSystem::new_with_fonts(vec![fontdb::Source::Binary(Arc::new(
            include_bytes!("../../assets/JetBrainsMonoNerdFont.ttf"),
        ))]);
        let swash_cache = SwashCache::new();
        let metrics = Metrics::new(16.0, 18.0);

        let mut tree = TaffyTree::new();
        let root = tree
            .new_leaf(Style {
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                ..Default::default()
            })
            .expect("Root to create");

        Self {
            font_system,
            swash_cache,
            metrics,
            tree,
            root,
        }
    }

    pub fn add_node(&mut self, style: Style, background: Option<Color>, text: &str) {
        let mut buffer = Buffer::new(&mut self.font_system, self.metrics);
        buffer.set_wrap(cosmic_text::Wrap::WordOrGlyph);
        buffer.set_ellipsize(cosmic_text::Ellipsize::None);

        let mut node = Node { buffer, background };
        node.set_text(text);

        let n = self.tree.new_leaf_with_context(style, node).unwrap();
        self.tree.add_child(self.root, n).unwrap();
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        self.tree
            .set_style(
                self.root,
                Style {
                    size: Size {
                        width: length(size.width as f32),
                        height: length(size.height as f32),
                    },
                    ..Default::default()
                },
            )
            .unwrap();
    }

    pub fn set_font_size(&mut self, size: f32) {
        self.metrics.font_size = size;
        self.metrics.line_height = size + (size / 8.0);
    }

    pub fn draw_text(&mut self, device: &wgpu::Device, size: PhysicalSize<u32>) -> Mesh {
        self.tree
            .compute_layout_with_measure(
                self.root,
                Size::max_content(),
                // TODO: Make this better
                |known_dimensions, _available_space, _node_id, _node_context, _style| {
                    if let Size {
                        width: Some(width),
                        height: Some(height),
                    } = known_dimensions
                    {
                        return Size { width, height };
                    }

                    return Size { width: 100.0, height: 100.0 }
                },
            )
            .unwrap();
        let mut mesh = MeshBuilder::new(size);
        let mut nodes: Vec<(u32, NodeId)> = self
            .tree
            .children(self.root)
            .unwrap()
            .into_iter()
            .map(|n| (0, n))
            .collect();

        while let Some((depth, node)) = nodes.pop() {
            nodes.extend(
                self.tree
                    .children(node)
                    .unwrap()
                    .into_iter()
                    .map(|n| (depth + 1, n)),
            );

            let layout = self.tree.get_final_layout(node);
            if let Some(ctx) = self.tree.get_node_context_mut(node) {
                ctx.draw_text(
                    depth,
                    layout,
                    &mut self.font_system,
                    &mut self.swash_cache,
                    &mut mesh,
                );
            }
        }

        mesh.build(device)
    }

    pub fn should_redraw(&self) -> bool {
        // self.tree.
        true
    }
}

impl Node {
    pub fn set_text(&mut self, text: &str) {
        let attrs = Attrs::new().family(cosmic_text::Family::Name("JetBrains Mono"));

        self.buffer.set_text(
            text,
            &attrs,
            Shaping::Advanced,
            Some(cosmic_text::Align::Left),
        );
    }

    pub fn draw_text(
        &mut self,
        depth: u32,
        layout: Layout,
        font_system: &mut FontSystem,
        swash_cache: &mut SwashCache,
        mesh: &mut MeshBuilder,
    ) {
        self.buffer.set_size(
            Some(layout.content_box_width()),
            Some(layout.content_box_height()),
        );

        let mut buffer = self.buffer.borrow_with(font_system);
        let text_color = Color::rgb(0xFF, 0xFF, 0xFF);
        let pos_x = layout.content_box_x();
        let pos_y = layout.content_box_y();
        let depth = -(depth as f32);

        // TODO: Figure out why this needs to happen before text
        if let Some(bg) = self.background {
            let bg = wgpu::Color {
                r: bg.r() as f64 / 256.0,
                g: bg.g() as f64 / 256.0,
                b: bg.b() as f64 / 256.0,
                a: bg.a() as f64 / 256.0,
            };
            mesh.add_quad(
                pos_x,
                pos_y,
                depth + 0.2,
                layout.content_box_width(),
                layout.content_box_height(),
                bg,
            );
        }

        buffer
            .draw(swash_cache, text_color, |x, y, w, h, color| {
                let color = wgpu::Color {
                    r: color.r() as f64 / 256.0,
                    g: color.g() as f64 / 256.0,
                    b: color.b() as f64 / 256.0,
                    a: color.a() as f64 / 256.0,
                };
                mesh.add_quad(
                    x as f32 + pos_x,
                    y as f32 + pos_y,
                    depth,
                    w as f32,
                    h as f32,
                    color,
                );
            });
    }

    pub fn should_redraw(&self) -> bool {
        self.buffer.redraw()
    }
}