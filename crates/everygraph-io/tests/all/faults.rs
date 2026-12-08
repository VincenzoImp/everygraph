// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Fault injection: the planned operation fails, a failed sync keeps or reverts, a lost
//! write is acknowledged and never durable, and writers and sinks share one count.

use std::io::{self, Write as _};
use std::sync::Arc;

use everygraph_core::{ByteSink, ByteSource, MemorySource};
use everygraph_io::faults::{AfterFailedSync, FaultPlan, Faults, Faulty, FaultyWriter, Op};

#[test]
fn the_planned_operation_fails_and_a_failed_sync_keeps_or_reverts() {
    for (after, left) in [
        (AfterFailedSync::KeepNew, &b"abcd"[..]),
        (AfterFailedSync::Revert, b"ab"),
    ] {
        let plan = FaultPlan {
            after_failed_sync: after,
            ..FaultPlan::at(3)
        };
        let mut sink = Faulty::new(MemorySource::new(Vec::new()), plan);
        sink.write_at(0, b"ab").unwrap();
        sink.sync().unwrap();
        sink.write_at(2, b"cd").unwrap();
        assert!(sink.sync().is_err());
        assert_eq!((sink.failed(), sink.ops()), (Some(Op::Sync), 4));
        assert_eq!(sink.durable(), b"ab");
        // A later sync succeeds and still does not make "cd" durable; a write after
        // it is durable again.
        sink.set_len(5).unwrap();
        sink.write_at(4, b"e").unwrap();
        sink.sync().unwrap();
        assert_eq!(sink.durable(), b"ab\0\0e");
        let mut kept = left.to_vec();
        kept.resize(4, 0);
        kept.push(b'e');
        assert_eq!(sink.into_inner().into_inner(), kept);
    }
    let mut sink = Faulty::new(MemorySource::new(Vec::new()), FaultPlan::at(0));
    let error = sink.write_at(0, b"abcd").unwrap_err();
    assert!(error.to_string().contains("ENOSPC"));
    assert_eq!(sink.into_inner().into_inner(), b"ab");
    let source = Faulty::new(
        MemorySource::new(b"abcd".to_vec()),
        FaultPlan {
            short_read: true,
            ..FaultPlan::at(1)
        },
    );
    assert_eq!(source.len(), 4);
    let mut buf = [0; 4];
    source.read_at(0, &mut buf).unwrap();
    // A short read fills half the buffer, then fails.
    let mut buf = [0; 4];
    assert!(source.read_at(0, &mut buf).is_err());
    assert_eq!(&buf, b"ab\0\0");
    assert!(source.as_slice().is_none());
}

#[test]
fn a_lost_write_is_acknowledged_and_never_durable_and_a_cut_is() {
    let plan = FaultPlan {
        lost_write: Some(1),
        ..FaultPlan::NONE
    };
    let mut sink = Faulty::new(MemorySource::new(b"0123456".to_vec()), plan);
    sink.write_at(0, b"ab").unwrap();
    sink.write_at(2, b"cd").unwrap();
    sink.set_len(5).unwrap();
    sink.set_len(6).unwrap();
    sink.sync().unwrap();
    assert_eq!(sink.durable(), b"ab234\0");
    assert_eq!(sink.into_inner().into_inner(), b"abcd4\0");
}

#[test]
fn writers_and_sinks_share_one_count() {
    let faults = Faults::new(FaultPlan::at(2));
    let mut sink = Faulty::sharing(MemorySource::new(Vec::new()), Arc::clone(&faults));
    let mut writer = FaultyWriter::sharing(io::BufWriter::new(Vec::new()), Arc::clone(&faults));
    sink.write_at(0, b"a").unwrap();
    writer.write_all(b"bc").unwrap();
    let error = writer.write(b"defg").unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::StorageFull);
    assert_eq!((faults.ops(), faults.failed()), (3, Some(Op::Write)));
    // A flush goes through to the wrapped writer.
    writer.flush().unwrap();
    assert_eq!(writer.into_inner().get_ref(), b"bcde");
}
