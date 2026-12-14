.section .boot,"ax"
.global _start
_start:
    csrr t0, mhartid
    bnez t0, .Lpark
    la sp, stack_end
    la t0, zero_begin
    la t1, zero_end
.Lclear:
    bgeu t0, t1, .Lready
    sd zero, 0(t0)
    addi t0, t0, 8
    j .Lclear
.Lready:
    call experiment
.Lpark:
    wfi
    j .Lpark
