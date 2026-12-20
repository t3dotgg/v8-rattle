//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/erase.h

use crate::include::v8_context::Context;
use crate::include::v8_local_handle::Local;
use crate::include::v8_persistent_handle::Global;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__vector::vector::vector_Global_Context;
use crate::test_::common::copies::lib::__algorithm::remove::remove_3722;

#[inline]
pub unsafe fn erase_Global_Context_3ca8(__c: *mut vector_Global_Context, __v: *const Local<Context>) -> usize {
    let old_size = vector_Global_Context::size(__c);
    vector_Global_Context::erase___wrap_iter_const_Global_Context_ptr(
        __c,
        __wrap_iter::<*const Global<Context>>::new_T_56(remove_3722(
            vector_Global_Context::begin(__c),
            vector_Global_Context::end(__c),
            __v,
        )),
        __wrap_iter::<*const Global<Context>>::new_T_56(vector_Global_Context::end(__c)),
    );
    old_size.wrapping_sub(vector_Global_Context::size(__c))
}
