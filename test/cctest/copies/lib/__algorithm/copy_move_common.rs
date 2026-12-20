//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_move_common.h

use crate::include::v8_debug::StackTrace_ScriptIdAndContext;
use crate::include::v8_profiler::AllocationProfile_Node;
use crate::lib::__algorithm::copy::__copy_impl;
use crate::src::copies::lib::__algorithm::in_out_result::__Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68;
use crate::src::copies::lib::__algorithm::unwrap_iter::{__rewrap_iter_Node_ptr_ptr_d37e, __unwrap_iter_Node_ptr_ptr_eb0f};
use crate::src::copies::lib::__algorithm::unwrap_range::{
    __Cr___unwrap_range_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_35_f84f6, __rewrap_range_Node_ptr_ptr_2a82,
};
use crate::src::copies::lib::__iterator::wrap_iter::__Cr___wrap_iter_Node_ptr_ptr_5c006;
use crate::src::profiler::profile_generator::CodeEntry;
use crate::test_::cctest::copies::lib::__algorithm::in_out_result::{
    __in_out_result_08fa, __in_out_result_41ae, __in_out_result_7a83, __in_out_result_95b0,
    __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr,
};
use crate::test_::cctest::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_66c5, __rewrap_iter_8b2f, __unwrap_iter_6a2d, __unwrap_iter_e55f,
};
use crate::test_::cctest::copies::lib::__algorithm::unwrap_range::{
    __rewrap_range_2f60, __rewrap_range_56be, __rewrap_range_9371, __rewrap_range_c0f6, __rewrap_range_f3a1,
    __unwrap_range_20d6, __unwrap_range_69a6, __unwrap_range_bf7c, __unwrap_range_c579, __unwrap_range_dfe0,
};
use crate::test_::cctest::copies::lib::__string::constexpr_c_functions::{
    __constexpr_memmove_9a29, __constexpr_memmove_CodeEntry_ptr_CodeEntry_ptr, __constexpr_memmove_CodeEntry_ptr_e112,
    __constexpr_memmove_Node_ptr_const_Node_ptr,
};

#[inline]
pub unsafe fn __copy_trivial_impl_7b1f(
    __first: *const StackTrace_ScriptIdAndContext,
    __last: *const StackTrace_ScriptIdAndContext,
    __result: *mut StackTrace_ScriptIdAndContext,
) -> __in_out_result_08fa {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_9a29(__result, __first, n);
    __in_out_result_08fa { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Node_ptr_Node_ptr(
    __first: *const *mut AllocationProfile_Node,
    __last: *const *mut AllocationProfile_Node,
    __result: *mut *mut AllocationProfile_Node,
) -> __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Node_ptr_const_Node_ptr(__result, __first, n);
    __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_CodeEntry_ptr_CodeEntry_ptr(
    __first: *mut *mut CodeEntry,
    __last: *mut *mut CodeEntry,
    __result: *mut *mut CodeEntry,
) -> __in_out_result_41ae {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_CodeEntry_ptr_CodeEntry_ptr(__result, __first, n);
    __in_out_result_41ae { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_253c(
    __first: *const *mut CodeEntry,
    __last: *const *mut CodeEntry,
    __result: *mut *mut CodeEntry,
) -> __in_out_result_7a83 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_CodeEntry_ptr_e112(__result, __first, n);
    __in_out_result_7a83 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5325(
    __first: *const StackTrace_ScriptIdAndContext,
    __last: *const StackTrace_ScriptIdAndContext,
    __out_first: *mut StackTrace_ScriptIdAndContext,
) -> __in_out_result_08fa {
    let range = __unwrap_range_dfe0(__first, __last);
    let result: __in_out_result_08fa =
        rt::zeroed!(__copy_impl).call_2750(range.first, range.second, __unwrap_iter_6a2d(__out_first));
    __in_out_result_08fa {
        __in_: __rewrap_range_2f60(__first, result.__in_),
        __out_: __rewrap_iter_8b2f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_ab9d(
    __first: __Cr___wrap_iter_Node_ptr_ptr_5c006,
    __last: __Cr___wrap_iter_Node_ptr_ptr_5c006,
    __out_first: *mut *mut AllocationProfile_Node,
) -> __in_out_result_95b0 {
    let range = __unwrap_range_69a6(__first, __last);
    let result: __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68 = rt::zeroed!(__copy_impl)
        .__Cr_call_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_b82b8(
            range.first,
            range.second,
            __unwrap_iter_Node_ptr_ptr_eb0f(__out_first),
        );
    __in_out_result_95b0 {
        __in_: __rewrap_range_c0f6(__first, result.__in_),
        __out_: __rewrap_iter_Node_ptr_ptr_d37e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_a6a2(
    __first: *mut *mut AllocationProfile_Node,
    __last: *mut *mut AllocationProfile_Node,
    __out_first: *mut *mut AllocationProfile_Node,
) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68 {
    let range = __Cr___unwrap_range_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_35_f84f6(__first, __last);
    let result: __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68 = rt::zeroed!(__copy_impl)
        .__Cr_call_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_b82b8(
            range.first,
            range.second,
            __unwrap_iter_Node_ptr_ptr_eb0f(__out_first),
        );
    __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68 {
        __in_: __rewrap_range_Node_ptr_ptr_2a82(__first, result.__in_),
        __out_: __rewrap_iter_Node_ptr_ptr_d37e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_063e(
    __first: *const *mut AllocationProfile_Node,
    __last: *const *mut AllocationProfile_Node,
    __out_first: *mut *mut AllocationProfile_Node,
) -> __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
    let range = __unwrap_range_bf7c(__first, __last);
    let result: __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr = rt::zeroed!(__copy_impl)
        .__Cr_call_const_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_036c9(
            range.first,
            range.second,
            __unwrap_iter_Node_ptr_ptr_eb0f(__out_first),
        );
    __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
        __in_: __rewrap_range_9371(__first, result.__in_),
        __out_: __rewrap_iter_Node_ptr_ptr_d37e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_fbd6(
    __first: *mut *mut CodeEntry,
    __last: *mut *mut CodeEntry,
    __out_first: *mut *mut CodeEntry,
) -> __in_out_result_41ae {
    let range = __unwrap_range_c579(__first, __last);
    let result: __in_out_result_41ae = rt::zeroed!(__copy_impl).call_CodeEntry_ptr_CodeEntry_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_e55f(__out_first),
    );
    __in_out_result_41ae {
        __in_: __rewrap_range_f3a1(__first, result.__in_),
        __out_: __rewrap_iter_66c5(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_8749(
    __first: *const *mut CodeEntry,
    __last: *const *mut CodeEntry,
    __out_first: *mut *mut CodeEntry,
) -> __in_out_result_7a83 {
    let range = __unwrap_range_20d6(__first, __last);
    let result: __in_out_result_7a83 =
        rt::zeroed!(__copy_impl).call_61a2(range.first, range.second, __unwrap_iter_e55f(__out_first));
    __in_out_result_7a83 {
        __in_: __rewrap_range_56be(__first, result.__in_),
        __out_: __rewrap_iter_66c5(__out_first, result.__out_),
    }
}
