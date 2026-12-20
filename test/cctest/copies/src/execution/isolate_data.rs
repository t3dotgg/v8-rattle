// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/isolate-data.h

use crate::src::execution::isolate_data::{IsolateData, IsolateData_RawArgument};

impl IsolateData {
    // Accessors for storage of raw arguments for runtime functions.
    #[inline]
    pub unsafe fn GetRawArgument_i32(this: *const Self, index: u32) -> i32 {
        *(&raw const (*(&raw const (*this).raw_arguments_ as *const IsolateData_RawArgument).offset(index as isize))
            .storage_ as *const i32)
    }

    #[inline]
    pub unsafe fn GetRawArgument_isize(this: *const Self, index: u32) -> isize {
        *(&raw const (*(&raw const (*this).raw_arguments_ as *const IsolateData_RawArgument).offset(index as isize))
            .storage_ as *const isize)
    }

    #[inline]
    pub unsafe fn GetRawArgument_usize(this: *const Self, index: u32) -> usize {
        *(&raw const (*(&raw const (*this).raw_arguments_ as *const IsolateData_RawArgument).offset(index as isize))
            .storage_ as *const usize)
    }
}
