// SPDX-License-Identifier: Apache-2.0
// Independent integration test: compile real Nirmal module, link to C oracle,
// and compare every scheduling decision. No production kernel modifications.
use std::fs;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
static SERIAL: AtomicU64 = AtomicU64::new(0);

#[test]
fn ready_queue_reference_matches_c_on_20000_updates() {
    let dir = std::env::temp_dir().join(format!(
        "nirmal-ready-oracle-{}-{}",
        std::process::id(), SERIAL.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    let object = dir.join("nirmal.o");
    let executable = dir.join("oracle");
    let caller = dir.join("oracle.c");
    fs::write(&caller, r#"
#include <stdint.h>
#include <stdio.h>
extern int32_t nirmal_wake(int32_t);
extern int32_t nirmal_block(int32_t);
extern int32_t nirmal_first(int32_t);
static uint8_t reference[4096];
static uint32_t seed = 20261212u;
static uint32_t next(void) {
    seed ^= seed << 13;
    seed ^= seed >> 17;
    seed ^= seed << 5;
    return seed;
}
static int expected(void) {
    for (int i=0;i<4096;i++) if (reference[i]) return i;
    return 4096;
}
static int check(void) { return nirmal_first(0) == expected(); }
static int change(int i, int ready) {
    if (ready) {
        if (nirmal_wake(i) != 0) return 0;
    } else {
        if (nirmal_block(i) != 0) return 0;
    }
    reference[i] = (uint8_t)ready;
    return check();
}
int main(void) {
    if (!check()) return 1;
    if (nirmal_wake(-1) != -1 || nirmal_block(4096) != -1 || !check()) return 2;
    const int boundaries[] = {0,1,63,64,65,127,128,4032,4095};
    for (unsigned j=0; j<sizeof(boundaries)/sizeof(boundaries[0]);j++) {
        int i=boundaries[j];
        if (!change(i, 1) || !change(i, 1) || !change(i, 0) || !change(i, 0)) return 3;
    }
    for (int i=4095;i>=0;i--) if (!change(i, 1)) return 4;
    for (int i=0;i<4096;i++) if (!change(i, 0)) return 5;
    for (int j=0;j<20000;j++) {
        int i = (int)(next() % 4096u);
        int ready = (int)(next() & 1u);
        if (!change(i, ready)) return 6;
    }
    for (int i=0;i<4096;i++) if (!change(i, 0)) return 7;
    puts("NIRMAL_READY_REFERENCE_OK slots=4096 updates=20000");
    return 0;
}
"#).unwrap();
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../kernel/ready_queue_reference.nirmal");
    for opt in ["-O0", "-O2"] {
        let result = Command::new(env!("CARGO_BIN_EXE_nirmal"))
            .args(["emit-obj"])
            .arg(&source)
            .args(["--single-core", "--entry", "ਪਹਿਲਾ"])
            .args(["--export", "ਜਗਾਓ=nirmal_wake"])
            .args(["--export", "ਰੋਕੋ=nirmal_block"])
            .args(["--export", "ਚੁਣੋ=nirmal_first"])
            .arg(opt).arg("-o").arg(&object)
            .output().expect("compiler process");
        assert!(result.status.success(), "Nirmal {opt}: {}", String::from_utf8_lossy(&result.stderr));
        let linked = Command::new("cc").arg("-O2").arg("-no-pie")
            .arg(&caller).arg(&object).arg("-o").arg(&executable)
            .output().expect("C linker");
        assert!(linked.status.success(), "link {opt}: {}", String::from_utf8_lossy(&linked.stderr));
        let ran = Command::new(&executable).output().expect("oracle executable");
        assert!(ran.status.success(), "oracle {opt}: exit {:?}, stderr {}",
            ran.status.code(), String::from_utf8_lossy(&ran.stderr));
        assert!(String::from_utf8_lossy(&ran.stdout).contains("NIRMAL_READY_REFERENCE_OK"));
    }
    fs::remove_dir_all(&dir).unwrap();
}
