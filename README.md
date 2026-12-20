# Advance Calculator

A Samsung-inspired scientific calculator for Linux desktop, written in Rust with `egui`/`eframe`.

![Screenshot](screenshot.png)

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

## Download & Run (AppImage)

1. Download `adv-calc-x86_64.AppImage` from the [Releases](../../releases) page.
2. Make it executable and run:

```bash
chmod +x adv-calc-x86_64.AppImage
./adv-calc-x86_64.AppImage
