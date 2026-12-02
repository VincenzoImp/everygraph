// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Bytes written and not yet on the drive stay within the room that a root budget of
//! `PAGES` leaves beside its ledger, beside one `WRITE_PIECE` per thread that writes: on
//! spill files written by several threads at once, on large writes in place, when a
//! reservation takes the room, and on every way a file ends (into its handle, a sync,
//! a drop). One test in its own binary, so that no other test writes meanwhile.

#![cfg(target_os = "linux")]

use std::io::Write as _;
use std::path::PathBuf;
use std::sync::Arc;

use everygraph_core::{Budget, ByteSink, Memory, MemoryKind, widen};
use everygraph_io::{FileSink, PAGES, ScratchFile, WRITE_PIECE, unsynced};

const THREADS: usize = 4;
const MIB: u64 = 1 << 20;

fn within(room: u64) {
    let now = unsynced();
    let bound = room + widen(THREADS * WRITE_PIECE);
    assert!(
        now <= bound,
        "{now} bytes not on the drive, more than {bound}"
    );
}

#[test]
fn written_bytes_not_on_the_drive_stay_within_the_room_beside_the_ledger() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("eg-written-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a directory");
    let root = Arc::new(Budget::new(64 * MIB).with_pages(PAGES));
    let memory = Memory::from(Arc::clone(&root));
    let held = memory
        .reserve("held", MemoryKind::Anonymous, 56 * MIB)
        .expect("room");
    let room = 8 * MIB;

    // Spill files of every write size, from a byte to several rooms; even threads read
    // theirs back, odd ones drop them.
    let sizes = [1, 4096, 65_536, WRITE_PIECE + 1, 3 << 20, 9 << 20];
    std::thread::scope(|s| {
        for t in 0..THREADS {
            let path = dir.join(format!("spill-{t}"));
            s.spawn(move || {
                let file = std::fs::File::options()
                    .read(true)
                    .write(true)
                    .create(true)
                    .truncate(true)
                    .open(&path)
                    .expect("a file");
                let mut file = ScratchFile::new(file).expect("a scratch file");
                let mut len = 0;
                for i in 0..sizes.len() * 2 {
                    let size = sizes[(i + t) % sizes.len()];
                    file.write_all(&vec![b'w'; size]).expect("a write");
                    len += size;
                    within(room);
                }
                if t % 2 == 0 {
                    let file = file.into_file().expect("the file");
                    assert_eq!(file.metadata().expect("its length").len(), widen(len));
                }
            });
        }
    });
    within(room);

    // One large write in place, then a reservation that leaves less room: what is not
    // on the drive is written back before the reservation returns.
    let mut sink = FileSink::create(dir.join("graph")).expect("a sink");
    sink.write_at(0, &vec![7; 20 << 20]).expect("a large write");
    within(room);
    sink.write_at(20 << 20, &vec![8; 3 << 20]).expect("a write");
    let more = memory
        .reserve("more", MemoryKind::Anonymous, 6 * MIB)
        .expect("room");
    within(2 * MIB);
    drop(more);
    sink.write_at(0, &vec![9; 2 << 20]).expect("a write");
    sink.sync().expect("a sync");
    assert_eq!(unsynced(), 0, "a synced file holds nothing back");
    sink.write_at(0, &vec![9; 2 << 20]).expect("a write");
    drop(sink);
    assert_eq!(unsynced(), 0, "a dropped file is written back");
    drop(held);
    let _ = std::fs::remove_dir_all(&dir);
}
