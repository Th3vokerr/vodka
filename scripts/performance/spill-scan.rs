//! Synthetic CPU comparison of the old spill scan and the no-headroom scan.
//! Run only with the game and builds idle. This does not measure gameplay FPS.
//! rustc --edition 2024 -O scripts/performance/spill-scan.rs -o target/spill-scan.exe
//! target/spill-scan.exe
#[allow(dead_code)]
#[path = "../../crates/larp-gpu/src/cardmem/spills.rs"]
mod spills;

use std::hint::black_box;
use std::sync::{Arc, Weak};
use std::time::Instant;

fn original(items: &mut Vec<Weak<u64>>) -> Vec<Arc<u64>> {
    let mut out = Vec::new();
    items.retain(|weak| {
        let Some(item) = weak.upgrade() else {
            return false;
        };
        if *item % 2 == 0 {
            out.push(item);
        }
        true
    });
    out
}

fn main() {
    for count in [64, 1024, 16384] {
        let owners: Vec<_> = (0..count).map(Arc::new).collect();
        let source: Vec<_> = owners.iter().map(Arc::downgrade).collect();
        for round in 0..6 {
            for candidate in if round % 2 == 0 {
                [false, true]
            } else {
                [true, false]
            } {
                let mut items = source.clone();
                let start = Instant::now();
                let mut capacity = 0;
                for _ in 0..2000 {
                    let out = if candidate {
                        spills::collect(black_box(&mut items), false, |v| {
                            if *v % 2 == 0 {
                                spills::State::Candidate
                            } else {
                                spills::State::Keep
                            }
                        })
                        .0
                    } else {
                        original(black_box(&mut items))
                    };
                    capacity += black_box(out.capacity());
                    black_box(&out);
                }
                println!(
                    "count={count} round={round} candidate={candidate} ns_per_pass={} allocated_slots={capacity}",
                    start.elapsed().as_nanos() / 2000
                );
            }
        }
    }
}
