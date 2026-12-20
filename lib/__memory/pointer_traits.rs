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

use crate::lib::__hash_table::{
    __hash_node_459f, __hash_node_base_9383, __hash_node_base___hash_node_string_void_ptr_ptr,
    __hash_node_base___hash_node_usize_void_ptr_ptr, __hash_node_base_db03, __hash_node_string_void_ptr,
};
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_i8_ptr};
use crate::lib::__tree::{
    __tree_end_node___tree_node_base_void_ptr_ptr, __tree_node_2ade, __tree_node_6122, __tree_node_7f6d,
    __tree_node_Region_ptr_void_ptr, __tree_node_base_void_ptr, __tree_node_string_void_ptr,
};
use crate::lib::__utility::pair::{pair_const_string_4bbf, pair_const_usize_usize, pair_string_string};
use crate::lib::string::string;
use crate::src::base::platform::platform::OS_SharedLibraryAddress;
use crate::src::base::platform::platform_linux::MemoryRegion;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_i8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_i8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1a38 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_264a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_69d0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_abd4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f678 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6e68 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ee1e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_7a08 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b574 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_caf2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_string_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_8990 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits___tree_node_base_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_string_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_1d14 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_usize_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_usize_usize_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_i32_ptr {
    pub _empty: u8,
}

impl pointer_traits_i8_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut i8) -> *mut i8 { __r }
}

impl pointer_traits_const_i8_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const i8) -> *const i8 { __r }
}

impl pointer_traits_const_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const i32) -> *const i32 { __r }
}

impl pointer_traits_264a {
    #[inline]
    pub unsafe fn __Cr_pointer_to___hash_node_base_db03_ref_665cf(
        __r: *mut __hash_node_base_db03,
    ) -> *mut __hash_node_base_db03 {
        __r
    }
}

impl pointer_traits_abd4 {
    #[inline]
    pub unsafe fn __Cr_pointer_to___hash_node_base_9383_ref_b80be(
        __r: *mut __hash_node_base_9383,
    ) -> *mut __hash_node_base_9383 {
        __r
    }

    #[inline]
    pub unsafe fn __Cr_pointer_to___hash_node_base_9383_ref_560f4(
        __r: *mut __hash_node_base_9383,
    ) -> *mut __hash_node_base_9383 {
        __r
    }
}

impl pointer_traits_f678 {
    #[inline]
    pub unsafe fn __Cr_pointer_to___hash_node_base___hash_node_string_void_ptr_pt_8bfd2(
        __r: *mut __hash_node_base___hash_node_string_void_ptr_ptr,
    ) -> *mut __hash_node_base___hash_node_string_void_ptr_ptr {
        __r
    }
}

impl pointer_traits_6e68 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __hash_node_base___hash_node_usize_void_ptr_ptr,
    ) -> *mut __hash_node_base___hash_node_usize_void_ptr_ptr {
        __r
    }
}

impl pointer_traits_ee1e {
    #[inline]
    pub unsafe fn __Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_835e2(
        __r: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        __r
    }

    #[inline]
    pub unsafe fn __Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
        __r: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        __r
    }
}

impl pointer_traits_7a08 {
    #[inline]
    pub unsafe fn __Cr_pointer_to___tree_node_7f6d_ref_abba4(__r: *mut __tree_node_7f6d) -> *mut __tree_node_7f6d {
        __r
    }
}

impl pointer_traits_b574 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_6122) -> *mut __tree_node_6122 { __r }
}

impl pointer_traits_caf2 {
    #[inline]
    pub unsafe fn __Cr_pointer_to___tree_node_2ade_ref_20c04(__r: *mut __tree_node_2ade) -> *mut __tree_node_2ade {
        __r
    }
}

impl pointer_traits___tree_node_string_void_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_pointer_to___tree_node_string_void_ptr_ref_5fe70(
        __r: *mut __tree_node_string_void_ptr,
    ) -> *mut __tree_node_string_void_ptr {
        __r
    }
}

impl pointer_traits_8990 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_Region_ptr_void_ptr) -> *mut __tree_node_Region_ptr_void_ptr { __r }
}

impl pointer_traits___tree_node_base_void_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
        __r: *mut __tree_node_base_void_ptr,
    ) -> *mut __tree_node_base_void_ptr {
        __r
    }
}

impl pointer_traits_1d14 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_4bbf) -> *mut pair_const_string_4bbf { __r }
}

impl pointer_traits_pair_const_usize_usize_ptr {
    #[inline]
    pub unsafe fn __Cr_pointer_to_pair_const_usize_usize_ref_d5aa8(
        __r: *mut pair_const_usize_usize,
    ) -> *mut pair_const_usize_usize {
        __r
    }
}

impl pointer_traits_i32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut i32) -> *mut i32 { __r }
}

#[inline]
pub unsafe fn __to_address_i8(__p: *mut i8) -> *mut i8 { __p }

#[inline]
pub unsafe fn __Cr___to_address_const_i8_i8_ptr_141_4d832(__p: *const i8) -> *const i8 { __p }

#[inline]
pub unsafe fn __Cr___to_address_const_i8_i8_ptr_141_8dbbd(__p: *const i8) -> *const i8 { __p }

#[inline]
pub unsafe fn __to_address_const_i32(__p: *const i32) -> *const i32 { __p }

#[inline]
pub unsafe fn __to_address_5b81(__p: *mut __hash_node_459f) -> *mut __hash_node_459f { __p }

#[inline]
pub unsafe fn __to_address___hash_node_string_void_ptr(
    __p: *mut __hash_node_string_void_ptr,
) -> *mut __hash_node_string_void_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_e366(__p: *mut *mut __hash_node_base_9383) -> *mut *mut __hash_node_base_9383 { __p }

#[inline]
pub unsafe fn __to_address_8637(
    __p: *mut *mut __hash_node_base___hash_node_usize_void_ptr_ptr,
) -> *mut *mut __hash_node_base___hash_node_usize_void_ptr_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_pair_string_string(__p: *mut pair_string_string) -> *mut pair_string_string { __p }

#[inline]
pub unsafe fn __to_address_string(__p: *mut string) -> *mut string { __p }

#[inline]
pub unsafe fn __to_address_usize(__p: *mut usize) -> *mut usize { __p }

#[inline]
pub unsafe fn __to_address_MemoryRegion(__p: *mut MemoryRegion) -> *mut MemoryRegion { __p }

#[inline]
pub unsafe fn __to_address_SharedLibraryAddress(__p: *mut OS_SharedLibraryAddress) -> *mut OS_SharedLibraryAddress {
    __p
}

#[inline]
pub unsafe fn __to_address_i32(__p: *mut i32) -> *mut i32 { __p }

#[inline]
pub unsafe fn __to_address___wrap_iter_i8_ptr_0(__p: __wrap_iter_i8_ptr) -> *mut i8 {
    __to_address_i8(__p.__Cr_op_arrow_const_db353())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_i8_ptr_0(__p: __wrap_iter_const_i8_ptr) -> *const i8 {
    __Cr___to_address_const_i8_i8_ptr_141_8dbbd(__p.__Cr_op_arrow_const_c5814())
}

#[inline]
pub unsafe fn to_address_i8(__p: *mut i8) -> *mut i8 { __to_address_i8(__p) }

// This function ensures safe conversions between fancy pointers at compile-time, where we avoid casts from/to
// `__void_pointer` by obtaining the underlying raw pointer from the fancy pointer using `std::to_address`,
// then dereferencing it to retrieve the pointed-to object, and finally constructing the target fancy pointer
// to that object using the `std::pointer_traits<>::pointer_to` function.
#[inline]
pub unsafe fn __static_fancy_pointer_cast_c4f8(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(__p)
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_eac4(
    __p: *mut __tree_node_6122,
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
pub unsafe fn __static_fancy_pointer_cast_b4e7(
    __p: *mut __tree_node_Region_ptr_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_b863(
    __p: *mut __tree_node_base_void_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_113c(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_7f6d {
    if !__p.is_null() {
        pointer_traits_7a08::__Cr_pointer_to___tree_node_7f6d_ref_abba4(__p as *mut __tree_node_7f6d)
    } else {
        std::ptr::null_mut::<__tree_node_7f6d>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2605(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_6122 {
    if !__p.is_null() {
        pointer_traits_b574::pointer_to(__p as *mut __tree_node_6122)
    } else {
        std::ptr::null_mut::<__tree_node_6122>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0dba(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_6122 {
    if !__p.is_null() {
        pointer_traits_b574::pointer_to(__p as *mut __tree_node_6122)
    } else {
        std::ptr::null_mut::<__tree_node_6122>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c36d(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_2ade {
    if !__p.is_null() {
        pointer_traits_caf2::__Cr_pointer_to___tree_node_2ade_ref_20c04(__p as *mut __tree_node_2ade)
    } else {
        std::ptr::null_mut::<__tree_node_2ade>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8c8e(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_string_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_string_void_ptr_ptr::__Cr_pointer_to___tree_node_string_void_ptr_ref_5fe70(
            __p as *mut __tree_node_string_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_string_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ef5d(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_Region_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_8990::pointer_to(__p as *mut __tree_node_Region_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Region_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_dd08(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_Region_ptr_void_ptr {
    if !__p.is_null() {
        pointer_traits_8990::pointer_to(__p as *mut __tree_node_Region_ptr_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Region_ptr_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6bf3(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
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
pub unsafe fn __static_fancy_pointer_cast_8b05(__p: *mut __tree_node_6122) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_84ed(
    __p: *mut __tree_node_Region_ptr_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}
