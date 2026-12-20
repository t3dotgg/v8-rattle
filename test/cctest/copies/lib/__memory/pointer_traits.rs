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

use crate::include::v8_profiler::AllocationProfile_Node;
use crate::lib::__memory::pointer_traits::{pointer_traits___tree_node_base_void_ptr_ptr, pointer_traits_ee1e};
use crate::lib::__tree::{__tree_end_node___tree_node_base_void_ptr_ptr, __tree_node_base_void_ptr};
use crate::src::copies::lib::__iterator::wrap_iter::__Cr___wrap_iter_Node_ptr_ptr_5c006;
use crate::test_::cctest::copies::lib::__hash_table::__hash_node_base___hash_node_isize_void_ptr_ptr;
use crate::test_::cctest::copies::lib::__iterator::wrap_iter::__wrap_iter_SymbolVectorElem_ptr;
use crate::test_::cctest::copies::lib::__memory::shared_ptr::{
    __shared_ptr_emplace_DummyAllocator_319b, __shared_ptr_emplace_MetricsRecorder_fc58,
    __shared_ptr_emplace_NullptrAllocator_99a0, __shared_ptr_emplace_Resolver_allocator_Resolver,
    __shared_ptr_emplace_e341, __shared_ptr_emplace_usize_allocator_usize, __shared_ptr_pointer_20c1,
    __shared_ptr_pointer_BackingStore_ptr_55d8, __shared_ptr_pointer_e4e3,
};
use crate::test_::cctest::copies::lib::__tree::{
    __tree_node_0b6a, __tree_node_5fd7, __tree_node_98ed, __tree_node___value_type_i32_usize_void_ptr,
};
use crate::test_::cctest::copies::lib::__utility::pair::{
    __Cr_pair_const_void_ptr_CodeEventEntry_1e306, pair_const_string_CcTest_ptr, pair_const_string_SymbolInfo,
};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolVectorElem;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ac1f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c6bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8c9e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bf1f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8d42 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_626f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9923 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7033 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_58c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a3fd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e9f9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6fff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_5e9e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8c5d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6d6c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b070 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e787 {
    pub _empty: u8,
}

impl pointer_traits_ac1f {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_string_CcTest_ptr) -> *const pair_const_string_CcTest_ptr { __r }
}

impl pointer_traits_c6bc {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_string_SymbolInfo) -> *const pair_const_string_SymbolInfo { __r }
}

impl pointer_traits_8c9e {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const __Cr_pair_const_void_ptr_CodeEventEntry_1e306,
    ) -> *const __Cr_pair_const_void_ptr_CodeEventEntry_1e306 {
        __r
    }
}

impl pointer_traits_bf1f {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __hash_node_base___hash_node_isize_void_ptr_ptr,
    ) -> *mut __hash_node_base___hash_node_isize_void_ptr_ptr {
        __r
    }
}

impl pointer_traits_8d42 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_MetricsRecorder_fc58,
    ) -> *mut __shared_ptr_emplace_MetricsRecorder_fc58 {
        __r
    }
}

impl pointer_traits_626f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_e341) -> *mut __shared_ptr_emplace_e341 { __r }
}

impl pointer_traits_9923 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_DummyAllocator_319b,
    ) -> *mut __shared_ptr_emplace_DummyAllocator_319b {
        __r
    }
}

impl pointer_traits_7033 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_NullptrAllocator_99a0,
    ) -> *mut __shared_ptr_emplace_NullptrAllocator_99a0 {
        __r
    }
}

impl pointer_traits_58c0 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_Resolver_allocator_Resolver,
    ) -> *mut __shared_ptr_emplace_Resolver_allocator_Resolver {
        __r
    }
}

impl pointer_traits_a3fd {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_usize_allocator_usize,
    ) -> *mut __shared_ptr_emplace_usize_allocator_usize {
        __r
    }
}

impl pointer_traits_e9f9 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_BackingStore_ptr_55d8,
    ) -> *mut __shared_ptr_pointer_BackingStore_ptr_55d8 {
        __r
    }
}

impl pointer_traits_6fff {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_20c1) -> *mut __shared_ptr_pointer_20c1 { __r }
}

impl pointer_traits_5e9e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_e4e3) -> *mut __shared_ptr_pointer_e4e3 { __r }
}

impl pointer_traits_8c5d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_5fd7) -> *mut __tree_node_5fd7 { __r }
}

impl pointer_traits_6d6c {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_i32_usize_void_ptr,
    ) -> *mut __tree_node___value_type_i32_usize_void_ptr {
        __r
    }
}

impl pointer_traits_b070 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_0b6a) -> *mut __tree_node_0b6a { __r }
}

impl pointer_traits_e787 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_98ed) -> *mut __tree_node_98ed { __r }
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Node_ptr_ptr_0(
    __p: __Cr___wrap_iter_Node_ptr_ptr_5c006,
) -> *mut *mut AllocationProfile_Node {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address_20f7(__p: __wrap_iter_SymbolVectorElem_ptr) -> *mut RegexParser_SymbolVectorElem {
    __p.op_arrow()
}

// This function ensures safe conversions between fancy pointers at compile-time, where we avoid casts from/to
// `__void_pointer` by obtaining the underlying raw pointer from the fancy pointer using `std::to_address`,
// then dereferencing it to retrieve the pointed-to object, and finally constructing the target fancy pointer
// to that object using the `std::pointer_traits<>::pointer_to` function.
#[inline]
pub unsafe fn __static_fancy_pointer_cast_7f84(
    __p: *mut __tree_node_5fd7,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_76be(
    __p: *mut __tree_node___value_type_i32_usize_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_e8eb(
    __p: *mut __tree_node_0b6a,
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
pub unsafe fn __static_fancy_pointer_cast_84e6(
    __p: *mut __tree_node_98ed,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8d03(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_5fd7 {
    if !__p.is_null() {
        pointer_traits_8c5d::pointer_to(__p as *mut __tree_node_5fd7)
    } else {
        std::ptr::null_mut::<__tree_node_5fd7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a43b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_5fd7 {
    if !__p.is_null() {
        pointer_traits_8c5d::pointer_to(__p as *mut __tree_node_5fd7)
    } else {
        std::ptr::null_mut::<__tree_node_5fd7>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6f59(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_i32_usize_void_ptr {
    if !__p.is_null() {
        pointer_traits_6d6c::pointer_to(__p as *mut __tree_node___value_type_i32_usize_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_i32_usize_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1045(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_i32_usize_void_ptr {
    if !__p.is_null() {
        pointer_traits_6d6c::pointer_to(__p as *mut __tree_node___value_type_i32_usize_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_i32_usize_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_4d69(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_0b6a {
    if !__p.is_null() {
        pointer_traits_b070::pointer_to(__p as *mut __tree_node_0b6a)
    } else {
        std::ptr::null_mut::<__tree_node_0b6a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ae17(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_0b6a {
    if !__p.is_null() {
        pointer_traits_b070::pointer_to(__p as *mut __tree_node_0b6a)
    } else {
        std::ptr::null_mut::<__tree_node_0b6a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_49b2(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_98ed {
    if !__p.is_null() {
        pointer_traits_e787::pointer_to(__p as *mut __tree_node_98ed)
    } else {
        std::ptr::null_mut::<__tree_node_98ed>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_69a2(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_98ed {
    if !__p.is_null() {
        pointer_traits_e787::pointer_to(__p as *mut __tree_node_98ed)
    } else {
        std::ptr::null_mut::<__tree_node_98ed>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f7a0(__p: *mut __tree_node_5fd7) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_46a0(
    __p: *mut __tree_node___value_type_i32_usize_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f651(__p: *mut __tree_node_0b6a) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ff77(__p: *mut __tree_node_98ed) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}
