mod render;
mod text;

use render::RenderState;
use tracing_subscriber::filter::LevelFilter;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Icon, Window, WindowId},
};

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(LevelFilter::INFO)
        .init();

    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Wait);

    let mut app = WyvApp::default();
    event_loop.run_app(&mut app)?;

    Ok(())
}

#[derive(Default)]
struct WyvApp<'a> {
    state: Option<RenderState<'a>>,
}

impl<'a> ApplicationHandler for WyvApp<'a> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window = event_loop
            .create_window(
                Window::default_attributes()
                    .with_title("Wyv")
                    .with_window_icon(Some(
                        Icon::from_rgba(include_bytes!("icon.rgba").to_vec(), 16, 16).unwrap(),
                    )),
            )
            .unwrap();
        self.state = Some(smol::block_on(RenderState::new(window)));
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let window = self.state.as_ref().unwrap().window();

        if window.id() == window_id {
            match event {
                WindowEvent::CloseRequested => {
                    event_loop.exit();
                }
                WindowEvent::Resized(physical_size) => {
                    self.state.as_mut().unwrap().resize(physical_size);
                }
                WindowEvent::RedrawRequested => {
                    self.state.as_mut().unwrap().draw_text("Hello!\nGod fucking damn it that's sick!\nArg => String\na1 == a2");
                    if let Err(e) = self.state.as_mut().unwrap().render() {
                        tracing::error!("Render error: {:?}", e);
                    }
                }
                _ => {}
            }
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        let window = self.state.as_ref().unwrap().window();
        window.request_redraw();
    }
}
