#![no_std]
#![no_main]

mod policy;
use core::{
    arch::global_asm,
    ptr::{read_volatile, write_volatile},
};
use policy::{Lab, State};
global_asm!(include_str!("boot.S"));

const PORT: usize = 0x1000_0000;

fn wait(mask: u8) {
    while unsafe { read_volatile((PORT + 5) as *const u8) } & mask == 0 {
        core::hint::spin_loop();
    }
}

fn put(c: u8) {
    wait(32);
    unsafe { write_volatile(PORT as *mut u8, c) }
}

fn print(s: &str) {
    for c in s.bytes() {
        if c == 10 {
            put(13);
        }
        put(c);
    }
}

fn say(s: &str) {
    print(s);
    print("\n");
}

fn line<'a>(buf: &'a mut [u8], skip: &mut bool, hide: bool) -> Option<&'a [u8]> {
    let mut n = 0;
    let mut bad = false;
    loop {
        wait(1);
        let c = unsafe { read_volatile(PORT as *const u8) };
        let ignore = *skip && c == 10;
        *skip = c == 13;
        if ignore {
            continue;
        }
        match c {
            10 | 13 => {
                print("\n");
                return (!bad).then_some(&buf[..n]);
            }
            8 | 127 if n > 0 => {
                n -= 1;
                if !hide {
                    print("\x08 \x08");
                }
            }
            8 | 127 => (),
            32..=126 if n < buf.len() => {
                buf[n] = c;
                n += 1;
                if !hide {
                    put(c);
                }
            }
            _ => bad = true,
        }
    }
}

fn stop(code: u32) -> ! {
    wait(64);
    unsafe { write_volatile(0x10_0000 as *mut u32, code) }
    loop {
        core::hint::spin_loop();
    }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    say("panic");
    stop(0x13333)
}

#[unsafe(no_mangle)]
extern "C" fn experiment() -> ! {
    let mut lab = Lab::new();
    let mut skip = false;
    let mut buf = [0; 48];
    say("creeper 0.1.0-alpha / simulation");
    say("help for commands. use demo pins only.");
    loop {
        print(lab.prompt());
        let hide = matches!(lab.state, State::First | State::Second);
        let Some(input) = line(&mut buf, &mut skip, hide) else {
            say("invalid line");
            continue;
        };
        match input {
            b"help" if !hide => say("read write foreign revoke rollback fault scan clear log quit"),
            b"log" if !hide => {
                for item in lab.history() {
                    say(item);
                }
            }
            b"" => continue,
            _ => say(lab.step(input)),
        }
        match lab.state {
            State::Blackout => {
                say("blackout: demo stopped");
                stop(0x5555)
            }
            State::Quit => stop(0x5555),
            _ => (),
        }
    }
}
