// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-chunk-constants.h

use crate::include::v8_internal::kPtrComprCageReservationSize;
use crate::src::base::build_config::kRegularPageSize;
use crate::src::common::globals::kMaximalTrustedRangeSize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryChunkConstants {
    pub _empty: u8,
}

impl MemoryChunkConstants {
    pub const kPagesInMainCage: usize = kPtrComprCageReservationSize / kRegularPageSize as usize;

    pub const kPagesInTrustedCage: usize = kMaximalTrustedRangeSize / kRegularPageSize as usize;

    pub const kMainCageMetadataOffset: usize = 0;

    pub const kTrustedSpaceMetadataOffset: usize = Self::kMainCageMetadataOffset + Self::kPagesInMainCage;

    pub const kCodeRangeMetadataOffset: usize = Self::kTrustedSpaceMetadataOffset + Self::kPagesInTrustedCage;

    pub const kMetadataPointerTableSizeLog2: usize = 15;

    pub const kMetadataPointerTableSize: usize = (1i32 << Self::kMetadataPointerTableSizeLog2) as usize;

    pub const kMetadataPointerTableSizeMask: usize = Self::kMetadataPointerTableSize - 1;
}
