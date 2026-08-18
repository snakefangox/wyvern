use cosmic_text::Color;
use taffy::{Rect, Style};
use tokio::runtime::Runtime;
use winit::{
    application::ApplicationHandler,
    event::{ElementState, KeyEvent, WindowEvent},
    event_loop::ActiveEventLoop,
    keyboard::Key,
    window::{Icon, Window, WindowId},
};

use crate::{engine::WyvEngine, renderer::RenderState, WyvError};

pub struct WyvernApp<'a> {
    state: Option<RenderState<'a>>,
    runtime: Runtime,
    engine: WyvEngine,
}

impl<'a> WyvernApp<'a> {
    pub fn new() -> Result<Self, WyvError> {
        Ok(Self {
            state: None,
            runtime: Runtime::new()?,
            engine: WyvEngine::new()?,
        })
    }
    pub fn state(&mut self) -> &mut RenderState<'a> {
        self.state.as_mut().expect("render state should be present")
    }
}

impl<'a> ApplicationHandler for WyvernApp<'a> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window = event_loop
            .create_window(
                Window::default_attributes()
                    .with_title("Wyvern")
                    .with_window_icon(Some(
                        Icon::from_rgba(include_bytes!("../assets/icon.rgba").to_vec(), 16, 16)
                            .unwrap(),
                    )),
            )
            .unwrap();
        self.state = Some(self.runtime.block_on(RenderState::new(window)));
        self.state().ui_renderer_mut().add_node(
            Style {
                flex_grow: 1.0,
                margin: Rect::length(16.),
                ..Default::default()
            },
            Some(Color::rgb(69, 34, 109)),
            "Hello!\nGod fucking damn it that's sick!\nArg => String\na1 == a2\n\u{f0c5}",
        );
        eat_err(self.engine.init());
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let window = self.state().window();

        if window.id() == window_id {
            match event {
                WindowEvent::CloseRequested => {
                    event_loop.exit();
                }
                WindowEvent::Resized(physical_size) => {
                    self.state().resize(physical_size);
                }
                WindowEvent::KeyboardInput {
                    device_id: _,
                    event,
                    is_synthetic: _,
                } => self.handle_key_event(event),
                WindowEvent::RedrawRequested => {
                    self.state().render();
                }
                _ => {}
            }
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if self.state().should_redraw() {
            self.state().window().request_redraw();
        }
    }
}

impl<'a> WyvernApp<'a> {
    pub fn handle_key_event(&mut self, event: KeyEvent) {
        if event.state == ElementState::Pressed {
            match event.logical_key {
                Key::Character(c) => {
                    if let Some(e) = self.engine.emit("key", c.to_string()).err() {
                        tracing::warn!("Error on key: {e}")
                    }
                }
                Key::Named(_) | Key::Unidentified(_) | Key::Dead(_) => (),
            }
        }
    }
}

fn eat_err<E: Into<WyvError>>(r: Result<(), E>) {
    match r {
        Ok(_) => (),
        Err(e) => tracing::error!("{:#}", e.into()),
    }
}
