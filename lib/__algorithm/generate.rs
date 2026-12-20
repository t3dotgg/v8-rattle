//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/generate.h

use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_u32_ptr;
use crate::test_::unittests::copies::lib::__algorithm::for_each::for_each___wrap_iter_u32_ptr_Lambda;
use crate::third_party::fuzztest::src::fuzztest::internal::seed_seq::MakeSeedMaterial_Lambda;

#[inline]
pub unsafe fn generate___wrap_iter_u32_ptr_Lambda(
    __first: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    mut __gen: MakeSeedMaterial_Lambda,
) {
    for_each___wrap_iter_u32_ptr_Lambda(
        __first,
        __last,
        generate___wrap_iter_u32_ptr_Lambda_Lambda { __gen: &raw mut __gen },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct generate___wrap_iter_u32_ptr_Lambda_Lambda {
    pub __gen: *mut MakeSeedMaterial_Lambda,
}

impl generate___wrap_iter_u32_ptr_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __element: *mut u32) {
        *__element = MakeSeedMaterial_Lambda::call((*this).__gen);
    }
}
