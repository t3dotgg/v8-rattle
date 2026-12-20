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
    __Cr___split_buffer_03b59, __split_buffer_size_layout_5f7f, __split_buffer_size_layout_7a5a,
    __split_buffer_size_layout_89b6, __split_buffer_size_layout_a3cf, __split_buffer_size_layout_d764,
};
use crate::lib::__utility::pair::pair_Global_String__Global_Module;
use crate::lib::__vector::layout::{
    __vector_layout_BundlePart_allocator_BundlePart, __vector_layout_ExecutionItem_c1da,
    __vector_layout_Realm_allocator_Realm, __vector_layout_e631, __vector_layout_fd03,
};
use crate::lib::tuple::tuple_Global_Promise_67ea;
use crate::src::d8::d8::{BundlePart, Realm, TryExecuteBundle_ExecutionItem};

impl __vector_layout_ExecutionItem_c1da {
    #[inline]
    pub unsafe fn __relocate___split_buffer_ExecutionItem_a971_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<TryExecuteBundle_ExecutionItem>,
    ) {
        __split_buffer_size_layout_5f7f::__relocate_ExecutionItem_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_5f7f,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_fd03 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_73f6_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<pair_Global_String__Global_Module>,
    ) {
        __split_buffer_size_layout_89b6::__relocate_pair_Global_String__Global_Module_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_89b6,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_e631 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_8eb6_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<tuple_Global_Promise_67ea>,
    ) {
        __split_buffer_size_layout_7a5a::__relocate_tuple_Global_Promise_67ea_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_7a5a,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_BundlePart_allocator_BundlePart {
    #[inline]
    pub unsafe fn __relocate___split_buffer_BundlePart_8f49_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<BundlePart>,
    ) {
        __split_buffer_size_layout_a3cf::__relocate_BundlePart_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_a3cf,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Realm_allocator_Realm {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Realm_9483_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Realm>,
    ) {
        __split_buffer_size_layout_d764::__relocate_Realm_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_d764,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}
