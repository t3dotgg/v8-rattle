// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/partition_lock.h

use crate::lib::third_party::partition_alloc::src::partition_alloc::spinning_mutex::SpinningMutex;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lock {
    pub lock: SpinningMutex,
}
