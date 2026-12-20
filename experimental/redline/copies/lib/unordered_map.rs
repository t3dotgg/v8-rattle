// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_map

use crate::experimental::redline::copies::lib::__functional::operations::equal_to_string_view;
use crate::experimental::redline::copies::lib::__hash_table::{
    __hash_const_iterator_4c8f, __hash_iterator_a5f8, __hash_iterator_e46a, __hash_table_1623, __hash_table_458e,
    __hash_table_4fd5, __hash_table_87be, op_eq___hash_const_iterator_4c8f_ref, op_eq___hash_iterator_e46a_ref,
};
use crate::experimental::redline::copies::lib::__memory::pointer_traits::{
    pointer_traits_0102, pointer_traits_4fdc, pointer_traits_pair_const_string_Action_ptr,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    pair_3a57, pair_const_string_Action, pair_const_string_view_BindingInfo, pair_const_u32_vector_usize,
};
use crate::experimental::redline::copies::lib::string_view::__string_view_hash_i8;
use crate::experimental::redline::copies::lib::tuple::forward_as_tuple_BindingInfo;
use crate::experimental::redline::core_::builder::BindingInfo;
use crate::experimental::redline::mutators::explore::Action;
use crate::lib::__functional::operations::equal_to_string;
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::__vector::vector::vector_usize;
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_e8486;
use crate::lib::string::{__string_hash_i8_allocator_i8, string};
use crate::lib::string_view::string_view;
use crate::lib::tuple::forward_as_tuple;
use crate::src::copies::lib::__functional::hash::__hash_impl_u32;
use crate::src::copies::lib::__functional::operations::equal_to_u32;
use crate::src::copies::lib::__hash_table::__hash_table_6d31;
use crate::src::copies::lib::__utility::pair::pair_const_u32_i32;
use crate::src::copies::lib::tuple::{forward_as_tuple_string_ref, forward_as_tuple_string_view, forward_as_tuple_u32_ref};
use crate::src::copies::lib::unordered_map::unordered_map_u32_u32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_string_3a30 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_string_view_de01 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_u32_1154 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_u32_1d84 {
    pub _empty: u8,
}

impl __unordered_map_hasher_string_3a30 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_string_view_de01 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_u32_1154 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_u32_1d84 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_string_3a30 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const string) -> usize {
        (*(&raw mut self as *const __string_hash_i8_allocator_i8)).call(__x)
    }
}

impl __unordered_map_hasher_string_view_de01 {
    #[inline]
    pub unsafe fn call(mut self, __x: string_view) -> usize {
        (*(&raw mut self as *const __string_view_hash_i8)).call(__x)
    }
}

impl __unordered_map_hasher_u32_1154 {
    #[inline]
    pub unsafe fn call(mut self, __x: u32) -> usize { (*(&raw mut self as *const __hash_impl_u32)).call(__x) }
}

impl __unordered_map_hasher_u32_1d84 {
    #[inline]
    pub unsafe fn call(mut self, __x: u32) -> usize { (*(&raw mut self as *const __hash_impl_u32)).call(__x) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_string_7fdb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_string_view_6a73 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_u32_99e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_u32_6d13 {
    pub _empty: u8,
}

impl __unordered_map_equal_string_7fdb {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_string_view_6a73 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_u32_99e5 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_u32_6d13 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_string_7fdb {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_string_Action, __y: *const string) -> bool {
        (*(&raw mut self as *const equal_to_string))
            .__Cr_call_string_ref_string_ref_const_d583a(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_string_view_6a73 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_string_view_BindingInfo, __y: string_view) -> bool {
        (*(&raw mut self as *const equal_to_string_view)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_u32_99e5 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_u32_i32, __y: u32) -> bool {
        (*(&raw mut self as *const equal_to_u32)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_u32_6d13 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_u32_vector_usize, __y: u32) -> bool {
        (*(&raw mut self as *const equal_to_u32)).call((*__x).first, __y)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_c268 {
    pub __i_: __hash_iterator_e46a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_b8ef {
    pub __i_: __hash_iterator_a5f8,
}

impl __hash_map_iterator_c268 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_e46a) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_b8ef {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_a5f8) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_c268 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_string_Action {
        pointer_traits_pair_const_string_Action_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_b8ef {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_string_view_BindingInfo {
        pointer_traits_4fdc::pointer_to(self.__i_.op_deref())
    }
}

#[inline]
pub unsafe fn op_eq(__x: __hash_map_iterator_b8ef, __y: __hash_map_iterator_b8ef) -> bool {
    crate::experimental::redline::copies::lib::__hash_table::op_eq(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_c268_ref(__x: __hash_map_iterator_c268, __y: __hash_map_iterator_c268) -> bool {
    op_eq___hash_iterator_e46a_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_79b3 {
    pub __i_: __hash_const_iterator_4c8f,
}

impl __hash_map_const_iterator_79b3 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_4c8f) -> Self { Self { __i_: __i } }

    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_u32_vector_usize {
        pointer_traits_0102::pointer_to(self.__i_.op_deref())
    }
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_79b3_ref(
    __x: __hash_map_const_iterator_79b3,
    __y: __hash_map_const_iterator_79b3,
) -> bool {
    op_eq___hash_const_iterator_4c8f_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_string_Action {
    pub __table_: __hash_table_458e,
}

impl rt::Destroy for unordered_map_string_Action {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_string_Action) { unordered_map_string_Action::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_string_view_BindingInfo {
    pub __table_: __hash_table_87be,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_u32_i32 {
    pub __table_: __hash_table_4fd5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_u32_vector_usize {
    pub __table_: __hash_table_1623,
}

impl unordered_map_string_Action {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_458e::new() } }
}

impl unordered_map_string_view_BindingInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_87be::new() } }
}

impl unordered_map_u32_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_4fd5::new() } }
}

impl unordered_map_u32_vector_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_1623::new() } }
}

impl unordered_map_string_Action {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_458e::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_string_view_BindingInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_87be::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_u32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_4fd5::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_u32_vector_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_1623::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_string_Action {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_c268 {
        __hash_map_iterator_c268::new(__hash_table_458e::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_string_view_BindingInfo {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_b8ef {
        __hash_map_iterator_b8ef::new(__hash_table_87be::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_u32_vector_usize {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_map_const_iterator_79b3 {
        __hash_map_const_iterator_79b3::new(__hash_table_1623::end(&raw const (*this).__table_))
    }
}

impl unordered_map_string_view_BindingInfo {
    #[inline]
    pub unsafe fn try_emplace_BindingInfo(
        this: *mut Self,
        __k: *mut string_view,
        __args: *mut BindingInfo,
    ) -> pair_3a57 {
        pair_3a57::new_1dbe(__hash_table_87be::__emplace_unique_4ef4(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_string_view(__k),
            &mut forward_as_tuple_BindingInfo(__args),
        ))
    }
}

impl unordered_map_string_Action {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __hash_map_iterator_c268 {
        __hash_map_iterator_c268::new(__hash_table_458e::find_string(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_string_view_BindingInfo {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string_view) -> __hash_map_iterator_b8ef {
        __hash_map_iterator_b8ef::new(__hash_table_87be::find_string_view(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_u32_vector_usize {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const u32) -> __hash_map_const_iterator_79b3 {
        __hash_map_const_iterator_79b3::new(__hash_table_1623::find_u32(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_string_Action {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut Action {
        &raw mut (*__hash_table_458e::__emplace_unique_58a3(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_string_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_u32_i32 {
    pub unsafe fn op_index(this: *mut Self, __k: *const u32) -> *mut i32 {
        &raw mut (*__hash_table_4fd5::__emplace_unique_689c(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_u32_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_u32_vector_usize {
    pub unsafe fn op_index(this: *mut Self, __k: *const u32) -> *mut vector_usize {
        &raw mut (*__hash_table_1623::__emplace_unique_ccec(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_u32_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_u32_u32 {
    pub unsafe fn __Cr_op_index_u32_ref_8b1e1(this: *mut Self, __k: *const u32) -> *mut u32 {
        &raw mut (*__hash_table_6d31::__emplace_unique_b220(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_u32_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_u32_vector_usize {
    pub unsafe fn at(this: *const Self, __k: *const u32) -> *const vector_usize {
        let i = Self::find(this, __k);
        if op_eq___hash_map_const_iterator_79b3_ref(i, Self::end(this)) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw const (*i.op_arrow()).second
    }
}
