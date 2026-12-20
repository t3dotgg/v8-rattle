//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/destroy.h

use crate::test_::cctest::copies::lib::__memory::allocator::{
    allocator_DynamicScriptCompiledEvent, allocator_PersistentScriptData, allocator_SymbolVectorElem,
};
use crate::test_::cctest::copies::lib::__memory::allocator_traits::{
    allocator_traits_6866, allocator_traits_allocator_PersistentScriptData, allocator_traits_allocator_SymbolVectorElem,
};
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolVectorElem;

// Destroy all elements in [__first, __last) from left to right using allocator destruction.
#[inline]
pub unsafe fn __allocator_destroy_8c10(
    __alloc: *mut allocator_DynamicScriptCompiledEvent,
    mut __first: *mut DynamicScriptCompiledEvent,
    __last: *mut DynamicScriptCompiledEvent,
) {
    while __first != __last {
        allocator_traits_6866::destroy_DynamicScriptCompiledEvent_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d15f(
    __alloc: *mut allocator_PersistentScriptData,
    mut __first: *mut PersistentScriptData,
    __last: *mut PersistentScriptData,
) {
    while __first != __last {
        allocator_traits_allocator_PersistentScriptData::destroy_PersistentScriptData_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_ed3e(
    __alloc: *mut allocator_SymbolVectorElem,
    mut __first: *mut RegexParser_SymbolVectorElem,
    __last: *mut RegexParser_SymbolVectorElem,
) {
    while __first != __last {
        allocator_traits_allocator_SymbolVectorElem::destroy_SymbolVectorElem_0(*__alloc, __first);
        __first = __first.add(1);
    }
}
