// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/snapshot-empty.cc

use crate::include::v8_snapshot::StartupData;
use crate::src::base::logging::unreachable;
use crate::src::snapshot::snapshot::Snapshot;
use rt::{Place as _, Ptr, Text as _};

// Used for building without snapshots.

/// Dummy implementations of Set*from_file(..) APIs.
///
/// These are meant for use with snapshot-external.cc. Should this file
/// be compiled with those options we just supply these dummy implementations
/// below. This happens when compiling the mksnapshot utility.
pub unsafe fn set_natives_from_file(data: Ptr<StartupData>) { unreachable!() }

pub unsafe fn set_snapshot_from_file(data: Ptr<StartupData>) { unreachable!() }

pub unsafe fn read_natives() {}

pub unsafe fn dispose_natives() {}

impl Snapshot {
    /// To be implemented by the snapshot source.
    pub unsafe fn default_snapshot_blob() -> Ptr<StartupData> { Ptr::null() }

    pub unsafe fn should_verify_checksum(data: Ptr<StartupData>) -> bool { false }
}
