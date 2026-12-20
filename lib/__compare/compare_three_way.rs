// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__compare/compare_three_way.h

use crate::lib::__compare::ordering::strong_ordering;
use crate::src::wasm::wasm_code_manager::NativeModule;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct compare_three_way {
    pub _empty: u8,
}

impl compare_three_way {
    #[inline]
    pub unsafe fn call_NativeModule_ptr_ae7b(self, __t: *mut NativeModule, __u: *mut NativeModule) -> strong_ordering {
        if __t < __u {
            strong_ordering::less
        } else if __t > __u {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        }
    }
}
