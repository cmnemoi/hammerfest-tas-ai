use ruffle_core::backend::{locale::DeterministicLocaleBackend, navigator::NullExecutor, log::LogBackend};
use ruffle_core::events::{KeyDescriptor, KeyLocation, LogicalKey, MouseButton, NamedKey, PhysicalKey};
use ruffle_core::{FloatDuration, Player, PlayerBuilder, PlayerEvent, TAS_CLOCK_MS};
use std::{sync::{Arc, Mutex, atomic::Ordering}, time::{Duration, Instant}};

/// A third of the time went to the allocator of the system.
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

mod nav;
struct Log;
impl LogBackend for Log {
    fn avm_trace(&self, m: &str) { eprintln!("trace: {m}"); }
    fn avm_warning(&self, _: &str) {}
}
const MILLISECONDS_PER_FRAME: f64 = 25.0;
struct G {
    p: Arc<Mutex<Player>>,
    ex: NullExecutor,
    f: u32,
    /// How much the clock of the game advances at each frame.
    milliseconds_of_this_frame: f64,
    clock: f64,
}
fn k(c: char) -> KeyDescriptor {
    let (l, p) = match c {
        'L' => (LogicalKey::Named(NamedKey::ArrowLeft), PhysicalKey::ArrowLeft),
        'R' => (LogicalKey::Named(NamedKey::ArrowRight), PhysicalKey::ArrowRight),
        'U' => (LogicalKey::Named(NamedKey::ArrowUp), PhysicalKey::ArrowUp),
        'D' => (LogicalKey::Named(NamedKey::ArrowDown), PhysicalKey::ArrowDown),
        'X' => (LogicalKey::Character('x'), PhysicalKey::KeyX),
        'C' => (LogicalKey::Character('c'), PhysicalKey::KeyC),
        'P' => (LogicalKey::Character('p'), PhysicalKey::KeyP),
        'E' => (LogicalKey::Named(NamedKey::Enter), PhysicalKey::Enter),
        'K' => (LogicalKey::Character('k'), PhysicalKey::KeyK),
        'T' => (LogicalKey::Character('t'), PhysicalKey::KeyT),
        _ => (LogicalKey::Character(' '), PhysicalKey::Space),
    };
    KeyDescriptor { physical_key: p, logical_key: l, key_location: KeyLocation::Standard }
}
impl G {
    fn new(swf: &str, us: i64, gfx: bool) -> G {
        let ex = NullExecutor::new();
        let nav = nav::Nav { root: swf.into(), sp: ex.spawner() };
        let data = std::fs::read(format!("{swf}/assets/loader.swf")).unwrap();
        let mut movie = ruffle_core::tag_utils::SwfMovieData::from_data(&data, format!("{}/assets/loader.swf", nav::HOST), None, None).unwrap();
        let ps: std::collections::BTreeMap<String, String> = serde_json::from_slice(&std::fs::read(format!("{swf}/params.json")).unwrap()).unwrap();
        movie.append_parameters(ps);
        let t = chrono::DateTime::from_timestamp_micros(us).unwrap().fixed_offset();
        let mut pb = PlayerBuilder::new().with_viewport_dimensions(420, 520, 1.0);
        if gfx {
            use ruffle_render_wgpu::{backend::*, descriptors::Descriptors, target::TextureTarget, wgpu};
            let inst = create_wgpu_instance(wgpu::Backends::VULKAN, wgpu::BackendOptions::default(), None);
            let (ad, de, qu) = futures::executor::block_on(request_adapter_and_device(wgpu::Backends::VULKAN, &inst, None, wgpu::PowerPreference::None)).map_err(|e| e.to_string()).unwrap();
            let d = Arc::new(Descriptors::new(inst, ad, de, qu));
            let t = TextureTarget::new(&d.device, (420, 520)).map_err(|e| e.to_string()).unwrap();
            pb = pb.with_renderer(WgpuRenderBackend::new(d, t).map_err(|e| e.to_string()).unwrap());
        }
        let p = pb.with_log(Log).with_navigator(nav)
            .with_locale(DeterministicLocaleBackend::new(t))
            .with_max_execution_duration(Duration::from_secs(300))
            .with_load_behavior(ruffle_core::LoadBehavior::Blocking)
            .with_external_interface(Box::new(nav::Ext)).with_movie(movie).with_autoplay(true).build();
        G { p, ex, f: 0, milliseconds_of_this_frame: MILLISECONDS_PER_FRAME, clock: 0.0 }
    }
    fn step(&mut self) {
        self.f += 1;
        self.clock += self.milliseconds_of_this_frame;
        let clock_of_ruffle = self.clock as u64 as u32; // It goes back to 0 after 2^32 ms, which are 50 days.
        TAS_CLOCK_MS.store(clock_of_ruffle, Ordering::Relaxed);
        self.p.lock().unwrap().tick(FloatDuration::from_millis(MILLISECONDS_PER_FRAME));
        self.ex.run();
    }
    fn shot(&self, f: &str) {
        use ruffle_render_wgpu::{backend::WgpuRenderBackend, target::TextureTarget};
        let mut p = self.p.lock().unwrap();
        p.render();
        let r = <dyn std::any::Any>::downcast_mut::<WgpuRenderBackend<TextureTarget>>(p.renderer_mut()).unwrap();
        r.capture_frame().unwrap().save(f).unwrap();
    }
    /// Calls a method of the game, such as `...::goto` with `13`.
    fn call(&self, map: &std::collections::HashMap<String, String>, path: &str, numbers: &str) -> String {
        let numbers: Vec<f64> = numbers.split(',').filter(|n| !n.is_empty()).map(|n| n.parse().unwrap()).collect();
        self.p.lock().unwrap().tas_call(&tree::path(map, path), &numbers)
    }
    fn get(&self, s: &str) -> String { self.p.lock().unwrap().tas_get(s) }
    fn ev(&self, e: PlayerEvent) { self.p.lock().unwrap().handle_event(e); }
    fn key(&self, c: char, down: bool) {
        self.ev(if down { PlayerEvent::KeyDown { key: k(c) } } else { PlayerEvent::KeyUp { key: k(c) } });
    }
    fn click(&self, x: f64, y: f64) {
        self.ev(PlayerEvent::MouseMove { x, y });
        self.ev(PlayerEvent::MouseDown { x, y, button: MouseButton::Left, index: None });
        self.ev(PlayerEvent::MouseUp { x, y, button: MouseButton::Left });
    }
}
mod tree;
fn main() {
    tracing_subscriber::fmt().with_max_level(tracing_subscriber::filter::LevelFilter::ERROR).with_writer(std::io::stderr).init();
    // args: www us gfx script...  script: N=step N, cX,Y=click, +K/-K=key, ?path=query, !file=screenshot, =path=numbers calls a method
    let a: Vec<String> = std::env::args().collect();
    let mut g = G::new(&a[1], a[2].parse().unwrap(), a[3] == "1");
    let map: std::collections::HashMap<String, String> = serde_json::from_slice(&std::fs::read(format!("{}/../map.json", a[1])).unwrap()).unwrap();
    if a[4] == "tree" { return tree::serve(g, &map, &a[5..]); }
    for t in &a[4..] {
        let r = &t[1..];
        match t.as_bytes()[0] {
            b'+' => r.chars().for_each(|c| g.key(c, true)),
            b'-' => r.chars().for_each(|c| g.key(c, false)),
            b'c' => { let (x, y) = r.split_once(',').unwrap(); g.click(x.parse().unwrap(), y.parse().unwrap()); }
            b'?' => { let q: Vec<&str> = r.split("::").map(|x| map.get(x).map(|s| s.as_str()).unwrap_or(x)).collect(); println!("[{}] {r} = {}", g.f, g.get(&q.join("\t"))); }
            b'!' => g.shot(r),
            b'=' => { let (path, numbers) = r.split_once('=').unwrap(); println!("[{}] {r} = {}", g.f, g.call(&map, path, numbers)); }
            _ => { let t0 = Instant::now(); let n: u32 = t.parse().unwrap(); for _ in 0..n { g.step(); } eprintln!("[{}] {n} frames in {:?}", g.f, t0.elapsed()); }
        }
    }
}
