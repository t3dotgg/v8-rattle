// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-chunk-constants.h

use crate::include::v8_internal::PTR_COMPR_CAGE_RESERVATION_SIZE;
use crate::src::base::build_config::REGULAR_PAGE_SIZE;
use crate::src::common::globals::MAXIMAL_TRUSTED_RANGE_SIZE;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryChunkConstants {
    pub _empty: u8,
}

impl MemoryChunkConstants {
    pub const PAGES_IN_MAIN_CAGE: usize = PTR_COMPR_CAGE_RESERVATION_SIZE / REGULAR_PAGE_SIZE as usize;

    pub const PAGES_IN_TRUSTED_CAGE: usize = MAXIMAL_TRUSTED_RANGE_SIZE / REGULAR_PAGE_SIZE as usize;

    pub const MAIN_CAGE_METADATA_OFFSET: usize = 0;

    pub const TRUSTED_SPACE_METADATA_OFFSET: usize = Self::MAIN_CAGE_METADATA_OFFSET + Self::PAGES_IN_MAIN_CAGE;

    pub const CODE_RANGE_METADATA_OFFSET: usize = Self::TRUSTED_SPACE_METADATA_OFFSET + Self::PAGES_IN_TRUSTED_CAGE;

    pub const METADATA_POINTER_TABLE_SIZE_LOG2: usize = 15;

    pub const METADATA_POINTER_TABLE_SIZE: usize = (1i32 << Self::METADATA_POINTER_TABLE_SIZE_LOG2) as usize;

    pub const METADATA_POINTER_TABLE_SIZE_MASK: usize = Self::METADATA_POINTER_TABLE_SIZE - 1;
}
