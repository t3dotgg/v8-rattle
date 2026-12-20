// Copyright 2018 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/pod_array.h

use crate::lib::memory::{UniquePtrU8ArrayPODArrayDeleter, allocator};
use crate::third_party::re2::src::re2::pod_array::{PODArray, PODArrayDeleter};

impl PODArray<u8> {
    #[inline]
    pub unsafe fn with_len_u8(len: i32) -> Self {
        Self {
            ptr: UniquePtrU8ArrayPODArrayDeleter::with_ptr(
                allocator::<u8>::allocate_2(&mut rt::zeroed!(allocator<u8>), len as usize),
                PODArrayDeleter::<u8>::with_len(len),
            ),
        }
    }
}
