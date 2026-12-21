// Copyright 2018 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/partition_alloc_constants.h

use rt::{Place as _, Ptr, Text as _};

pub type SlotSpanRingMaxSize = i16;
pub const SMALL: SlotSpanRingMaxSize = 1 << 4;
pub const MEDIUM: SlotSpanRingMaxSize = 1 << 7;
pub const LARGE: SlotSpanRingMaxSize = 1 << 10;

/// This is the maximum ring size supported across all modes:
pub const MAX_EMPTY_SLOT_SPAN_RING_SIZE: usize = LARGE as usize;
