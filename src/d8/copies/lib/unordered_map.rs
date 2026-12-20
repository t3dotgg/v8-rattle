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

use crate::include::v8_persistent_handle::Global_Module;
use crate::include::v8_platform::TaskRunner;
use crate::lib::__functional::operations::equal_to_string;
use crate::lib::__hash_table::{__hash_iterator_0c20, __hash_table_67aa};
use crate::lib::__memory::pointer_traits::pointer_traits_pair_const_string_string_ptr;
use crate::lib::__utility::pair::pair_const_string_string;
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::string::{__string_hash_i8_allocator_i8, string};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_string};
use crate::lib::unordered_map::{
    __unordered_map_equal_string_4cc3, __unordered_map_hasher_string_aebe, unordered_map_string_string,
};
use crate::src::copies::lib::__functional::hash::hash_void_ptr;
use crate::src::copies::lib::__functional::operations::equal_to_void_ptr;
use crate::src::copies::lib::tuple::forward_as_tuple_void_ptr_ref;
use crate::src::d8::copies::lib::__functional::hash::hash_TaskRunner_ptr;
use crate::src::d8::copies::lib::__functional::operations::{equal_to_Global_Module, equal_to_TaskRunner_ptr};
use crate::src::d8::copies::lib::__hash_table::{
    __hash_const_iterator_64ff, __hash_iterator_77ff, __hash_iterator_79e9, __hash_iterator_9f7a, __hash_iterator_d1f7,
    __hash_table_0933, __hash_table_1193, __hash_table_302c, __hash_table_ac44, __hash_table_bf6b,
    op_eq___hash_iterator_0c20_ref, op_eq___hash_iterator_77ff_ref, op_eq___hash_iterator_79e9_ref,
    op_eq___hash_iterator_9f7a_ref, op_eq___hash_iterator_d1f7_ref,
};
use crate::src::d8::copies::lib::__memory::pointer_traits::{pointer_traits_24e7, pointer_traits_5244, pointer_traits_d06d};
use crate::src::d8::copies::lib::__memory::shared_ptr::weak_ptr_DelayedTaskRunner;
use crate::src::d8::copies::lib::__utility::pair::{
    pair_Global_Module_string, pair_b085, pair_const_Global_Module_string, pair_const_string_Counter_ptr,
    pair_const_string_f64, pair_const_void_ptr_void_ptr, pair_d90b, pair_ebad,
};
use crate::src::d8::copies::lib::tuple::forward_as_tuple_TaskRunner_ptr;
use crate::src::d8::d8::{Counter, ModuleEmbedderData_ModuleGlobalHash};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_string_0b16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_string_0fd9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Global_Module_1eb4 {
    pub __hash_: ModuleEmbedderData_ModuleGlobalHash,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_TaskRunner_ptr_4e6a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_void_ptr_6332 {
    pub _empty: u8,
}

impl __unordered_map_hasher_string_0b16 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_string_aebe {
    #[inline]
    pub unsafe fn __Cr_new_1d9fc() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_string_0fd9 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_TaskRunner_ptr_4e6a {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_void_ptr_6332 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_Global_Module_1eb4 {
    #[inline]
    pub unsafe fn new(__h: ModuleEmbedderData_ModuleGlobalHash) -> Self { Self { __hash_: __h } }
}

impl __unordered_map_hasher_string_0b16 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const string) -> usize {
        (*(&raw mut self as *const __string_hash_i8_allocator_i8)).call(__x)
    }
}

impl __unordered_map_hasher_string_aebe {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_const_d528e(mut self, __x: *const string) -> usize {
        (*(&raw mut self as *const __string_hash_i8_allocator_i8)).call(__x)
    }
}

impl __unordered_map_hasher_string_0fd9 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const string) -> usize {
        (*(&raw mut self as *const __string_hash_i8_allocator_i8)).call(__x)
    }
}

impl __unordered_map_hasher_Global_Module_1eb4 {
    #[inline]
    pub unsafe fn call(self, __x: *const Global_Module) -> usize { self.__hash_.call(__x) }
}

impl __unordered_map_hasher_TaskRunner_ptr_4e6a {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut TaskRunner) -> usize {
        (*(&raw mut self as *const hash_TaskRunner_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_void_ptr_6332 {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut rt::c_void) -> usize { (*(&raw mut self as *const hash_void_ptr)).call(__x) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_string_5db8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_string_b7a6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_Global_Module_2dee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_TaskRunner_ptr_af27 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_void_ptr_df53 {
    pub _empty: u8,
}

impl __unordered_map_equal_string_5db8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_string_4cc3 {
    #[inline]
    pub unsafe fn __Cr_new_28971() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_string_b7a6 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_TaskRunner_ptr_af27 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_void_ptr_df53 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_Global_Module_2dee {
    #[inline]
    pub unsafe fn new(__p: equal_to_Global_Module) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_string_5db8 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_string_f64, __y: *const string) -> bool {
        (*(&raw mut self as *const equal_to_string))
            .__Cr_call_string_ref_string_ref_const_d583a(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_string_4cc3 {
    #[inline]
    pub unsafe fn __Cr_call_pair_const_string_string_ref_string_ref_const_7bcbb(
        mut self,
        __x: *const pair_const_string_string,
        __y: *const string,
    ) -> bool {
        (*(&raw mut self as *const equal_to_string))
            .__Cr_call_string_ref_string_ref_const_d583a(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_string_b7a6 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_string_Counter_ptr, __y: *const string) -> bool {
        (*(&raw mut self as *const equal_to_string))
            .__Cr_call_string_ref_string_ref_const_d583a(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_Global_Module_2dee {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_Global_Module_string, __y: *const Global_Module) -> bool {
        (*(&raw mut self as *const equal_to_Global_Module)).call(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_TaskRunner_ptr_af27 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_b085, __y: *mut TaskRunner) -> bool {
        (*(&raw mut self as *const equal_to_TaskRunner_ptr)).call((*__x).first, __y)
    }
}

impl __unordered_map_equal_void_ptr_df53 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_void_ptr_void_ptr, __y: *mut rt::c_void) -> bool {
        (*(&raw mut self as *const equal_to_void_ptr)).call(__x.first, __y)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_e989 {
    pub __i_: __hash_iterator_77ff,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_cef4 {
    pub __i_: __hash_iterator_0c20,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_a77a {
    pub __i_: __hash_iterator_9f7a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_fedd {
    pub __i_: __hash_iterator_d1f7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_b82c {
    pub __i_: __hash_iterator_79e9,
}

impl __hash_map_iterator_e989 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_77ff) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_cef4 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_0c20) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_a77a {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_9f7a) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_fedd {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_d1f7) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_b82c {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_79e9) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_a77a {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_string_Counter_ptr { self.__i_.op_deref() }
}

impl __hash_map_iterator_cef4 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_string_string {
        pointer_traits_pair_const_string_string_ptr::__Cr_pointer_to_pair_const_string_string_ref_dfeec(
            self.__i_.op_deref(),
        )
    }
}

impl __hash_map_iterator_a77a {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_string_Counter_ptr {
        pointer_traits_5244::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_fedd {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_Global_Module_string {
        pointer_traits_24e7::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_b82c {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_b085 { pointer_traits_d06d::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_iterator_a77a {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_9f7a::op_inc(&raw mut (*this).__i_);
        this
    }
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_e989_ref(__x: __hash_map_iterator_e989, __y: __hash_map_iterator_e989) -> bool {
    op_eq___hash_iterator_77ff_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_b82c_ref(__x: __hash_map_iterator_b82c, __y: __hash_map_iterator_b82c) -> bool {
    op_eq___hash_iterator_79e9_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_cef4_ref(__x: __hash_map_iterator_cef4, __y: __hash_map_iterator_cef4) -> bool {
    op_eq___hash_iterator_0c20_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_fedd_ref(__x: __hash_map_iterator_fedd, __y: __hash_map_iterator_fedd) -> bool {
    op_eq___hash_iterator_d1f7_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq(__x: __hash_map_iterator_a77a, __y: __hash_map_iterator_a77a) -> bool {
    op_eq___hash_iterator_9f7a_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_string_f64 {
    pub __table_: __hash_table_ac44,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_string_Counter_ptr {
    pub __table_: __hash_table_302c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_Global_Module_f4b6 {
    pub __table_: __hash_table_bf6b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_TaskRunner_ptr_f88f {
    pub __table_: __hash_table_0933,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_void_ptr_void_ptr {
    pub __table_: __hash_table_1193,
}

impl unordered_map_string_f64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_ac44::new() } }
}

impl unordered_map_string_string {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_67aa::__Cr_new_2fea3() } }
}

impl unordered_map_string_Counter_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_302c::new() } }
}

impl unordered_map_TaskRunner_ptr_f88f {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_0933::new() } }
}

impl unordered_map_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_1193::new() } }
}

impl unordered_map_string_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_ac44::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_string_Counter_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_302c::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_Global_Module_f4b6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_bf6b::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_TaskRunner_ptr_f88f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_0933::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_1193::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_string_Counter_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_a77a {
        __hash_map_iterator_a77a::new(__hash_table_302c::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_string_f64 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_e989 {
        __hash_map_iterator_e989::new(__hash_table_ac44::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_string_string {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_cef4 {
        __hash_map_iterator_cef4::new(__hash_table_67aa::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_string_Counter_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_a77a {
        __hash_map_iterator_a77a::new(__hash_table_302c::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_Global_Module_f4b6 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_fedd {
        __hash_map_iterator_fedd::new(__hash_table_bf6b::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_TaskRunner_ptr_f88f {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_b82c {
        __hash_map_iterator_b82c::new(__hash_table_0933::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_Global_Module_f4b6 {
    #[inline]
    pub unsafe fn insert_pair_Global_Module_string_0(
        this: *mut Self,
        __x: *mut pair_Global_Module_string,
    ) -> pair_d90b {
        pair_d90b::new_ad2b(__hash_table_bf6b::__emplace_unique_pair_Global_Module_string(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_map_string_string {
    #[inline]
    pub unsafe fn emplace_string_ref_string_ref(
        this: *mut Self,
        __args: *const string,
        __args_2: *const string,
    ) -> pair_ebad {
        pair_ebad::new_379e(__hash_table_67aa::__emplace_unique_string_ref_string_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_TaskRunner_ptr_f88f {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __hash_map_iterator_b82c) -> __hash_map_iterator_b82c {
        __hash_map_iterator_b82c::new(__hash_table_0933::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_64ff::new(__p.__i_),
        ))
    }
}

impl unordered_map_Global_Module_f4b6 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const Global_Module) -> usize {
        __hash_table_bf6b::__erase_unique_Global_Module(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut rt::c_void) -> usize {
        __hash_table_1193::__erase_unique_void_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_string_string {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_67aa::clear(&raw mut (*this).__table_); }
}

impl unordered_map_string_Counter_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __hash_table_302c::clear(&raw mut (*this).__table_); }
}

impl unordered_map_string_f64 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __hash_map_iterator_e989 {
        __hash_map_iterator_e989::new(__hash_table_ac44::find_string(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_string_string {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __hash_map_iterator_cef4 {
        __hash_map_iterator_cef4::new(__hash_table_67aa::find_string(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_string_Counter_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __hash_map_iterator_a77a {
        __hash_map_iterator_a77a::new(__hash_table_302c::find_string(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_Global_Module_f4b6 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const Global_Module) -> __hash_map_iterator_fedd {
        __hash_map_iterator_fedd::new(__hash_table_bf6b::find_Global_Module(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_TaskRunner_ptr_f88f {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut TaskRunner) -> __hash_map_iterator_b82c {
        __hash_map_iterator_b82c::new(__hash_table_0933::find_TaskRunner_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_Global_Module_f4b6 {
    pub unsafe fn ctor(
        this: *mut Self,
        __n: usize,
        __hf: ModuleEmbedderData_ModuleGlobalHash,
        __eql: equal_to_Global_Module,
    ) {
        (*this).__table_ = __hash_table_bf6b::new(
            &__unordered_map_hasher_Global_Module_1eb4::new(__hf),
            &__unordered_map_equal_Global_Module_2dee::new(__eql),
        );
        __hash_table_bf6b::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_void_ptr_void_ptr {
    pub unsafe fn op_index(this: *mut Self, __k: *const *mut rt::c_void) -> *mut *mut rt::c_void {
        &raw mut (*__hash_table_1193::__emplace_unique_84ce(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_void_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_string_f64 {
    pub unsafe fn op_index(this: *mut Self, __k: *mut string) -> *mut f64 {
        &raw mut (*__hash_table_ac44::__emplace_unique_955e(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_string(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_string_Counter_ptr {
    pub unsafe fn op_index(this: *mut Self, __k: *mut string) -> *mut *mut Counter {
        &raw mut (*__hash_table_302c::__emplace_unique_64c2(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_string(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_TaskRunner_ptr_f88f {
    pub unsafe fn op_index(this: *mut Self, __k: *mut *mut TaskRunner) -> *mut weak_ptr_DelayedTaskRunner {
        &raw mut (*__hash_table_0933::__emplace_unique_24fe(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_TaskRunner_ptr(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}
