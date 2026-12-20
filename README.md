# Advance Calculator

A Samsung-inspired scientific calculator for Linux desktop, written in Rust with `egui`/`eframe`.

## Features

- **Basic arithmetic** — `+`, `−`, `×`, `÷`, `%`, sign toggle, decimals, chained operations
- **Scientific functions** — trig, inverse trig, hyperbolic, `ln`, `log`, `exp`, `√`, `x²`, `xʸ`, `π`, `e`, `∞`, `|x|`
- **Calculus tools** — symbolic derivative (`d/dx`), indefinite & definite integrals (`∫`, `∫[a,b]`), limits (`lim`), summation (`Σ`), product (`∏`)
- **Tabs** — `123` basic, `πe√` scientific, `d/dx` calculus
- **Fast startup** — `glow` OpenGL backend, launches in ~0.8s (parity with KCalc)

## AI Disclosure

This project was built with the assistance of AI.

- The Rust/egui implementation was ported from a personal Python/Tkinter + SymPy calculator using an AI coding assistant.
- AI was used to generate and refine the GUI layout, event handling, `meval` integration, and Python/SymPy subprocess bridge.
- All code was reviewed, compiled, tested, and packaged by the human author.

## Dependencies

- **Basic & scientific functions**: pure Rust (`meval`) — no external runtime needed.
- **Calculus buttons** (`d/dx`, `∫`, `∫[a,b]`, `lim`, `Σ`, `∏`): call `python3` with `sympy`.
  - If `sympy` is missing, those buttons show an error dialog; the rest of the calculator still works.
  - Install SymPy if needed:

~~~bash
# Fedora
sudo dnf install python3-sympy

# Ubuntu / Debian
sudo apt install python3-sympy

# or via pip
pip install sympy
~~~

## Build from Source

Requires Rust (`cargo`) and standard Linux desktop/OpenGL libraries.

~~~bash
git clone https://github.com/Aditya90284/Advanced-Calculator.git
cd Advanced-Calculator
cargo build --release
./target/release/adv_calc
~~~

## Tech Stack

- Rust 2021
- `eframe` / `egui` with `glow` OpenGL backend
- `meval` for pure-Rust expression evaluation
- `python3` + `sympy` bridge for symbolic calculus

## License

MIT
