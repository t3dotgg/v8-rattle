// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/snapshot-empty.cc

use crate::include::v8_snapshot::StartupData;
use crate::src::base::logging::V8_Fatal;
use crate::src::snapshot::snapshot::Snapshot;

// Used for building without snapshots.

/// Dummy implementations of Set*FromFile(..) APIs.
///
/// These are meant for use with snapshot-external.cc. Should this file
/// be compiled with those options we just supply these dummy implementations
/// below. This happens when compiling the mksnapshot utility.
pub unsafe fn SetNativesFromFile(data: *mut StartupData) { rt::fatal!(V8_Fatal, c"unreachable code") }

pub unsafe fn SetSnapshotFromFile(data: *mut StartupData) { rt::fatal!(V8_Fatal, c"unreachable code") }

pub unsafe fn ReadNatives() {}

pub unsafe fn DisposeNatives() {}

impl Snapshot {
    /// To be implemented by the snapshot source.
    pub unsafe fn DefaultSnapshotBlob() -> *const StartupData { std::ptr::null::<StartupData>() }

    pub unsafe fn ShouldVerifyChecksum(data: *const StartupData) -> bool { false }
}
