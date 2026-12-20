//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::lib::__optional::optional::{
    __Cr___optional_destruct_base_48189, __Cr_optional_15d95, __optional_storage_base_CodeCommentsIterator,
};
use crate::src::codegen::code_comments::CodeCommentsIterator;
use crate::src::snapshot::copies::lib::__memory::construct_at::__construct_at_b4f0;

impl __optional_storage_base_CodeCommentsIterator {
    #[inline]
    pub unsafe fn __construct_usize_u32(this: *mut Self, __args: usize, __args_2: u32) {
        __construct_at_b4f0(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __Cr_optional_15d95<CodeCommentsIterator> {
    #[inline]
    pub unsafe fn emplace_usize_u32_0(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut u32,
    ) -> *mut CodeCommentsIterator {
        __Cr___optional_destruct_base_48189::<CodeCommentsIterator>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_CodeCommentsIterator::__construct_usize_u32(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_CodeCommentsIterator::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}
