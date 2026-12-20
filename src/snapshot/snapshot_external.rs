// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/snapshot-external.cc

use crate::include::v8_snapshot::StartupData;
use crate::src::base::lazy_instance::LazyMutex;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::snapshot::snapshot::Snapshot;

// Used for building with external snapshots.

pub static EXTERNAL_STARTUP_DATA_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static EXTERNAL_STARTUP_BLOB: rt::Global<StartupData> = rt::Global::zeroed();

#[cfg(not(any(
    feature = "mksnapshot",
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
pub unsafe fn set_snapshot_from_file(snapshot_blob: *mut StartupData) {
    let _lock_guard = rt::scoped(MutexGuard::new(LazyMutex::pointer::<8>(EXTERNAL_STARTUP_DATA_MUTEX.p())));
    rt::dcheck!(!snapshot_blob.is_null());
    *EXTERNAL_STARTUP_BLOB.p() = *snapshot_blob;
}

impl Snapshot {
    #[cfg(not(any(
        feature = "mksnapshot",
        feature = "v8_heap_base_unittests",
        feature = "bigint_shell",
        feature = "dtoa_benchmark",
        feature = "empty_benchmark",
        feature = "libv8_debug_helper.so",
        feature = "metagen"
    )))]
    pub unsafe fn should_verify_checksum(data: *const StartupData) -> bool {
        V8_FLAGS.verify_snapshot_checksum.to_value()
    }

    /// To be implemented by the snapshot source.
    #[cfg(not(any(
        feature = "mksnapshot",
        feature = "v8_heap_base_unittests",
        feature = "bigint_shell",
        feature = "dtoa_benchmark",
        feature = "empty_benchmark",
        feature = "libv8_debug_helper.so",
        feature = "metagen"
    )))]
    pub unsafe fn default_snapshot_blob() -> *const StartupData {
        let _lock_guard = rt::scoped(MutexGuard::new(LazyMutex::pointer::<8>(EXTERNAL_STARTUP_DATA_MUTEX.p())));
        EXTERNAL_STARTUP_BLOB.p()
    }
}
