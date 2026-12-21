// Copyright 2023 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/thread_isolation/thread_isolation.h

use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolationOption {
    pub pkey: i32,
    pub enabled: bool,
}

impl ThreadIsolationOption {
    #[inline]
    pub unsafe fn new() -> Self { Self { pkey: -1, enabled: false } }
}
