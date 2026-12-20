// Copyright 2013 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/partition_alloc.h

use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_root::PartitionRoot;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartitionAllocator {
    pub partition_root_: PartitionRoot,
}

impl PartitionAllocator {
    #[inline(always)]
    pub unsafe fn root(this: *mut Self) -> *mut PartitionRoot { &raw mut (*this).partition_root_ }
}
