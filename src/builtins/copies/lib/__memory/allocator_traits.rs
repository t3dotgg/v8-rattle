// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_traits.h

use crate::lib::__hash_table::__hash_node_e5e0;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_d2f5};
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Block_484a5, unique_ptr_CodeAssemblerLabel, unique_ptr_Handler};
use crate::lib::__utility::pair::pair;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::list::__list_node;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::src::builtins::builtins_array_gen::ArrayBuiltinsAssembler;
use crate::src::builtins::copies::lib::__memory::construct_at::{
    __construct_at_1077, __construct_at_c118, __destroy_at_6941, __destroy_at_CodeAssemblerLabel,
    __destroy_at_unique_ptr_Block, __destroy_at_unique_ptr_CodeAssemblerLabel, __destroy_at_unique_ptr_Handler,
};
use crate::src::builtins::profile_data_reader::ProfileDataFromFileInternal;
use crate::src::compiler::code_assembler::CodeAssemblerLabel;

impl allocator_traits<allocator<__hash_node_e5e0>> {
    #[inline]
    pub unsafe fn construct_1cc8(
        p1: allocator<__hash_node_e5e0>,
        __p: *mut pair<string, ProfileDataFromFileInternal>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const string>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_1077(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_2546(p1: allocator<__hash_node_e5e0>, __p: *mut pair<string, ProfileDataFromFileInternal>) {
        __destroy_at_6941(__p);
    }
}

impl allocator_traits_d2f5 {
    #[inline]
    pub unsafe fn construct_9542(
        p1: allocator<__list_node<CodeAssemblerLabel>>,
        __p: *mut CodeAssemblerLabel,
        __args: *mut ArrayBuiltinsAssembler,
    ) {
        __construct_at_c118(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_CodeAssemblerLabel_0(
        p1: allocator<__list_node<CodeAssemblerLabel>>,
        __p: *mut CodeAssemblerLabel,
    ) {
        __destroy_at_CodeAssemblerLabel(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_CodeAssemblerLabel>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_CodeAssemblerLabel_0(
        p1: allocator<unique_ptr_CodeAssemblerLabel>,
        __p: *mut unique_ptr_CodeAssemblerLabel,
    ) {
        __destroy_at_unique_ptr_CodeAssemblerLabel(__p);
    }
}

impl allocator_traits<allocator<__Cr_unique_ptr_Block_484a5>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Block_0(
        p1: allocator<__Cr_unique_ptr_Block_484a5>,
        __p: *mut __Cr_unique_ptr_Block_484a5,
    ) {
        __destroy_at_unique_ptr_Block(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_Handler>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Handler_0(p1: allocator<unique_ptr_Handler>, __p: *mut unique_ptr_Handler) {
        __destroy_at_unique_ptr_Handler(__p);
    }
}
