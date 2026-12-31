# Run the kitchen sink

> Build the kitchen sink on macOS or Linux, or for the browser, and start it.


The [kitchen sink](/kitchen-sink.md) shows every standard component of Rune in this theme.
You can open it in the browser without building anything. Build it yourself to see it as a
desktop application, or after you change the theme.

| Platform | State |
|---|---|
| macOS (Apple silicon) | Built and opened for the releases |
| Linux (x86_64) | Built and opened on Ubuntu 24.04 with X11, without a graphics card. Not tried: Wayland and a graphics card |
| Browser | Opened in Chromium. Not tried: Safari and Firefox |
| Windows | Not supported. The code compiles for it, but nobody has started it there |
| iOS and Android | Rune can run there, but this project has no build for them |

## Before you start

Get the source:

```sh
git clone https://github.com/projectious-work/rune-theme-projectious
cd rune-theme-projectious
```

The first build compiles all of Rune and takes 6 to 20 minutes. Later builds are much shorter.

## macOS

1. Install the Apple command line tools, if you do not have them: `xcode-select --install`
2. Build and open the application:

   ```sh
   ./scripts/demo-macos.sh
   ```

The script needs nothing else. Without `rustup`, it installs Rust inside `demo/target/`. If a step
fails, the report at the end names it.

## Linux

1. Install [`rustup`](https://rustup.rs). It then fetches the right Rust version by itself.
2. Install a C linker and, for X11, one library. On Debian and Ubuntu:

   ```sh
   sudo apt install build-essential libxkbcommon-x11-0
   ```

3. Build and open the application:

   ```sh
   cd demo
   cargo run --release --locked -p kitchen-sink
   ```

Rune draws with Vulkan. Without a Vulkan driver it says "no GPU" and draws with the processor, which is slower.

## Browser

Build it on Linux or in the dev container, with Bash 4 or newer, Python 3.11 or newer, and `rustup`. The build is not
tried on macOS, whose own Bash is too old. The built folder can be opened on any system.

```sh
./scripts/demo-web.sh            # build into demo/target/web/
./scripts/demo-web.sh --serve    # open http://localhost:8000/
```

The first run also builds the tool `wasm-bindgen`. The result is a folder of files that any web server can offer.

## Windows

Use the version in the browser. The theme does not support Windows, so there are no steps for it here.


---
Source: https://projectious-work.github.io/rune-theme-projectious/docs/run-the-kitchen-sink/index.md
