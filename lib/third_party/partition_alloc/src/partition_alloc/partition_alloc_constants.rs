// Copyright 2018 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/partition_alloc_constants.h

pub type SlotSpanRingMaxSize = i16;
pub const kSmall: SlotSpanRingMaxSize = 1 << 4;
pub const kMedium: SlotSpanRingMaxSize = 1 << 7;
pub const kLarge: SlotSpanRingMaxSize = 1 << 10;

/// This is the maximum ring size supported across all modes:
pub const kMaxEmptySlotSpanRingSize: usize = kLarge as usize;
