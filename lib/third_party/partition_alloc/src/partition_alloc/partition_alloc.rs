// Copyright 2013 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/partition_alloc.h

use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_root::PartitionRoot;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartitionAllocator {
    pub partition_root: PartitionRoot,
}

impl PartitionAllocator {
    #[inline(always)]
    pub unsafe fn root(&self) -> Ptr<PartitionRoot> { self.partition_root.p() }
}
