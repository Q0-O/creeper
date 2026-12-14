# creeper

An experimental RISC-V kernel written in Rust and assembly.

The current implementation runs on QEMU and provides a basic permission model, revocation checks and a serial console.

## Requirements

- Rust 2024 edition
- riscv64imac-unknown-none-elf
- QEMU
- Python 3.9+
- Make
- C linker

## Build

```sh
rustup target add riscv64imac-unknown-none-elf
make build
```

## Run

```sh
make run
```

## Tests

```sh
make check
```

## Status

Early development. Interfaces and behavior may change.

## Disclaimer

Experimental software provided as is, without warranty.
Intended for research and educational purposes only.
Do not use in production environments.
