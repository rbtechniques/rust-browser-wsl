use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop};
use wry::web::WebView;

fn main() {
    let event_loop = EventLoop::new().unwrap();
    let mut webview = WebView::new(&event_loop).unwrap();

    // Load a starting page - Brave-like new tab
    webview.load_url("https://duckduckgo.com").unwrap();

    event_loop.run(move |event| {
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                window_id,
            } => {
                println!("Closing browser window...");
                std::process::exit(0);
            }
            Event::WindowEvent {
                event: WindowEvent::RedrawRequested,
                ..
            } => {
                // The webview handles its own redrawing
            }
            _ => {}
        }
        ControlFlow::Wait
    }).unwrap();
}