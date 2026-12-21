// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-utils.h

use crate::src::interpreter::bytecode_register::RegisterList;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeUtils {
    pub _empty: u8,
}

impl BytecodeUtils {
    /// Expose raw RegisterList construction to tests.
    #[inline]
    pub unsafe fn new_register_list(first_reg_index: i32, register_count: i32) -> RegisterList {
        RegisterList::with_first_reg_index(first_reg_index, register_count)
    }
}
