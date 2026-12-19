//! Native smoke test. Build with cargo test -p mg-ui --test desktop_windows
//! --no-run, then run the binary under the display lock on the isolated
//! display. MG_DESKTOP_SECONDS sets how long to leave the windows up.
//! Set MG_DESKTOP_CHILDREN to 0, 1 or 2 to compare settled passes
//! under the exclusive quiet lock. The harness wakes at least once a second.
//! MG_DESKTOP_CONTINUOUS requests a redraw after every pass so the
//! frame counts can also be compared while windows are minimized.
//! MG_DESKTOP_TRACE logs logic and UI calls separately to check a window
//! that stops getting redraws while another editor still has the keys.
#[allow(dead_code, unused_imports)]
#[path = "app/common.rs"]
mod common;
#[path = "support/own_cache.rs"]
mod own_cache;
mod dialog_pattern {
    pub(crate) fn scratch(name: &str) -> String {
        name.to_owned()
    }
}
use common::*;
use std::time::{Duration, Instant};
struct Native {
    app: Moonglow,
    script: Tab,
    area: Tab,
    start: Instant,
    phase: u8,
    seconds: u64,
    children: u8,
    trace: bool,
    continuous: bool,
    frames: u64,
    settled: u64,
    work: Duration,
    last: String,
    text: String,
}
impl eframe::App for Native {
    fn logic(&mut self, _: &egui::Context, _: &mut eframe::Frame) {
        if self.trace {
            println!("logic {} {}", self.frames, self.start.elapsed().as_millis());
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        self.frames += 1;
        if self.trace {
            println!("ui {} {}", self.frames, self.start.elapsed().as_millis());
        }
        let ctx = ui.ctx().clone();
        let before = Instant::now();
        self.app.ui(ui);
        if before.duration_since(self.start).as_secs() >= 4 {
            self.work += before.elapsed();
            self.settled += 1;
        }
        if let Tab::Script(key) = self.script
            && let Some(text) = self.app.script_text(key)
            && self.text != text
        {
            println!("sample draft {text:?}");
            self.text = text;
        }
        let elapsed = self.start.elapsed();
        let n = ctx.input(|i| i.raw.viewports.len());
        let summary = ctx.input(|i| {
            format!(
                "windows={n} {:?}",
                i.raw
                    .viewports
                    .iter()
                    .map(|(id, v)| (
                        id,
                        v.native_pixels_per_point,
                        v.focused,
                        v.minimized,
                        v.inner_rect
                    ))
                    .collect::<Vec<_>>()
            )
        });
        if summary != self.last {
            println!("{summary}");
            self.last = summary;
        }
        if self.phase < self.children && elapsed.as_secs() > u64::from(self.phase) {
            let t = if self.phase == 0 { &self.script } else { &self.area };
            assert!(self.app.dock.find_tab(t).is_some());
            self.app.move_to_desktop(t.clone(), false);
            self.phase += 1;
            ctx.request_repaint();
        }
        if elapsed.as_secs() >= self.seconds {
            println!("frames={} viewports={n} elapsed={elapsed:?}", self.frames);
            if self.settled > 0 {
                println!(
                    "settled={} mean UI pass {:?} (after 4s)",
                    self.settled,
                    self.work.div_f64(self.settled as f64)
                );
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if self.continuous {
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
    }
}
fn main() {
    assert!(
        std::env::var("MOONGLOW_LOCKS_HELD").unwrap_or_default().split(',').any(|s| s == "display")
    );
    assert!(std::env::var("DISPLAY").is_ok_and(|s| s.starts_with(':') && !s.starts_with(":0")));
    let _gpu = mg_testkit::gpu::hold();
    let key = ResKey::parse("sample", ResType::NSS).unwrap();
    let user = mg_testkit::scratch_dir("desktop-user");
    let (mut app, area) = area_ui_app("desktop", "ttr01", None, 4, Some(user), &|m, _, _| {
        m.set(key, b"void main() { }\n".to_vec());
    })
    .expect("test game install");
    let script = Tab::Script(key);
    app.actions.push(mg_ui::Action::OpenTab(script.clone()));
    let mut options = eframe::NativeOptions {
        persist_window: false,
        viewport: egui::ViewportBuilder::default().with_inner_size([1100., 800.]),
        ..Default::default()
    };
    options.wgpu_options.wgpu_setup = mg_ui::graphics_setup(options.wgpu_options.wgpu_setup);
    let seconds =
        std::env::var("MG_DESKTOP_SECONDS").ok().and_then(|s| s.parse().ok()).unwrap_or(10);
    eframe::run_native(
        "Editor window test",
        options,
        Box::new(move |cc| {
            app.set_render_state(cc.wgpu_render_state.clone().unwrap());
            Ok(Box::new(Native {
                app,
                script,
                area: Tab::Area(area),
                start: Instant::now(),
                phase: 0,
                seconds,
                children: std::env::var("MG_DESKTOP_CHILDREN")
                    .ok()
                    .and_then(|s| s.parse::<u8>().ok())
                    .unwrap_or(2)
                    .min(2),
                trace: std::env::var_os("MG_DESKTOP_TRACE").is_some(),
                continuous: std::env::var_os("MG_DESKTOP_CONTINUOUS").is_some(),
                frames: 0,
                settled: 0,
                work: Duration::ZERO,
                last: String::new(),
                text: String::new(),
            }))
        }),
    )
    .unwrap();
}
