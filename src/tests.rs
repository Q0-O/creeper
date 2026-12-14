use super::*;

fn paused() -> Lab {
    let mut lab = Lab::new();
    lab.step(b"foreign");
    lab.step(b"scan");
    lab
}

#[test]
fn issuer_and_scope() {
    let mut lab = Lab::new();
    assert_eq!(lab.step(b"read"), "allow");
    assert_eq!(lab.step(b"write"), "read only");
    assert_eq!(lab.step(b"read"), "unavailable");
    assert_eq!(Lab::new().step(b"foreign"), "wrong issuer");
}

#[test]
fn rollback() {
    let mut lab = Lab::new();
    assert_eq!(lab.step(b"rollback"), "copy: expired; restored: allow");
    lab.step(b"revoke");
    assert_eq!(lab.step(b"read"), "expired");
}

#[test]
fn overflow() {
    let mut d = Desk {
        id: 1,
        generation: Some(u64::MAX),
    };
    let p = d.issue().unwrap();
    d.revoke();
    d.revoke();
    assert!(d.issue().is_none());
    assert_eq!(d.check(p, false), "expired");
}

#[test]
fn digits() {
    assert!(matches(b"731946", b"750248"));
    assert!(matches(b"285019", b"021693"));
    assert!(!matches(b"731946", b"75024"));
    assert!(!matches(b"731946", b"7502480"));
}

#[test]
fn new_pass() {
    let mut lab = paused();
    let old = lab.pass;
    lab.step(b"750248");
    assert_eq!(lab.state, Review);
    lab.step(b"scan");
    assert_eq!(lab.desk.check(old, false), "expired");
    assert_eq!(lab.step(b"read"), "allow");
}

#[test]
fn audit_limit() {
    let mut lab = Lab::new();
    for _ in 0..20 {
        lab.step(b"read");
    }
    lab.step(b"write");
    assert_eq!(lab.history().len(), 12);
    assert_eq!(lab.history()[11], "read only");
}

#[test]
fn all_short_paths() {
    let cmds: &[&[u8]] = &[
        b"read", b"scan", b"clear", b"750248", b"021693", b"present", b"missing", b"x",
    ];
    for mut n in 0..cmds.len().pow(5) {
        let mut lab = paused();
        for _ in 0..5 {
            let cmd = cmds[n % cmds.len()];
            n /= cmds.len();
            let before = lab.state;
            let result = lab.step(cmd);
            if result == "allow" {
                assert_eq!(before, Normal);
            }
            if lab.state == Normal && before != Normal {
                assert_eq!((before, cmd), (Review, &b"scan"[..]));
            }
            if before == Blackout {
                assert_eq!(lab.state, Blackout);
            }
            if lab.state == Review && before != Review {
                assert!(matches!(
                    (before, cmd),
                    (First, b"750248") | (Second, b"021693") | (Key, b"present")
                ));
            }
        }
    }
}
