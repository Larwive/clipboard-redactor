mod clipboard;
mod config;
mod redact;
mod tray;

use tao::event::{Event, StartCause};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tray_icon::menu::MenuEvent;

enum UserEvent {
    Menu(MenuEvent),
}

fn main() {
    tracing_subscriber::fmt::init();

    // --config-path: handle and exit before any UI exists.
    if config::handle_cli_args() {
        return;
    }

    let cfg = config::load();
    tracing::info!("config loaded, version {}", cfg.version);

    #[allow(unused_mut)] // Only needed on macOS.
    let mut event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();

    #[cfg(target_os = "macos")]
    {
        use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
        event_loop.set_activation_policy(ActivationPolicy::Accessory);
    }

    // Forward tray menu clicks into the event loop so ControlFlow::Wait wakes up.
    let proxy = event_loop.create_proxy();
    MenuEvent::set_event_handler(Some(move |e| {
        let _ = proxy.send_event(UserEvent::Menu(e));
    }));

    let mut tray = None;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            // Create the icon once the loop is running (required on macOS).
            Event::NewEvents(StartCause::Init) => {
                tray = Some(tray::create_tray_icon());
            }
            Event::UserEvent(UserEvent::Menu(e)) => {
                if let Some((_, ids)) = &tray {
                    if e.id == ids.open_config {
                        config::open_config_folder();
                    } else if e.id == ids.quit {
                        tray = None;
                        *control_flow = ControlFlow::Exit;
                    }
                }
            }
            _ => {}
        }
    });
}