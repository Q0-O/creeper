ARCH = riscv64imac-unknown-none-elf
BOOT = qemu-system-riscv64 -machine virt -bios none -smp 1 -m 64M -display none -monitor none -serial stdio -nic none -kernel
BUILD = cargo build --locked --target $(ARCH) --bin creeper
ELF = target/$(ARCH)/debug/creeper

.PHONY: run check build
build:
	$(BUILD)
run: build
	$(BOOT) $(ELF)
check:
	mkdir -p target
	rustc --edition=2024 --test src/policy.rs -o target/policy-tests
	target/policy-tests
	python3 check.py
