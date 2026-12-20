// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/array

use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_bucket::PartitionBucket;
use crate::opaque::SlotSpanMetadata;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_PartitionBucket_112 {
    pub __elems_: [PartitionBucket; 112],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_SlotSpanMetadata_ptr_1024 {
    pub __elems_: [*mut SlotSpanMetadata; 1024],
}
