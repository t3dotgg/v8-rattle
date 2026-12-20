//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_move_common.h

use crate::include::v8_inspector::V8URLBreakpoint;
use crate::include::v8_persistent_handle::Global_Context;
use crate::lib::__algorithm::copy::__copy_impl;
use crate::lib::__algorithm::move_::__move_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::lib::__iterator::wrap_iter::__wrap_iter_string_ptr;
use crate::src::copies::lib::__algorithm::unwrap_range::{__rewrap_range_0401, __unwrap_range_6b0a};
use crate::test_::common::copies::lib::__algorithm::in_out_result::{
    __in_out_result_0114, __in_out_result_28f4, __in_out_result_30ef, __in_out_result_5461, __in_out_result_5851,
    __in_out_result_8069, __in_out_result_8f90, __in_out_result_TestInfo_ptr_ptr_37c9,
    __in_out_result_TestInfo_ptr_ptr_66f3, __in_out_result_a81d, __in_out_result_const_EditType_ptr_EditType_ptr,
    __in_out_result_dfa4, __in_out_result_i8_ptr_ptr_i8_ptr_ptr, __in_out_result_string_ptr_0f4e,
    __in_out_result_string_ptr_19fd,
};
use crate::test_::common::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_06f8, __rewrap_iter_23e3, __rewrap_iter_47ba, __rewrap_iter_51f9, __rewrap_iter_7cee,
    __rewrap_iter_93bf, __rewrap_iter_EditType_ptr_c2d3, __rewrap_iter_a84a, __rewrap_iter_d358, __rewrap_iter_ebea,
    __rewrap_iter_i8_ptr_ptr_2fb9, __unwrap_iter_16d0, __unwrap_iter_1b64, __unwrap_iter_2166, __unwrap_iter_4768,
    __unwrap_iter_57eb, __unwrap_iter_5d43, __unwrap_iter_7b3b, __unwrap_iter_EditType_ptr_ef63, __unwrap_iter_ba72,
    __unwrap_iter_fe7e, __unwrap_iter_i8_ptr_ptr_ef16,
};
use crate::test_::common::copies::lib::__algorithm::unwrap_range::{
    __rewrap_range_353f, __rewrap_range_5fc8, __rewrap_range_88e0, __rewrap_range_TestInfo_ptr_ptr_3453,
    __rewrap_range_a238, __rewrap_range_ac2e, __rewrap_range_d63c, __rewrap_range_ef4a, __rewrap_range_fb8f,
    __rewrap_range_i8_ptr_ptr_i8_ptr_ptr_i8_ptr_ptr, __unwrap_range_4b09, __unwrap_range_861f,
    __unwrap_range_TestInfo_ptr_ptr_a63e, __unwrap_range_aa66, __unwrap_range_c525, __unwrap_range_cebf,
    __unwrap_range_d59e, __unwrap_range_f719, __unwrap_range_f86a, __unwrap_range_i8_ptr_ptr_i8_ptr_ptr,
};
use crate::test_::common::copies::lib::__iterator::insert_iterator::{
    insert_iterator_unordered_set_string, insert_iterator_vector_string,
};
use crate::test_::common::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator_TestInfo_ptr_ptr, reverse_iterator___wrap_iter_TestInfo_ptr_ptr,
};
use crate::test_::common::copies::lib::__iterator::wrap_iter::__wrap_iter_TestInfo_ptr_ptr;
use crate::test_::common::copies::lib::__string::constexpr_c_functions::{
    __constexpr_memmove_4c89, __constexpr_memmove_59e8, __constexpr_memmove_EditType_const_EditType,
    __constexpr_memmove_TestInfo_ptr_TestInfo_ptr, __constexpr_memmove_TestSuite_ptr_TestSuite_ptr,
    __constexpr_memmove_V8URLBreakpoint_6263, __constexpr_memmove_i8_ptr_i8_ptr,
};
use crate::test_::common::copies::lib::variant::variant_WasmValue_PrintSymbol;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{TestEventListener, TestInfo, TestSuite};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;

#[inline]
pub unsafe fn __copy_trivial_impl_i8_ptr_i8_ptr(
    __first: *mut *mut i8,
    __last: *mut *mut i8,
    __result: *mut *mut i8,
) -> __in_out_result_i8_ptr_ptr_i8_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_i8_ptr_i8_ptr(__result, __first, n);
    __in_out_result_i8_ptr_ptr_i8_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_2584(
    __first: *const variant_WasmValue_PrintSymbol,
    __last: *const variant_WasmValue_PrintSymbol,
    __result: *mut variant_WasmValue_PrintSymbol,
) -> __in_out_result_28f4 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_59e8(__result, __first, n);
    __in_out_result_28f4 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_EditType_EditType(
    __first: *const EditType,
    __last: *const EditType,
    __result: *mut EditType,
) -> __in_out_result_const_EditType_ptr_EditType_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_EditType_const_EditType(__result, __first, n);
    __in_out_result_const_EditType_ptr_EditType_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_11f0(
    __first: *const V8URLBreakpoint,
    __last: *const V8URLBreakpoint,
    __result: *mut V8URLBreakpoint,
) -> __in_out_result_0114 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_V8URLBreakpoint_6263(__result, __first, n);
    __in_out_result_0114 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_44e7(
    __first: *mut *mut TestEventListener,
    __last: *mut *mut TestEventListener,
    __result: *mut *mut TestEventListener,
) -> __in_out_result_5851 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_4c89(__result, __first, n);
    __in_out_result_5851 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_TestInfo_ptr_TestInfo_ptr(
    __first: *mut *mut TestInfo,
    __last: *mut *mut TestInfo,
    __result: *mut *mut TestInfo,
) -> __in_out_result_TestInfo_ptr_ptr_66f3 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_TestInfo_ptr_TestInfo_ptr(__result, __first, n);
    __in_out_result_TestInfo_ptr_ptr_66f3 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_TestSuite_ptr_TestSuite_ptr(
    __first: *mut *mut TestSuite,
    __last: *mut *mut TestSuite,
    __result: *mut *mut TestSuite,
) -> __in_out_result_30ef {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_TestSuite_ptr_TestSuite_ptr(__result, __first, n);
    __in_out_result_30ef { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_TestInfo_ptr_TestInfo_ptr(
    __first: *mut *mut TestInfo,
    __last: *mut *mut TestInfo,
    mut __result: *mut *mut TestInfo,
) -> __in_out_result_TestInfo_ptr_ptr_66f3 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_TestInfo_ptr_TestInfo_ptr(__result, __first, n);
    __in_out_result_TestInfo_ptr_ptr_66f3 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_TestSuite_ptr_TestSuite_ptr(
    __first: *mut *mut TestSuite,
    __last: *mut *mut TestSuite,
    mut __result: *mut *mut TestSuite,
) -> __in_out_result_30ef {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_TestSuite_ptr_TestSuite_ptr(__result, __first, n);
    __in_out_result_30ef { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_679e(
    __first: *const variant_WasmValue_PrintSymbol,
    __last: *const variant_WasmValue_PrintSymbol,
    __out_first: *mut variant_WasmValue_PrintSymbol,
) -> __in_out_result_28f4 {
    let range = __unwrap_range_861f(__first, __last);
    let result: __in_out_result_28f4 =
        rt::zeroed!(__copy_impl).call_55ff(range.first, range.second, __unwrap_iter_57eb(__out_first));
    __in_out_result_28f4 {
        __in_: __rewrap_range_ef4a(__first, result.__in_),
        __out_: __rewrap_iter_47ba(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_aa9c(
    __first: *const EditType,
    __last: *const EditType,
    __out_first: *mut EditType,
) -> __in_out_result_const_EditType_ptr_EditType_ptr {
    let range = __unwrap_range_f86a(__first, __last);
    let result: __in_out_result_const_EditType_ptr_EditType_ptr = rt::zeroed!(__copy_impl)
        .call_const_EditType_EditType_0(range.first, range.second, __unwrap_iter_EditType_ptr_ef63(__out_first));
    __in_out_result_const_EditType_ptr_EditType_ptr {
        __in_: __rewrap_range_d63c(__first, result.__in_),
        __out_: __rewrap_iter_EditType_ptr_c2d3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_cb31(
    __first: *const V8URLBreakpoint,
    __last: *const V8URLBreakpoint,
    __out_first: *mut V8URLBreakpoint,
) -> __in_out_result_0114 {
    let range = __unwrap_range_d59e(__first, __last);
    let result: __in_out_result_0114 =
        rt::zeroed!(__copy_impl).call_54be(range.first, range.second, __unwrap_iter_4768(__out_first));
    __in_out_result_0114 {
        __in_: __rewrap_range_88e0(__first, result.__in_),
        __out_: __rewrap_iter_93bf(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_79c3(
    __first: __wrap_iter_TestInfo_ptr_ptr,
    __last: __wrap_iter_TestInfo_ptr_ptr,
    __out_first: __wrap_iter_TestInfo_ptr_ptr,
) -> __in_out_result_8069 {
    let range = __unwrap_range_4b09(__first, __last);
    let result: __in_out_result_TestInfo_ptr_ptr_66f3 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_TestInfo_ptr_TestInfo_ptr_0(range.first, range.second, __unwrap_iter_ba72(__out_first));
    __in_out_result_8069 {
        __in_: __rewrap_range_5fc8(__first, result.__in_),
        __out_: __rewrap_iter_23e3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2441(
    __first: *mut *mut TestSuite,
    __last: *mut *mut TestSuite,
    __out_first: *mut *mut TestSuite,
) -> __in_out_result_30ef {
    let range = __unwrap_range_f719(__first, __last);
    let result: __in_out_result_30ef = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_TestSuite_ptr_TestSuite_ptr_0(range.first, range.second, __unwrap_iter_1b64(__out_first));
    __in_out_result_30ef {
        __in_: __rewrap_range_ac2e(__first, result.__in_),
        __out_: __rewrap_iter_7cee(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_19c2(
    __first: *mut *mut i8,
    __last: *mut *mut i8,
    __out_first: *mut *mut i8,
) -> __in_out_result_i8_ptr_ptr_i8_ptr_ptr {
    let range = __unwrap_range_i8_ptr_ptr_i8_ptr_ptr(__first, __last);
    let result: __in_out_result_i8_ptr_ptr_i8_ptr_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_i8_ptr_i8_ptr_0(range.first, range.second, __unwrap_iter_i8_ptr_ptr_ef16(__out_first));
    __in_out_result_i8_ptr_ptr_i8_ptr_ptr {
        __in_: __rewrap_range_i8_ptr_ptr_i8_ptr_ptr_i8_ptr_ptr(__first, result.__in_),
        __out_: __rewrap_iter_i8_ptr_ptr_2fb9(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_4516(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __out_first: insert_iterator_unordered_set_string,
) -> __in_out_result_dfa4 {
    let range = __unwrap_range_6b0a(__first, __last);
    let result: __in_out_result_string_ptr_0f4e = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_string_ptr_f2f7(
        range.first,
        range.second,
        __unwrap_iter_16d0(__out_first),
    );
    __in_out_result_dfa4 {
        __in_: __rewrap_range_0401(__first, result.__in_),
        __out_: __rewrap_iter_06f8(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_3200(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __out_first: insert_iterator_vector_string,
) -> __in_out_result_a81d {
    let range = __unwrap_range_6b0a(__first, __last);
    let result: __in_out_result_string_ptr_19fd = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_string_ptr_8c62(
        range.first,
        range.second,
        __unwrap_iter_5d43(__out_first),
    );
    __in_out_result_a81d {
        __in_: __rewrap_range_0401(__first, result.__in_),
        __out_: __rewrap_iter_51f9(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_5faa(
    __first: __wrap_iter_TestInfo_ptr_ptr,
    __last: __wrap_iter_TestInfo_ptr_ptr,
    __out_first: __wrap_iter_TestInfo_ptr_ptr,
) -> __in_out_result_8069 {
    let range = __unwrap_range_4b09(__first, __last);
    let result: __in_out_result_TestInfo_ptr_ptr_66f3 = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_TestInfo_ptr_TestInfo_ptr_0(range.first, range.second, __unwrap_iter_ba72(__out_first));
    __in_out_result_8069 {
        __in_: __rewrap_range_5fc8(__first, result.__in_),
        __out_: __rewrap_iter_23e3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_fcda(
    __first: reverse_iterator_TestInfo_ptr_ptr,
    __last: reverse_iterator_TestInfo_ptr_ptr,
    __out_first: reverse_iterator___wrap_iter_TestInfo_ptr_ptr,
) -> __in_out_result_8f90 {
    let range = __unwrap_range_c525(__first, __last);
    let result: __in_out_result_8f90 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_8836(
        range.first,
        range.second,
        __unwrap_iter_2166(__out_first),
    );
    __in_out_result_8f90 {
        __in_: __rewrap_range_fb8f(__first, result.__in_),
        __out_: __rewrap_iter_ebea(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f161(
    __first: *mut *mut TestEventListener,
    __last: *mut *mut TestEventListener,
    __out_first: *mut *mut TestEventListener,
) -> __in_out_result_5851 {
    let range = __unwrap_range_cebf(__first, __last);
    let result: __in_out_result_5851 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_a44b(
        range.first,
        range.second,
        __unwrap_iter_7b3b(__out_first),
    );
    __in_out_result_5851 {
        __in_: __rewrap_range_353f(__first, result.__in_),
        __out_: __rewrap_iter_a84a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_c302(
    __first: *mut *mut TestInfo,
    __last: *mut *mut TestInfo,
    __out_first: __wrap_iter_TestInfo_ptr_ptr,
) -> __in_out_result_TestInfo_ptr_ptr_37c9 {
    let range = __unwrap_range_TestInfo_ptr_ptr_a63e(__first, __last);
    let result: __in_out_result_TestInfo_ptr_ptr_66f3 = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_TestInfo_ptr_TestInfo_ptr_0(range.first, range.second, __unwrap_iter_ba72(__out_first));
    __in_out_result_TestInfo_ptr_ptr_37c9 {
        __in_: __rewrap_range_TestInfo_ptr_ptr_3453(__first, result.__in_),
        __out_: __rewrap_iter_23e3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_c783(
    __first: *mut *mut TestSuite,
    __last: *mut *mut TestSuite,
    __out_first: *mut *mut TestSuite,
) -> __in_out_result_30ef {
    let range = __unwrap_range_f719(__first, __last);
    let result: __in_out_result_30ef = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_TestSuite_ptr_TestSuite_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_1b64(__out_first),
    );
    __in_out_result_30ef {
        __in_: __rewrap_range_ac2e(__first, result.__in_),
        __out_: __rewrap_iter_7cee(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_fc24(
    __first: *mut Global_Context,
    __last: *mut Global_Context,
    __out_first: *mut Global_Context,
) -> __in_out_result_5461 {
    let range = __unwrap_range_aa66(__first, __last);
    let result: __in_out_result_5461 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_9ace(
        range.first,
        range.second,
        __unwrap_iter_fe7e(__out_first),
    );
    __in_out_result_5461 {
        __in_: __rewrap_range_a238(__first, result.__in_),
        __out_: __rewrap_iter_d358(__out_first, result.__out_),
    }
}
