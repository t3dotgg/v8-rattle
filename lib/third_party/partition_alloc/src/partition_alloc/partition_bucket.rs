// Copyright 2018 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/partition_bucket.h

use crate::opaque::SlotSpanMetadata;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartitionBucket {
    /// Accessed most in hot path => goes first. Only nullptr for invalid buckets,
    /// may be pointing to the sentinel.
    pub active_slot_spans_head: Ptr<SlotSpanMetadata>,
    pub empty_slot_spans_head: Ptr<SlotSpanMetadata>,
    pub decommitted_slot_spans_head: Ptr<SlotSpanMetadata>,
    pub slot_size: usize,
    pub bits: u32,
    /// `slot_size_reciprocal` is used to improve the performance of
    /// `GetSlotOffset`. It is computed as `(1 / size) * (2 ** M)` where M is
    /// chosen to provide the desired accuracy. As a result, we can replace a slow
    /// integer division (or modulo) operation with a pair of multiplication and a
    /// bit shift, i.e. `value / size` becomes `(value * size_reciprocal) >> M`.
    pub slot_size_reciprocal: usize,
    pub can_store_raw_size: bool,
}

impl PartitionBucket {
    #[inline(always)]
    pub unsafe fn num_system_pages_per_slot_span(&self) -> u32 { rt::bits_get(&raw const self.bits, 0, 8) as u32 }

    #[inline(always)]
    pub unsafe fn set_num_system_pages_per_slot_span(&self, value: u32) {
        rt::bits_set((&raw const self.bits).cast_mut(), 0, 8, value as u32)
    }

    #[inline(always)]
    pub unsafe fn num_full_slot_spans(&self) -> u32 { rt::bits_get(&raw const self.bits, 8, 24) as u32 }

    #[inline(always)]
    pub unsafe fn set_num_full_slot_spans(&self, value: u32) {
        rt::bits_set((&raw const self.bits).cast_mut(), 8, 24, value as u32)
    }
}
