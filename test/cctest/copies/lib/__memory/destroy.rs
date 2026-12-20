//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/destroy.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolVectorElem;

/// Destroy all elements in [__first, __last) from left to right using allocator destruction.
#[inline]
pub unsafe fn __allocator_destroy_8c10(
    __alloc: *mut allocator<DynamicScriptCompiledEvent>,
    mut __first: *mut DynamicScriptCompiledEvent,
    __last: *mut DynamicScriptCompiledEvent,
) {
    while __first != __last {
        allocator_traits::<allocator<DynamicScriptCompiledEvent>>::destroy_DynamicScriptCompiledEvent_0(
            *__alloc, __first,
        );
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d15f(
    __alloc: *mut allocator<PersistentScriptData>,
    mut __first: *mut PersistentScriptData,
    __last: *mut PersistentScriptData,
) {
    while __first != __last {
        allocator_traits::<allocator<PersistentScriptData>>::destroy_PersistentScriptData_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_ed3e(
    __alloc: *mut allocator<RegexParser_SymbolVectorElem>,
    mut __first: *mut RegexParser_SymbolVectorElem,
    __last: *mut RegexParser_SymbolVectorElem,
) {
    while __first != __last {
        allocator_traits::<allocator<RegexParser_SymbolVectorElem>>::destroy_SymbolVectorElem_0(*__alloc, __first);
        __first = __first.add(1);
    }
}
