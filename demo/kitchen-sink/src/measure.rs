//! A measurement for a report, only when the person asks for it. "Measure" in the Mac app starts the app again; from
//! then until it is closed it records every two seconds what it drew, why, and what that cost, in `logs/` beside the
//! app. Nothing leaves the computer, and without "Measure" nothing is written.
//!
//! - `frames.jsonl`: Rune's own frame log, one line for each frame with its reasons
//! - `samples.jsonl`: two seconds each, with the page, frames, input, GPU, CPU and memory
//! - `summary.md`: both by page, at rest and in use
//! - `gpu-check.txt`: the lines of `ioreg` that the GPU values come from
//! - `kitchen-sink-….zip`: these four files in one, for sending

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::{Read as _, Seek as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use rune::{El, Tx, col, row, text};
use rune_json::Value;
use rune_kit::*;
use rune_theme_projectious::TextSize;

use crate::{G, explorer};

/// The folder of this session.
const FOLDER: &str = "KITCHEN_SINK_LOG";
const FRAMES: &str = "RUNE_FRAME_LOG";
/// What the person had set before the restart.
const LOOK: &str = "KITCHEN_SINK_LOOK";
const EVERY: Duration = Duration::from_secs(2);
/// Older sessions go when a new one starts.
const SESSIONS: usize = 5;
/// The frame log starts again at this size, so that a forgotten window does not fill the disk.
const MOST_BYTES: u64 = 200 << 20;

fn folder() -> Option<&'static Path> {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| std::env::var_os(FOLDER).map(PathBuf::from)).as_deref()
}

pub fn on() -> bool {
    folder().is_some()
}

/// `…/logs` beside the app bundle that this program is in.
fn logs_beside(program: &Path) -> Option<PathBuf> {
    let app = program.ancestors().find(|path| path.extension().is_some_and(|end| end == "app"))?;
    Some(app.parent()?.join("logs"))
}

/// Where a measurement of this program goes. `None` outside an app bundle: there is no "Measure" then.
fn logs() -> Option<&'static Path> {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| logs_beside(&std::env::current_exe().ok()?)).as_deref()
}

/// Makes the folder of a session and starts the program again in its place, with the variables that switch the
/// recording on: Rune reads its own from the environment, once, before the first frame. Only returns if it fails.
#[cfg(unix)]
fn restart(logs: &Path, look: &str) -> std::io::Error {
    use std::os::unix::process::CommandExt as _;
    let session = || {
        let now = Command::new("/bin/date").arg("+%Y-%m-%d_%H-%M-%S").output()?;
        let session = logs.join(String::from_utf8_lossy(&now.stdout).trim());
        std::fs::create_dir_all(&session)?;
        remove_old(logs)?;
        Ok((std::env::current_exe()?, session))
    };
    match session() {
        Ok((program, session)) => recording(&program, &session, look).exec(),
        Err(error) => error,
    }
}

#[cfg(not(unix))]
fn restart(_: &Path, _: &str) -> std::io::Error {
    std::io::ErrorKind::Unsupported.into()
}

fn recording(program: &Path, session: &Path, look: &str) -> Command {
    let mut command = Command::new(program);
    command.env(FOLDER, session).env(FRAMES, session.join("frames.jsonl")).env(LOOK, look);
    command
}

/// What the person has set, in words for [`resume`].
fn look(s: &G) -> String {
    let p = &s.preferences;
    let mut words = vec![format!("zoom={}", s.zoom), format!("appearance={}", s.appearance.index())];
    for (name, on) in [
        ("neutral", s.neutral),
        ("compare", s.compare),
        ("loose", p.loose_text_spacing),
        ("underlined", p.underlined_links),
    ] {
        words.extend(on.then(|| name.to_owned()));
    }
    for (name, on) in
        [("contrast", p.high_contrast), ("motion", p.reduced_motion), ("transparency", p.reduced_transparency)]
    {
        words.extend(on.map(|on| format!("{name}={on}")));
    }
    let size = TextSize::all().iter().position(|size| Some(*size) == p.text_size);
    words.extend(size.map(|size| format!("text={size}")));
    words.join(" ")
}

/// Sets the look from before the restart and begins the guided run.
fn resume(s: &mut G, look: &str) {
    let p = &mut s.preferences;
    for word in look.split_whitespace() {
        let (name, value) = word.split_once('=').unwrap_or((word, ""));
        match name {
            "zoom" => s.zoom = value.parse().unwrap_or(s.zoom),
            "appearance" => s.appearance = explorer::Appearance::from_index(value.parse().unwrap_or_default()),
            "neutral" => s.neutral = true,
            "compare" => s.compare = true,
            "loose" => p.loose_text_spacing = true,
            "underlined" => p.underlined_links = true,
            "contrast" => p.high_contrast = value.parse().ok(),
            "motion" => p.reduced_motion = value.parse().ok(),
            "transparency" => p.reduced_transparency = value.parse().ok(),
            "text" => p.text_size = value.parse().ok().and_then(|n: usize| TextSize::all().get(n)).copied(),
            _ => {}
        }
    }
    begin(s, 0.0);
}

/// Goes on where "Measure" has started the program again. At any other start it does nothing.
pub fn prepare(s: &mut G) {
    if on()
        && let Ok(look) = std::env::var(LOOK)
    {
        resume(s, &look);
    }
}

/// Whether `name` is one that [`restart`] gives, such as `2026-12-24_22-15-03`.
fn is_session(name: &str) -> bool {
    name.len() == 19
        && name
            .bytes()
            .zip(b"0000-00-00_00-00-00")
            .all(|(is, like)| if *like == b'0' { is.is_ascii_digit() } else { is == *like })
}

fn remove_old(logs: &Path) -> std::io::Result<()> {
    let mut sessions: Vec<PathBuf> = std::fs::read_dir(logs)?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.is_dir() && path.file_name().and_then(|name| name.to_str()).is_some_and(is_session))
        .collect();
    sessions.sort();
    let extra = sessions.len().saturating_sub(SESSIONS);
    sessions.iter().take(extra).try_for_each(std::fs::remove_dir_all)
}

const FILES: [&str; 4] = ["summary.md", "samples.jsonl", "frames.jsonl", "gpu-check.txt"];

/// Puts the files of the session into one ZIP file beside them, for sending. A later call brings it up to date.
/// `scripts/demo-macos.sh` does the same once the window is closed.
fn pack(folder: &Path) -> std::io::Result<()> {
    let session = folder.file_name().unwrap_or_default().to_string_lossy();
    let files = FILES.iter().filter(|name| folder.join(name).is_file());
    let output = Command::new("/usr/bin/zip")
        .current_dir(folder)
        .args(["-q", "-X", &format!("kitchen-sink-{session}.zip")])
        .args(files)
        .output()?;
    if output.status.success() {
        return Ok(());
    }
    Err(std::io::Error::other(format!("zip: {}", String::from_utf8_lossy(&output.stderr).trim())))
}

/// What the window tells the thread that writes.
struct Now {
    page: &'static str,
    window: String,
    marks: u32,
    marked: bool,
    guided: bool,
    /// The ZIP file is wanted.
    pack: bool,
}

static NOW: Mutex<Now> =
    Mutex::new(Now { page: "", window: String::new(), marks: 0, marked: false, guided: false, pack: false });

fn now() -> std::sync::MutexGuard<'static, Now> {
    NOW.lock().unwrap_or_else(|broken| broken.into_inner())
}

pub fn page(id: &'static str, size: (f32, f32)) {
    if on() {
        let mut now = now();
        now.page = id;
        now.window = format!("{:.0} × {:.0} points", size.0, size.1);
    }
}

/// GPU time by process, in nanoseconds since each began, and the load of the whole GPU in percent.
#[derive(Default, Debug, PartialEq)]
struct Gpu {
    app: Option<u64>,
    window_server: Option<u64>,
    all: Option<u64>,
    load: Option<u64>,
}

/// The number after `key=` in the output of `ioreg`.
fn number(line: &str, key: &str) -> Option<u64> {
    let rest = &line[line.find(key)? + key.len()..];
    let digits = rest.trim_start_matches([' ', '=']);
    let end = digits.find(|c: char| !c.is_ascii_digit()).unwrap_or(digits.len());
    digits[..end].parse().ok()
}

/// Reads `ioreg -l -r -c IOAccelerator`: the GPU and below it every program that uses it.
fn read_gpu(output: &str, pid: u32) -> Gpu {
    fn add(sum: &mut Option<u64>, time: u64) {
        *sum = Some(sum.unwrap_or(0) + time);
    }
    let mut gpu = Gpu::default();
    let mut owner: Option<(u32, bool)> = None;
    let mut time: Option<u64> = None;
    // A last heading ends the last entry.
    for line in output.lines().chain(["+-o"]) {
        if line.contains("+-o") {
            if let Some(time) = time.take() {
                add(&mut gpu.all, time);
                match owner {
                    Some((id, _)) if id == pid => add(&mut gpu.app, time),
                    Some((_, true)) => add(&mut gpu.window_server, time),
                    _ => {}
                }
            }
            owner = None;
        } else if line.contains("\"PerformanceStatistics\"") {
            gpu.load = number(line, "\"Device Utilization %\"").or(gpu.load);
        } else if line.contains("\"IOUserClientCreator\"") {
            owner = number(line, "\"pid ").map(|id| (id as u32, line.contains("WindowServer")));
        } else if line.contains("\"AppUsage\"") {
            let key = "\"accumulatedGPUTime\"";
            let times = line.match_indices(key).filter_map(|(at, _)| number(&line[at..], key));
            time = times.reduce(|a, b| a + b);
        }
    }
    gpu
}

fn ioreg() -> Option<String> {
    let output = Command::new("/usr/sbin/ioreg").args(["-l", "-r", "-w", "0", "-c", "IOAccelerator"]).output().ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The lines behind the GPU values, without the names of other programs.
fn gpu_lines(output: &str, pid: u32) -> String {
    let own = format!("\"pid {pid},");
    let mut kept = String::new();
    for entry in output.split("+-o") {
        let ours = entry.contains(&own);
        for line in entry.lines() {
            let line = line.trim_start_matches([' ', '|']);
            if line.starts_with("\"PerformanceStatistics\"")
                || ours && (line.starts_with("\"AppUsage\"") || line.starts_with("\"IOUserClientCreator\""))
            {
                kept.push_str(line);
                kept.push('\n');
            }
        }
    }
    kept
}

/// Frames of one sample, and how many of them had each reason.
#[derive(Default, Debug)]
struct Frames {
    count: u64,
    inputs: u64,
    reasons: BTreeMap<String, u32>,
}

/// Reads lines of Rune's frame log.
fn read_frames(lines: &str) -> Frames {
    let mut frames = Frames::default();
    for line in lines.lines() {
        let Ok(frame) = rune_json::parse_owned(line) else { continue };
        frames.count += 1;
        frames.inputs += frame.get("inputs").and_then(Value::as_u64).unwrap_or(0);
        let mut count = |reason: String| *frames.reasons.entry(reason).or_default() += 1;
        for key in ["why", "next", "loops", "asked", "wakers"] {
            for name in frame.get(key).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
                let name = name.rsplit_once("crates/").map_or(name, |(_, path)| path);
                count(format!("{key} {name}"));
            }
        }
        match frame.get("whole").and_then(Value::as_str) {
            Some(why) => count(format!("whole window {why}")),
            None if frame.get("damage").is_none_or(|area| area.as_array().is_none()) => count("whole window".into()),
            None => count("part of the window".into()),
        }
    }
    frames
}

/// The frame log since the last look, without a line that is still being written.
fn new_lines(file: &mut std::fs::File, at: &mut u64) -> std::io::Result<String> {
    file.seek(std::io::SeekFrom::Start(*at))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    let end = bytes.iter().rposition(|byte| *byte == b'\n').map_or(0, |last| last + 1);
    bytes.truncate(end);
    *at += end as u64;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// Sums of samples. GPU and CPU are in percent, each with its number of samples.
#[derive(Default)]
struct Sum {
    seconds: f64,
    frames: u64,
    shares: [(f64, u32); 5],
    reasons: BTreeMap<String, u32>,
}

/// This app, the system's window server, all programs, the whole GPU as macOS states it, and the CPU.
type Shares = [Option<f64>; 5];

impl Sum {
    fn add(&mut self, seconds: f64, frames: &Frames, shares: &Shares) {
        self.seconds += seconds;
        self.frames += frames.count;
        for (sum, share) in self.shares.iter_mut().zip(shares) {
            if let Some(share) = share {
                *sum = (sum.0 + share, sum.1 + 1);
            }
        }
        for (reason, count) in &frames.reasons {
            *self.reasons.entry(reason.clone()).or_default() += count;
        }
    }

    fn row(&self, page: &str) -> String {
        let mut row = format!("| {page} | {:.0} | {:.1} |", self.seconds, self.frames as f64 / self.seconds.max(0.001));
        for (sum, count) in self.shares {
            let cell = if count == 0 { " – |".into() } else { format!(" {:.1} |", sum / f64::from(count)) };
            row.push_str(&cell);
        }
        row
    }
}

#[derive(Default)]
struct Summary {
    rest: BTreeMap<&'static str, Sum>,
    used: BTreeMap<&'static str, Sum>,
}

impl Summary {
    fn text(&self, window: &str) -> String {
        let commit = option_env!("KITCHEN_SINK_COMMIT").unwrap_or("unknown");
        let mut out = format!("kitchen sink measurement, commit {commit}, window {window}\n");
        for (title, pages) in [("At rest: no input for four seconds", &self.rest), ("In use", &self.used)] {
            let _ = write!(
                out,
                "\n{title}. Averages; GPU and CPU in percent.\n\n\
                 | Page | Seconds | Frames/s | GPU app | GPU window server | GPU all programs | GPU load | CPU app |\n\
                 |---|---|---|---|---|---|---|---|\n"
            );
            for (page, sum) in pages {
                let _ = writeln!(out, "{}", sum.row(page));
            }
        }
        out.push_str("\nWhy frames were drawn at rest:\n\n");
        for (page, sum) in self.rest.iter().filter(|(_, sum)| sum.frames > 0) {
            let mut reasons: Vec<_> = sum.reasons.iter().collect();
            reasons.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
            let reasons: Vec<String> =
                reasons.iter().take(10).map(|(reason, count)| format!("{reason} ({count})")).collect();
            let _ = writeln!(out, "- {page}, {} frames: {}", sum.frames, reasons.join(", "));
        }
        out
    }
}

/// The share of `seconds` that a growing time of nanoseconds took, in percent.
fn share(before: Option<u64>, after: Option<u64>, seconds: f64) -> Option<f64> {
    Some(after?.checked_sub(before?)? as f64 / 1e7 / seconds)
}

fn rounded(value: Option<f64>) -> Value {
    value.map_or(Value::Null, |value| rune_json::json!((value * 10.0).round() / 10.0))
}

fn record(folder: &Path, every: Duration, turns: u64) -> std::io::Result<()> {
    let pid = std::process::id();
    let mut samples = std::fs::File::create(folder.join("samples.jsonl"))?;
    let mut check = std::fs::File::create(folder.join("gpu-check.txt"))?;
    let log = folder.join("frames.jsonl");
    let start = Instant::now();
    let cpu = || procwatch::usage().cpu_time.map(|time| time.as_nanos() as u64);
    let (mut file, mut at, mut kept_from) = (None, 0, 0);
    let mut summary = Summary::default();
    let (mut last, mut last_gpu, mut last_cpu) = (start, Gpu::default(), cpu());
    let (mut last_page, mut was_quiet) = ("", false);
    for turn in 0..turns {
        std::thread::sleep(every);
        let output = ioreg().unwrap_or_default();
        // The times belong to this moment, not to the end of the work below.
        let (time, gpu, cpu) = (Instant::now(), read_gpu(&output, pid), cpu());
        let seconds = (time - last).as_secs_f64();
        if turn < 3 {
            writeln!(check, "after {:.1} s, process {pid}\n{}", (time - start).as_secs_f64(), gpu_lines(&output, pid))?;
        }
        if file.is_none() {
            file = std::fs::File::open(&log).ok();
        }
        let lines = file.as_mut().map(|file| new_lines(file, &mut at)).transpose()?.unwrap_or_default();
        let frames = read_frames(&lines);
        if at - kept_from > MOST_BYTES {
            // Rune goes on writing where it was, so the place to read from stays right.
            std::fs::OpenOptions::new().write(true).open(&log)?.set_len(0)?;
            kept_from = at;
        }
        let (page, window, mark, marks, guided, wanted) = {
            let mut now = now();
            (
                now.page,
                now.window.clone(),
                std::mem::take(&mut now.marked),
                now.marks,
                now.guided,
                std::mem::take(&mut now.pack),
            )
        };
        let shares: Shares = [
            share(last_gpu.app, gpu.app, seconds),
            share(last_gpu.window_server, gpu.window_server, seconds),
            share(last_gpu.all, gpu.all, seconds),
            gpu.load.map(|load| load as f64),
            share(last_cpu, cpu, seconds),
        ];
        let quiet = frames.inputs == 0 && page == last_page;
        let rest = quiet && was_quiet;
        let pages = if rest { &mut summary.rest } else { &mut summary.used };
        pages.entry(page).or_default().add(seconds, &frames, &shares);
        let [app, window_server, all, load, cpu_share] = shares.map(rounded);
        let line = rune_json::json!({
            "second": rounded(Some((time - start).as_secs_f64())), "page": page, "rest": rest, "guided": guided,
            "frames": frames.count, "inputs": frames.inputs,
            "gpu_app": app, "gpu_window_server": window_server, "gpu_all_programs": all, "gpu_load": load, "cpu_app": cpu_share,
            "memory_mb": procwatch::memory_usage().footprint.map(|bytes| bytes >> 20),
            "mark": mark.then_some(marks),
        });
        writeln!(samples, "{line}")?;
        std::fs::write(folder.join("summary.md"), summary.text(&window))?;
        if wanted && let Err(error) = pack(folder) {
            eprintln!("no ZIP file: {error}");
        }
        (last, last_gpu, last_cpu) = (time, gpu, cpu);
        (last_page, was_quiet) = (page, quiet);
    }
    Ok(())
}

pub fn start(_: &rune::WindowHandle) {
    static STARTED: OnceLock<()> = OnceLock::new();
    let Some(folder) = folder() else { return };
    if STARTED.set(()).is_ok() {
        std::thread::spawn(|| {
            if let Err(error) = record(folder, EVERY, u64::MAX) {
                eprintln!("the measurement ended: {error}");
            }
        });
    }
}

/// The guided run: opens these pages one after the other, while nobody touches the computer.
pub const PAGES: [&str; 10] = [
    "index",
    "page-buttons",
    "page-text-fields",
    "page-cards",
    "page-dashboard",
    "page-charts",
    "page-tables",
    "page-diagrams",
    "page-images",
    "page-progress",
];
const STAY: f64 = 12.0;

/// The place of the next page, and when it opens.
pub struct Run {
    next: usize,
    due: f64,
}

fn begin(s: &mut G, now: f64) {
    s.run = Some(Run { next: 0, due: now });
    self::now().guided = true;
}

/// Starts or stops the guided run. The first one starts the program again, because it does not record yet.
fn measure(s: &mut G, tx: &mut Tx) {
    if on() {
        toggle_run(s, tx);
    } else if let Some(logs) = logs() {
        let error = restart(logs, &look(s));
        s.notes.tell("The measurement does not start", &error.to_string(), tx);
    }
}

pub fn toggle_run(s: &mut G, tx: &mut Tx) {
    if s.run.take().is_some() {
        now().guided = false;
        s.notes.tell("Measurement stopped", "What it recorded so far is kept.", tx);
    } else {
        begin(s, tx.clock());
        tick(s, tx.clock(), tx);
    }
}

/// Opens the next page when its time has come.
pub fn tick(s: &mut G, time: f64, tx: &mut Tx) -> bool {
    let Some(Run { next, .. }) = s.run.as_ref().filter(|run| run.due <= time + 1e-6) else { return false };
    let next = *next;
    if let Some(page) = PAGES.get(next) {
        explorer::select_story(s, page);
        let due = time.max(tx.clock()) + STAY;
        tx.wake_at(due);
        s.run = Some(Run { next: next + 1, due });
        if next == 0 {
            s.notes.tell("Measurement runs", "Please do not touch the mouse or keyboard for two minutes.", tx);
        }
    } else {
        s.run = None;
        {
            let mut now = now();
            now.guided = false;
            now.pack = true;
        }
        explorer::select_story(s, "index");
        s.notes.tell("Measurement is done", "\"Logs\" shows the report, also as one ZIP file.", tx);
    }
    true
}

fn mark(s: &mut G, tx: &mut Tx) {
    let number = {
        let mut now = now();
        now.marks += 1;
        now.marked = true;
        now.marks
    };
    s.notes.tell(&format!("Mark {number} is set"), "The log shows this moment.", tx);
}

/// The controls below the navigation, only in the Mac app. Before a measurement there is "Measure" alone.
pub fn controls(s: &G, k: &Kit) -> Option<El> {
    let small = |label: &str| Button::new(label).variant(ButtonVariant::Outline).control_size(ControlSize::Small);
    let titled = |title: &str, buttons: El| {
        let title = text(title.to_owned()).font(k.ty.text_small).color(k.c.text_muted).wrap();
        col().w_full().gap(8.0).child(title).child(buttons)
    };
    let Some(folder) = folder() else {
        logs()?;
        let button = small("Measure").on_press(measure).build(k).key("measure-run");
        return Some(titled("Restarts and records for a report", row().child(button)));
    };
    let buttons = row()
        .gap(8.0)
        .child(small(if s.run.is_some() { "Stop" } else { "Measure" }).on_press(measure).build(k).key("measure-run"))
        .child(small("Mark").on_press(mark).build(k).key("measure-mark"))
        .child(
            small("Logs")
                .on_press(move |s: &mut G, tx: &mut Tx| {
                    now().pack = true;
                    if Command::new("/usr/bin/open").arg(folder).spawn().is_err() {
                        s.notes.tell("The folder does not open", &folder.display().to_string(), tx);
                    }
                })
                .build(k)
                .key("measure-logs"),
        );
    Some(titled("Recording until you close the window", buttons))
}

#[cfg(test)]
mod tests {
    use super::*;

    const IOREG: &str = r#"
+-o AGXAcceleratorG14G  <class AGXAcceleratorG14G, id 0x1, registered, matched, active, busy 0, retain 90>
  | {
  |   "PerformanceStatistics" = {"In use system memory"=7,"Tiler Utilization %"=40,"Device Utilization %"=52,"Renderer Utilization %"=50}
  | }
  +-o AGXDeviceUserClient  <class AGXDeviceUserClient, id 0x2, !registered, !matched, active, busy 0, retain 6>
  |   {
  |     "IOUserClientCreator" = "pid 401, WindowServer"
  |     "AppUsage" = ({"API"="Metal","lastSubmittedTime"=9,"accumulatedGPUTime"=1000})
  |   }
  +-o AGXDeviceUserClient  <class AGXDeviceUserClient, id 0x3, !registered, !matched, active, busy 0, retain 6>
  |   {
  |     "AppUsage" = ({"API"="Metal","accumulatedGPUTime"=30},{"accumulatedGPUTime"=4,"API"="Metal"})
  |     "IOUserClientCreator" = "pid 77, kitchen-sink"
  |   }
  +-o AGXDeviceUserClient  <class AGXDeviceUserClient, id 0x4, !registered, !matched, active, busy 0, retain 6>
      {
        "IOUserClientCreator" = "pid 770, Secret Program"
        "AppUsage" = ({"API"="Metal","accumulatedGPUTime"=500})
      }
"#;

    #[test]
    fn gpu_time_belongs_to_its_program() {
        let gpu = read_gpu(IOREG, 77);
        assert_eq!(gpu, Gpu { app: Some(34), window_server: Some(1000), all: Some(1534), load: Some(52) });
        assert_eq!(read_gpu("", 77), Gpu::default());
        let kept = gpu_lines(IOREG, 77);
        assert!(kept.contains("kitchen-sink") && kept.contains("Device Utilization"), "{kept}");
        assert!(!kept.contains("Secret") && !kept.contains("500"), "{kept}");
    }

    const LOG: &str = concat!(
        r#"{"t":1,"inputs":2,"why":["input"],"next":["motion"],"loops":[],"asked":["/x/crates/rune-host/src/a.rs:7"],"wakers":[],"damage":[[0,0,9,9]],"whole":null}"#,
        "\n",
        r#"{"t":2,"inputs":0,"why":[],"next":["motion"],"loops":["a/spinner"],"asked":[],"wakers":[],"damage":null,"whole":"effect"}"#,
        "\n",
    );

    #[test]
    fn frames_keep_their_reasons() {
        let frames = read_frames(&format!("{LOG}not a frame\n"));
        assert_eq!((frames.count, frames.inputs), (2, 2));
        let reasons: Vec<_> = frames.reasons.iter().map(|(reason, count)| (reason.as_str(), *count)).collect();
        assert_eq!(
            reasons,
            [
                ("asked rune-host/src/a.rs:7", 1),
                ("loops a/spinner", 1),
                ("next motion", 2),
                ("part of the window", 1),
                ("whole window effect", 1),
                ("why input", 1),
            ]
        );
    }

    #[test]
    fn the_summary_separates_rest_from_use() {
        let mut summary = Summary::default();
        let frames = read_frames(LOG);
        let shares = [Some(10.0), None, Some(20.0), Some(52.0), Some(3.0)];
        summary.rest.entry("page-progress").or_default().add(2.0, &frames, &shares);
        summary.used.entry("index").or_default().add(2.0, &Frames::default(), &shares);
        let text = summary.text("1 × 1");
        assert!(text.contains("| page-progress | 2 | 1.0 | 10.0 | – | 20.0 | 52.0 | 3.0 |"), "{text}");
        assert!(text.contains("- page-progress, 2 frames: next motion (2)"), "{text}");
        assert!(!text.contains("- index"), "{text}");
        assert_eq!(share(Some(0), Some(1_000_000_000), 2.0), Some(50.0));
        assert_eq!(share(Some(5), Some(4), 2.0), None, "a program that began again");
    }

    #[test]
    fn a_half_written_line_waits() {
        let path = std::env::temp_dir().join(format!("kitchen-sink-lines-{}", std::process::id()));
        std::fs::write(&path, "one\ntw").expect("writes");
        let (mut file, mut at) = (std::fs::File::open(&path).expect("opens"), 0);
        assert_eq!(new_lines(&mut file, &mut at).expect("reads"), "one\n");
        std::fs::write(&path, "one\ntwo\n").expect("writes");
        assert_eq!(new_lines(&mut file, &mut at).expect("reads"), "two\n");
        std::fs::remove_file(&path).expect("goes");
    }

    #[test]
    fn a_recording_writes_its_files() {
        let folder = std::env::temp_dir().join(format!("kitchen-sink-record-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("makes");
        std::fs::write(folder.join("frames.jsonl"), LOG).expect("writes");
        record(&folder, Duration::from_millis(50), 4).expect("records");
        let read = |name: &str| std::fs::read_to_string(folder.join(name)).expect(name);
        let samples: Vec<Value> =
            read("samples.jsonl").lines().map(|line| rune_json::parse_owned(line).expect("JSON")).collect();
        let frames: Vec<_> = samples.iter().map(|sample| sample["frames"].as_u64()).collect();
        assert_eq!(frames, [Some(2), Some(0), Some(0), Some(0)]);
        assert!(
            samples.iter().all(|sample| !sample["cpu_app"].is_null() && sample.get("gpu_app").is_some()),
            "{samples:?}"
        );
        assert_eq!(read("gpu-check.txt").matches("after ").count(), 3);
        assert!(read("summary.md").contains("At rest"));
        // Every Mac has this program; a Linux computer may not.
        if Path::new("/usr/bin/zip").is_file() {
            pack(&folder).expect("packs");
            pack(&folder).expect("packs again");
            let session = folder.file_name().and_then(|name| name.to_str()).expect("a name");
            let zip = std::fs::read(folder.join(format!("kitchen-sink-{session}.zip"))).expect("the ZIP file");
            for name in FILES {
                assert!(zip.windows(name.len()).any(|part| part == name.as_bytes()), "{name}");
            }
        }
        std::fs::remove_dir_all(&folder).expect("goes");
    }

    #[test]
    fn a_restart_keeps_the_look_and_begins_the_run() {
        let mut before = crate::init();
        (before.compare, before.neutral, before.zoom) = (true, true, 1.3);
        before.appearance = explorer::Appearance::DeepDark;
        let p = &mut before.preferences;
        (p.high_contrast, p.text_size) = (Some(false), Some(TextSize::Huge));
        (p.loose_text_spacing, p.underlined_links) = (true, true);
        (p.reduced_motion, p.reduced_transparency) = (Some(true), None);

        let command = recording(Path::new("/a/program"), Path::new("/logs/one"), &look(&before));
        let set = |name: &str| {
            let (_, value) = command.get_envs().find(|(key, _)| *key == name).expect("a variable");
            value.and_then(|value| value.to_str()).expect("text").to_owned()
        };
        assert_eq!((set(FOLDER), set(FRAMES)), ("/logs/one".into(), "/logs/one/frames.jsonl".into()));

        let mut after = crate::init();
        resume(&mut after, &set(LOOK));
        assert_eq!((after.compare, after.neutral, after.zoom), (true, true, 1.3));
        assert_eq!((after.appearance, after.preferences), (before.appearance, before.preferences));
        assert!(after.run.is_some());

        let mut plain = crate::init();
        prepare(&mut plain);
        assert!(plain.run.is_none(), "nothing begins without being asked for");
    }

    #[test]
    fn only_old_sessions_go() {
        let logs = std::env::temp_dir().join(format!("kitchen-sink-logs-{}", std::process::id()));
        for name in (1..=7).map(|day| format!("2026-12-0{day}_10-00-00")).chain(["my notes".into()]) {
            std::fs::create_dir_all(logs.join(name)).expect("makes");
        }
        remove_old(&logs).expect("removes");
        let mut left: Vec<_> = std::fs::read_dir(&logs)
            .expect("reads")
            .map(|entry| entry.expect("entry").file_name().into_string().expect("name"))
            .collect();
        left.sort();
        assert_eq!(left.len(), SESSIONS + 1);
        assert!(left[0].starts_with("2026-12-03") && left[SESSIONS] == "my notes", "{left:?}");
        std::fs::remove_dir_all(&logs).expect("goes");
        assert_eq!(logs_beside(Path::new("/a/b.app/Contents/MacOS/c")), Some("/a/logs".into()));
        assert_eq!(logs_beside(Path::new("/a/debug/c")), None);
    }
}
