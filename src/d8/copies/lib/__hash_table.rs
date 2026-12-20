// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__hash_table

use crate::imports::{__libcpp_verbose_abort_87ddb, __next_prime};
use crate::include::v8_persistent_handle::Global_Module;
use crate::include::v8_platform::TaskRunner;
use crate::lib::__hash_table::{
    __Cr___constrain_hash_usize_usize_de357, __Cr___is_hash_power2_usize_fbbcd, __Cr___next_hash_pow2_usize_6a6e2,
    __bucket_list_deallocator_fb24, __hash_iterator_0c20, __hash_node_459f, __hash_node_base_db03,
    __hash_node_destructor_a84b, __hash_table_67aa,
};
use crate::lib::__math::rounding_functions::__math_ceil_f32_c1fa4;
use crate::lib::__memory::allocator::{allocator_0e5e, allocator_2c4f};
use crate::lib::__memory::allocator_traits::{allocator_traits_30de, allocator_traits_b7ad};
use crate::lib::__memory::pointer_traits::pointer_traits_264a;
use crate::lib::__memory::unique_ptr::{unique_ptr_2c64, unique_ptr_d3c8};
use crate::lib::__utility::exchange::__exchange_usize_i32;
use crate::lib::__utility::pair::{pair_9d8a, pair_const_string_string};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__utility::swap::swap_usize;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_string_ref_7c4f5, tuple};
use crate::lib::unordered_map::{__unordered_map_equal_string_4cc3, __unordered_map_hasher_string_aebe};
use crate::src::copies::lib::__utility::swap::swap_f32;
use crate::src::copies::lib::tuple::tuple_void_ptr_ref;
use crate::src::d8::copies::lib::__functional::hash::hash_DynamicImportData_ptr;
use crate::src::d8::copies::lib::__functional::operations::{equal_to_DynamicImportData_ptr, equal_to_shared_ptr_Worker};
use crate::src::d8::copies::lib::__memory::allocator::{
    allocator_1bf4, allocator_3020, allocator_3778, allocator_38e0, allocator_4a62, allocator_5986, allocator_6839,
    allocator_688b, allocator_7451, allocator_8adb, allocator_c5a5, allocator_dcd4, allocator_dd20, allocator_f918,
    op_eq_b63e,
};
use crate::src::d8::copies::lib::__memory::allocator_traits::{
    allocator_traits_0c2f, allocator_traits_0eec, allocator_traits_17b9, allocator_traits_2b32, allocator_traits_3494,
    allocator_traits_4199, allocator_traits_65e7, allocator_traits_66d2, allocator_traits_6f63, allocator_traits_8b00,
    allocator_traits_8f1a, allocator_traits_a626, allocator_traits_d6c7, allocator_traits_ed38,
};
use crate::src::d8::copies::lib::__memory::construct_at::{
    __construct_at_008c, __construct_at_21fa, __construct_at_221d, __construct_at_25a9, __construct_at_26a7,
    __construct_at_4713, __construct_at_4a07, __construct_at_5aa3, __destroy_at_450b, __destroy_at_5621,
    __destroy_at_8fd0, __destroy_at_91e0, __destroy_at_9d31, __destroy_at_edf1,
};
use crate::src::d8::copies::lib::__memory::pointer_traits::{
    __to_address_3231, __to_address_3739, __to_address_5bf4, __to_address_7e70, __to_address_ab36, __to_address_bf70,
    pointer_traits_19b1, pointer_traits_441a, pointer_traits_5244, pointer_traits_6b0e, pointer_traits_6d21,
    pointer_traits_7773, pointer_traits_9070, pointer_traits_a291, pointer_traits_d06d,
    pointer_traits_pair_const_string_f64_ptr, pointer_traits_pair_const_void_ptr_void_ptr_ptr,
};
use crate::src::d8::copies::lib::__memory::shared_ptr::{hash_shared_ptr_Worker, shared_ptr_Worker};
use crate::src::d8::copies::lib::__memory::unique_ptr::{
    unique_ptr_0bc8, unique_ptr_28c0, unique_ptr_2abc, unique_ptr_43de, unique_ptr_4ffa, unique_ptr_55a1,
    unique_ptr_6688, unique_ptr_6871, unique_ptr_8bbe, unique_ptr_9b41, unique_ptr_a01d, unique_ptr_b4c7,
    unique_ptr_b95d, unique_ptr_e2e3,
};
use crate::src::d8::copies::lib::__utility::pair::{
    pair_020e, pair_1a03, pair_4070, pair_5809, pair_5e2c, pair_6029, pair_9cfd, pair_Global_Module_string, pair_b085,
    pair_const_Global_Module_string, pair_const_string_Counter_ptr, pair_const_string_f64,
    pair_const_void_ptr_void_ptr,
};
use crate::src::d8::copies::lib::__utility::swap::{
    swap_6c89, swap_equal_to_shared_ptr_Worker, swap_hash_shared_ptr_Worker,
};
use crate::src::d8::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_0a23, __try_key_extraction_65b8, __try_key_extraction_Global_Module_b8c0,
    __try_key_extraction_TaskRunner_ptr_7bc2, __try_key_extraction_string_Lambda_4dad,
    __try_key_extraction_string_Lambda_5795, __try_key_extraction_string_Lambda_5c82,
    __try_key_extraction_void_ptr_Lambda_fed4,
};
use crate::src::d8::copies::lib::tuple::tuple_TaskRunner_ptr_ref;
use crate::src::d8::copies::lib::unordered_map::{
    __unordered_map_equal_Global_Module_2dee, __unordered_map_equal_TaskRunner_ptr_af27,
    __unordered_map_equal_string_5db8, __unordered_map_equal_string_b7a6, __unordered_map_equal_void_ptr_df53,
    __unordered_map_hasher_Global_Module_1eb4, __unordered_map_hasher_TaskRunner_ptr_4e6a,
    __unordered_map_hasher_string_0b16, __unordered_map_hasher_string_0fd9, __unordered_map_hasher_void_ptr_6332,
};
use crate::src::d8::d8::DynamicImportData;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_779f {
    pub __next_: *mut __hash_node_base_779f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_aa4e {
    pub __next_: *mut __hash_node_base_aa4e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_327d {
    pub __next_: *mut __hash_node_base_327d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_683f {
    pub __next_: *mut __hash_node_base_683f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_0b61 {
    pub __next_: *mut __hash_node_base_0b61,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_5a7b {
    pub __next_: *mut __hash_node_base_5a7b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_256c {
    pub __next_: *mut __hash_node_base_256c,
}

impl __hash_node_base_779f {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_9070::pointer_to(this) }
}

impl __hash_node_base_db03 {
    #[inline]
    pub unsafe fn __Cr___ptr_1abbf(this: *mut Self) -> *mut Self {
        pointer_traits_264a::__Cr_pointer_to___hash_node_base_db03_ref_95815(this)
    }
}

impl __hash_node_base_aa4e {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_441a::pointer_to(this) }
}

impl __hash_node_base_327d {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_6b0e::pointer_to(this) }
}

impl __hash_node_base_683f {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_a291::pointer_to(this) }
}

impl __hash_node_base_0b61 {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_19b1::pointer_to(this) }
}

impl __hash_node_base_5a7b {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_7773::pointer_to(this) }
}

impl __hash_node_base_256c {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_6d21::pointer_to(this) }
}

impl __hash_node_base_779f {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_590e {
        pointer_traits_9070::pointer_to(this) as *mut __hash_node_590e
    }
}

impl __hash_node_base_db03 {
    #[inline]
    pub unsafe fn __Cr___upcast_be2a5(this: *mut Self) -> *mut __hash_node_459f {
        pointer_traits_264a::__Cr_pointer_to___hash_node_base_db03_ref_95815(this) as *mut __hash_node_459f
    }
}

impl __hash_node_base_aa4e {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_53bb {
        pointer_traits_441a::pointer_to(this) as *mut __hash_node_53bb
    }
}

impl __hash_node_base_327d {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_b4a9 {
        pointer_traits_6b0e::pointer_to(this) as *mut __hash_node_b4a9
    }
}

impl __hash_node_base_683f {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_e68e {
        pointer_traits_a291::pointer_to(this) as *mut __hash_node_e68e
    }
}

impl __hash_node_base_0b61 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_f514 {
        pointer_traits_19b1::pointer_to(this) as *mut __hash_node_f514
    }
}

impl __hash_node_base_5a7b {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_shared_ptr_Worker_void_ptr {
        pointer_traits_7773::pointer_to(this) as *mut __hash_node_shared_ptr_Worker_void_ptr
    }
}

impl __hash_node_base_256c {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_DynamicImportData_ptr_void_ptr {
        pointer_traits_6d21::pointer_to(this) as *mut __hash_node_DynamicImportData_ptr_void_ptr
    }
}

impl __hash_node_base_779f {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_590e)).__hash_ }
}

impl __hash_node_base_db03 {
    #[inline]
    pub unsafe fn __Cr___hash_const_7116f(this: *const Self) -> usize { (*(this as *const __hash_node_459f)).__hash_ }
}

impl __hash_node_base_aa4e {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_53bb)).__hash_ }
}

impl __hash_node_base_327d {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_b4a9)).__hash_ }
}

impl __hash_node_base_683f {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_e68e)).__hash_ }
}

impl __hash_node_base_0b61 {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_f514)).__hash_ }
}

impl __hash_node_base_5a7b {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize {
        (*(this as *const __hash_node_shared_ptr_Worker_void_ptr)).__hash_
    }
}

impl __hash_node_base_256c {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize {
        (*(this as *const __hash_node_DynamicImportData_ptr_void_ptr)).__hash_
    }
}

impl __hash_node_base_779f {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_db03 {
    #[inline]
    pub unsafe fn __Cr_new_3d253() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_aa4e {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_327d {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_683f {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_0b61 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_5a7b {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_256c {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_779f {
    #[inline]
    pub unsafe fn new___hash_node_base_779f_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_db03 {
    #[inline]
    pub unsafe fn __Cr_new___hash_node_base_db03_ptr_d8bda(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_aa4e {
    #[inline]
    pub unsafe fn new___hash_node_base_aa4e_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_327d {
    #[inline]
    pub unsafe fn new___hash_node_base_327d_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_683f {
    #[inline]
    pub unsafe fn new___hash_node_base_683f_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_0b61 {
    #[inline]
    pub unsafe fn new___hash_node_base_0b61_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_5a7b {
    #[inline]
    pub unsafe fn new___hash_node_base_5a7b_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_256c {
    #[inline]
    pub unsafe fn new___hash_node_base_256c_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_590e {
    pub base: __hash_node_base_779f,
    pub __hash_: usize,
    pub __value_: pair_const_string_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_53bb {
    pub base: __hash_node_base_aa4e,
    pub __hash_: usize,
    pub __value_: pair_const_string_Counter_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_b4a9 {
    pub base: __hash_node_base_327d,
    pub __hash_: usize,
    pub __value_: pair_const_Global_Module_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_e68e {
    pub base: __hash_node_base_683f,
    pub __hash_: usize,
    pub __value_: pair_b085,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_f514 {
    pub base: __hash_node_base_0b61,
    pub __hash_: usize,
    pub __value_: pair_const_void_ptr_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_shared_ptr_Worker_void_ptr {
    pub base: __hash_node_base_5a7b,
    pub __hash_: usize,
    pub __value_: shared_ptr_Worker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_DynamicImportData_ptr_void_ptr {
    pub base: __hash_node_base_256c,
    pub __hash_: usize,
    pub __value_: *mut DynamicImportData,
}

impl __hash_node_590e {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_f64 { &raw mut (*this).__value_ }
}

impl __hash_node_459f {
    #[inline]
    pub unsafe fn __Cr___get_value_d52a3(this: *mut Self) -> *mut pair_const_string_string { &raw mut (*this).__value_ }
}

impl __hash_node_53bb {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_Counter_ptr { &raw mut (*this).__value_ }
}

impl __hash_node_b4a9 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_Global_Module_string { &raw mut (*this).__value_ }
}

impl __hash_node_e68e {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_b085 { &raw mut (*this).__value_ }
}

impl __hash_node_f514 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_void_ptr_void_ptr { &raw mut (*this).__value_ }
}

impl __hash_node_shared_ptr_Worker_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut shared_ptr_Worker { &raw mut (*this).__value_ }
}

impl __hash_node_DynamicImportData_ptr_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *mut DynamicImportData { &raw mut (*this).__value_ }
}

impl __hash_node_590e {
    #[inline]
    pub unsafe fn ctor_d5fd(
        this: *mut Self,
        __hash: usize,
        __na: allocator_dcd4,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_7c4f5,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_779f) =
            __hash_node_base_779f::new___hash_node_base_779f_ptr(std::ptr::null_mut::<__hash_node_base_779f>());
        (*this).__hash_ = __hash;
        allocator_traits_8b00::construct_e9c0(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_459f {
    #[inline]
    pub unsafe fn ctor_6fdb(
        this: *mut Self,
        __hash: usize,
        __na: allocator_0e5e,
        __args: *const string,
        __args_4: *const string,
    ) {
        *(this as *mut __hash_node_base_db03) = __hash_node_base_db03::__Cr_new___hash_node_base_db03_ptr_d8bda(
            std::ptr::null_mut::<__hash_node_base_db03>(),
        );
        (*this).__hash_ = __hash;
        allocator_traits_b7ad::construct_8def(__na, Self::__Cr___get_value_d52a3(this), __args, __args_4);
    }
}

impl __hash_node_53bb {
    #[inline]
    pub unsafe fn ctor_7307(
        this: *mut Self,
        __hash: usize,
        __na: allocator_8adb,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_7c4f5,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_aa4e) =
            __hash_node_base_aa4e::new___hash_node_base_aa4e_ptr(std::ptr::null_mut::<__hash_node_base_aa4e>());
        (*this).__hash_ = __hash;
        allocator_traits_d6c7::construct_579b(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_b4a9 {
    #[inline]
    pub unsafe fn ctor_066c(
        this: *mut Self,
        __hash: usize,
        __na: allocator_c5a5,
        __args: *mut pair_Global_Module_string,
    ) {
        *(this as *mut __hash_node_base_327d) =
            __hash_node_base_327d::new___hash_node_base_327d_ptr(std::ptr::null_mut::<__hash_node_base_327d>());
        (*this).__hash_ = __hash;
        allocator_traits_ed38::construct_d56e(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_e68e {
    #[inline]
    pub unsafe fn ctor_54ea(
        this: *mut Self,
        __hash: usize,
        __na: allocator_dd20,
        __args: piecewise_construct_t,
        __args_4: tuple_TaskRunner_ptr_ref,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_683f) =
            __hash_node_base_683f::new___hash_node_base_683f_ptr(std::ptr::null_mut::<__hash_node_base_683f>());
        (*this).__hash_ = __hash;
        allocator_traits_0eec::construct_1148(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_f514 {
    #[inline]
    pub unsafe fn ctor_62c3(
        this: *mut Self,
        __hash: usize,
        __na: allocator_1bf4,
        __args: piecewise_construct_t,
        __args_4: tuple_void_ptr_ref,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_0b61) =
            __hash_node_base_0b61::new___hash_node_base_0b61_ptr(std::ptr::null_mut::<__hash_node_base_0b61>());
        (*this).__hash_ = __hash;
        allocator_traits_66d2::construct_1f39(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_shared_ptr_Worker_void_ptr {
    #[inline]
    pub unsafe fn ctor_1b24(this: *mut Self, __hash: usize, __na: allocator_3020, __args: shared_ptr_Worker) {
        *(this as *mut __hash_node_base_5a7b) =
            __hash_node_base_5a7b::new___hash_node_base_5a7b_ptr(std::ptr::null_mut::<__hash_node_base_5a7b>());
        (*this).__hash_ = __hash;
        allocator_traits_2b32::construct_8dfe(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_DynamicImportData_ptr_void_ptr {
    #[inline]
    pub unsafe fn ctor_e4e7(this: *mut Self, __hash: usize, __na: allocator_3778, __args: *mut DynamicImportData) {
        *(this as *mut __hash_node_base_256c) =
            __hash_node_base_256c::new___hash_node_base_256c_ptr(std::ptr::null_mut::<__hash_node_base_256c>());
        (*this).__hash_ = __hash;
        allocator_traits_4199::construct_c802(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_590e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __hash_node_459f {
    #[inline]
    pub unsafe fn __Cr_dtor_afb25(this: *mut Self) {}
}

impl __hash_node_53bb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __hash_node_b4a9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __hash_node_e68e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __hash_node_shared_ptr_Worker_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_77ff {
    pub __node_: *mut __hash_node_base_779f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_9f7a {
    pub __node_: *mut __hash_node_base_aa4e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_d1f7 {
    pub __node_: *mut __hash_node_base_327d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_79e9 {
    pub __node_: *mut __hash_node_base_683f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_0baf {
    pub __node_: *mut __hash_node_base_0b61,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_69f7 {
    pub __node_: *mut __hash_node_base_5a7b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_0107 {
    pub __node_: *mut __hash_node_base_256c,
}

impl __hash_iterator_0c20 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_string_string {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_459f::__Cr___get_value_d52a3(__hash_node_base_db03::__Cr___upcast_be2a5(self.__node_))
    }
}

impl __hash_iterator_9f7a {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_string_Counter_ptr {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_53bb::__get_value(__hash_node_base_aa4e::__upcast(self.__node_))
    }
}

impl __hash_iterator_d1f7 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_Global_Module_string {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_b4a9::__get_value(__hash_node_base_327d::__upcast(self.__node_))
    }
}

impl __hash_iterator_79e9 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_b085 {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_e68e::__get_value(__hash_node_base_683f::__upcast(self.__node_))
    }
}

impl __hash_iterator_77ff {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_string_f64 {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_pair_const_string_f64_ptr::pointer_to(__hash_node_590e::__get_value(
            __hash_node_base_779f::__upcast(self.__node_),
        ))
    }
}

impl __hash_iterator_9f7a {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_string_Counter_ptr {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_5244::pointer_to(__hash_node_53bb::__get_value(__hash_node_base_aa4e::__upcast(self.__node_)))
    }
}

impl __hash_iterator_79e9 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_b085 {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_d06d::pointer_to(__hash_node_e68e::__get_value(__hash_node_base_683f::__upcast(self.__node_)))
    }
}

impl __hash_iterator_0baf {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_void_ptr_void_ptr {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_pair_const_void_ptr_void_ptr_ptr::pointer_to(__hash_node_f514::__get_value(
            __hash_node_base_0b61::__upcast(self.__node_),
        ))
    }
}

impl __hash_iterator_9f7a {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:258: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

impl __hash_iterator_d1f7 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:258: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

impl __hash_iterator_79e9 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:258: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

impl __hash_iterator_0baf {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:258: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

impl __hash_iterator_69f7 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:258: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

impl __hash_iterator_0107 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:258: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

#[inline]
pub unsafe fn op_eq___hash_iterator_77ff_ref(__x: __hash_iterator_77ff, __y: __hash_iterator_77ff) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_iterator_d1f7_ref(__x: __hash_iterator_d1f7, __y: __hash_iterator_d1f7) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_iterator_79e9_ref(__x: __hash_iterator_79e9, __y: __hash_iterator_79e9) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq(__x: __hash_iterator_0107, __y: __hash_iterator_0107) -> bool { __x.__node_ == __y.__node_ }

#[inline]
pub unsafe fn op_eq___hash_iterator_69f7_ref(__x: __hash_iterator_69f7, __y: __hash_iterator_69f7) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_iterator_9f7a_ref(__x: __hash_iterator_9f7a, __y: __hash_iterator_9f7a) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_iterator_0c20_ref(__x: __hash_iterator_0c20, __y: __hash_iterator_0c20) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_iterator_0baf_ref(__x: __hash_iterator_0baf, __y: __hash_iterator_0baf) -> bool {
    __x.__node_ == __y.__node_
}

impl __hash_iterator_77ff {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_779f) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_0c20 {
    #[inline]
    pub unsafe fn __Cr_new___hash_node_base_db03_ptr_eb776(__node: *mut __hash_node_base_db03) -> Self {
        Self { __node_: __node }
    }
}

impl __hash_iterator_9f7a {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_aa4e) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_d1f7 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_327d) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_79e9 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_683f) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_0baf {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_0b61) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_69f7 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_5a7b) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_0107 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_256c) -> Self { Self { __node_: __node } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_e152 {
    pub __node_: *mut __hash_node_base_327d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_64ff {
    pub __node_: *mut __hash_node_base_683f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_e44e {
    pub __node_: *mut __hash_node_base_0b61,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_9eb6 {
    pub __node_: *mut __hash_node_base_5a7b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_07e7 {
    pub __node_: *mut __hash_node_base_256c,
}

impl __hash_const_iterator_e152 {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_d1f7) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_64ff {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_79e9) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_e44e {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_0baf) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_9eb6 {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_69f7) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_07e7 {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_0107) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_9eb6 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const shared_ptr_Worker {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:315: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container const_iterator\n".as_ptr()));
        __hash_node_shared_ptr_Worker_void_ptr::__get_value(__hash_node_base_5a7b::__upcast(self.__node_))
    }
}

impl __hash_const_iterator_07e7 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut DynamicImportData {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:315: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container const_iterator\n".as_ptr()));
        __hash_node_DynamicImportData_ptr_void_ptr::__get_value(__hash_node_base_256c::__upcast(self.__node_))
    }
}

impl __hash_const_iterator_9eb6 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:326: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container const_iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

impl __hash_const_iterator_07e7 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:326: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container const_iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_9eb6_ref(
    __x: __hash_const_iterator_9eb6,
    __y: __hash_const_iterator_9eb6,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_e152_ref(
    __x: __hash_const_iterator_e152,
    __y: __hash_const_iterator_e152,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_07e7_ref(
    __x: __hash_const_iterator_07e7,
    __y: __hash_const_iterator_07e7,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_e44e_ref(
    __x: __hash_const_iterator_e44e,
    __y: __hash_const_iterator_e44e,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_64ff_ref(
    __x: __hash_const_iterator_64ff,
    __y: __hash_const_iterator_64ff,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_ne___hash_const_iterator_9eb6_ref(
    __x: __hash_const_iterator_9eb6,
    __y: __hash_const_iterator_9eb6,
) -> bool {
    !op_eq___hash_const_iterator_9eb6_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___hash_const_iterator_e152_ref(
    __x: __hash_const_iterator_e152,
    __y: __hash_const_iterator_e152,
) -> bool {
    !op_eq___hash_const_iterator_e152_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne(__x: __hash_const_iterator_07e7, __y: __hash_const_iterator_07e7) -> bool {
    !op_eq___hash_const_iterator_07e7_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___hash_const_iterator_e44e_ref(
    __x: __hash_const_iterator_e44e,
    __y: __hash_const_iterator_e44e,
) -> bool {
    !op_eq___hash_const_iterator_e44e_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___hash_const_iterator_64ff_ref(
    __x: __hash_const_iterator_64ff,
    __y: __hash_const_iterator_64ff,
) -> bool {
    !op_eq___hash_const_iterator_64ff_ref(__x, __y)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_cd25 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_6448 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_9938 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_65b0 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_83c1 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_f82e {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_c306 {
    pub __size_: usize,
}

impl __bucket_list_deallocator_cd25 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_fb24 {
    #[inline]
    pub unsafe fn __Cr_new_42c83() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_6448 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_9938 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_65b0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_83c1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_f82e {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_c306 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_9938 {
    #[inline]
    pub unsafe fn new___bucket_list_deallocator_9938_ref(__x: *mut Self) -> Self {
        Self { __size_: __exchange_usize_i32(&raw mut (*__x).__size_, 0) }
    }
}

impl __bucket_list_deallocator_cd25 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_fb24 {
    #[inline]
    pub unsafe fn __Cr_size_1ebe3(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_6448 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_9938 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_65b0 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_83c1 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_f82e {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_c306 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_cd25 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_fb24 {
    #[inline]
    pub unsafe fn __Cr_size_const_fa4f4(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_6448 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_9938 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_65b0 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_83c1 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_f82e {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_c306 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_cd25 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_6839 { this as *mut allocator_6839 }
}

impl __bucket_list_deallocator_fb24 {
    #[inline]
    pub unsafe fn __Cr___alloc_09845(this: *mut Self) -> *mut allocator_2c4f { this as *mut allocator_2c4f }
}

impl __bucket_list_deallocator_6448 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_4a62 { this as *mut allocator_4a62 }
}

impl __bucket_list_deallocator_9938 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_38e0 { this as *mut allocator_38e0 }
}

impl __bucket_list_deallocator_65b0 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_7451 { this as *mut allocator_7451 }
}

impl __bucket_list_deallocator_83c1 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_5986 { this as *mut allocator_5986 }
}

impl __bucket_list_deallocator_f82e {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_688b { this as *mut allocator_688b }
}

impl __bucket_list_deallocator_c306 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_f918 { this as *mut allocator_f918 }
}

impl __bucket_list_deallocator_cd25 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_779f) {
        allocator_traits_17b9::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_fb24 {
    #[inline]
    pub unsafe fn __Cr_call___hash_node_base_db03_ptr_ptr_e73d2(this: *mut Self, __p: *mut *mut __hash_node_base_db03) {
        allocator_traits_30de::__Cr_deallocate_allocator_2c4f_ref___hash_node_base_db03_ptr_pt_600ea(
            Self::__Cr___alloc_09845(this),
            __p,
            *Self::__Cr_size_1ebe3(this),
        );
    }
}

impl __bucket_list_deallocator_6448 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_aa4e) {
        allocator_traits_8f1a::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_9938 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_327d) {
        allocator_traits_0c2f::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_65b0 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_683f) {
        allocator_traits_65e7::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_83c1 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_0b61) {
        allocator_traits_6f63::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_f82e {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_5a7b) {
        allocator_traits_3494::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_c306 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_256c) {
        allocator_traits_a626::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_cb20 {
    pub __na_: *mut allocator_dcd4,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_37af {
    pub __na_: *mut allocator_8adb,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_ef75 {
    pub __na_: *mut allocator_c5a5,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_83fd {
    pub __na_: *mut allocator_dd20,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_c2f3 {
    pub __na_: *mut allocator_1bf4,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_c543 {
    pub __na_: *mut allocator_3020,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_38be {
    pub __na_: *mut allocator_3778,
    pub __value_constructed: bool,
}

impl __hash_node_destructor_cb20 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_dcd4, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_a84b {
    #[inline]
    pub unsafe fn __Cr_new_allocator_0e5e_ref_bool_1d73b(__na: *mut allocator_0e5e, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_37af {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_8adb, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_ef75 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_c5a5, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_83fd {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_dd20, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_c2f3 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_1bf4, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_c543 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_3020, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_38be {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_3778, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_cb20 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_590e) {
        if (*this).__value_constructed {
            allocator_traits_8b00::destroy_pair_const_string_f64_0(*(*this).__na_, __hash_node_590e::__get_value(__p));
            __destroy_at_9d31(__p);
        }
        if !__p.is_null() {
            allocator_traits_8b00::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_37af {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_53bb) {
        if (*this).__value_constructed {
            allocator_traits_d6c7::destroy_pair_const_string_Counter_ptr_0(
                *(*this).__na_,
                __hash_node_53bb::__get_value(__p),
            );
            __destroy_at_91e0(__p);
        }
        if !__p.is_null() {
            allocator_traits_d6c7::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_ef75 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_b4a9) {
        if (*this).__value_constructed {
            allocator_traits_ed38::destroy_4047(*(*this).__na_, __hash_node_b4a9::__get_value(__p));
            __destroy_at_450b(__p);
        }
        if !__p.is_null() {
            allocator_traits_ed38::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_83fd {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_e68e) {
        if (*this).__value_constructed {
            allocator_traits_0eec::destroy_fa99(*(*this).__na_, __hash_node_e68e::__get_value(__p));
            __destroy_at_8fd0(__p);
        }
        if !__p.is_null() {
            allocator_traits_0eec::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_c2f3 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_f514) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_66d2::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_c543 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_shared_ptr_Worker_void_ptr) {
        if (*this).__value_constructed {
            allocator_traits_2b32::destroy_shared_ptr_Worker_0(
                *(*this).__na_,
                __hash_node_shared_ptr_Worker_void_ptr::__get_value(__p),
            );
            __destroy_at_5621(__p);
        }
        if !__p.is_null() {
            allocator_traits_2b32::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_38be {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_DynamicImportData_ptr_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_4199::deallocate((*this).__na_, __p, 1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_ac44 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_55a1,
    pub __first_node_: __hash_node_base_779f,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_302c {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_6688,
    pub __first_node_: __hash_node_base_aa4e,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_bf6b {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_0bc8,
    pub __first_node_: __hash_node_base_327d,
    pub __size_: usize,
    pub __hasher_: __unordered_map_hasher_Global_Module_1eb4,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_0933 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_8bbe,
    pub __first_node_: __hash_node_base_683f,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_1193 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_6871,
    pub __first_node_: __hash_node_base_0b61,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_6f07 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_b4c7,
    pub __first_node_: __hash_node_base_5a7b,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_d8ad {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_43de,
    pub __first_node_: __hash_node_base_256c,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl __hash_table_ac44 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __Cr_size_4a366(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_302c {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_bf6b {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_0933 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_1193 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_6f07 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_d8ad {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_ac44 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_string_0b16 {
        this as *mut __unordered_map_hasher_string_0b16
    }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __Cr_hash_function_40d54(this: *mut Self) -> *mut __unordered_map_hasher_string_aebe {
        this as *mut __unordered_map_hasher_string_aebe
    }
}

impl __hash_table_302c {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_string_0fd9 {
        this as *mut __unordered_map_hasher_string_0fd9
    }
}

impl __hash_table_bf6b {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_Global_Module_1eb4 {
        &raw mut (*this).__hasher_
    }
}

impl __hash_table_0933 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_TaskRunner_ptr_4e6a {
        this as *mut __unordered_map_hasher_TaskRunner_ptr_4e6a
    }
}

impl __hash_table_1193 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_void_ptr_6332 {
        this as *mut __unordered_map_hasher_void_ptr_6332
    }
}

impl __hash_table_6f07 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut hash_shared_ptr_Worker { this as *mut hash_shared_ptr_Worker }
}

impl __hash_table_d8ad {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut hash_DynamicImportData_ptr {
        this as *mut hash_DynamicImportData_ptr
    }
}

impl __hash_table_ac44 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __Cr_max_load_factor_74718(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_302c {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_bf6b {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_0933 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_1193 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_6f07 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_d8ad {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_ac44 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_string_5db8 {
        this as *mut __unordered_map_equal_string_5db8
    }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __Cr_key_eq_53612(this: *mut Self) -> *mut __unordered_map_equal_string_4cc3 {
        this as *mut __unordered_map_equal_string_4cc3
    }
}

impl __hash_table_302c {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_string_b7a6 {
        this as *mut __unordered_map_equal_string_b7a6
    }
}

impl __hash_table_bf6b {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_Global_Module_2dee {
        this as *mut __unordered_map_equal_Global_Module_2dee
    }
}

impl __hash_table_0933 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_TaskRunner_ptr_af27 {
        this as *mut __unordered_map_equal_TaskRunner_ptr_af27
    }
}

impl __hash_table_1193 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_void_ptr_df53 {
        this as *mut __unordered_map_equal_void_ptr_df53
    }
}

impl __hash_table_6f07 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut equal_to_shared_ptr_Worker { this as *mut equal_to_shared_ptr_Worker }
}

impl __hash_table_d8ad {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut equal_to_DynamicImportData_ptr {
        this as *mut equal_to_DynamicImportData_ptr
    }
}

impl __hash_table_ac44 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_dcd4 { this as *mut allocator_dcd4 }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __Cr___node_alloc_48fe7(this: *mut Self) -> *mut allocator_0e5e { this as *mut allocator_0e5e }
}

impl __hash_table_302c {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_8adb { this as *mut allocator_8adb }
}

impl __hash_table_bf6b {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_c5a5 { this as *mut allocator_c5a5 }
}

impl __hash_table_0933 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_dd20 { this as *mut allocator_dd20 }
}

impl __hash_table_1193 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_1bf4 { this as *mut allocator_1bf4 }
}

impl __hash_table_6f07 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_3020 { this as *mut allocator_3020 }
}

impl __hash_table_d8ad {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_3778 { this as *mut allocator_3778 }
}

impl __hash_table_ac44 {
    #[inline]
    pub unsafe fn __emplace_unique_955e(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_7c4f5,
        __args_3: *mut tuple,
    ) -> pair_020e {
        __try_key_extraction_string_Lambda_5c82(
            __hash_table_ac44___emplace_unique_955e_Lambda_792 { this_: this },
            __hash_table_ac44___emplace_unique_955e_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __emplace_unique_string_ref_string_ref(
        this: *mut Self,
        __args: *const string,
        __args_2: *const string,
    ) -> pair_9d8a {
        __try_key_extraction_string_Lambda_5795(
            __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_792 { this_: this },
            __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_841 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __hash_table_302c {
    #[inline]
    pub unsafe fn __emplace_unique_64c2(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_7c4f5,
        __args_3: *mut tuple,
    ) -> pair_5e2c {
        __try_key_extraction_string_Lambda_4dad(
            __hash_table_302c___emplace_unique_64c2_Lambda_792 { this_: this },
            __hash_table_302c___emplace_unique_64c2_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_bf6b {
    #[inline]
    pub unsafe fn __emplace_unique_pair_Global_Module_string(
        this: *mut Self,
        __args: *mut pair_Global_Module_string,
    ) -> pair_6029 {
        __try_key_extraction_Global_Module_b8c0(
            __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_792 { this_: this },
            __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_0933 {
    #[inline]
    pub unsafe fn __emplace_unique_24fe(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_TaskRunner_ptr_ref,
        __args_3: *mut tuple,
    ) -> pair_5809 {
        __try_key_extraction_TaskRunner_ptr_7bc2(
            __hash_table_0933___emplace_unique_24fe_Lambda_792 { this_: this },
            __hash_table_0933___emplace_unique_24fe_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_1193 {
    #[inline]
    pub unsafe fn __emplace_unique_84ce(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_void_ptr_ref,
        __args_3: *mut tuple,
    ) -> pair_9cfd {
        __try_key_extraction_void_ptr_Lambda_fed4(
            __hash_table_1193___emplace_unique_84ce_Lambda_792 { this_: this },
            __hash_table_1193___emplace_unique_84ce_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_6f07 {
    #[inline]
    pub unsafe fn __emplace_unique_shared_ptr_Worker_ref(
        this: *mut Self,
        __args: *const shared_ptr_Worker,
    ) -> pair_4070 {
        __try_key_extraction_65b8(
            __hash_table_6f07___emplace_unique_shared_ptr_Worker_ref_Lambda_792 { this_: this },
            __hash_table_6f07___emplace_unique_shared_ptr_Worker_ref_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_d8ad {
    #[inline]
    pub unsafe fn __emplace_unique_DynamicImportData_ptr_ref(
        this: *mut Self,
        __args: *const *mut DynamicImportData,
    ) -> pair_1a03 {
        __try_key_extraction_0a23(
            __hash_table_d8ad___emplace_unique_DynamicImportData_ptr_ref_Lambda_792 { this_: this },
            __hash_table_d8ad___emplace_unique_DynamicImportData_ptr_ref_Lambda_841 { this_: this },
            __args,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_d8ad___emplace_unique_DynamicImportData_ptr_ref_Lambda_792 {
    pub this_: *mut __hash_table_d8ad,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_792 {
    pub this_: *mut __hash_table_bf6b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_1193___emplace_unique_84ce_Lambda_792 {
    pub this_: *mut __hash_table_1193,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_6f07___emplace_unique_shared_ptr_Worker_ref_Lambda_792 {
    pub this_: *mut __hash_table_6f07,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_792 {
    pub this_: *mut __hash_table_67aa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_ac44___emplace_unique_955e_Lambda_792 {
    pub this_: *mut __hash_table_ac44,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_0933___emplace_unique_24fe_Lambda_792 {
    pub this_: *mut __hash_table_0933,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_302c___emplace_unique_64c2_Lambda_792 {
    pub this_: *mut __hash_table_302c,
}

impl __hash_table_ac44___emplace_unique_955e_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_7c4f5,
        __args2_4: *mut tuple,
    ) -> pair_020e {
        let hash: usize = (*__hash_table_ac44::hash_function((*this).this_)).call(__key);
        let mut bc = __hash_table_ac44::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_779f>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_55a1::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_779f::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_779f::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_779f::__hash(nd) == hash
                            && (*__hash_table_ac44::key_eq((*this).this_))
                                .call(__hash_node_590e::__get_value(__hash_node_base_779f::__upcast(nd)), __key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_ac44::__construct_node_hash_be3e((*this).this_, hash, __args2, __args2_3, __args2_4);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_ac44::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_ac44::max_load_factor((*this).this_)
                {
                    __hash_table_ac44::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_ac44::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_ac44::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_ac44::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_55a1::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_779f::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_2abc::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_779f::__ptr(unique_ptr_2abc::get(&raw const h) as *mut __hash_node_base_779f);
                    // fix up __bucket_list_
                    *unique_ptr_55a1::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_2abc::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_55a1::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_779f::__hash((*unique_ptr_2abc::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_779f::__ptr(
                            unique_ptr_2abc::get(&raw const h) as *mut __hash_node_base_779f
                        );
                    }
                } else {
                    (*unique_ptr_2abc::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_2abc::get(&raw const h) as *mut __hash_node_base_779f;
                }
                nd = unique_ptr_2abc::release(&raw mut h) as *mut __hash_node_base_779f;
                // increment size
                let p_1 = __hash_table_ac44::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_020e::new_9773(__hash_iterator_77ff::new(nd), inserted)
    }
}

impl __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const string,
        __args2_3: *const string,
    ) -> pair_9d8a {
        let hash: usize =
            (*__hash_table_67aa::__Cr_hash_function_40d54((*this).this_)).__Cr_call_string_ref_const_d528e(__key);
        let mut bc = __hash_table_67aa::__Cr_bucket_count_const_04111((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_db03>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_d3c8::__Cr_op_index_usize_const_1f656(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_db03::__Cr___hash_const_7116f(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_db03::__Cr___hash_const_7116f(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base_db03::__Cr___hash_const_7116f(nd) == hash
                            && (*__hash_table_67aa::__Cr_key_eq_53612((*this).this_))
                                .__Cr_call_pair_const_string_string_ref_string_ref_const_7bcbb(
                                    __hash_node_459f::__Cr___get_value_d52a3(
                                        __hash_node_base_db03::__Cr___upcast_be2a5(nd),
                                    ),
                                    __key,
                                )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h = __hash_table_67aa::__construct_node_hash_string_ref_string_ref(
                    (*this).this_,
                    hash,
                    __args2,
                    __args2_3,
                );
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_67aa::__Cr_size_4a366((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_67aa::__Cr_max_load_factor_74718((*this).this_)
                {
                    __hash_table_67aa::__Cr___rehash_unique_usize_997bb(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_67aa::__Cr_size_4a366((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_67aa::__Cr_max_load_factor_74718((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_67aa::__Cr_bucket_count_const_04111((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_d3c8::__Cr_op_index_usize_const_1f656(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base_db03::__Cr___ptr_1abbf(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_2c64::__Cr_op_arrow_const_66d0c(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base_db03::__Cr___ptr_1abbf(unique_ptr_2c64::__Cr_get_const_d1ad0(
                        &raw const h,
                    )
                        as *mut __hash_node_base_db03);
                    // fix up __bucket_list_
                    *unique_ptr_d3c8::__Cr_op_index_usize_const_1f656(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_2c64::__Cr_op_arrow_const_66d0c(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_d3c8::__Cr_op_index_usize_const_1f656(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_db03::__Cr___hash_const_7116f(
                                    (*unique_ptr_2c64::__Cr_op_arrow_const_66d0c(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_db03::__Cr___ptr_1abbf(
                            unique_ptr_2c64::__Cr_get_const_d1ad0(&raw const h) as *mut __hash_node_base_db03,
                        );
                    }
                } else {
                    (*unique_ptr_2c64::__Cr_op_arrow_const_66d0c(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_2c64::__Cr_get_const_d1ad0(&raw const h) as *mut __hash_node_base_db03;
                }
                nd = unique_ptr_2c64::__Cr_release_707f8(&raw mut h) as *mut __hash_node_base_db03;
                // increment size
                let p_1 = __hash_table_67aa::__Cr_size_4a366((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_9d8a::new_be12(__hash_iterator_0c20::__Cr_new___hash_node_base_db03_ptr_eb776(nd), inserted)
    }
}

impl __hash_table_302c___emplace_unique_64c2_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_7c4f5,
        __args2_4: *mut tuple,
    ) -> pair_5e2c {
        let hash: usize = (*__hash_table_302c::hash_function((*this).this_)).call(__key);
        let mut bc = __hash_table_302c::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_aa4e>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_6688::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_aa4e::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_aa4e::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_aa4e::__hash(nd) == hash
                            && (*__hash_table_302c::key_eq((*this).this_))
                                .call(__hash_node_53bb::__get_value(__hash_node_base_aa4e::__upcast(nd)), __key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_302c::__construct_node_hash_bfff((*this).this_, hash, __args2, __args2_3, __args2_4);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_302c::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_302c::max_load_factor((*this).this_)
                {
                    __hash_table_302c::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_302c::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_302c::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_302c::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_6688::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_aa4e::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_b95d::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_aa4e::__ptr(unique_ptr_b95d::get(&raw const h) as *mut __hash_node_base_aa4e);
                    // fix up __bucket_list_
                    *unique_ptr_6688::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_b95d::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_6688::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_aa4e::__hash((*unique_ptr_b95d::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_aa4e::__ptr(
                            unique_ptr_b95d::get(&raw const h) as *mut __hash_node_base_aa4e
                        );
                    }
                } else {
                    (*unique_ptr_b95d::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_b95d::get(&raw const h) as *mut __hash_node_base_aa4e;
                }
                nd = unique_ptr_b95d::release(&raw mut h) as *mut __hash_node_base_aa4e;
                // increment size
                let p_1 = __hash_table_302c::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_5e2c::new_9ec3(__hash_iterator_9f7a::new(nd), inserted)
    }
}

impl __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const Global_Module,
        __args2: *mut pair_Global_Module_string,
    ) -> pair_6029 {
        let hash: usize = (*__hash_table_bf6b::hash_function((*this).this_)).call(__key);
        let mut bc = __hash_table_bf6b::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_327d>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_0bc8::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_327d::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_327d::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_327d::__hash(nd) == hash
                            && (*__hash_table_bf6b::key_eq((*this).this_))
                                .call(__hash_node_b4a9::__get_value(__hash_node_base_327d::__upcast(nd)), __key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_bf6b::__construct_node_hash_pair_Global_Module_string((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_bf6b::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_bf6b::max_load_factor((*this).this_)
                {
                    __hash_table_bf6b::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_bf6b::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_bf6b::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_bf6b::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_0bc8::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_327d::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_9b41::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_327d::__ptr(unique_ptr_9b41::get(&raw const h) as *mut __hash_node_base_327d);
                    // fix up __bucket_list_
                    *unique_ptr_0bc8::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_9b41::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_0bc8::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_327d::__hash((*unique_ptr_9b41::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_327d::__ptr(
                            unique_ptr_9b41::get(&raw const h) as *mut __hash_node_base_327d
                        );
                    }
                } else {
                    (*unique_ptr_9b41::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_9b41::get(&raw const h) as *mut __hash_node_base_327d;
                }
                nd = unique_ptr_9b41::release(&raw mut h) as *mut __hash_node_base_327d;
                // increment size
                let p_1 = __hash_table_bf6b::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_6029::new_8ab2(__hash_iterator_d1f7::new(nd), inserted)
    }
}

impl __hash_table_0933___emplace_unique_24fe_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut TaskRunner,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_TaskRunner_ptr_ref,
        __args2_4: *mut tuple,
    ) -> pair_5809 {
        let hash: usize = (*__hash_table_0933::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_0933::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_683f>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_8bbe::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_683f::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_683f::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_683f::__hash(nd) == hash
                            && (*__hash_table_0933::key_eq((*this).this_))
                                .call(__hash_node_e68e::__get_value(__hash_node_base_683f::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_0933::__construct_node_hash_6ba2((*this).this_, hash, __args2, __args2_3, __args2_4);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_0933::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_0933::max_load_factor((*this).this_)
                {
                    __hash_table_0933::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_0933::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_0933::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_0933::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_8bbe::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_683f::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_28c0::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_683f::__ptr(unique_ptr_28c0::get(&raw const h) as *mut __hash_node_base_683f);
                    // fix up __bucket_list_
                    *unique_ptr_8bbe::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_28c0::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_8bbe::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_683f::__hash((*unique_ptr_28c0::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_683f::__ptr(
                            unique_ptr_28c0::get(&raw const h) as *mut __hash_node_base_683f
                        );
                    }
                } else {
                    (*unique_ptr_28c0::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_28c0::get(&raw const h) as *mut __hash_node_base_683f;
                }
                nd = unique_ptr_28c0::release(&raw mut h) as *mut __hash_node_base_683f;
                // increment size
                let p_2 = __hash_table_0933::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_5809::new_607c(__hash_iterator_79e9::new(nd), inserted)
    }
}

impl __hash_table_1193___emplace_unique_84ce_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut rt::c_void,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_void_ptr_ref,
        __args2_4: *mut tuple,
    ) -> pair_9cfd {
        let hash: usize = (*__hash_table_1193::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_1193::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_0b61>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_6871::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_0b61::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0b61::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_0b61::__hash(nd) == hash
                            && (*__hash_table_1193::key_eq((*this).this_))
                                .call(*__hash_node_f514::__get_value(__hash_node_base_0b61::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_1193::__construct_node_hash_a647((*this).this_, hash, __args2, __args2_3, __args2_4);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_1193::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_1193::max_load_factor((*this).this_)
                {
                    __hash_table_1193::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_1193::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_1193::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_1193::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_6871::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_0b61::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_e2e3::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_0b61::__ptr(unique_ptr_e2e3::get(&raw const h) as *mut __hash_node_base_0b61);
                    // fix up __bucket_list_
                    *unique_ptr_6871::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_e2e3::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_6871::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_0b61::__hash((*unique_ptr_e2e3::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_0b61::__ptr(
                            unique_ptr_e2e3::get(&raw const h) as *mut __hash_node_base_0b61
                        );
                    }
                } else {
                    (*unique_ptr_e2e3::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_e2e3::get(&raw const h) as *mut __hash_node_base_0b61;
                }
                nd = unique_ptr_e2e3::release(&raw mut h) as *mut __hash_node_base_0b61;
                // increment size
                let p_2 = __hash_table_1193::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_9cfd::new_aba7(__hash_iterator_0baf::new(nd), inserted)
    }
}

impl __hash_table_6f07___emplace_unique_shared_ptr_Worker_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const shared_ptr_Worker,
        __args2: *const shared_ptr_Worker,
    ) -> pair_4070 {
        let hash: usize = (*__hash_table_6f07::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_6f07::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_5a7b>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_b4c7::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_5a7b::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_5a7b::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_5a7b::__hash(nd) == hash
                            && (*__hash_table_6f07::key_eq((*this).this_)).call(
                                *__hash_node_shared_ptr_Worker_void_ptr::__get_value(__hash_node_base_5a7b::__upcast(
                                    nd,
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_6f07::__construct_node_hash_shared_ptr_Worker_ref((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_6f07::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_6f07::max_load_factor((*this).this_)
                {
                    __hash_table_6f07::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_6f07::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_6f07::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_6f07::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_b4c7::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_5a7b::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_a01d::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_5a7b::__ptr(unique_ptr_a01d::get(&raw const h) as *mut __hash_node_base_5a7b);
                    // fix up __bucket_list_
                    *unique_ptr_b4c7::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_a01d::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_b4c7::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_5a7b::__hash((*unique_ptr_a01d::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_5a7b::__ptr(
                            unique_ptr_a01d::get(&raw const h) as *mut __hash_node_base_5a7b
                        );
                    }
                } else {
                    (*unique_ptr_a01d::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_a01d::get(&raw const h) as *mut __hash_node_base_5a7b;
                }
                nd = unique_ptr_a01d::release(&raw mut h) as *mut __hash_node_base_5a7b;
                // increment size
                let p_2 = __hash_table_6f07::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_4070::new_0f74(__hash_iterator_69f7::new(nd), inserted)
    }
}

impl __hash_table_d8ad___emplace_unique_DynamicImportData_ptr_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut DynamicImportData,
        __args2: *const *mut DynamicImportData,
    ) -> pair_1a03 {
        let hash: usize = (*__hash_table_d8ad::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_d8ad::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_256c>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_43de::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_256c::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_256c::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_256c::__hash(nd) == hash
                            && (*__hash_table_d8ad::key_eq((*this).this_)).call(
                                *__hash_node_DynamicImportData_ptr_void_ptr::__get_value(
                                    __hash_node_base_256c::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_d8ad::__construct_node_hash_DynamicImportData_ptr_ref((*this).this_, hash, __args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_d8ad::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_d8ad::max_load_factor((*this).this_)
                {
                    __hash_table_d8ad::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_d8ad::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_d8ad::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_d8ad::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_43de::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_256c::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_4ffa::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_256c::__ptr(unique_ptr_4ffa::get(&raw const h) as *mut __hash_node_base_256c);
                    // fix up __bucket_list_
                    *unique_ptr_43de::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_4ffa::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_43de::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_256c::__hash((*unique_ptr_4ffa::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_256c::__ptr(
                            unique_ptr_4ffa::get(&raw const h) as *mut __hash_node_base_256c
                        );
                    }
                } else {
                    (*unique_ptr_4ffa::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_4ffa::get(&raw const h) as *mut __hash_node_base_256c;
                }
                nd = unique_ptr_4ffa::release(&raw mut h) as *mut __hash_node_base_256c;
                // increment size
                let p_2 = __hash_table_d8ad::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_1a03::new_9c36(__hash_iterator_0107::new(nd), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_d8ad___emplace_unique_DynamicImportData_ptr_ref_Lambda_841 {
    pub this_: *mut __hash_table_d8ad,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_841 {
    pub this_: *mut __hash_table_bf6b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_1193___emplace_unique_84ce_Lambda_841 {
    pub this_: *mut __hash_table_1193,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_6f07___emplace_unique_shared_ptr_Worker_ref_Lambda_841 {
    pub this_: *mut __hash_table_6f07,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_841 {
    pub this_: *mut __hash_table_67aa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_ac44___emplace_unique_955e_Lambda_841 {
    pub this_: *mut __hash_table_ac44,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_0933___emplace_unique_24fe_Lambda_841 {
    pub this_: *mut __hash_table_0933,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_302c___emplace_unique_64c2_Lambda_841 {
    pub this_: *mut __hash_table_302c,
}

impl __hash_table_ac44 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __Cr___rehash_unique_usize_997bb(this: *mut Self, __n: usize) {
        Self::__Cr___rehash_1_usize_1725_59e7b(this, __n);
    }
}

impl __hash_table_302c {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_bf6b {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_0933 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_1193 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_6f07 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_d8ad {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_ac44 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_cd25::size_const(unique_ptr_55a1::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __Cr_bucket_count_const_04111(this: *const Self) -> usize {
        __bucket_list_deallocator_fb24::__Cr_size_const_fa4f4(unique_ptr_d3c8::__Cr_get_deleter_const_38537(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_302c {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_6448::size_const(unique_ptr_6688::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_bf6b {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_9938::size_const(unique_ptr_0bc8::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_0933 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_65b0::size_const(unique_ptr_8bbe::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_1193 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_83c1::size_const(unique_ptr_6871::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_6f07 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_f82e::size_const(unique_ptr_b4c7::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_d8ad {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_c306::size_const(unique_ptr_43de::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_ac44 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_590e) {
        let alloc_: *mut allocator_dcd4 = Self::__node_alloc(this);
        allocator_traits_8b00::destroy_pair_const_string_f64_0(*alloc_, __hash_node_590e::__get_value(__nd));
        __destroy_at_9d31(__to_address_7e70(__nd));
        allocator_traits_8b00::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __Cr___deallocate_node___hash_node_459f_ptr_b36e3(this: *mut Self, __nd: *mut __hash_node_459f) {
        let alloc_: *mut allocator_0e5e = Self::__Cr___node_alloc_48fe7(this);
        allocator_traits_b7ad::__Cr_destroy_pair_const_string_string_0_allocator_0e5e_ref_pair_const_string_string_ptr_9597a(*alloc_, __hash_node_459f::__Cr___get_value_d52a3(__nd));
        __destroy_at_edf1(__to_address_ab36(__nd));
        allocator_traits_b7ad::__Cr_deallocate_allocator_0e5e_ref___hash_node_459f_ptr_usize_11959(alloc_, __nd, 1);
    }
}

impl __hash_table_302c {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_53bb) {
        let alloc_: *mut allocator_8adb = Self::__node_alloc(this);
        allocator_traits_d6c7::destroy_pair_const_string_Counter_ptr_0(*alloc_, __hash_node_53bb::__get_value(__nd));
        __destroy_at_91e0(__to_address_5bf4(__nd));
        allocator_traits_d6c7::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_bf6b {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_b4a9) {
        let alloc_: *mut allocator_c5a5 = Self::__node_alloc(this);
        allocator_traits_ed38::destroy_4047(*alloc_, __hash_node_b4a9::__get_value(__nd));
        __destroy_at_450b(__to_address_3739(__nd));
        allocator_traits_ed38::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_0933 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_e68e) {
        let alloc_: *mut allocator_dd20 = Self::__node_alloc(this);
        allocator_traits_0eec::destroy_fa99(*alloc_, __hash_node_e68e::__get_value(__nd));
        __destroy_at_8fd0(__to_address_3231(__nd));
        allocator_traits_0eec::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_1193 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_f514) {
        let alloc_: *mut allocator_1bf4 = Self::__node_alloc(this);
        allocator_traits_66d2::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_6f07 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_shared_ptr_Worker_void_ptr) {
        let alloc_: *mut allocator_3020 = Self::__node_alloc(this);
        allocator_traits_2b32::destroy_shared_ptr_Worker_0(
            *alloc_,
            __hash_node_shared_ptr_Worker_void_ptr::__get_value(__nd),
        );
        __destroy_at_5621(__to_address_bf70(__nd));
        allocator_traits_2b32::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_d8ad {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_DynamicImportData_ptr_void_ptr) {
        let alloc_: *mut allocator_3778 = Self::__node_alloc(this);
        allocator_traits_4199::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_ac44 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_779f) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_779f::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __Cr___deallocate_node_list___hash_node_base_db03_ptr_c220c(
        this: *mut Self,
        mut __np: *mut __hash_node_base_db03,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__Cr___deallocate_node___hash_node_459f_ptr_b36e3(
                this,
                __hash_node_base_db03::__Cr___upcast_be2a5(__np),
            );
            __np = next;
        }
    }
}

impl __hash_table_302c {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_aa4e) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_aa4e::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_bf6b {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_327d) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_327d::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_0933 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_683f) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_683f::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_1193 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_0b61) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_0b61::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_6f07 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_5a7b) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_5a7b::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_d8ad {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_256c) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_256c::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_ac44 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_55a1::new_c469(),
            __first_node_: __hash_node_base_779f::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_string_0b16::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_string_5db8::new();
        this
    }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __Cr_new_2fea3() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_d3c8::new_bc52(),
            __first_node_: __hash_node_base_db03::__Cr_new_3d253(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_string_aebe::__Cr_new_1d9fc();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_string_4cc3::__Cr_new_28971();
        this
    }
}

impl __hash_table_302c {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_6688::new_c8cc(),
            __first_node_: __hash_node_base_aa4e::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_string_0fd9::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_string_b7a6::new();
        this
    }
}

impl __hash_table_0933 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_8bbe::new_4a0b(),
            __first_node_: __hash_node_base_683f::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_TaskRunner_ptr_4e6a::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_TaskRunner_ptr_af27::new();
        this
    }
}

impl __hash_table_1193 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_6871::new_94bb(),
            __first_node_: __hash_node_base_0b61::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_void_ptr_6332::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_void_ptr_df53::new();
        this
    }
}

impl __hash_table_6f07 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __bucket_list_: unique_ptr_b4c7::new_4f4b(),
            __first_node_: __hash_node_base_5a7b::new(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_d8ad {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __bucket_list_: unique_ptr_43de::new_50ed(),
            __first_node_: __hash_node_base_256c::new(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_bf6b {
    #[inline]
    pub unsafe fn new(
        __hf: *const __unordered_map_hasher_Global_Module_1eb4,
        __eql: *const __unordered_map_equal_Global_Module_2dee,
    ) -> Self {
        Self {
            __bucket_list_: unique_ptr_0bc8::new_4549(
                std::ptr::null_mut::<rt::c_void>(),
                &mut __bucket_list_deallocator_9938::new(),
            ),
            __first_node_: __hash_node_base_327d::new(),
            __size_: 0,
            __hasher_: *__hf,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_ac44 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_55a1::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_302c {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_6688::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_bf6b {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_0bc8::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_0933 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_8bbe::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_1193 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_6871::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_6f07 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_b4c7::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_d8ad {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_43de::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_302c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_iterator_9f7a {
        __hash_iterator_9f7a::new((*this).__first_node_.__next_)
    }
}

impl __hash_table_6f07 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_iterator_69f7 {
        __hash_iterator_69f7::new((*this).__first_node_.__next_)
    }
}

impl __hash_table_d8ad {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_iterator_0107 {
        __hash_iterator_0107::new((*this).__first_node_.__next_)
    }
}

impl __hash_table_ac44 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_77ff {
        __hash_iterator_77ff::new(std::ptr::null_mut::<__hash_node_base_779f>())
    }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_0c20 {
        __hash_iterator_0c20::__Cr_new___hash_node_base_db03_ptr_eb776(std::ptr::null_mut::<__hash_node_base_db03>())
    }
}

impl __hash_table_302c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_9f7a {
        __hash_iterator_9f7a::new(std::ptr::null_mut::<__hash_node_base_aa4e>())
    }
}

impl __hash_table_bf6b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_d1f7 {
        __hash_iterator_d1f7::new(std::ptr::null_mut::<__hash_node_base_327d>())
    }
}

impl __hash_table_0933 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_79e9 {
        __hash_iterator_79e9::new(std::ptr::null_mut::<__hash_node_base_683f>())
    }
}

impl __hash_table_1193 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_0baf {
        __hash_iterator_0baf::new(std::ptr::null_mut::<__hash_node_base_0b61>())
    }
}

impl __hash_table_6f07 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_69f7 {
        __hash_iterator_69f7::new(std::ptr::null_mut::<__hash_node_base_5a7b>())
    }
}

impl __hash_table_d8ad {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_0107 {
        __hash_iterator_0107::new(std::ptr::null_mut::<__hash_node_base_256c>())
    }
}

impl __hash_table_67aa {
    pub unsafe fn clear(this: *mut Self) {
        if *Self::__Cr_size_4a366(this) > 0 {
            Self::__Cr___deallocate_node_list___hash_node_base_db03_ptr_c220c(this, (*this).__first_node_.__next_);
            (*this).__first_node_.__next_ = std::ptr::null_mut::<__hash_node_base_db03>();
            let bc = Self::__Cr_bucket_count_const_04111(this);
            for __i in 0..bc {
                *unique_ptr_d3c8::__Cr_op_index_usize_const_1f656(&raw const (*this).__bucket_list_, __i) =
                    std::ptr::null_mut::<__hash_node_base_db03>();
            }
            *Self::__Cr_size_4a366(this) = 0;
        }
    }
}

impl __hash_table_302c {
    pub unsafe fn clear(this: *mut Self) {
        if *Self::size(this) > 0 {
            Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
            (*this).__first_node_.__next_ = std::ptr::null_mut::<__hash_node_base_aa4e>();
            let bc = Self::bucket_count(this);
            for __i in 0..bc {
                *unique_ptr_6688::op_index(&raw const (*this).__bucket_list_, __i) =
                    std::ptr::null_mut::<__hash_node_base_aa4e>();
            }
            *Self::size(this) = 0;
        }
    }
}

impl __hash_table_ac44 {
    pub unsafe fn __rehash_1(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash_1(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_67aa {
    pub unsafe fn __Cr___rehash_1_usize_1725_59e7b(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::__Cr_bucket_count_const_04111(this);
        if __n > bc {
            Self::__Cr___do_rehash_1_usize_1745_f0c68(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::__Cr_size_4a366(this) as f32 / *Self::__Cr_max_load_factor_74718(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::__Cr_size_4a366(this) as f32 / *Self::__Cr_max_load_factor_74718(this),
                )))
            });
            if __n < bc {
                Self::__Cr___do_rehash_1_usize_1745_f0c68(this, __n);
            }
        }
    }
}

impl __hash_table_302c {
    pub unsafe fn __rehash_1(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash_1(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_bf6b {
    pub unsafe fn __rehash_1(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash_1(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_0933 {
    pub unsafe fn __rehash_1(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash_1(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_1193 {
    pub unsafe fn __rehash_1(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash_1(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_6f07 {
    pub unsafe fn __rehash_1(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash_1(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_d8ad {
    pub unsafe fn __rehash_1(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash_1(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }
}

impl __hash_table_ac44 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_6839 =
            __bucket_list_deallocator_cd25::__alloc(unique_ptr_55a1::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_55a1::reset_990b(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_17b9::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_779f>()
            },
        );
        *__bucket_list_deallocator_cd25::size(unique_ptr_55a1::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_55a1::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_779f>();
        }
        let mut pp = __hash_node_base_779f::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_779f::__hash(cp), __bucket_count);
        *unique_ptr_55a1::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_779f::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_55a1::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_55a1::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_55a1::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_55a1::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_67aa {
    pub unsafe fn __Cr___do_rehash_1_usize_1745_f0c68(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_2c4f = __bucket_list_deallocator_fb24::__Cr___alloc_09845(
            unique_ptr_d3c8::__Cr_get_deleter_19d6a(&raw mut (*this).__bucket_list_),
        );
        unique_ptr_d3c8::reset_e98b(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_30de::__Cr_allocate_allocator_2c4f_ref_usize_bf284(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_db03>()
            },
        );
        *__bucket_list_deallocator_fb24::__Cr_size_1ebe3(unique_ptr_d3c8::__Cr_get_deleter_19d6a(
            &raw mut (*this).__bucket_list_,
        )) = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_d3c8::__Cr_op_index_usize_const_1f656(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_db03>();
        }
        let mut pp = __hash_node_base_db03::__Cr___ptr_1abbf(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash =
            __Cr___constrain_hash_usize_usize_de357(__hash_node_base_db03::__Cr___hash_const_7116f(cp), __bucket_count);
        *unique_ptr_d3c8::__Cr_op_index_usize_const_1f656(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(
                __hash_node_base_db03::__Cr___hash_const_7116f(cp),
                __bucket_count,
            );
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_d3c8::__Cr_op_index_usize_const_1f656(&raw const (*this).__bucket_list_, chash))
                .is_null()
            {
                *unique_ptr_d3c8::__Cr_op_index_usize_const_1f656(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ =
                    (**unique_ptr_d3c8::__Cr_op_index_usize_const_1f656(&raw const (*this).__bucket_list_, chash))
                        .__next_;
                (**unique_ptr_d3c8::__Cr_op_index_usize_const_1f656(&raw const (*this).__bucket_list_, chash))
                    .__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_302c {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_4a62 =
            __bucket_list_deallocator_6448::__alloc(unique_ptr_6688::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_6688::reset_623e(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_8f1a::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_aa4e>()
            },
        );
        *__bucket_list_deallocator_6448::size(unique_ptr_6688::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_6688::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_aa4e>();
        }
        let mut pp = __hash_node_base_aa4e::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_aa4e::__hash(cp), __bucket_count);
        *unique_ptr_6688::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_aa4e::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_6688::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_6688::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_6688::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_6688::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_bf6b {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_38e0 =
            __bucket_list_deallocator_9938::__alloc(unique_ptr_0bc8::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_0bc8::reset_7c3d(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_0c2f::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_327d>()
            },
        );
        *__bucket_list_deallocator_9938::size(unique_ptr_0bc8::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_0bc8::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_327d>();
        }
        let mut pp = __hash_node_base_327d::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_327d::__hash(cp), __bucket_count);
        *unique_ptr_0bc8::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_327d::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_0bc8::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_0bc8::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_0bc8::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_0bc8::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_0933 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_7451 =
            __bucket_list_deallocator_65b0::__alloc(unique_ptr_8bbe::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_8bbe::reset_97b7(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_65e7::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_683f>()
            },
        );
        *__bucket_list_deallocator_65b0::size(unique_ptr_8bbe::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_8bbe::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_683f>();
        }
        let mut pp = __hash_node_base_683f::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_683f::__hash(cp), __bucket_count);
        *unique_ptr_8bbe::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_683f::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_8bbe::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_8bbe::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_8bbe::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_8bbe::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_1193 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_5986 =
            __bucket_list_deallocator_83c1::__alloc(unique_ptr_6871::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_6871::reset_9640(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_6f63::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_0b61>()
            },
        );
        *__bucket_list_deallocator_83c1::size(unique_ptr_6871::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_6871::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_0b61>();
        }
        let mut pp = __hash_node_base_0b61::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0b61::__hash(cp), __bucket_count);
        *unique_ptr_6871::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0b61::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_6871::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_6871::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_6871::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_6871::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_6f07 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_688b =
            __bucket_list_deallocator_f82e::__alloc(unique_ptr_b4c7::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_b4c7::reset_2866(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_3494::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_5a7b>()
            },
        );
        *__bucket_list_deallocator_f82e::size(unique_ptr_b4c7::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_b4c7::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_5a7b>();
        }
        let mut pp = __hash_node_base_5a7b::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_5a7b::__hash(cp), __bucket_count);
        *unique_ptr_b4c7::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_5a7b::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_b4c7::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_b4c7::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_b4c7::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_b4c7::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_d8ad {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_f918 =
            __bucket_list_deallocator_c306::__alloc(unique_ptr_43de::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_43de::reset_6ea9(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_a626::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_256c>()
            },
        );
        *__bucket_list_deallocator_c306::size(unique_ptr_43de::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_43de::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_256c>();
        }
        let mut pp = __hash_node_base_256c::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_256c::__hash(cp), __bucket_count);
        *unique_ptr_43de::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_256c::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_43de::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_43de::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_43de::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_43de::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_ac44 {
    pub unsafe fn find_string(this: *mut Self, __k: *const string) -> __hash_iterator_77ff {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_55a1::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_779f::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_779f::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_779f::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call(__hash_node_590e::__get_value(__hash_node_base_779f::__upcast(nd)), __k)
                    {
                        return __hash_iterator_77ff::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_67aa {
    pub unsafe fn find_string(this: *mut Self, __k: *const string) -> __hash_iterator_0c20 {
        let bc = Self::__Cr_bucket_count_const_04111(this);
        if bc != 0 && *Self::__Cr_size_4a366(this) != 0 {
            let hash: usize = (*Self::__Cr_hash_function_40d54(this)).__Cr_call_string_ref_const_d528e(__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_d3c8::__Cr_op_index_usize_const_1f656(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_db03::__Cr___hash_const_7116f(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(
                            __hash_node_base_db03::__Cr___hash_const_7116f(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base_db03::__Cr___hash_const_7116f(nd) == hash
                        && (*Self::__Cr_key_eq_53612(this))
                            .__Cr_call_pair_const_string_string_ref_string_ref_const_7bcbb(
                                __hash_node_459f::__Cr___get_value_d52a3(__hash_node_base_db03::__Cr___upcast_be2a5(
                                    nd,
                                )),
                                __k,
                            )
                    {
                        return __hash_iterator_0c20::__Cr_new___hash_node_base_db03_ptr_eb776(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_302c {
    pub unsafe fn find_string(this: *mut Self, __k: *const string) -> __hash_iterator_9f7a {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_6688::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_aa4e::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_aa4e::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_aa4e::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call(__hash_node_53bb::__get_value(__hash_node_base_aa4e::__upcast(nd)), __k)
                    {
                        return __hash_iterator_9f7a::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_bf6b {
    pub unsafe fn find_Global_Module(this: *mut Self, __k: *const Global_Module) -> __hash_iterator_d1f7 {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_0bc8::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_327d::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_327d::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_327d::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call(__hash_node_b4a9::__get_value(__hash_node_base_327d::__upcast(nd)), __k)
                    {
                        return __hash_iterator_d1f7::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_0933 {
    pub unsafe fn find_TaskRunner_ptr(this: *mut Self, __k: *const *mut TaskRunner) -> __hash_iterator_79e9 {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_8bbe::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_683f::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_683f::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_683f::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call(__hash_node_e68e::__get_value(__hash_node_base_683f::__upcast(nd)), *__k)
                    {
                        return __hash_iterator_79e9::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_1193 {
    pub unsafe fn find_void_ptr(this: *mut Self, __k: *const *mut rt::c_void) -> __hash_iterator_0baf {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_6871::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_0b61::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0b61::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_0b61::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call(*__hash_node_f514::__get_value(__hash_node_base_0b61::__upcast(nd)), *__k)
                    {
                        return __hash_iterator_0baf::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_6f07 {
    pub unsafe fn find_shared_ptr_Worker(this: *mut Self, __k: *const shared_ptr_Worker) -> __hash_iterator_69f7 {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_b4c7::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_5a7b::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_5a7b::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_5a7b::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            *__hash_node_shared_ptr_Worker_void_ptr::__get_value(__hash_node_base_5a7b::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator_69f7::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_d8ad {
    pub unsafe fn find_DynamicImportData_ptr(
        this: *mut Self,
        __k: *const *mut DynamicImportData,
    ) -> __hash_iterator_0107 {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_43de::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_256c::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_256c::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_256c::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            *__hash_node_DynamicImportData_ptr_void_ptr::__get_value(__hash_node_base_256c::__upcast(
                                nd,
                            )),
                            *__k,
                        )
                    {
                        return __hash_iterator_0107::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_ac44 {
    pub unsafe fn __construct_node_hash_be3e(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_string_ref_7c4f5,
        __args_4: *mut tuple,
    ) -> unique_ptr_2abc {
        let na: *mut allocator_dcd4 = Self::__node_alloc(this);
        let mut h = unique_ptr_2abc::new_5b71(
            allocator_traits_8b00::allocate(na, 1),
            __hash_node_destructor_cb20::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_008c(unique_ptr_2abc::op_deref_f4c9(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_2abc::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_67aa {
    pub unsafe fn __construct_node_hash_string_ref_string_ref(
        this: *mut Self,
        __hash: usize,
        __args: *const string,
        __args_3: *const string,
    ) -> unique_ptr_2c64 {
        let na: *mut allocator_0e5e = Self::__Cr___node_alloc_48fe7(this);
        let mut h = unique_ptr_2c64::new_e6eb(
            allocator_traits_b7ad::__Cr_allocate_allocator_0e5e_ref_usize_9a4c5(na, 1),
            __hash_node_destructor_a84b::__Cr_new_allocator_0e5e_ref_bool_1d73b(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_5aa3(unique_ptr_2c64::op_deref_4097(&raw const h), __hash, *na, __args, __args_3);
        (*unique_ptr_2c64::__Cr_get_deleter_21f25(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_302c {
    pub unsafe fn __construct_node_hash_bfff(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_string_ref_7c4f5,
        __args_4: *mut tuple,
    ) -> unique_ptr_b95d {
        let na: *mut allocator_8adb = Self::__node_alloc(this);
        let mut h = unique_ptr_b95d::new_1cc9(
            allocator_traits_d6c7::allocate(na, 1),
            __hash_node_destructor_37af::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_221d(unique_ptr_b95d::op_deref_1c0c(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_b95d::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_bf6b {
    pub unsafe fn __construct_node_hash_pair_Global_Module_string(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair_Global_Module_string,
    ) -> unique_ptr_9b41 {
        let na: *mut allocator_c5a5 = Self::__node_alloc(this);
        let mut h = unique_ptr_9b41::new_3243(
            allocator_traits_ed38::allocate(na, 1),
            __hash_node_destructor_ef75::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_25a9(unique_ptr_9b41::op_deref_1174(&raw const h), __hash, *na, __args);
        (*unique_ptr_9b41::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_0933 {
    pub unsafe fn __construct_node_hash_6ba2(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut tuple_TaskRunner_ptr_ref,
        __args_4: *mut tuple,
    ) -> unique_ptr_28c0 {
        let na: *mut allocator_dd20 = Self::__node_alloc(this);
        let mut h = unique_ptr_28c0::new_a261(
            allocator_traits_0eec::allocate(na, 1),
            __hash_node_destructor_83fd::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_21fa(unique_ptr_28c0::op_deref_11d5(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_28c0::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_1193 {
    pub unsafe fn __construct_node_hash_a647(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut tuple_void_ptr_ref,
        __args_4: *mut tuple,
    ) -> unique_ptr_e2e3 {
        let na: *mut allocator_1bf4 = Self::__node_alloc(this);
        let mut h = unique_ptr_e2e3::new_2db9(
            allocator_traits_66d2::allocate(na, 1),
            __hash_node_destructor_c2f3::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_4713(unique_ptr_e2e3::op_deref_47f7(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_e2e3::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_6f07 {
    pub unsafe fn __construct_node_hash_shared_ptr_Worker_ref(
        this: *mut Self,
        __hash: usize,
        __args: *const shared_ptr_Worker,
    ) -> unique_ptr_a01d {
        let na: *mut allocator_3020 = Self::__node_alloc(this);
        let mut h = unique_ptr_a01d::new_c8ce(
            allocator_traits_2b32::allocate(na, 1),
            __hash_node_destructor_c543::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_4a07(unique_ptr_a01d::op_deref_c8ba(&raw const h), __hash, *na, *__args);
        (*unique_ptr_a01d::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_d8ad {
    pub unsafe fn __construct_node_hash_DynamicImportData_ptr_ref(
        this: *mut Self,
        __hash: usize,
        __args: *const *mut DynamicImportData,
    ) -> unique_ptr_4ffa {
        let na: *mut allocator_3778 = Self::__node_alloc(this);
        let mut h = unique_ptr_4ffa::new_2f9e(
            allocator_traits_4199::allocate(na, 1),
            __hash_node_destructor_38be::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_26a7(unique_ptr_4ffa::op_deref_2bdc(&raw const h), __hash, *na, *__args);
        (*unique_ptr_4ffa::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_bf6b {
    pub unsafe fn erase(this: *mut Self, __p: __hash_const_iterator_e152) -> __hash_iterator_d1f7 {
        let np = __p.__node_;
        rt::check!(op_ne___hash_const_iterator_e152_ref(__p, __hash_const_iterator_e152::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let mut r = __hash_iterator_d1f7::new(np);
        __hash_iterator_d1f7::op_inc(&raw mut r);
        &mut rt::scoped(Self::remove(this, __p)).0 as *mut unique_ptr_9b41;
        r
    }
}

impl __hash_table_0933 {
    pub unsafe fn erase(this: *mut Self, __p: __hash_const_iterator_64ff) -> __hash_iterator_79e9 {
        let np = __p.__node_;
        rt::check!(op_ne___hash_const_iterator_64ff_ref(__p, __hash_const_iterator_64ff::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let mut r = __hash_iterator_79e9::new(np);
        __hash_iterator_79e9::op_inc(&raw mut r);
        &mut rt::scoped(Self::remove(this, __p)).0 as *mut unique_ptr_28c0;
        r
    }
}

impl __hash_table_1193 {
    pub unsafe fn erase(this: *mut Self, __p: __hash_const_iterator_e44e) -> __hash_iterator_0baf {
        let np = __p.__node_;
        rt::check!(op_ne___hash_const_iterator_e44e_ref(__p, __hash_const_iterator_e44e::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let mut r = __hash_iterator_0baf::new(np);
        __hash_iterator_0baf::op_inc(&raw mut r);
        &mut rt::scoped(Self::remove(this, __p)).0 as *mut unique_ptr_e2e3;
        r
    }
}

impl __hash_table_6f07 {
    pub unsafe fn erase(this: *mut Self, __p: __hash_const_iterator_9eb6) -> __hash_iterator_69f7 {
        let np = __p.__node_;
        rt::check!(op_ne___hash_const_iterator_9eb6_ref(__p, __hash_const_iterator_9eb6::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let mut r = __hash_iterator_69f7::new(np);
        __hash_iterator_69f7::op_inc(&raw mut r);
        &mut rt::scoped(Self::remove(this, __p)).0 as *mut unique_ptr_a01d;
        r
    }
}

impl __hash_table_d8ad {
    pub unsafe fn erase(this: *mut Self, __p: __hash_const_iterator_07e7) -> __hash_iterator_0107 {
        let np = __p.__node_;
        rt::check!(op_ne(__p, __hash_const_iterator_07e7::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let mut r = __hash_iterator_0107::new(np);
        __hash_iterator_0107::op_inc(&raw mut r);
        &mut rt::scoped(Self::remove(this, __p)).0 as *mut unique_ptr_4ffa;
        r
    }
}

impl __hash_table_bf6b {
    pub unsafe fn __erase_unique_Global_Module(this: *mut Self, __k: *const Global_Module) -> usize {
        let i = Self::find_Global_Module(this, __k);
        if op_eq___hash_iterator_d1f7_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __hash_const_iterator_e152::new(i));
        1
    }
}

impl __hash_table_1193 {
    pub unsafe fn __erase_unique_void_ptr(this: *mut Self, __k: *const *mut rt::c_void) -> usize {
        let i = Self::find_void_ptr(this, __k);
        if op_eq___hash_iterator_0baf_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __hash_const_iterator_e44e::new(i));
        1
    }
}

impl __hash_table_6f07 {
    pub unsafe fn __erase_unique_shared_ptr_Worker(this: *mut Self, __k: *const shared_ptr_Worker) -> usize {
        let i = Self::find_shared_ptr_Worker(this, __k);
        if op_eq___hash_iterator_69f7_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __hash_const_iterator_9eb6::new(i));
        1
    }
}

impl __hash_table_d8ad {
    pub unsafe fn __erase_unique_DynamicImportData_ptr(this: *mut Self, __k: *const *mut DynamicImportData) -> usize {
        let i = Self::find_DynamicImportData_ptr(this, __k);
        if op_eq(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __hash_const_iterator_07e7::new(i));
        1
    }
}

impl __hash_table_bf6b {
    pub unsafe fn remove(this: *mut Self, __p: __hash_const_iterator_e152) -> unique_ptr_9b41 {
        // current node
        let cn = __p.__node_;
        let bc = Self::bucket_count(this);
        let chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_327d::__hash(cn), bc);
        // find previous node
        let mut pn = *unique_ptr_0bc8::op_index(&raw const (*this).__bucket_list_, chash);
        while (*pn).__next_ != cn {
            pn = (*pn).__next_;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == __hash_node_base_327d::__ptr(&raw mut (*this).__first_node_)
            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_327d::__hash(pn), bc) != chash
        {
            if (*cn).__next_.is_null()
                || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_327d::__hash((*cn).__next_), bc) != chash
            {
                *unique_ptr_0bc8::op_index(&raw const (*this).__bucket_list_, chash) =
                    std::ptr::null_mut::<__hash_node_base_327d>();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !(*cn).__next_.is_null() {
            let nhash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_327d::__hash((*cn).__next_), bc);
            if nhash != chash {
                *unique_ptr_0bc8::op_index(&raw const (*this).__bucket_list_, nhash) = pn;
            }
        }
        // remove __cn
        (*pn).__next_ = (*cn).__next_;
        (*cn).__next_ = std::ptr::null_mut::<__hash_node_base_327d>();
        let p_1 = Self::size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        unique_ptr_9b41::new_3243(
            __hash_node_base_327d::__upcast(cn),
            __hash_node_destructor_ef75::new(Self::__node_alloc(this), true),
        )
    }
}

impl __hash_table_0933 {
    pub unsafe fn remove(this: *mut Self, __p: __hash_const_iterator_64ff) -> unique_ptr_28c0 {
        // current node
        let cn = __p.__node_;
        let bc = Self::bucket_count(this);
        let chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_683f::__hash(cn), bc);
        // find previous node
        let mut pn = *unique_ptr_8bbe::op_index(&raw const (*this).__bucket_list_, chash);
        while (*pn).__next_ != cn {
            pn = (*pn).__next_;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == __hash_node_base_683f::__ptr(&raw mut (*this).__first_node_)
            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_683f::__hash(pn), bc) != chash
        {
            if (*cn).__next_.is_null()
                || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_683f::__hash((*cn).__next_), bc) != chash
            {
                *unique_ptr_8bbe::op_index(&raw const (*this).__bucket_list_, chash) =
                    std::ptr::null_mut::<__hash_node_base_683f>();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !(*cn).__next_.is_null() {
            let nhash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_683f::__hash((*cn).__next_), bc);
            if nhash != chash {
                *unique_ptr_8bbe::op_index(&raw const (*this).__bucket_list_, nhash) = pn;
            }
        }
        // remove __cn
        (*pn).__next_ = (*cn).__next_;
        (*cn).__next_ = std::ptr::null_mut::<__hash_node_base_683f>();
        let p_1 = Self::size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        unique_ptr_28c0::new_a261(
            __hash_node_base_683f::__upcast(cn),
            __hash_node_destructor_83fd::new(Self::__node_alloc(this), true),
        )
    }
}

impl __hash_table_1193 {
    pub unsafe fn remove(this: *mut Self, __p: __hash_const_iterator_e44e) -> unique_ptr_e2e3 {
        // current node
        let cn = __p.__node_;
        let bc = Self::bucket_count(this);
        let chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0b61::__hash(cn), bc);
        // find previous node
        let mut pn = *unique_ptr_6871::op_index(&raw const (*this).__bucket_list_, chash);
        while (*pn).__next_ != cn {
            pn = (*pn).__next_;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == __hash_node_base_0b61::__ptr(&raw mut (*this).__first_node_)
            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0b61::__hash(pn), bc) != chash
        {
            if (*cn).__next_.is_null()
                || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0b61::__hash((*cn).__next_), bc) != chash
            {
                *unique_ptr_6871::op_index(&raw const (*this).__bucket_list_, chash) =
                    std::ptr::null_mut::<__hash_node_base_0b61>();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !(*cn).__next_.is_null() {
            let nhash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0b61::__hash((*cn).__next_), bc);
            if nhash != chash {
                *unique_ptr_6871::op_index(&raw const (*this).__bucket_list_, nhash) = pn;
            }
        }
        // remove __cn
        (*pn).__next_ = (*cn).__next_;
        (*cn).__next_ = std::ptr::null_mut::<__hash_node_base_0b61>();
        let p_1 = Self::size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        unique_ptr_e2e3::new_2db9(
            __hash_node_base_0b61::__upcast(cn),
            __hash_node_destructor_c2f3::new(Self::__node_alloc(this), true),
        )
    }
}

impl __hash_table_6f07 {
    pub unsafe fn remove(this: *mut Self, __p: __hash_const_iterator_9eb6) -> unique_ptr_a01d {
        // current node
        let cn = __p.__node_;
        let bc = Self::bucket_count(this);
        let chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_5a7b::__hash(cn), bc);
        // find previous node
        let mut pn = *unique_ptr_b4c7::op_index(&raw const (*this).__bucket_list_, chash);
        while (*pn).__next_ != cn {
            pn = (*pn).__next_;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == __hash_node_base_5a7b::__ptr(&raw mut (*this).__first_node_)
            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_5a7b::__hash(pn), bc) != chash
        {
            if (*cn).__next_.is_null()
                || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_5a7b::__hash((*cn).__next_), bc) != chash
            {
                *unique_ptr_b4c7::op_index(&raw const (*this).__bucket_list_, chash) =
                    std::ptr::null_mut::<__hash_node_base_5a7b>();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !(*cn).__next_.is_null() {
            let nhash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_5a7b::__hash((*cn).__next_), bc);
            if nhash != chash {
                *unique_ptr_b4c7::op_index(&raw const (*this).__bucket_list_, nhash) = pn;
            }
        }
        // remove __cn
        (*pn).__next_ = (*cn).__next_;
        (*cn).__next_ = std::ptr::null_mut::<__hash_node_base_5a7b>();
        let p_1 = Self::size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        unique_ptr_a01d::new_c8ce(
            __hash_node_base_5a7b::__upcast(cn),
            __hash_node_destructor_c543::new(Self::__node_alloc(this), true),
        )
    }
}

impl __hash_table_d8ad {
    pub unsafe fn remove(this: *mut Self, __p: __hash_const_iterator_07e7) -> unique_ptr_4ffa {
        // current node
        let cn = __p.__node_;
        let bc = Self::bucket_count(this);
        let chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_256c::__hash(cn), bc);
        // find previous node
        let mut pn = *unique_ptr_43de::op_index(&raw const (*this).__bucket_list_, chash);
        while (*pn).__next_ != cn {
            pn = (*pn).__next_;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == __hash_node_base_256c::__ptr(&raw mut (*this).__first_node_)
            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_256c::__hash(pn), bc) != chash
        {
            if (*cn).__next_.is_null()
                || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_256c::__hash((*cn).__next_), bc) != chash
            {
                *unique_ptr_43de::op_index(&raw const (*this).__bucket_list_, chash) =
                    std::ptr::null_mut::<__hash_node_base_256c>();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !(*cn).__next_.is_null() {
            let nhash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_256c::__hash((*cn).__next_), bc);
            if nhash != chash {
                *unique_ptr_43de::op_index(&raw const (*this).__bucket_list_, nhash) = pn;
            }
        }
        // remove __cn
        (*pn).__next_ = (*cn).__next_;
        (*cn).__next_ = std::ptr::null_mut::<__hash_node_base_256c>();
        let p_1 = Self::size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        unique_ptr_4ffa::new_2f9e(
            __hash_node_base_256c::__upcast(cn),
            __hash_node_destructor_38be::new(Self::__node_alloc(this), true),
        )
    }
}

impl __hash_table_6f07 {
    pub unsafe fn swap(this: *mut Self, __u: *mut Self) {
        rt::check!(op_eq_b63e(*Self::__node_alloc(this), *Self::__node_alloc(__u)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:2089: libc++ Hardening assertion __node_traits::propagate_on_container_swap::value || this->__node_alloc() == __u.__node_alloc() failed: unordered container::swap: Either propagate_on_container_swap must be true or the allocators must compare equal\n".as_ptr()));
        let npp = unique_ptr_b4c7::release(&raw mut (*this).__bucket_list_);
        unique_ptr_b4c7::reset_2866(
            &raw mut (*this).__bucket_list_,
            unique_ptr_b4c7::release(&raw mut (*__u).__bucket_list_),
        );
        unique_ptr_b4c7::reset_2866(&raw mut (*__u).__bucket_list_, npp);
        swap_usize(
            __bucket_list_deallocator_f82e::size(unique_ptr_b4c7::get_deleter(&raw mut (*this).__bucket_list_)),
            __bucket_list_deallocator_f82e::size(unique_ptr_b4c7::get_deleter(&raw mut (*__u).__bucket_list_)),
        );
        swap_6c89(&raw mut (*this).__first_node_.__next_, &raw mut (*__u).__first_node_.__next_);
        swap_usize(&raw mut (*this).__size_, &raw mut (*__u).__size_);
        swap_hash_shared_ptr_Worker(this as *mut hash_shared_ptr_Worker, __u as *mut hash_shared_ptr_Worker);
        swap_f32(&raw mut (*this).__max_load_factor_, &raw mut (*__u).__max_load_factor_);
        swap_equal_to_shared_ptr_Worker(
            this as *mut equal_to_shared_ptr_Worker,
            __u as *mut equal_to_shared_ptr_Worker,
        );
        if *Self::size(this) > 0 {
            *unique_ptr_b4c7::op_index(
                &raw const (*this).__bucket_list_,
                __Cr___constrain_hash_usize_usize_de357(
                    __hash_node_base_5a7b::__hash((*this).__first_node_.__next_),
                    Self::bucket_count(this),
                ),
            ) = __hash_node_base_5a7b::__ptr(&raw mut (*this).__first_node_);
        }
        if *Self::size(__u) > 0 {
            *unique_ptr_b4c7::op_index(
                &raw const (*__u).__bucket_list_,
                __Cr___constrain_hash_usize_usize_de357(
                    __hash_node_base_5a7b::__hash((*__u).__first_node_.__next_),
                    Self::bucket_count(__u),
                ),
            ) = __hash_node_base_5a7b::__ptr(&raw mut (*__u).__first_node_);
        }
    }
}
