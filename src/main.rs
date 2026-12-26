//! poco-link — protótipo Rust (Windows-first) sobre o scrcpy.
//!
//! Ideia honesta: reescrever o cliente inteiro em Rust NÃO acelera o
//! encode (MediaCodec no POCO) nem o decode (FFmpeg/SDL no PC) — esses
//! são os gargalos. O ganho real está em: perfil certo por uso, UHID
//! ligado sempre, janela na proporção exata (sem tarja), buffer zero
//! e diagnóstico. Este protótipo faz isso e deixa a porta aberta pra
//! um cliente nativo depois (decode via Media Foundation no Windows).
//!
//! Uso:
//!   poco-link doctor            checa adb/scrcpy/celular
//!   poco-link show [perfil]     mostra o comando gerado (não roda)
//!   poco-link run  [perfil]     roda o scrcpy com o perfil
//! Perfis: qualidade | latencia | desktop | jogo

mod dxva;
mod pacing;
mod raw_mouse;

use std::env;
use std::process::{exit, Command};

// POCO F3: 2400x1080 (20:9), 120 Hz, Snapdragon 870 / Adreno 650.
const PHONE_W: u32 = 2400;
const PHONE_H: u32 = 1080;

#[derive(Clone, Copy)]
struct Profile {
    name: &'static str,
    codec: &'static str,      // h264 = menor latência; h265 = mais qualidade/bit
    bitrate_mbps: u32,
    max_fps: u32,
    max_size: u32,            // 0 = nativo
    new_display: Option<&'static str>, // display virtual 16:9 (modo desktop)
    turn_screen_off: bool,
    audio: bool,
}

const PROFILES: &[Profile] = &[
    // Espelho fiel: nativo H.264. H.265/AV1 nao tem decode HW na GT 610/HD 2500
    // (pesquisa 2026-12-26, docs/PESQUISA.md); 16 Mbps/60fps e o teto util.
    Profile { name: "qualidade", codec: "h264", bitrate_mbps: 16, max_fps: 60,
              max_size: 0, new_display: None, turn_screen_off: false, audio: true },
    // Jogo/uso rápido: H.264 (decode mais leve na GT 610/i3), buffer 0.
    Profile { name: "latencia", codec: "h264", bitrate_mbps: 12, max_fps: 60,
              max_size: 0, new_display: None, turn_screen_off: true, audio: false },
    // Desktop de verdade: display virtual 1920x1080 16:9 — sem tarja,
    // porque a imagem NASCE 16:9 em vez de espelhar o 20:9 do celular.
    // Requer scrcpy >= 3.0 (--new-display). É aqui que o iDroid/macOS
    // deveria rodar: janela 16:9 cheia no monitor.
    Profile { name: "desktop", codec: "h264", bitrate_mbps: 16, max_fps: 60,
              max_size: 0, new_display: Some("1920x1080"), turn_screen_off: false, audio: true },
    // Jogo pesado no celular: resolução menor = encode/decode mais rápido.
    Profile { name: "jogo", codec: "h264", bitrate_mbps: 12, max_fps: 60,
              max_size: 1600, new_display: None, turn_screen_off: true, audio: false },
];

fn profile(name: &str) -> Profile {
    PROFILES.iter().find(|p| p.name == name).copied().unwrap_or_else(|| {
        eprintln!("perfil desconhecido: {name} (qualidade|latencia|desktop|jogo)");
        exit(2);
    })
}

/// Janela na proporção exata do conteúdo => zero tarja preta.
/// Monitor assumido 1920x1080; ajusta pela altura disponível.
fn window_size(p: &Profile) -> (u32, u32) {
    let (cw, ch) = match p.new_display {
        Some(_) => (1920, 1080),
        None => (PHONE_W, PHONE_H), // paisagem
    };
    let max_h = 1000u32;
    let w = cw * max_h / ch;
    if w <= 1920 { (w, max_h) } else { (1920, 1920 * ch / cw) }
}

fn build_args(p: &Profile) -> Vec<String> {
    let (ww, wh) = window_size(p);
    let mut a: Vec<String> = vec![
        format!("--video-codec={}", p.codec),
        format!("--video-bit-rate={}M", p.bitrate_mbps),
        format!("--max-fps={}", p.max_fps),
        // UHID: celular enxerga teclado/mouse físicos (kernel HID),
        // não injeção SDK. É o "como se fosse hub USB", sem root.
        "--keyboard=uhid".into(),
        "--mouse=uhid".into(),
        "--stay-awake".into(),
        // Clipboard sincronizado nos dois sentidos (copiar no PC,
        // colar no POCO e vice-versa) — comportamento "iMac".
        // (autosync já é padrão no scrcpy; não passar --no-clipboard-autosync)
        "--audio-codec=opus".into(),
        // Decode em hardware via D3D11VA/DXVA (GT 610/iGPU) quando
        // o scrcpy suporta (--hwdec, scrcpy >= 3.x/5.x). H.264 only:
        // GT 610 nao decodifica H.265 em hardware.
        "--hwdec=d3d11va".into(),
        "--print-fps".into(),
        // Buffer de vídeo zero: frame que chega é frame que mostra.
        "--video-buffer=0".into(),
        format!("--window-width={ww}"),
        format!("--window-height={wh}"),
        format!("--window-title=POCO F3 [{}]", p.name),
    ];
    if p.max_size > 0 { a.push(format!("--max-size={}", p.max_size)); }
    if let Some(d) = p.new_display { a.push(format!("--new-display={d}")); }
    if p.turn_screen_off { a.push("--turn-screen-off".into()); }
    if !p.audio { a.push("--no-audio".into()); }
    a
}

fn exe(name: &str) -> String {
    // No Windows o binário é scrcpy.exe/adb.exe ao lado do poco-link.exe.
    if cfg!(windows) { format!("{name}.exe") } else { name.into() }
}

fn run_capture(cmd: &str, args: &[&str]) -> Option<String> {
    Command::new(exe(cmd)).args(args).output().ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
}

fn doctor() {
    println!("== poco-link doctor ==");
    match run_capture("scrcpy", &["--version"]) {
        Some(v) => println!("scrcpy: {}", v.lines().next().unwrap_or("?")),
        None => println!("scrcpy: NÃO ACHADO (coloque scrcpy.exe na mesma pasta)"),
    }
    match run_capture("adb", &["devices"]) {
        Some(d) => {
            let devs: Vec<&str> = d.lines().skip(1).filter(|l| l.contains("device")).collect();
            if devs.is_empty() {
                println!("adb: nenhum celular (cabo USB + depuração USB ligada?)");
            } else {
                for l in devs { println!("adb: {l}"); }
                if let Some(m) = run_capture("adb", &["shell", "getprop", "ro.product.model"]) {
                    println!("modelo: {m}");
                }
                if let Some(s) = run_capture("adb", &["shell", "wm", "size"]) {
                    println!("tela: {s}");
                }
            }
        }
        None => println!("adb: NÃO ACHADO"),
    }
    println!("lembrete POCO/Xiaomi: ativar 'Depuração USB (configurações de segurança)'");
    println!("pra injeção SDK; com UHID (-K -M) isso nem é necessário.");
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("show");
    let prof = profile(args.get(1).map(|s| s.as_str()).unwrap_or("latencia"));
    match cmd {
        "doctor" => doctor(),
        "dxva" => {
            let r = dxva::probe();
            println!("windows={} d3d11={} h264_vld={:?}", r.platform_windows, r.d3d11_device_ok, r.h264_vld);
            println!("{}", r.note);
        }
        "selftest" => selftest(),
        "show" => {
            let a = build_args(&prof);
            println!("{} {}", exe("scrcpy"), a.join(" "));
            let bpp = prof.bitrate_mbps as f64 * 1e6
                / (PHONE_W as f64 * PHONE_H as f64 * prof.max_fps as f64);
            println!("// {} Mbps @ {}x{} {}fps = {:.3} bits/pixel (padrão scrcpy: 8 Mbps)",
                     prof.bitrate_mbps, PHONE_W, PHONE_H, prof.max_fps, bpp);
        }
        "run" => {
            let a = build_args(&prof);
            println!("rodando perfil {} ...", prof.name);
            let st = Command::new(exe("scrcpy")).args(&a).status()
                .unwrap_or_else(|e| { eprintln!("falhou ao abrir scrcpy: {e}"); exit(1); });
            exit(st.code().unwrap_or(1));
        }
        _ => { eprintln!("uso: poco-link doctor|dxva|selftest|show [perfil]|run [perfil]"); exit(2); }
    }
}

/// Prova local (sem celular): pacing descarta frame velho, mouse raw
/// fatia delta sem perder movimento. Roda em qualquer SO.
fn selftest() {
    use pacing::{FrameMeta, Pacer};
    use raw_mouse::RawMouse;
    let mut p = Pacer::for_fps(120);
    for i in 0..120u64 {
        let t = i * 8_333;
        p.push(FrameMeta { seq: i, pts_us: t, arrived_us: t });
        let _ = p.take_for_present(t + 2_000);
    }
    // rajada atrasada: 5 frames velhos de uma vez -> só o novo vive
    for i in 0..5u64 {
        p.push(FrameMeta { seq: 200 + i, pts_us: 0, arrived_us: 0 });
    }
    let presented = p.take_for_present(40_000);
    println!("pacing: recebidos={} apresentados={} substituidos={} velhos_descartados={} rajada_apresentou={}",
        p.stats.received, p.stats.presented, p.stats.dropped_replaced,
        p.stats.dropped_stale, presented.is_some());
    let mut m = RawMouse::new();
    m.set_button(0, true);
    m.add_delta(300, -260);
    m.add_wheel(-3);
    let reports = m.drain_reports();
    let sx: i32 = reports.iter().map(|r| r[1] as i8 as i32).sum();
    let sy: i32 = reports.iter().map(|r| r[2] as i8 as i32).sum();
    println!("mouse raw: {} relatorios UHID, soma dx={} dy={} (esperado 300/-260)",
        reports.len(), sx, sy);
    assert_eq!((sx, sy), (300, -260));
    println!("selftest OK");
}
