OUTPUT_ARCH(riscv)
ENTRY(_start)
SECTIONS {
    . = 0x80000000;
    .text : { KEEP(*(.boot)) *(.text .text.*) }
    .rodata : { *(.rodata* .srodata*) }
    .data : { *(.data* .sdata*) }
    .bss (NOLOAD) : ALIGN(8) {
        zero_begin = .;
        *(.bss* .sbss* COMMON)
        . = ALIGN(8);
        zero_end = .;
    }
    .stack (NOLOAD) : ALIGN(16) {
        . += 16K;
        stack_end = .;
    }
    ASSERT(stack_end <= 0x84000000, "image exceeds 64 MiB")
}
