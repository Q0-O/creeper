from pathlib import Path
from subprocess import run

arch = "riscv64imac-unknown-none-elf"
qemu = ("qemu-system-riscv64 -machine virt -bios none -smp 1 -m 64M "
        "-display none -monitor none -serial stdio -nic none -kernel").split()
cases = {
    "basic": ("read\r\nrollback\r\nquit", ["allow", "copy: expired; restored: allow", "bye"]),
    "issuer": ("foreign\nscan\n750248\nscan\nread\nquit",
               ["wrong issuer", "access paused", "verified; scan required", "new read pass", "allow", "bye"]),
    "scope": ("write\nscan\n123456\n021693\nscan\nquit",
              ["read only", "rejected", "verified; scan required", "new read pass", "bye"]),
    "key": ("revoke\nread\nscan\nx\ny\npresent\nscan\nquit",
            ["revoked", "expired", "rejected", "rejected", "verified; scan required", "new read pass", "bye"]),
    "fault": ("fault\nscan\n750248\nscan\nread\nclear\nscan\nquit",
              ["fault still active", "unavailable", "simulated fault cleared", "new read pass", "bye"]),
    "lock": ("fault\nscan\nx\ny\nmissing", ["rejected", "rejected", "rejected", "blackout: demo stopped"]),
    "input": ("read" + "x"*60 + "\nreax\x7fd\nquit", ["invalid line", "allow", "bye"]),
    "audit": ("write\nscan\n123456\n021693\nlog\nscan\nquit",
              ["verified; scan required", "read only", "access paused", "rejected", "verified; scan required", "bye"]),
}

for profile in ("debug", "release"):
    run(["cargo", "build", "--locked", "--target", arch] + (["--release"] if profile == "release" else []), check=True)
    elf = Path("target") / arch / profile / "creeper"
    for name, (script, expected) in cases.items():
        result = run([*qemu, elf], input=(script+"\n").encode(), capture_output=True, timeout=6)
        output = result.stdout.decode()
        if result.returncode or any(pin in output for pin in ("750248","021693","123456")):
            raise SystemExit((name, output, result.stderr))
        lines = iter(output.splitlines())
        for item in expected:
            if item not in lines:
                raise SystemExit((name, item, output))
        print(profile, name, "ok")
