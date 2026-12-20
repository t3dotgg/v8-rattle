// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/pointer_traits.h

use crate::lib::__memory::pointer_traits::{pointer_traits___tree_node_base_void_ptr_ptr, pointer_traits_ee1e};
use crate::lib::__tree::{__tree_end_node___tree_node_base_void_ptr_ptr, __tree_node_base_void_ptr};
use crate::src::builtins::copies::lib::__hash_table::__hash_node_base_df3f;
use crate::src::builtins::copies::lib::__memory::unique_ptr::{
    unique_ptr_Block, unique_ptr_CodeAssemblerLabel, unique_ptr_Handler,
};
use crate::src::builtins::copies::lib::__tree::__tree_node___value_type_string_i32_void_ptr;
use crate::src::builtins::copies::lib::__utility::pair::pair_const_string_757d;
use crate::src::builtins::copies::lib::list::{
    __list_node_CodeAssemblerLabel_void_ptr, __list_node_base_CodeAssemblerLabel_void_ptr,
};
use crate::src::codegen::code_stub_assembler::PrototypeCheckAssembler_DescriptorIndexNameValue;
use crate::src::compiler::code_assembler::CodeAssemblerLabel;
use crate::src::copies::lib::__tree::__tree_node_0dde;
use crate::src::copies::lib::__utility::pair::pair_const_i8_ptr_i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_126a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d629 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a1e2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_48ae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ce35 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1cac {
    pub _empty: u8,
}

impl pointer_traits_126a {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_string_757d) -> *const pair_const_string_757d { __r }
}

impl pointer_traits_d629 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_df3f) -> *mut __hash_node_base_df3f { __r }
}

impl pointer_traits_a1e2 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_CodeAssemblerLabel_void_ptr,
    ) -> *mut __list_node_CodeAssemblerLabel_void_ptr {
        __r
    }
}

impl pointer_traits_48ae {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_base_CodeAssemblerLabel_void_ptr,
    ) -> *mut __list_node_base_CodeAssemblerLabel_void_ptr {
        __r
    }
}

impl pointer_traits_ce35 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_string_i32_void_ptr,
    ) -> *mut __tree_node___value_type_string_i32_void_ptr {
        __r
    }
}

impl pointer_traits_1cac {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_757d) -> *mut pair_const_string_757d { __r }
}

#[inline]
pub unsafe fn __to_address_const_pair_const_i8_ptr_i32(
    __p: *const pair_const_i8_ptr_i32,
) -> *const pair_const_i8_ptr_i32 {
    __p
}

#[inline]
pub unsafe fn __to_address_450b(__p: *mut *mut __hash_node_base_df3f) -> *mut *mut __hash_node_base_df3f { __p }

#[inline]
pub unsafe fn __to_address_unique_ptr_CodeAssemblerLabel(
    __p: *mut unique_ptr_CodeAssemblerLabel,
) -> *mut unique_ptr_CodeAssemblerLabel {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_Block(__p: *mut unique_ptr_Block) -> *mut unique_ptr_Block { __p }

#[inline]
pub unsafe fn __to_address_unique_ptr_Handler(__p: *mut unique_ptr_Handler) -> *mut unique_ptr_Handler { __p }

#[inline]
pub unsafe fn __to_address_DescriptorIndexNameValue(
    __p: *mut PrototypeCheckAssembler_DescriptorIndexNameValue,
) -> *mut PrototypeCheckAssembler_DescriptorIndexNameValue {
    __p
}

#[inline]
pub unsafe fn __to_address_CodeAssemblerLabel_ptr(__p: *mut *mut CodeAssemblerLabel) -> *mut *mut CodeAssemblerLabel {
    __p
}

#[inline]
pub unsafe fn to_address_DescriptorIndexNameValue(
    __p: *mut PrototypeCheckAssembler_DescriptorIndexNameValue,
) -> *mut PrototypeCheckAssembler_DescriptorIndexNameValue {
    __to_address_DescriptorIndexNameValue(__p)
}

// This function ensures safe conversions between fancy pointers at compile-time, where we avoid casts from/to
// `__void_pointer` by obtaining the underlying raw pointer from the fancy pointer using `std::to_address`,
// then dereferencing it to retrieve the pointed-to object, and finally constructing the target fancy pointer
// to that object using the `std::pointer_traits<>::pointer_to` function.
#[inline]
pub unsafe fn __static_fancy_pointer_cast_e9d6(
    __p: *mut __tree_node___value_type_string_i32_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d118(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_string_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits_ce35::pointer_to(__p as *mut __tree_node___value_type_string_i32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_string_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0c50(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_string_i32_void_ptr {
    if !__p.is_null() {
        pointer_traits_ce35::pointer_to(__p as *mut __tree_node___value_type_string_i32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_string_i32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_860d(__p: *mut __tree_node_0dde) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1707(
    __p: *mut __tree_node___value_type_string_i32_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}
