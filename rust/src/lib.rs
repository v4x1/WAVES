use mystify_audio::{local, playback::Player};
use rust_glass::prelude::*;
use rust_glass::widgets::text_edit::TextEdit;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, TryRecvError};
use std::time::{Duration, Instant, SystemTime};

#[derive(Default)]
struct Waves {
    songs: Vec<PathBuf>,
    scanned: Option<Instant>,
    tab: usize,
    query: String,
    now: Option<usize>,
    player: Option<Player>,
    paused: bool,
    loading: Option<mpsc::Receiver<Result<(Vec<f32>, u32, u16), String>>>,
    error: String,
}

fn scan(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        let ext = path.extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase();
        if path.is_dir() {
            scan(&path, out);
        } else if ["mp3", "m4a", "flac", "ogg", "wav"].contains(&ext.as_str()) {
            out.push(path);
        }
    }
}

fn title(path: &Path) -> String {
    path.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}

fn modified(path: &Path) -> SystemTime {
    path.metadata().and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH)
}

impl Waves {
    fn play(&mut self, index: usize) {
        let path = self.songs[index].clone();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let decoded = local::decode_file(&path).map(|a| (a.samples, a.sample_rate, a.channels));
            let _ = tx.send(decoded);
        });
        self.player = None;
        self.now = Some(index);
        self.paused = false;
        self.error.clear();
        self.loading = Some(rx);
    }

    fn next(&mut self) {
        if let Some(i) = self.now {
            self.play((i + 1) % self.songs.len());
        }
    }

    fn tick(&mut self, ctx: &mut Context) {
        if self.songs.is_empty() {
            if self.scanned.is_none_or(|t| t.elapsed() > Duration::from_secs(2)) {
                for dir in ["/storage/emulated/0/Music", "/storage/emulated/0/Download"] {
                    scan(Path::new(dir), &mut self.songs);
                }
                self.songs.sort_by_key(|p| title(p).to_lowercase());
                self.scanned = Some(Instant::now());
            }
            ctx.request_repaint_after(Duration::from_secs(2));
        }
        if let Some(rx) = &self.loading {
            match rx.try_recv() {
                Ok(result) => {
                    match result.and_then(|(s, rate, ch)| Player::play(&s, rate, ch)) {
                        Ok(player) => self.player = Some(player),
                        Err(e) => self.error = e,
                    }
                    self.loading = None;
                }
                Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(100)),
                Err(TryRecvError::Disconnected) => self.loading = None,
            }
        }
        if self.player.as_ref().is_some_and(|p| p.is_finished()) {
            self.next();
        }
        if self.player.is_some() {
            ctx.request_repaint_after(Duration::from_millis(500));
        }
    }
}

impl App for Waves {
    fn setup(&mut self, ctx: &mut Context) {
        ctx.set_theme(Theme::dark());
    }

    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        self.tick(ctx);
        let screen = ctx.screen;
        let (w, h) = (screen.width(), screen.height());
        let back = ctx.layer(Id::new("backdrop"), Order::Background);
        ctx.painter(back, screen).gradient(screen, 0.0, Color::hex(0x33213f), Color::hex(0x0b1423), vec2(0.0, 1.0));

        let mut chosen = None;
        region(ctx, "page", rect(16.0, 48.0, w - 32.0, h - 48.0), |ui| {
            ui.heading(["Recently added", "Library", "Search"][self.tab]);
            if self.tab == 2 {
                ui.add(TextEdit::new(&mut self.query).hint("Search your music"));
            }
            if self.songs.is_empty() {
                ui.label("No songs found in Music or Download. Allow audio access and add some files.");
            }
            let mut shown: Vec<usize> = (0..self.songs.len()).collect();
            if self.tab == 0 {
                shown.sort_by_cached_key(|&i| std::cmp::Reverse(modified(&self.songs[i])));
                shown.truncate(20);
            } else if self.tab == 2 {
                let q = self.query.to_lowercase();
                shown.retain(|&i| title(&self.songs[i]).to_lowercase().contains(&q));
            }
            ScrollArea::new().show(ui, |ui| {
                for i in shown {
                    if ui.button(&title(&self.songs[i])).clicked() {
                        chosen = Some(i);
                    }
                }
                ui.space(220.0);
            });
        });
        if let Some(i) = chosen {
            self.play(i);
        }

        if let Some(i) = self.now {
            Panel::new("mini", rect(12.0, h - 208.0, w - 24.0, 72.0)).show(ctx, |ui| {
                let name = if self.error.is_empty() { title(&self.songs[i]) } else { self.error.clone() };
                ui.label(&name);
                ui.horizontal(|ui| {
                    if ui.button(if self.paused { "Play" } else { "Pause" }).clicked() {
                        if let Some(p) = &self.player {
                            if self.paused { p.resume() } else { p.pause() }
                            self.paused = !self.paused;
                        }
                    }
                    if ui.button("Next").clicked() {
                        self.next();
                    }
                });
            });
        }
        let tabs = [(Icon::Home, "Home"), (Icon::Library, "Library"), (Icon::Search, "Search")];
        TabBar::new(&mut self.tab, &tabs).show_at(ctx, Id::new("tabs"), vec2(w / 2.0, h - 96.0));
    }
}

#[unsafe(no_mangle)]
fn android_main(app: rust_glass::winit::platform::android::activity::AndroidApp) {
    let _ = rust_glass::app::ANDROID_APP.set(app);
    let options = Options { title: "Waves".into(), ..Default::default() };
    std::panic::set_hook(Box::new(|p| log(&p.to_string())));
    if let Err(e) = rust_glass::run(options, Waves::default()) {
        log(&e);
    }
}

#[link(name = "log")]
unsafe extern "C" {
    fn __android_log_write(priority: i32, tag: *const u8, text: *const u8) -> i32;
}

fn log(text: &str) {
    let text = format!("{}\0", text.replace('\0', " "));
    unsafe { __android_log_write(6, b"waves\0".as_ptr(), text.as_ptr()) };
}
