// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/snapshot-external.cc

use crate::include::v8_snapshot::StartupData;
use crate::src::base::lazy_instance::LazyMutex;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::flags::flags::v8_flags;
use crate::src::snapshot::snapshot::Snapshot;

// Used for building with external snapshots.

pub static external_startup_data_mutex: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static external_startup_blob: rt::Global<StartupData> = rt::Global::zeroed();

#[cfg(not(any(
    feature = "mksnapshot",
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
pub unsafe fn SetSnapshotFromFile(snapshot_blob: *mut StartupData) {
    let _lock_guard =
        rt::scoped(LockGuard::<Mutex>::new(LazyMutex::base_Pointer_929a2(external_startup_data_mutex.p())));
    *external_startup_blob.p() = *snapshot_blob;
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
    pub unsafe fn ShouldVerifyChecksum(data: *const StartupData) -> bool {
        (*v8_flags.p()).verify_snapshot_checksum.to_bool()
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
    pub unsafe fn DefaultSnapshotBlob() -> *const StartupData {
        let _lock_guard =
            rt::scoped(LockGuard::<Mutex>::new(LazyMutex::base_Pointer_929a2(external_startup_data_mutex.p())));
        external_startup_blob.p()
    }
}
