//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy.h

use crate::include::v8_debug::StackTrace_ScriptIdAndContext;
use crate::include::v8_profiler::AllocationProfile_Node;
use crate::lib::__algorithm::copy::__copy_impl;
use crate::src::copies::lib::__algorithm::copy_move_common::__Cr___copy_trivial_impl_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_58_49062;
use crate::src::copies::lib::__algorithm::in_out_result::__Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68;
use crate::src::copies::lib::__iterator::wrap_iter::__Cr___wrap_iter_Node_ptr_ptr_5c006;
use crate::src::profiler::profile_generator::CodeEntry;
use crate::test_::cctest::copies::lib::__algorithm::copy_move_common::{
    __copy_move_unwrap_iters___copy_impl_063e, __copy_move_unwrap_iters___copy_impl_5325,
    __copy_move_unwrap_iters___copy_impl_8749, __copy_move_unwrap_iters___copy_impl_a6a2,
    __copy_move_unwrap_iters___copy_impl_ab9d, __copy_move_unwrap_iters___copy_impl_fbd6, __copy_trivial_impl_253c,
    __copy_trivial_impl_7b1f, __copy_trivial_impl_CodeEntry_ptr_CodeEntry_ptr,
    __copy_trivial_impl_const_Node_ptr_Node_ptr,
};
use crate::test_::cctest::copies::lib::__algorithm::in_out_result::{
    __in_out_result_08fa, __in_out_result_41ae, __in_out_result_7a83, __in_out_result_95b0,
    __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr,
};

impl __copy_impl {
    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_2750(
        self,
        __first: *const StackTrace_ScriptIdAndContext,
        __last: *const StackTrace_ScriptIdAndContext,
        __result: *mut StackTrace_ScriptIdAndContext,
    ) -> __in_out_result_08fa {
        __copy_trivial_impl_7b1f(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_b82b8(
        self,
        __first: *mut *mut AllocationProfile_Node,
        __last: *mut *mut AllocationProfile_Node,
        __result: *mut *mut AllocationProfile_Node,
    ) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68 {
        __Cr___copy_trivial_impl_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_58_49062(
            __first, __last, __result,
        )
    }

    #[inline]
    pub unsafe fn __Cr_call_const_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_036c9(
        self,
        __first: *const *mut AllocationProfile_Node,
        __last: *const *mut AllocationProfile_Node,
        __result: *mut *mut AllocationProfile_Node,
    ) -> __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
        __copy_trivial_impl_const_Node_ptr_Node_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_CodeEntry_ptr_CodeEntry_ptr_0(
        self,
        __first: *mut *mut CodeEntry,
        __last: *mut *mut CodeEntry,
        __result: *mut *mut CodeEntry,
    ) -> __in_out_result_41ae {
        __copy_trivial_impl_CodeEntry_ptr_CodeEntry_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_61a2(
        self,
        __first: *const *mut CodeEntry,
        __last: *const *mut CodeEntry,
        __result: *mut *mut CodeEntry,
    ) -> __in_out_result_7a83 {
        __copy_trivial_impl_253c(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __copy_36e3(
    __first: *const StackTrace_ScriptIdAndContext,
    __last: *const StackTrace_ScriptIdAndContext,
    __result: *mut StackTrace_ScriptIdAndContext,
) -> __in_out_result_08fa {
    __copy_move_unwrap_iters___copy_impl_5325(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_dcce(
    __first: __Cr___wrap_iter_Node_ptr_ptr_5c006,
    __last: __Cr___wrap_iter_Node_ptr_ptr_5c006,
    __result: *mut *mut AllocationProfile_Node,
) -> __in_out_result_95b0 {
    __copy_move_unwrap_iters___copy_impl_ab9d(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_Node_ptr_ptr_8fdb(
    __first: *mut *mut AllocationProfile_Node,
    __last: *mut *mut AllocationProfile_Node,
    __result: *mut *mut AllocationProfile_Node,
) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68 {
    __copy_move_unwrap_iters___copy_impl_a6a2(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_8a75(
    __first: *const *mut AllocationProfile_Node,
    __last: *const *mut AllocationProfile_Node,
    __result: *mut *mut AllocationProfile_Node,
) -> __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
    __copy_move_unwrap_iters___copy_impl_063e(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_ad95(
    __first: *mut *mut CodeEntry,
    __last: *mut *mut CodeEntry,
    __result: *mut *mut CodeEntry,
) -> __in_out_result_41ae {
    __copy_move_unwrap_iters___copy_impl_fbd6(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_dfef(
    __first: *const *mut CodeEntry,
    __last: *const *mut CodeEntry,
    __result: *mut *mut CodeEntry,
) -> __in_out_result_7a83 {
    __copy_move_unwrap_iters___copy_impl_8749(__first, __last, __result)
}

#[inline]
pub unsafe fn copy_4fba(
    __first: *const StackTrace_ScriptIdAndContext,
    __last: *const StackTrace_ScriptIdAndContext,
    __result: *mut StackTrace_ScriptIdAndContext,
) -> *mut StackTrace_ScriptIdAndContext {
    __copy_36e3(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_Node_ptr_ptr_Node_ptr_ptr(
    __first: *mut *mut AllocationProfile_Node,
    __last: *mut *mut AllocationProfile_Node,
    __result: *mut *mut AllocationProfile_Node,
) -> *mut *mut AllocationProfile_Node {
    __copy_Node_ptr_ptr_8fdb(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_Node_ptr_ptr_Node_ptr_ptr(
    __first: *const *mut AllocationProfile_Node,
    __last: *const *mut AllocationProfile_Node,
    __result: *mut *mut AllocationProfile_Node,
) -> *mut *mut AllocationProfile_Node {
    __copy_8a75(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_9d98(
    __first: *mut *mut CodeEntry,
    __last: *mut *mut CodeEntry,
    __result: *mut *mut CodeEntry,
) -> *mut *mut CodeEntry {
    __copy_ad95(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_4f6f(
    __first: *const *mut CodeEntry,
    __last: *const *mut CodeEntry,
    __result: *mut *mut CodeEntry,
) -> *mut *mut CodeEntry {
    __copy_dfef(__first, __last, __result).__out_
}
