# creeper

What happens if you revoke a pass and then bring back the old copy of the desk that issued it?

I started creeper to try that out. It boots on a virtual RISC-V machine and gives you a small text prompt. The first version models one read-only pass. Everything resets when you restart QEMU.

## Run it

On Linux or WSL2 you'll need Rust via rustup, a C linker, Make, Python 3.9+ and `qemu-system-riscv64`.

```sh
rustup target add riscv64imac-unknown-none-elf
make run
```

Try these commands in order.

```text
read
rollback
revoke
read
```

The first read works. The last one fails. In between, `rollback` checks the same pass against two copies of the issuer in memory. The old copy still accepts it. That's the part I wanted to see.

## Get back in

At the suspicious prompt type `scan`. The demo asks for a PIN. Reverse the digits and add one to each, wrapping 9 to 0.

- First try: 731946 → `750248`
- Second try: 285019 → `021693`

After two wrong answers you can simulate a key with `present` or end the session with `missing`. Use only the demo numbers. The key and PIN checks are part of the simulation.

Once verified, type `scan` again for a fresh pass. To see why there's a second scan, try `fault` from normal mode and repeat the steps. This time you'll need to run `clear` in review before the scan succeeds.

Type `log` for the last 12 results or `quit` in normal mode to exit.

## Tests

Run `make check` for the Rust tests and the QEMU sessions. The rules live in [policy.rs](src/policy.rs). [check.py](check.py) drives the console.

This prototype has no disk or network attached. It doesn't protect real files or detect intrusions.

I used OpenAI Codex for implementation and testing. Boot code references were [xv6](https://github.com/mit-pdos/xv6-riscv/tree/riscv/kernel) and [rCore](https://github.com/rcore-os/rCore-Tutorial-v3/tree/ch2/os/src).
