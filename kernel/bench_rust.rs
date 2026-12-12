// SPDX-License-Identifier: Apache-2.0
// Rust port of the bench.c tick policy, same guards and state layout.
// Benchmark comparison only; not part of the kernel image.
#![allow(static_mut_refs)]

const TASKS: i32 = 8;

struct Policy {
    state: [i32; 9],
    weight: [i32; 9],
    delay: [i32; 9],
    used: [i32; 9],
    count: i32,
    current: i32,
    last: i32,
    budget: i32,
    clock: i32,
    sleeping: i32,
}

static mut P: Policy = Policy {
    state: [0; 9], weight: [0; 9], delay: [0; 9], used: [0; 9],
    count: 0, current: 0, last: 0, budget: 0, clock: 0, sleeping: 0,
};

#[no_mangle]
pub extern "C" fn rust_init() {
    let weights = [0, 1, 2, 3, 4, 1, 2, 3, 4];
    unsafe {
        P.count = TASKS;
        for id in 1..=TASKS as usize {
            P.state[id] = 1;
            P.weight[id] = weights[id];
        }
        P.last = 1;
        P.current = 1;
        P.budget = 1;
    }
}

#[no_mangle]
pub extern "C" fn rust_step(event: i32) -> i32 {
    unsafe {
        let p = &mut P;
        if event != 1 || p.clock >= 1_000_000_000 {
            return -1;
        }
        if p.count as u32 > TASKS as u32
            || p.current as u32 > TASKS as u32
            || p.last as u32 > TASKS as u32
        {
            std::process::abort();
        }
        p.clock += 1;
        let cur = p.current as usize;
        p.used[cur] = p.used[cur].checked_add(1).unwrap_or_else(|| std::process::abort());
        if p.sleeping > 0 {
            for i in 1..=p.count as usize {
                if p.state[i] != 2 {
                    continue;
                }
                p.delay[i] = p.delay[i].checked_sub(1).unwrap_or_else(|| std::process::abort());
                if p.delay[i] == 0 {
                    p.state[i] = 1;
                    p.sleeping = p.sleeping.checked_sub(1).unwrap_or_else(|| std::process::abort());
                }
            }
        }
        if p.budget > 1 {
            p.budget -= 1;
            return p.current;
        }
        let mut id = p.last;
        let mut remaining = p.count;
        while remaining > 0 {
            id = if id >= p.count { 1 } else { id + 1 };
            if p.state[id as usize] == 1 {
                p.last = id;
                p.current = id;
                p.budget = p.weight[id as usize];
                return id;
            }
            remaining -= 1;
        }
        p.current = 0;
        p.budget = 0;
        0
    }
}
