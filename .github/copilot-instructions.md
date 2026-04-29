# Copilot Agent Instructions – MyExperimentalRustOS

## Project Overview

This is a bare-metal, `no_std` Rust project targeting STM32 microcontrollers (specifically the **STM32F407 Discovery** board). It is the early foundation of an experimental RTOS written entirely in Rust without any external crates, HAL, or runtime libraries. All hardware interaction is performed through direct, raw memory-mapped register writes.

The current implementation:
- Boots from the `Reset_Handler` entry point (defined manually)
- Initialises the `.data` and `.bss` sections in RAM
- Blinks the green LED on **PD12** (pin 12 of GPIOD) by toggling the RCC clock, configuring the GPIO mode register, and writing to the BSSR register in a busy-wait loop

---

## Repository Layout

```
MyExperimentalRustOS/
├── README.md
└── stm32-rust-core/          # The main Rust crate
    ├── .cargo/
    │   └── config.toml       # Cross-compilation target + linker flags
    ├── src/
    │   └── main.rs           # Entire firmware: startup, panic handler, main loop
    ├── Cargo.toml            # Package metadata; panic = "abort" for both profiles
    ├── Cargo.lock            # No external dependencies
    ├── link.x                # Custom linker script (vector table, sections)
    └── memory.x              # Flash/RAM layout for STM32F407
```

There are **no external crate dependencies**. Everything relies solely on `core`.

---

## Build Environment Setup

Before building, install the required Rust toolchain target:

```sh
rustup target add thumbv7em-none-eabihf
```

You may also need the ARM cross-toolchain for inspecting/converting ELF output:

```sh
sudo apt-get install gcc-arm-none-eabi binutils-arm-none-eabi
```

---

## Building

All build commands must be run from inside the `stm32-rust-core/` directory, because `.cargo/config.toml` sets the cross-compilation target and linker flags:

```sh
cd stm32-rust-core

# Debug build
cargo build

# Release build (smaller, optimised)
cargo build --release
```

The `.cargo/config.toml` configures:
- **Target**: `thumbv7em-none-eabihf` (ARM Cortex-M4F with hardware floating point)
- **Linker flags**: `-Tlink.x -L.` (picks up `link.x` and `memory.x` from the crate root)

The output ELF is placed at:
- Debug: `stm32-rust-core/target/thumbv7em-none-eabihf/debug/stm32-rust-core`
- Release: `stm32-rust-core/target/thumbv7em-none-eabihf/release/stm32-rust-core`

To produce a raw binary for flashing:

```sh
arm-none-eabi-objcopy -O binary \
  target/thumbv7em-none-eabihf/release/stm32-rust-core \
  firmware.bin
```

---

## Linting and Checks

There are no custom lint or test scripts. Use standard Cargo tooling:

```sh
cd stm32-rust-core
cargo check          # Fast type/borrow check (no linking)
cargo clippy         # Linting (install with: rustup component add clippy)
```

There are currently **no unit tests** – the firmware runs on hardware only.

---

## Flashing to Hardware

Flash the firmware using ST-Link tools (e.g., `st-flash` from `stlink`):

```sh
st-flash write firmware.bin 0x08000000
```

Or use OpenOCD with a suitable board config.

---

## Hardware Target Details

| Property          | Value                          |
|-------------------|--------------------------------|
| MCU               | STM32F407VGT6                  |
| Board             | STM32F407 Discovery            |
| Core              | ARM Cortex-M4F                 |
| Rust target       | `thumbv7em-none-eabihf`        |
| Flash base        | `0x0800_0000` (1 MB)           |
| RAM base          | `0x2000_0000` (128 KB)         |
| LED pin           | PD12 (green LED)               |
| RCC AHB1ENR       | `0x4002_3830` (bit 3 = GPIOD)  |
| GPIOD MODER       | `0x4002_0C00`                  |
| GPIOD BSRR        | `0x4002_0C18`                  |

---

## Coding Conventions

- **No `std`**: All files must begin with `#![no_std]`. Never add `std`-dependent code.
- **No external crates**: Keep the crate dependency-free unless there is a strong reason. If a crate must be added, prefer `cortex-m`, `cortex-m-rt`, or `stm32f4` PAC — and check for `no_std` compatibility first.
- **Raw register access**: Hardware is accessed via raw `*mut u32` pointer writes using `core::ptr::write_volatile` / `core::ptr::read_volatile`. This is intentional; do not introduce HAL abstractions without discussion.
- **`unsafe` blocks**: All volatile pointer reads/writes must be inside `unsafe` blocks. Use `#[unsafe(no_mangle)]` and `#[unsafe(link_section = "...")]` attributes as needed (Rust 2024 edition syntax).
- **Panic handler**: The panic handler is a hard `loop {}`. Keep it minimal unless explicitly expanding error reporting.
- **Linker scripts**: `link.x` includes `memory.x`. When adding new memory sections, update both files consistently.
- **Rust edition**: `2024` — use edition-2024-compatible syntax (e.g., `unsafe(no_mangle)` attribute form).

---

## Known Issues and Workarounds

- **No interrupt vector table**: The current linker script only places the initial stack pointer and reset handler in the vector table. Interrupt support requires extending the `.vector_table` section in `link.x` with the full Cortex-M4 exception/interrupt entries.
- **Busy-wait delay**: The delay loop uses `core::hint::spin_loop()` — not cycle-accurate. Actual timing depends on CPU clock speed (default internal clock is 16 MHz on the STM32F407 after reset).
- **No clock configuration**: The MCU runs on the internal HSI oscillator (16 MHz). PLL configuration has not been implemented yet.
- **Shallow clone on CI**: If git history or other branches are needed during CI, run `git fetch --unshallow origin` before branch operations.
- **`cargo build` must be run from `stm32-rust-core/`**: Running it from the repo root will fail because `Cargo.toml` is inside the subdirectory. There is no workspace-level `Cargo.toml`.

---

## Extending the Project

When adding new features, follow this general pattern:

1. Define hardware register addresses as `const *mut u32` with comments identifying the peripheral and bit fields.
2. Wrap register access in safe abstraction structs/functions where possible, keeping `unsafe` contained.
3. Update `link.x` / `memory.x` only if new memory regions or sections are required.
4. Add new source files under `stm32-rust-core/src/` and declare them as modules in `main.rs`.
5. Run `cargo check` and `cargo clippy` to validate before committing.
