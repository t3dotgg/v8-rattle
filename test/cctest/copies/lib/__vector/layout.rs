//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/layout.h

use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __split_buffer_size_layout_71aa, __split_buffer_size_layout_9ff2,
    __split_buffer_size_layout_ccc5,
};
use crate::lib::__vector::layout::{__vector_layout_SymbolVectorElem_3c05, __vector_layout_b097, __vector_layout_f4aa};
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolVectorElem;

impl __vector_layout_f4aa {
    #[inline]
    pub unsafe fn __relocate___split_buffer_2169_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<DynamicScriptCompiledEvent>,
    ) {
        __split_buffer_size_layout_71aa::__relocate_DynamicScriptCompiledEvent_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_71aa,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_b097 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_1e7e_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<PersistentScriptData>,
    ) {
        __split_buffer_size_layout_ccc5::__relocate_PersistentScriptData_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_ccc5,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_SymbolVectorElem_3c05 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_SymbolVectorElem_bf79_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<RegexParser_SymbolVectorElem>,
    ) {
        __split_buffer_size_layout_9ff2::__relocate_SymbolVectorElem_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_9ff2,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}
