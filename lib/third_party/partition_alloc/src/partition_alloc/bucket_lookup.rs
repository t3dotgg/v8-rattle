// Copyright 2025 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/bucket_lookup.h

use rt::{Place as _, Ptr, Text as _};

// `BucketIndexLookup` class provides 2-way mapping between "allocation size"
// and "bucket index".
// https://chromium.googlesource.com/chromium/src/+/HEAD/base/allocator/partition_allocator/buckets.md
//
// We have two different mappings; Neutral Bucket
// Distribution and Denser Bucket Distribution. As the name implies, Denser one
// has about twice as many buckets. Neutral Bucket Distribution leaves some
// buckets unused. This structure allows us to switch from Neutral to Denser at
// runtime easily. To simplify implementation, Neutral is implemented by
// rounding up indices from Denser (see `GetIndexForNeutralBuckets()`).
//
// Denser distribution is mixture of linear and exponential curve.
// For small size, we have a bucket for every `kAlignment` bytes linearly.
// For larger size, we have `kNumBucketsPerOrder` buckets for every power
// of two ("order"), exponentially.
//
// Constants in this file must be kept in sync with
// //tools/memory/partition_allocator/objects_per_size.py.
// LINT.IfChange

pub type BucketDistribution = u8;
pub mod bucket_distribution {
    pub const NEUTRAL: u8 = 0;
    pub const DENSER: u8 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BucketIndexLookup {
    pub _empty: u8,
}

impl BucketIndexLookup {
    /// 8 buckets per order (for the higher orders).
    /// Note: this is not what is used by neutral distribution, but the maximum
    /// amount of buckets per order. For neutral distribution, only 4 are used.
    pub const NUM_BUCKETS_PER_ORDER_BITS: usize = 3;

    /// The largest bucketed order is 20, storing nearly 1 MiB (983040 bytes
    /// precisely).
    pub const MAX_BUCKETED_ORDER: usize = 20;

    pub const MAX_BUCKET_SIZE: usize =
        (1 << Self::MAX_BUCKETED_ORDER) - (1 << (Self::MAX_BUCKETED_ORDER - Self::NUM_BUCKETS_PER_ORDER_BITS - 1));
}
