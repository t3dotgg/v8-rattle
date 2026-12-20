//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_range.h

use crate::include::v8_debug::StackTrace_ScriptIdAndContext;
use crate::include::v8_profiler::AllocationProfile_Node;
use crate::src::copies::lib::__iterator::wrap_iter::__Cr___wrap_iter_Node_ptr_ptr_5c006;
use crate::src::copies::lib::__utility::pair::{__Cr_pair_Node_ptr_ptr_Node_ptr_ptr_fb9f6, pair_u32_i32};
use crate::src::profiler::profile_generator::CodeEntry;
use crate::test_::cctest::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_0005, __rewrap_iter_148a, __rewrap_iter_66c5, __rewrap_iter_8187, __rewrap_iter_ac9b,
    __unwrap_iter_07b1, __unwrap_iter_320b, __unwrap_iter_454e, __unwrap_iter_5a11, __unwrap_iter_8021,
    __unwrap_iter_a15e, __unwrap_iter_e55f,
};
use crate::test_::cctest::copies::lib::__utility::pair::{pair_333a, pair_6ba3, pair_ada5, pair_b20f, pair_b744, pair_f5d5};
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;

#[inline]
pub unsafe fn __unwrap_range_b95c(
    __first: *const DefineNamedOwnICInterceptorConfig,
    __last: *const DefineNamedOwnICInterceptorConfig,
) -> pair_b20f {
    pair_b20f::new_9101(__unwrap_iter_8021(__first), __unwrap_iter_8021(__last))
}

#[inline]
pub unsafe fn __unwrap_range_3cbb(__first: *const pair_u32_i32, __last: *const pair_u32_i32) -> pair_ada5 {
    pair_ada5::new_0bbe(__unwrap_iter_a15e(__first), __unwrap_iter_a15e(__last))
}

#[inline]
pub unsafe fn __unwrap_range_dfe0(
    __first: *const StackTrace_ScriptIdAndContext,
    __last: *const StackTrace_ScriptIdAndContext,
) -> pair_6ba3 {
    pair_6ba3::new_f138(__unwrap_iter_5a11(__first), __unwrap_iter_5a11(__last))
}

#[inline]
pub unsafe fn __unwrap_range_69a6(
    __first: __Cr___wrap_iter_Node_ptr_ptr_5c006,
    __last: __Cr___wrap_iter_Node_ptr_ptr_5c006,
) -> __Cr_pair_Node_ptr_ptr_Node_ptr_ptr_fb9f6 {
    __Cr_pair_Node_ptr_ptr_Node_ptr_ptr_fb9f6::new_Node_ptr_ptr_Node_ptr_ptr_0(
        __unwrap_iter_07b1(__first),
        __unwrap_iter_07b1(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_bf7c(
    __first: *const *mut AllocationProfile_Node,
    __last: *const *mut AllocationProfile_Node,
) -> pair_333a {
    pair_333a::new_6893(__unwrap_iter_320b(__first), __unwrap_iter_320b(__last))
}

#[inline]
pub unsafe fn __unwrap_range_c579(__first: *mut *mut CodeEntry, __last: *mut *mut CodeEntry) -> pair_f5d5 {
    pair_f5d5::new_5637(__unwrap_iter_e55f(__first), __unwrap_iter_e55f(__last))
}

#[inline]
pub unsafe fn __unwrap_range_20d6(__first: *const *mut CodeEntry, __last: *const *mut CodeEntry) -> pair_b744 {
    pair_b744::new_4e5c(__unwrap_iter_454e(__first), __unwrap_iter_454e(__last))
}

#[inline]
pub unsafe fn __rewrap_range_2f60(
    __orig_iter: *const StackTrace_ScriptIdAndContext,
    __iter: *const StackTrace_ScriptIdAndContext,
) -> *const StackTrace_ScriptIdAndContext {
    __rewrap_iter_ac9b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_c0f6(
    __orig_iter: __Cr___wrap_iter_Node_ptr_ptr_5c006,
    __iter: *mut *mut AllocationProfile_Node,
) -> __Cr___wrap_iter_Node_ptr_ptr_5c006 {
    __rewrap_iter_0005(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_9371(
    __orig_iter: *const *mut AllocationProfile_Node,
    __iter: *const *mut AllocationProfile_Node,
) -> *const *mut AllocationProfile_Node {
    __rewrap_iter_148a(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_f3a1(
    __orig_iter: *mut *mut CodeEntry,
    __iter: *mut *mut CodeEntry,
) -> *mut *mut CodeEntry {
    __rewrap_iter_66c5(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_56be(
    __orig_iter: *const *mut CodeEntry,
    __iter: *const *mut CodeEntry,
) -> *const *mut CodeEntry {
    __rewrap_iter_8187(__orig_iter, __iter)
}
