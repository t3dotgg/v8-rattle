// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/shim/allocator_shim.h

use rt::{Place as _, Ptr, Text as _};

pub type BucketDistribution = u8;
pub mod bucket_distribution {
    pub const NEUTRAL: u8 = 0;
    pub const DENSER: u8 = 1;
}
