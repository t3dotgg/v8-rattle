//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__string/constexpr_c_functions.h

use crate::include::v8_debug::StackTrace_ScriptIdAndContext;
use crate::include::v8_profiler::AllocationProfile_Node;
use crate::lib::__utility::element_count::__element_count;
use crate::src::profiler::profile_generator::CodeEntry;

#[inline]
pub unsafe fn __constexpr_memmove_Node_ptr_const_Node_ptr(
    __dest: *mut *mut AllocationProfile_Node,
    __src: *const *mut AllocationProfile_Node,
    __n: __element_count,
) -> *mut *mut AllocationProfile_Node {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut AllocationProfile_Node>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_9a29(
    __dest: *mut StackTrace_ScriptIdAndContext,
    __src: *const StackTrace_ScriptIdAndContext,
    __n: __element_count,
) -> *mut StackTrace_ScriptIdAndContext {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<StackTrace_ScriptIdAndContext>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_CodeEntry_ptr_CodeEntry_ptr(
    __dest: *mut *mut CodeEntry,
    __src: *mut *mut CodeEntry,
    __n: __element_count,
) -> *mut *mut CodeEntry {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut CodeEntry>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_CodeEntry_ptr_e112(
    __dest: *mut *mut CodeEntry,
    __src: *const *mut CodeEntry,
    __n: __element_count,
) -> *mut *mut CodeEntry {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut CodeEntry>()));
    __dest
}
