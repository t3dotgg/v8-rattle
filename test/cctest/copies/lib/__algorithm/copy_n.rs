//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_n.h

use crate::include::v8_debug::StackTrace_ScriptIdAndContext;
use crate::include::v8_profiler::AllocationProfile_Node;
use crate::src::copies::lib::__algorithm::copy::__copy_1205;
use crate::src::copies::lib::__algorithm::in_out_result::__in_out_result_8b59;
use crate::src::copies::lib::__iterator::wrap_iter::__Cr___wrap_iter_Node_ptr_ptr_5c006;
use crate::src::profiler::profile_generator::CodeEntryAndPosition;
use crate::test_::cctest::copies::lib::__algorithm::copy::{__copy_36e3, __copy_dcce};
use crate::test_::cctest::copies::lib::__algorithm::in_out_result::{__in_out_result_08fa, __in_out_result_95b0};

#[inline]
pub unsafe fn __copy_n_589a(
    __first: *const StackTrace_ScriptIdAndContext,
    __n: isize,
    __result: *mut StackTrace_ScriptIdAndContext,
) -> __in_out_result_08fa {
    if __n <= 0 {
        return __in_out_result_08fa { __in_: __first, __out_: __result };
    }
    __copy_36e3(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_c277(
    __first: *const CodeEntryAndPosition,
    __n: isize,
    __result: *mut CodeEntryAndPosition,
) -> __in_out_result_8b59 {
    if __n <= 0 {
        return __in_out_result_8b59 { __in_: __first, __out_: __result };
    }
    __copy_1205(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_fc9e(
    __first: __Cr___wrap_iter_Node_ptr_ptr_5c006,
    __n: isize,
    __result: *mut *mut AllocationProfile_Node,
) -> __in_out_result_95b0 {
    if __n <= 0 {
        return __in_out_result_95b0 { __in_: __first, __out_: __result };
    }
    __copy_dcce(__first, __first.op_add(__n), __result)
}
