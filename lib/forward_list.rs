// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/forward_list

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::codegen::assembler::HeapNumberRequest;
use crate::src::copies::lib::__memory::allocation_guard::{
    __allocation_guard_58d9, __allocation_guard_5c76, __allocation_guard_8ee9, __allocation_guard_a94e,
    __allocation_guard_b837,
};
use crate::src::copies::lib::__memory::allocator::{allocator_4940, allocator_72a5, allocator_ec19};
use crate::src::copies::lib::__memory::allocator_traits::{
    allocator_traits_39ec, allocator_traits_8b37, allocator_traits_b277, allocator_traits_cb1f, allocator_traits_fe1d,
};
use crate::src::copies::lib::__memory::construct_at::{
    __construct_at_21b9, __construct_at_32f9, __construct_at_62f8, __construct_at_761d, __construct_at_cebf,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_4164, __static_fancy_pointer_cast_6beb, __static_fancy_pointer_cast_6de2,
    __static_fancy_pointer_cast_6ec7, __static_fancy_pointer_cast_9d6d, __static_fancy_pointer_cast_a9d2,
    __static_fancy_pointer_cast_b602, __static_fancy_pointer_cast_d957, __static_fancy_pointer_cast_e3f8,
    __static_fancy_pointer_cast_f788, pointer_traits_3c31, pointer_traits_406f, pointer_traits_8956,
    pointer_traits_b7b7, pointer_traits_c478,
};
use crate::src::handles::handles::{Handle_InState_SourceTextModule_2, Handle_InState_SourceTextModule_4};
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler_MessageDetails;
use crate::src::zone::zone_allocator::{ZoneAllocator_bcd9, ZoneAllocator_cb63, ZoneAllocator_edff, ZoneAllocator_fa7f};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_begin_node_2fe8 {
    pub __next_: *mut __forward_list_node_const_AstRawString_ptr_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_begin_node_9703 {
    pub __next_: *mut __forward_list_node_399f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_begin_node_a489 {
    pub __next_: *mut __forward_list_node_564b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_begin_node_d2f0 {
    pub __next_: *mut __forward_list_node_HeapNumberRequest_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_begin_node_ffaf {
    pub __next_: *mut __forward_list_node_MessageDetails_void_ptr,
}

impl __forward_begin_node_2fe8 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __next_: std::ptr::null_mut::<__forward_list_node_const_AstRawString_ptr_void_ptr>() }
    }
}

impl __forward_begin_node_9703 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<__forward_list_node_399f>() } }
}

impl __forward_begin_node_a489 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<__forward_list_node_564b>() } }
}

impl __forward_begin_node_d2f0 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __next_: std::ptr::null_mut::<__forward_list_node_HeapNumberRequest_void_ptr>() }
    }
}

impl __forward_begin_node_ffaf {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __next_: std::ptr::null_mut::<__forward_list_node_MessageDetails_void_ptr>() }
    }
}

impl __forward_begin_node_2fe8 {
    #[inline]
    pub unsafe fn new___forward_list_node_const_AstRawString_ptr_void_ptr_ptr(
        __n: *mut __forward_list_node_const_AstRawString_ptr_void_ptr,
    ) -> Self {
        Self { __next_: __n }
    }
}

impl __forward_begin_node_9703 {
    #[inline]
    pub unsafe fn new___forward_list_node_399f_ptr(__n: *mut __forward_list_node_399f) -> Self { Self { __next_: __n } }
}

impl __forward_begin_node_a489 {
    #[inline]
    pub unsafe fn new___forward_list_node_564b_ptr(__n: *mut __forward_list_node_564b) -> Self { Self { __next_: __n } }
}

impl __forward_begin_node_d2f0 {
    #[inline]
    pub unsafe fn new___forward_list_node_HeapNumberRequest_void_ptr_ptr(
        __n: *mut __forward_list_node_HeapNumberRequest_void_ptr,
    ) -> Self {
        Self { __next_: __n }
    }
}

impl __forward_begin_node_ffaf {
    #[inline]
    pub unsafe fn new___forward_list_node_MessageDetails_void_ptr_ptr(
        __n: *mut __forward_list_node_MessageDetails_void_ptr,
    ) -> Self {
        Self { __next_: __n }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_node_const_AstRawString_ptr_void_ptr {
    pub base: __forward_begin_node_2fe8,
    pub __value_: *const AstRawString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_node_399f {
    pub base: __forward_begin_node_9703,
    pub __value_: Handle_InState_SourceTextModule_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_node_564b {
    pub base: __forward_begin_node_a489,
    pub __value_: Handle_InState_SourceTextModule_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_node_HeapNumberRequest_void_ptr {
    pub base: __forward_begin_node_d2f0,
    pub __value_: HeapNumberRequest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_node_MessageDetails_void_ptr {
    pub base: __forward_begin_node_ffaf,
    pub __value_: PendingCompilationErrorHandler_MessageDetails,
}

impl __forward_list_node_const_AstRawString_ptr_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *const AstRawString { &raw mut (*this).__value_ }
}

impl __forward_list_node_399f {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut Handle_InState_SourceTextModule_4 { &raw mut (*this).__value_ }
}

impl __forward_list_node_564b {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut Handle_InState_SourceTextModule_2 { &raw mut (*this).__value_ }
}

impl __forward_list_node_HeapNumberRequest_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut HeapNumberRequest { &raw mut (*this).__value_ }
}

impl __forward_list_node_MessageDetails_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut PendingCompilationErrorHandler_MessageDetails {
        &raw mut (*this).__value_
    }
}

impl __forward_list_node_const_AstRawString_ptr_void_ptr {
    #[inline]
    pub unsafe fn new(__next: *mut Self) -> Self {
        Self {
            base: __forward_begin_node_2fe8::new___forward_list_node_const_AstRawString_ptr_void_ptr_ptr(__next),
            __value_: std::ptr::null::<AstRawString>(),
        }
    }
}

impl __forward_list_node_399f {
    #[inline]
    pub unsafe fn new(__next: *mut Self) -> Self {
        Self {
            base: __forward_begin_node_9703::new___forward_list_node_399f_ptr(__next),
            __value_: rt::room!(Handle_InState_SourceTextModule_4),
        }
    }
}

impl __forward_list_node_564b {
    #[inline]
    pub unsafe fn new(__next: *mut Self) -> Self {
        Self {
            base: __forward_begin_node_a489::new___forward_list_node_564b_ptr(__next),
            __value_: rt::room!(Handle_InState_SourceTextModule_2),
        }
    }
}

impl __forward_list_node_HeapNumberRequest_void_ptr {
    #[inline]
    pub unsafe fn new(__next: *mut Self) -> Self {
        Self {
            base: __forward_begin_node_d2f0::new___forward_list_node_HeapNumberRequest_void_ptr_ptr(__next),
            __value_: rt::room!(HeapNumberRequest),
        }
    }
}

impl __forward_list_node_MessageDetails_void_ptr {
    #[inline]
    pub unsafe fn new(__next: *mut Self) -> Self {
        Self {
            base: __forward_begin_node_ffaf::new___forward_list_node_MessageDetails_void_ptr_ptr(__next),
            __value_: rt::room!(PendingCompilationErrorHandler_MessageDetails),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_iterator_c8a0 {
    pub __ptr_: *mut __forward_begin_node_2fe8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_iterator_0bb5 {
    pub __ptr_: *mut __forward_begin_node_9703,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_iterator_c1cd {
    pub __ptr_: *mut __forward_begin_node_a489,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_iterator_3bae {
    pub __ptr_: *mut __forward_begin_node_d2f0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_iterator_e118 {
    pub __ptr_: *mut __forward_begin_node_ffaf,
}

impl __forward_list_iterator_c8a0 {
    #[inline]
    pub unsafe fn new(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<__forward_begin_node_2fe8>() }
    }
}

impl __forward_list_iterator_0bb5 {
    #[inline]
    pub unsafe fn new(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<__forward_begin_node_9703>() }
    }
}

impl __forward_list_iterator_c1cd {
    #[inline]
    pub unsafe fn new(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<__forward_begin_node_a489>() }
    }
}

impl __forward_list_iterator_3bae {
    #[inline]
    pub unsafe fn new(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<__forward_begin_node_d2f0>() }
    }
}

impl __forward_list_iterator_e118 {
    #[inline]
    pub unsafe fn new(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<__forward_begin_node_ffaf>() }
    }
}

impl __forward_list_iterator_c8a0 {
    #[inline]
    pub unsafe fn new___forward_list_node_const_AstRawString_ptr_void_ptr_ptr(
        __p: *mut __forward_list_node_const_AstRawString_ptr_void_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_e3f8(__p) }
    }
}

impl __forward_list_iterator_0bb5 {
    #[inline]
    pub unsafe fn new___forward_list_node_399f_ptr(__p: *mut __forward_list_node_399f) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_6de2(__p) }
    }
}

impl __forward_list_iterator_c1cd {
    #[inline]
    pub unsafe fn new___forward_list_node_564b_ptr(__p: *mut __forward_list_node_564b) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_d957(__p) }
    }
}

impl __forward_list_iterator_3bae {
    #[inline]
    pub unsafe fn new___forward_list_node_HeapNumberRequest_void_ptr_ptr(
        __p: *mut __forward_list_node_HeapNumberRequest_void_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_6beb(__p) }
    }
}

impl __forward_list_iterator_e118 {
    #[inline]
    pub unsafe fn new___forward_list_node_MessageDetails_void_ptr_ptr(
        __p: *mut __forward_list_node_MessageDetails_void_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_b602(__p) }
    }
}

impl __forward_list_iterator_c8a0 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *const AstRawString {
        __forward_list_node_const_AstRawString_ptr_void_ptr::__get_value(__static_fancy_pointer_cast_f788(
            (*this).__ptr_,
        ))
    }
}

impl __forward_list_iterator_0bb5 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut Handle_InState_SourceTextModule_4 {
        __forward_list_node_399f::__get_value(__static_fancy_pointer_cast_4164((*this).__ptr_))
    }
}

impl __forward_list_iterator_c1cd {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut Handle_InState_SourceTextModule_2 {
        __forward_list_node_564b::__get_value(__static_fancy_pointer_cast_6ec7((*this).__ptr_))
    }
}

impl __forward_list_iterator_3bae {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut HeapNumberRequest {
        __forward_list_node_HeapNumberRequest_void_ptr::__get_value(__static_fancy_pointer_cast_a9d2((*this).__ptr_))
    }
}

impl __forward_list_iterator_e118 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut PendingCompilationErrorHandler_MessageDetails {
        __forward_list_node_MessageDetails_void_ptr::__get_value(__static_fancy_pointer_cast_9d6d((*this).__ptr_))
    }
}

impl __forward_list_iterator_c8a0 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __static_fancy_pointer_cast_e3f8((*(*this).__ptr_).__next_);
        this
    }
}

impl __forward_list_iterator_0bb5 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __static_fancy_pointer_cast_6de2((*(*this).__ptr_).__next_);
        this
    }
}

impl __forward_list_iterator_c1cd {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __static_fancy_pointer_cast_d957((*(*this).__ptr_).__next_);
        this
    }
}

impl __forward_list_iterator_3bae {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __static_fancy_pointer_cast_6beb((*(*this).__ptr_).__next_);
        this
    }
}

impl __forward_list_iterator_e118 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __static_fancy_pointer_cast_b602((*(*this).__ptr_).__next_);
        this
    }
}

#[inline]
pub unsafe fn op_eq___forward_list_iterator_e118_ref(
    __x: __forward_list_iterator_e118,
    __y: __forward_list_iterator_e118,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq(__x: __forward_list_iterator_0bb5, __y: __forward_list_iterator_0bb5) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___forward_list_iterator_c1cd_ref(
    __x: __forward_list_iterator_c1cd,
    __y: __forward_list_iterator_c1cd,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___forward_list_iterator_3bae_ref(
    __x: __forward_list_iterator_3bae,
    __y: __forward_list_iterator_3bae,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___forward_list_iterator_c8a0_ref(
    __x: __forward_list_iterator_c8a0,
    __y: __forward_list_iterator_c8a0,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne___forward_list_iterator_e118_ref(
    __x: __forward_list_iterator_e118,
    __y: __forward_list_iterator_e118,
) -> bool {
    !op_eq___forward_list_iterator_e118_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne(__x: __forward_list_iterator_0bb5, __y: __forward_list_iterator_0bb5) -> bool { !op_eq(__x, __y) }

#[inline]
pub unsafe fn op_ne___forward_list_iterator_c1cd_ref(
    __x: __forward_list_iterator_c1cd,
    __y: __forward_list_iterator_c1cd,
) -> bool {
    !op_eq___forward_list_iterator_c1cd_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___forward_list_iterator_3bae_ref(
    __x: __forward_list_iterator_3bae,
    __y: __forward_list_iterator_3bae,
) -> bool {
    !op_eq___forward_list_iterator_3bae_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___forward_list_iterator_c8a0_ref(
    __x: __forward_list_iterator_c8a0,
    __y: __forward_list_iterator_c8a0,
) -> bool {
    !op_eq___forward_list_iterator_c8a0_ref(__x, __y)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_const_iterator_be2f {
    pub __ptr_: *mut __forward_begin_node_ffaf,
}

impl __forward_list_const_iterator_be2f {
    #[inline]
    pub unsafe fn new(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<__forward_begin_node_ffaf>() }
    }

    #[inline]
    pub unsafe fn new___forward_list_node_MessageDetails_void_ptr_ptr(
        __p: *mut __forward_list_node_MessageDetails_void_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_b602(__p) }
    }

    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const PendingCompilationErrorHandler_MessageDetails {
        __forward_list_node_MessageDetails_void_ptr::__get_value(__static_fancy_pointer_cast_9d6d((*this).__ptr_))
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __static_fancy_pointer_cast_b602((*(*this).__ptr_).__next_);
        this
    }
}

#[inline]
pub unsafe fn op_eq___forward_list_const_iterator_be2f_ref(
    __x: __forward_list_const_iterator_be2f,
    __y: __forward_list_const_iterator_be2f,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne___forward_list_const_iterator_be2f_ref(
    __x: __forward_list_const_iterator_be2f,
    __y: __forward_list_const_iterator_be2f,
) -> bool {
    !op_eq___forward_list_const_iterator_be2f_ref(__x, __y)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_base_ba0e {
    pub __before_begin_: __forward_begin_node_2fe8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_base_504c {
    pub __before_begin_: __forward_begin_node_9703,
    pub __alloc_: ZoneAllocator_fa7f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_base_757a {
    pub __before_begin_: __forward_begin_node_a489,
    pub __alloc_: ZoneAllocator_bcd9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_base_4dd1 {
    pub __before_begin_: __forward_begin_node_d2f0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_list_base_MessageDetails_bbab {
    pub __before_begin_: __forward_begin_node_ffaf,
}

impl __forward_list_base_ba0e {
    #[inline]
    pub unsafe fn __before_begin(this: *mut Self) -> *mut __forward_begin_node_2fe8 {
        pointer_traits_b7b7::pointer_to(&raw mut (*this).__before_begin_)
    }
}

impl __forward_list_base_504c {
    #[inline]
    pub unsafe fn __before_begin(this: *mut Self) -> *mut __forward_begin_node_9703 {
        pointer_traits_c478::pointer_to(&raw mut (*this).__before_begin_)
    }
}

impl __forward_list_base_757a {
    #[inline]
    pub unsafe fn __before_begin(this: *mut Self) -> *mut __forward_begin_node_a489 {
        pointer_traits_8956::pointer_to(&raw mut (*this).__before_begin_)
    }
}

impl __forward_list_base_4dd1 {
    #[inline]
    pub unsafe fn __before_begin(this: *mut Self) -> *mut __forward_begin_node_d2f0 {
        pointer_traits_406f::pointer_to(&raw mut (*this).__before_begin_)
    }
}

impl __forward_list_base_MessageDetails_bbab {
    #[inline]
    pub unsafe fn __before_begin(this: *mut Self) -> *mut __forward_begin_node_ffaf {
        pointer_traits_3c31::pointer_to(&raw mut (*this).__before_begin_)
    }
}

impl __forward_list_base_504c {
    #[inline]
    pub unsafe fn __before_begin_const(this: *const Self) -> *mut __forward_begin_node_9703 {
        pointer_traits_c478::pointer_to(&raw const (*this).__before_begin_ as *mut __forward_begin_node_9703)
    }
}

impl __forward_list_base_757a {
    #[inline]
    pub unsafe fn __before_begin_const(this: *const Self) -> *mut __forward_begin_node_a489 {
        pointer_traits_8956::pointer_to(&raw const (*this).__before_begin_ as *mut __forward_begin_node_a489)
    }
}

impl __forward_list_base_MessageDetails_bbab {
    #[inline]
    pub unsafe fn __before_begin_const(this: *const Self) -> *mut __forward_begin_node_ffaf {
        pointer_traits_3c31::pointer_to(&raw const (*this).__before_begin_ as *mut __forward_begin_node_ffaf)
    }
}

impl __forward_list_base_ba0e {
    #[inline]
    pub unsafe fn new() -> Self { Self { __before_begin_: __forward_begin_node_2fe8::new() } }
}

impl __forward_list_base_4dd1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __before_begin_: __forward_begin_node_d2f0::new() } }
}

impl __forward_list_base_MessageDetails_bbab {
    #[inline]
    pub unsafe fn new() -> Self { Self { __before_begin_: __forward_begin_node_ffaf::new() } }
}

impl __forward_list_base_504c {
    #[inline]
    pub unsafe fn new(__a: ZoneAllocator_edff) -> Self {
        Self { __before_begin_: __forward_begin_node_9703::new(), __alloc_: ZoneAllocator_fa7f::new_f71a(__a) }
    }
}

impl __forward_list_base_757a {
    #[inline]
    pub unsafe fn new(__a: ZoneAllocator_cb63) -> Self {
        Self { __before_begin_: __forward_begin_node_a489::new(), __alloc_: ZoneAllocator_bcd9::new_cd0f(__a) }
    }
}

impl __forward_list_base_ba0e {
    #[inline]
    pub unsafe fn __Cr___create_node_AstRawString_ptr_ref___forward_list_node_const_AstRawString_ptr_void_a2ac0(
        this: *mut Self,
        __next: *mut __forward_list_node_const_AstRawString_ptr_void_ptr,
        __args: *mut *const AstRawString,
    ) -> *mut __forward_list_node_const_AstRawString_ptr_void_ptr {
        let mut guard = rt::room!(__allocation_guard_5c76);
        __allocation_guard_5c76::ctor_f89f(&raw mut guard, *(this as *mut allocator_4940), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_21b9(__allocation_guard_5c76::__get(&raw const guard), __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_cb1f::construct_1ab2(
            *(this as *mut allocator_4940),
            __forward_list_node_const_AstRawString_ptr_void_ptr::__get_value(__allocation_guard_5c76::__get(
                &raw const guard,
            )),
            *__args,
        );
        __allocation_guard_5c76::__release_ptr(&raw mut guard)
    }

    #[inline]
    pub unsafe fn __Cr___create_node_AstRawString_ptr_ref___forward_list_node_const_AstRawString_ptr_void_3f82f(
        this: *mut Self,
        __next: *mut __forward_list_node_const_AstRawString_ptr_void_ptr,
        __args: *const *const AstRawString,
    ) -> *mut __forward_list_node_const_AstRawString_ptr_void_ptr {
        let mut guard = rt::room!(__allocation_guard_5c76);
        __allocation_guard_5c76::ctor_f89f(&raw mut guard, *(this as *mut allocator_4940), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_21b9(__allocation_guard_5c76::__get(&raw const guard), __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_cb1f::construct_3d2f(
            *(this as *mut allocator_4940),
            __forward_list_node_const_AstRawString_ptr_void_ptr::__get_value(__allocation_guard_5c76::__get(
                &raw const guard,
            )),
            *__args,
        );
        __allocation_guard_5c76::__release_ptr(&raw mut guard)
    }
}

impl __forward_list_base_504c {
    #[inline]
    pub unsafe fn __create_node_fe4e(
        this: *mut Self,
        __next: *mut __forward_list_node_399f,
        __args: *const Handle_InState_SourceTextModule_4,
    ) -> *mut __forward_list_node_399f {
        let mut guard = rt::room!(__allocation_guard_a94e);
        __allocation_guard_a94e::ctor_d7c1(&raw mut guard, (*this).__alloc_, 1);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_761d(__allocation_guard_a94e::__get(&raw const guard), __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_39ec::construct_0bd8(
            &raw mut (*this).__alloc_,
            __forward_list_node_399f::__get_value(__allocation_guard_a94e::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_a94e::__release_ptr(&raw mut guard)
    }
}

impl __forward_list_base_757a {
    #[inline]
    pub unsafe fn __create_node_d407(
        this: *mut Self,
        __next: *mut __forward_list_node_564b,
        __args: *const Handle_InState_SourceTextModule_2,
    ) -> *mut __forward_list_node_564b {
        let mut guard = rt::room!(__allocation_guard_58d9);
        __allocation_guard_58d9::ctor_af52(&raw mut guard, (*this).__alloc_, 1);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_62f8(__allocation_guard_58d9::__get(&raw const guard), __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_b277::construct_f78e(
            &raw mut (*this).__alloc_,
            __forward_list_node_564b::__get_value(__allocation_guard_58d9::__get(&raw const guard)),
            *__args,
        );
        __allocation_guard_58d9::__release_ptr(&raw mut guard)
    }
}

impl __forward_list_base_4dd1 {
    #[inline]
    pub unsafe fn __create_node_HeapNumberRequest_ref(
        this: *mut Self,
        __next: *mut __forward_list_node_HeapNumberRequest_void_ptr,
        __args: *const HeapNumberRequest,
    ) -> *mut __forward_list_node_HeapNumberRequest_void_ptr {
        let mut guard = rt::room!(__allocation_guard_8ee9);
        __allocation_guard_8ee9::ctor_0e2a(&raw mut guard, *(this as *mut allocator_72a5), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_32f9(__allocation_guard_8ee9::__get(&raw const guard), __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_8b37::construct_feb6(
            *(this as *mut allocator_72a5),
            __forward_list_node_HeapNumberRequest_void_ptr::__get_value(__allocation_guard_8ee9::__get(
                &raw const guard,
            )),
            *__args,
        );
        __allocation_guard_8ee9::__release_ptr(&raw mut guard)
    }
}

impl __forward_list_base_MessageDetails_bbab {
    #[inline]
    pub unsafe fn __create_node_MessageDetails(
        this: *mut Self,
        __next: *mut __forward_list_node_MessageDetails_void_ptr,
        __args: *mut PendingCompilationErrorHandler_MessageDetails,
    ) -> *mut __forward_list_node_MessageDetails_void_ptr {
        let mut guard = rt::room!(__allocation_guard_b837);
        __allocation_guard_b837::ctor_9f0f(&raw mut guard, *(this as *mut allocator_ec19), 1);
        let ___guard = rt::guard(&raw mut guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_cebf(__allocation_guard_b837::__get(&raw const guard), __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_fe1d::construct_MessageDetails_MessageDetails_0(
            *(this as *mut allocator_ec19),
            __forward_list_node_MessageDetails_void_ptr::__get_value(__allocation_guard_b837::__get(&raw const guard)),
            __args,
        );
        __allocation_guard_b837::__release_ptr(&raw mut guard)
    }
}

impl __forward_list_base_ba0e {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __forward_list_node_const_AstRawString_ptr_void_ptr) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_cb1f::deallocate(this as *mut allocator_4940, __node, 1);
    }
}

impl __forward_list_base_4dd1 {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __forward_list_node_HeapNumberRequest_void_ptr) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_8b37::deallocate(this as *mut allocator_72a5, __node, 1);
    }
}

impl __forward_list_base_MessageDetails_bbab {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __forward_list_node_MessageDetails_void_ptr) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits_fe1d::deallocate(this as *mut allocator_ec19, __node, 1);
    }
}

impl __forward_list_base_ba0e {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __forward_list_base_504c {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __forward_list_base_757a {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __forward_list_base_4dd1 {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __forward_list_base_MessageDetails_bbab {
    pub unsafe fn dtor(this: *mut Self) { Self::clear(this); }
}

impl __forward_list_base_ba0e {
    pub unsafe fn clear(this: *mut Self) {
        let mut p = (*Self::__before_begin(this)).__next_;
        while !p.is_null() {
            let next = (*p).base.__next_;
            Self::__delete_node(this, p);
            p = next;
        }
        (*Self::__before_begin(this)).__next_ =
            std::ptr::null_mut::<__forward_list_node_const_AstRawString_ptr_void_ptr>();
    }
}

impl __forward_list_base_504c {
    pub unsafe fn clear(this: *mut Self) {
        (*Self::__before_begin(this)).__next_ = std::ptr::null_mut::<__forward_list_node_399f>();
    }
}

impl __forward_list_base_757a {
    pub unsafe fn clear(this: *mut Self) {
        (*Self::__before_begin(this)).__next_ = std::ptr::null_mut::<__forward_list_node_564b>();
    }
}

impl __forward_list_base_4dd1 {
    pub unsafe fn clear(this: *mut Self) {
        let mut p = (*Self::__before_begin(this)).__next_;
        while !p.is_null() {
            let next = (*p).base.__next_;
            Self::__delete_node(this, p);
            p = next;
        }
        (*Self::__before_begin(this)).__next_ = std::ptr::null_mut::<__forward_list_node_HeapNumberRequest_void_ptr>();
    }
}

impl __forward_list_base_MessageDetails_bbab {
    pub unsafe fn clear(this: *mut Self) {
        let mut p = (*Self::__before_begin(this)).__next_;
        while !p.is_null() {
            let next = (*p).base.__next_;
            Self::__delete_node(this, p);
            p = next;
        }
        (*Self::__before_begin(this)).__next_ = std::ptr::null_mut::<__forward_list_node_MessageDetails_void_ptr>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct forward_list_const_AstRawString_ptr {
    pub base: __forward_list_base_ba0e,
}

impl rt::Destroy for forward_list_const_AstRawString_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut forward_list_const_AstRawString_ptr) {
        forward_list_const_AstRawString_ptr::dtor(this)
    }
}

impl forward_list_const_AstRawString_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __forward_list_base_ba0e::dtor(this as *mut __forward_list_base_ba0e); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct forward_list_3a85 {
    pub base: __forward_list_base_504c,
}

impl forward_list_3a85 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __forward_list_base_504c::dtor(this as *mut __forward_list_base_504c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct forward_list_7333 {
    pub base: __forward_list_base_757a,
}

impl forward_list_7333 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __forward_list_base_757a::dtor(this as *mut __forward_list_base_757a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct forward_list_HeapNumberRequest {
    pub base: __forward_list_base_4dd1,
}

impl forward_list_HeapNumberRequest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __forward_list_base_4dd1::dtor(this as *mut __forward_list_base_4dd1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct forward_list_MessageDetails {
    pub base: __forward_list_base_MessageDetails_bbab,
}

impl forward_list_MessageDetails {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __forward_list_base_MessageDetails_bbab::dtor(this as *mut __forward_list_base_MessageDetails_bbab);
    }
}

impl forward_list_const_AstRawString_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __forward_list_base_ba0e::new() } }
}

impl forward_list_HeapNumberRequest {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __forward_list_base_4dd1::new() } }
}

impl forward_list_MessageDetails {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __forward_list_base_MessageDetails_bbab::new() } }
}

impl forward_list_const_AstRawString_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __forward_list_iterator_c8a0 {
        __forward_list_iterator_c8a0::new___forward_list_node_const_AstRawString_ptr_void_ptr_ptr(
            (*__forward_list_base_ba0e::__before_begin(this as *mut __forward_list_base_ba0e)).__next_,
        )
    }
}

impl forward_list_3a85 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __forward_list_iterator_0bb5 {
        __forward_list_iterator_0bb5::new___forward_list_node_399f_ptr(
            (*__forward_list_base_504c::__before_begin(this as *mut __forward_list_base_504c)).__next_,
        )
    }
}

impl forward_list_7333 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __forward_list_iterator_c1cd {
        __forward_list_iterator_c1cd::new___forward_list_node_564b_ptr(
            (*__forward_list_base_757a::__before_begin(this as *mut __forward_list_base_757a)).__next_,
        )
    }
}

impl forward_list_HeapNumberRequest {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __forward_list_iterator_3bae {
        __forward_list_iterator_3bae::new___forward_list_node_HeapNumberRequest_void_ptr_ptr(
            (*__forward_list_base_4dd1::__before_begin(this as *mut __forward_list_base_4dd1)).__next_,
        )
    }
}

impl forward_list_MessageDetails {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __forward_list_iterator_e118 {
        __forward_list_iterator_e118::new___forward_list_node_MessageDetails_void_ptr_ptr(
            (*__forward_list_base_MessageDetails_bbab::__before_begin(
                this as *mut __forward_list_base_MessageDetails_bbab,
            ))
            .__next_,
        )
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __forward_list_const_iterator_be2f {
        __forward_list_const_iterator_be2f::new___forward_list_node_MessageDetails_void_ptr_ptr(
            (*__forward_list_base_MessageDetails_bbab::__before_begin_const(
                this as *const __forward_list_base_MessageDetails_bbab,
            ))
            .__next_,
        )
    }
}

impl forward_list_const_AstRawString_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __forward_list_iterator_c8a0 {
        __forward_list_iterator_c8a0::new(std::ptr::null_mut::<rt::c_void>())
    }
}

impl forward_list_3a85 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __forward_list_iterator_0bb5 {
        __forward_list_iterator_0bb5::new(std::ptr::null_mut::<rt::c_void>())
    }
}

impl forward_list_7333 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __forward_list_iterator_c1cd {
        __forward_list_iterator_c1cd::new(std::ptr::null_mut::<rt::c_void>())
    }
}

impl forward_list_HeapNumberRequest {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __forward_list_iterator_3bae {
        __forward_list_iterator_3bae::new(std::ptr::null_mut::<rt::c_void>())
    }
}

impl forward_list_MessageDetails {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __forward_list_iterator_e118 {
        __forward_list_iterator_e118::new(std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __forward_list_const_iterator_be2f {
        __forward_list_const_iterator_be2f::new(std::ptr::null_mut::<rt::c_void>())
    }
}

impl forward_list_3a85 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        (*__forward_list_base_504c::__before_begin_const(this as *const __forward_list_base_504c)).__next_.is_null()
    }
}

impl forward_list_7333 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        (*__forward_list_base_757a::__before_begin_const(this as *const __forward_list_base_757a)).__next_.is_null()
    }
}

impl forward_list_MessageDetails {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        (*__forward_list_base_MessageDetails_bbab::__before_begin_const(
            this as *const __forward_list_base_MessageDetails_bbab,
        ))
        .__next_
        .is_null()
    }
}

impl forward_list_3a85 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut Handle_InState_SourceTextModule_4 {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"forward_list:776: libc++ Hardening assertion !empty() failed: forward_list::front called on an empty list\n".as_ptr()));
        __forward_list_node_399f::__get_value(
            (*__forward_list_base_504c::__before_begin(this as *mut __forward_list_base_504c)).__next_,
        )
    }
}

impl forward_list_7333 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut Handle_InState_SourceTextModule_2 {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"forward_list:776: libc++ Hardening assertion !empty() failed: forward_list::front called on an empty list\n".as_ptr()));
        __forward_list_node_564b::__get_value(
            (*__forward_list_base_757a::__before_begin(this as *mut __forward_list_base_757a)).__next_,
        )
    }
}

impl forward_list_3a85 {
    #[inline]
    pub unsafe fn new(__a: ZoneAllocator_edff) -> Self { Self { base: __forward_list_base_504c::new(__a) } }
}

impl forward_list_7333 {
    #[inline]
    pub unsafe fn new(__a: ZoneAllocator_cb63) -> Self { Self { base: __forward_list_base_757a::new(__a) } }
}

impl forward_list_const_AstRawString_ptr {
    pub unsafe fn __Cr_emplace_front_AstRawString_ptr_ref_AstRawString_ptr_ref_1103_fe274(
        this: *mut Self,
        __args: *mut *const AstRawString,
    ) -> *mut *const AstRawString {
        (*__forward_list_base_ba0e::__before_begin(this as *mut __forward_list_base_ba0e)).__next_ = __forward_list_base_ba0e::__Cr___create_node_AstRawString_ptr_ref___forward_list_node_const_AstRawString_ptr_void_a2ac0(this as *mut __forward_list_base_ba0e, (*__forward_list_base_ba0e::__before_begin(this as *mut __forward_list_base_ba0e)).__next_, __args);
        __forward_list_node_const_AstRawString_ptr_void_ptr::__get_value(
            (*__forward_list_base_ba0e::__before_begin(this as *mut __forward_list_base_ba0e)).__next_,
        )
    }

    pub unsafe fn __Cr_emplace_front_AstRawString_ptr_ref_AstRawString_ptr_ref_1103_50df6(
        this: *mut Self,
        __args: *const *const AstRawString,
    ) -> *mut *const AstRawString {
        (*__forward_list_base_ba0e::__before_begin(this as *mut __forward_list_base_ba0e)).__next_ = __forward_list_base_ba0e::__Cr___create_node_AstRawString_ptr_ref___forward_list_node_const_AstRawString_ptr_void_3f82f(this as *mut __forward_list_base_ba0e, (*__forward_list_base_ba0e::__before_begin(this as *mut __forward_list_base_ba0e)).__next_, __args);
        __forward_list_node_const_AstRawString_ptr_void_ptr::__get_value(
            (*__forward_list_base_ba0e::__before_begin(this as *mut __forward_list_base_ba0e)).__next_,
        )
    }
}

impl forward_list_MessageDetails {
    pub unsafe fn emplace_front_MessageDetails(
        this: *mut Self,
        __args: *mut PendingCompilationErrorHandler_MessageDetails,
    ) -> *mut PendingCompilationErrorHandler_MessageDetails {
        (*__forward_list_base_MessageDetails_bbab::__before_begin(
            this as *mut __forward_list_base_MessageDetails_bbab,
        ))
        .__next_ = __forward_list_base_MessageDetails_bbab::__create_node_MessageDetails(
            this as *mut __forward_list_base_MessageDetails_bbab,
            (*__forward_list_base_MessageDetails_bbab::__before_begin(
                this as *mut __forward_list_base_MessageDetails_bbab,
            ))
            .__next_,
            __args,
        );
        __forward_list_node_MessageDetails_void_ptr::__get_value(
            (*__forward_list_base_MessageDetails_bbab::__before_begin(
                this as *mut __forward_list_base_MessageDetails_bbab,
            ))
            .__next_,
        )
    }
}

impl forward_list_3a85 {
    pub unsafe fn push_front(this: *mut Self, __v: *const Handle_InState_SourceTextModule_4) {
        (*__forward_list_base_504c::__before_begin(this as *mut __forward_list_base_504c)).__next_ =
            __forward_list_base_504c::__create_node_fe4e(
                this as *mut __forward_list_base_504c,
                (*__forward_list_base_504c::__before_begin(this as *mut __forward_list_base_504c)).__next_,
                __v,
            );
    }
}

impl forward_list_7333 {
    pub unsafe fn push_front(this: *mut Self, __v: *const Handle_InState_SourceTextModule_2) {
        (*__forward_list_base_757a::__before_begin(this as *mut __forward_list_base_757a)).__next_ =
            __forward_list_base_757a::__create_node_d407(
                this as *mut __forward_list_base_757a,
                (*__forward_list_base_757a::__before_begin(this as *mut __forward_list_base_757a)).__next_,
                __v,
            );
    }
}

impl forward_list_HeapNumberRequest {
    pub unsafe fn push_front(this: *mut Self, __v: *const HeapNumberRequest) {
        (*__forward_list_base_4dd1::__before_begin(this as *mut __forward_list_base_4dd1)).__next_ =
            __forward_list_base_4dd1::__create_node_HeapNumberRequest_ref(
                this as *mut __forward_list_base_4dd1,
                (*__forward_list_base_4dd1::__before_begin(this as *mut __forward_list_base_4dd1)).__next_,
                __v,
            );
    }
}

impl forward_list_3a85 {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"forward_list:1126: libc++ Hardening assertion !empty() failed: forward_list::pop_front called on an empty list\n".as_ptr()));
        let p = (*__forward_list_base_504c::__before_begin(this as *mut __forward_list_base_504c)).__next_;
        (*__forward_list_base_504c::__before_begin(this as *mut __forward_list_base_504c)).__next_ = (*p).base.__next_;
    }
}

impl forward_list_7333 {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"forward_list:1126: libc++ Hardening assertion !empty() failed: forward_list::pop_front called on an empty list\n".as_ptr()));
        let p = (*__forward_list_base_757a::__before_begin(this as *mut __forward_list_base_757a)).__next_;
        (*__forward_list_base_757a::__before_begin(this as *mut __forward_list_base_757a)).__next_ = (*p).base.__next_;
    }
}
