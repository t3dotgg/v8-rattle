// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/thread_cache.h

use rt::{Place as _, Ptr, Text as _};

pub const INVALID_THREAD_CACHE_INDEX: usize = usize::MAX;

/// Static only struct, working as a wrapper of internal::ThreadCache.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadCache {
    pub _empty: u8,
}
