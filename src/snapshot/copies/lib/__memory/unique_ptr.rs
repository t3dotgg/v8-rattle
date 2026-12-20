// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/unique_ptr.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__memory::unique_ptr::__unique_ptr_array_bounds_stateless;
use crate::src::builtins::copies::lib::__memory::unique_ptr::unique_ptr_039c;
use crate::src::builtins::copies::lib::__tree::__tree_node___value_type_string_i32_void_ptr;
use crate::src::snapshot::copies::lib::__hash_table::{
    __bucket_list_deallocator_7561, __hash_node_base_9c0e, __hash_node_destructor_c977, __hash_node_e202,
};
use crate::src::snapshot::copies::lib::__memory::pointer_traits::__to_address_f360;
use crate::src::snapshot::copies::lib::__tree::{__tree_node_8a31, __tree_node_destructor_b5a7};
use crate::src::snapshot::embedded::platform_embedded_file_writer_aix::{
    PlatformEmbeddedFileWriterAIX, PlatformEmbeddedFileWriterAIX_vtable,
};
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::{
    EmbeddedTargetArch, EmbeddedTargetOs, PlatformEmbeddedFileWriterBase, PlatformEmbeddedFileWriterBase_vtable,
};
use crate::src::snapshot::embedded::platform_embedded_file_writer_generic::{
    PlatformEmbeddedFileWriterGeneric, PlatformEmbeddedFileWriterGeneric_vtable,
};
use crate::src::snapshot::embedded::platform_embedded_file_writer_mac::{
    PlatformEmbeddedFileWriterMac, PlatformEmbeddedFileWriterMac_vtable,
};
use crate::src::snapshot::embedded::platform_embedded_file_writer_win::{
    PlatformEmbeddedFileWriterWin, PlatformEmbeddedFileWriterWin_vtable,
};
use crate::src::snapshot::embedded::platform_embedded_file_writer_zos::{
    PlatformEmbeddedFileWriterZOS, PlatformEmbeddedFileWriterZOS_vtable,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_PlatformEmbeddedFileWriterAIX {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_PlatformEmbeddedFileWriterBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_d34c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_PlatformEmbeddedFileWriterMac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_PlatformEmbeddedFileWriterWin {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_PlatformEmbeddedFileWriterZOS {
    pub _empty: u8,
}

impl default_delete_PlatformEmbeddedFileWriterBase {
    #[inline]
    pub unsafe fn new_PlatformEmbeddedFileWriterAIX_0(p1: default_delete_PlatformEmbeddedFileWriterAIX) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_e979(p1: default_delete_d34c) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_PlatformEmbeddedFileWriterMac_0(p1: default_delete_PlatformEmbeddedFileWriterMac) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_PlatformEmbeddedFileWriterWin_0(p1: default_delete_PlatformEmbeddedFileWriterWin) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_PlatformEmbeddedFileWriterZOS_0(p1: default_delete_PlatformEmbeddedFileWriterZOS) -> Self {
        Self { _empty: 0 }
    }
}

impl default_delete_PlatformEmbeddedFileWriterAIX {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut PlatformEmbeddedFileWriterAIX) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PlatformEmbeddedFileWriterAIX_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_PlatformEmbeddedFileWriterBase {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut PlatformEmbeddedFileWriterBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PlatformEmbeddedFileWriterBase_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_d34c {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut PlatformEmbeddedFileWriterGeneric) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PlatformEmbeddedFileWriterGeneric_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_PlatformEmbeddedFileWriterMac {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut PlatformEmbeddedFileWriterMac) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PlatformEmbeddedFileWriterMac_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_PlatformEmbeddedFileWriterWin {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut PlatformEmbeddedFileWriterWin) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PlatformEmbeddedFileWriterWin_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_PlatformEmbeddedFileWriterZOS {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut PlatformEmbeddedFileWriterZOS) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PlatformEmbeddedFileWriterZOS_vtable)).delete)(__ptr);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_8042 {
    pub __ptr_: *mut __hash_node_e202,
    pub __deleter_: __hash_node_destructor_c977,
}

impl rt::Destroy for unique_ptr_8042 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8042) { unique_ptr_8042::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_abec {
    pub __ptr_: *mut __tree_node_8a31,
    pub __deleter_: __tree_node_destructor_b5a7,
}

impl rt::Destroy for unique_ptr_abec {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_abec) { unique_ptr_abec::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_PlatformEmbeddedFileWriterAIX {
    pub __ptr_: *mut PlatformEmbeddedFileWriterAIX,
}

impl rt::Destroy for unique_ptr_PlatformEmbeddedFileWriterAIX {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PlatformEmbeddedFileWriterAIX) {
        unique_ptr_PlatformEmbeddedFileWriterAIX::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_PlatformEmbeddedFileWriterBase {
    pub __ptr_: *mut PlatformEmbeddedFileWriterBase,
}

impl rt::Destroy for unique_ptr_PlatformEmbeddedFileWriterBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PlatformEmbeddedFileWriterBase) {
        unique_ptr_PlatformEmbeddedFileWriterBase::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_654c {
    pub __ptr_: *mut PlatformEmbeddedFileWriterGeneric,
}

impl rt::Destroy for unique_ptr_654c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_654c) { unique_ptr_654c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_PlatformEmbeddedFileWriterMac {
    pub __ptr_: *mut PlatformEmbeddedFileWriterMac,
}

impl rt::Destroy for unique_ptr_PlatformEmbeddedFileWriterMac {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PlatformEmbeddedFileWriterMac) {
        unique_ptr_PlatformEmbeddedFileWriterMac::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_PlatformEmbeddedFileWriterWin {
    pub __ptr_: *mut PlatformEmbeddedFileWriterWin,
}

impl rt::Destroy for unique_ptr_PlatformEmbeddedFileWriterWin {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PlatformEmbeddedFileWriterWin) {
        unique_ptr_PlatformEmbeddedFileWriterWin::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_PlatformEmbeddedFileWriterZOS {
    pub __ptr_: *mut PlatformEmbeddedFileWriterZOS,
}

impl rt::Destroy for unique_ptr_PlatformEmbeddedFileWriterZOS {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PlatformEmbeddedFileWriterZOS) {
        unique_ptr_PlatformEmbeddedFileWriterZOS::dtor(this)
    }
}

impl unique_ptr_PlatformEmbeddedFileWriterAIX {
    #[inline]
    pub unsafe fn new_7e3e(__p: *mut PlatformEmbeddedFileWriterAIX) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_654c {
    #[inline]
    pub unsafe fn new_8070(__p: *mut PlatformEmbeddedFileWriterGeneric) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_PlatformEmbeddedFileWriterMac {
    #[inline]
    pub unsafe fn new_a51b(__p: *mut PlatformEmbeddedFileWriterMac) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_PlatformEmbeddedFileWriterWin {
    #[inline]
    pub unsafe fn new_17c1(__p: *mut PlatformEmbeddedFileWriterWin) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_PlatformEmbeddedFileWriterZOS {
    #[inline]
    pub unsafe fn new_47a9(__p: *mut PlatformEmbeddedFileWriterZOS) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_8042 {
    #[inline]
    pub unsafe fn new_8d46(__p: *mut __hash_node_e202, __d: __hash_node_destructor_c977) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_abec {
    #[inline]
    pub unsafe fn new_4609(__p: *mut __tree_node_8a31, __d: __tree_node_destructor_b5a7) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_PlatformEmbeddedFileWriterBase {
    #[inline]
    pub unsafe fn new_08a1(__u: *mut unique_ptr_PlatformEmbeddedFileWriterAIX) -> Self {
        let this = Self {
            __ptr_: unique_ptr_PlatformEmbeddedFileWriterAIX::release(__u) as *mut PlatformEmbeddedFileWriterBase,
        };
        _ = default_delete_PlatformEmbeddedFileWriterBase::new_PlatformEmbeddedFileWriterAIX_0(
            *unique_ptr_PlatformEmbeddedFileWriterAIX::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_fe19(__u: *mut unique_ptr_654c) -> Self {
        let this = Self { __ptr_: unique_ptr_654c::release(__u) as *mut PlatformEmbeddedFileWriterBase };
        _ = default_delete_PlatformEmbeddedFileWriterBase::new_e979(*unique_ptr_654c::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_07b1(__u: *mut unique_ptr_PlatformEmbeddedFileWriterMac) -> Self {
        let this = Self {
            __ptr_: unique_ptr_PlatformEmbeddedFileWriterMac::release(__u) as *mut PlatformEmbeddedFileWriterBase,
        };
        _ = default_delete_PlatformEmbeddedFileWriterBase::new_PlatformEmbeddedFileWriterMac_0(
            *unique_ptr_PlatformEmbeddedFileWriterMac::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_6296(__u: *mut unique_ptr_PlatformEmbeddedFileWriterWin) -> Self {
        let this = Self {
            __ptr_: unique_ptr_PlatformEmbeddedFileWriterWin::release(__u) as *mut PlatformEmbeddedFileWriterBase,
        };
        _ = default_delete_PlatformEmbeddedFileWriterBase::new_PlatformEmbeddedFileWriterWin_0(
            *unique_ptr_PlatformEmbeddedFileWriterWin::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_8c48(__u: *mut unique_ptr_PlatformEmbeddedFileWriterZOS) -> Self {
        let this = Self {
            __ptr_: unique_ptr_PlatformEmbeddedFileWriterZOS::release(__u) as *mut PlatformEmbeddedFileWriterBase,
        };
        _ = default_delete_PlatformEmbeddedFileWriterBase::new_PlatformEmbeddedFileWriterZOS_0(
            *unique_ptr_PlatformEmbeddedFileWriterZOS::get_deleter(__u),
        );
        this
    }
}

impl unique_ptr_8042 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_e202>()); }
}

impl unique_ptr_abec {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_8a31>()); }
}

impl unique_ptr_PlatformEmbeddedFileWriterAIX {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<PlatformEmbeddedFileWriterAIX>()); }
}

impl unique_ptr_PlatformEmbeddedFileWriterBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<PlatformEmbeddedFileWriterBase>()); }
}

impl unique_ptr_654c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<PlatformEmbeddedFileWriterGeneric>());
    }
}

impl unique_ptr_PlatformEmbeddedFileWriterMac {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<PlatformEmbeddedFileWriterMac>()); }
}

impl unique_ptr_PlatformEmbeddedFileWriterWin {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<PlatformEmbeddedFileWriterWin>()); }
}

impl unique_ptr_PlatformEmbeddedFileWriterZOS {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<PlatformEmbeddedFileWriterZOS>()); }
}

impl unique_ptr_8042 {
    #[inline]
    pub unsafe fn op_deref_ec0b(this: *const Self) -> *mut __hash_node_e202 { (*this).__ptr_ }
}

impl unique_ptr_abec {
    #[inline]
    pub unsafe fn op_deref_8038(this: *const Self) -> *mut __tree_node_8a31 { (*this).__ptr_ }
}

impl unique_ptr_8042 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_e202 { (*this).__ptr_ }
}

impl unique_ptr_039c {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __tree_node___value_type_string_i32_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_PlatformEmbeddedFileWriterBase {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut PlatformEmbeddedFileWriterBase { self.__ptr_ }
}

impl unique_ptr_8042 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_e202 { (*this).__ptr_ }
}

impl unique_ptr_abec {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_8a31 { (*this).__ptr_ }
}

impl unique_ptr_PlatformEmbeddedFileWriterBase {
    #[inline]
    pub unsafe fn get(self) -> *mut PlatformEmbeddedFileWriterBase { self.__ptr_ }
}

impl unique_ptr_8042 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_c977 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_abec {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_b5a7 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_PlatformEmbeddedFileWriterAIX {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_PlatformEmbeddedFileWriterAIX {
        this as *mut default_delete_PlatformEmbeddedFileWriterAIX
    }
}

impl unique_ptr_654c {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_d34c { this as *mut default_delete_d34c }
}

impl unique_ptr_PlatformEmbeddedFileWriterMac {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_PlatformEmbeddedFileWriterMac {
        this as *mut default_delete_PlatformEmbeddedFileWriterMac
    }
}

impl unique_ptr_PlatformEmbeddedFileWriterWin {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_PlatformEmbeddedFileWriterWin {
        this as *mut default_delete_PlatformEmbeddedFileWriterWin
    }
}

impl unique_ptr_PlatformEmbeddedFileWriterZOS {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_PlatformEmbeddedFileWriterZOS {
        this as *mut default_delete_PlatformEmbeddedFileWriterZOS
    }
}

impl unique_ptr_8042 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_e202 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_e202>();
        t
    }
}

impl unique_ptr_abec {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_8a31 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_8a31>();
        t
    }
}

impl unique_ptr_PlatformEmbeddedFileWriterAIX {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut PlatformEmbeddedFileWriterAIX {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<PlatformEmbeddedFileWriterAIX>();
        t
    }
}

impl unique_ptr_654c {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut PlatformEmbeddedFileWriterGeneric {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<PlatformEmbeddedFileWriterGeneric>();
        t
    }
}

impl unique_ptr_PlatformEmbeddedFileWriterMac {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut PlatformEmbeddedFileWriterMac {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<PlatformEmbeddedFileWriterMac>();
        t
    }
}

impl unique_ptr_PlatformEmbeddedFileWriterWin {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut PlatformEmbeddedFileWriterWin {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<PlatformEmbeddedFileWriterWin>();
        t
    }
}

impl unique_ptr_PlatformEmbeddedFileWriterZOS {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut PlatformEmbeddedFileWriterZOS {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<PlatformEmbeddedFileWriterZOS>();
        t
    }
}

impl unique_ptr_8042 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_e202) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_c977::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_abec {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_8a31) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_b5a7::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_PlatformEmbeddedFileWriterAIX {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut PlatformEmbeddedFileWriterAIX) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_PlatformEmbeddedFileWriterAIX)).call(tmp);
        }
    }
}

impl unique_ptr_PlatformEmbeddedFileWriterBase {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut PlatformEmbeddedFileWriterBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_PlatformEmbeddedFileWriterBase)).call(tmp);
        }
    }
}

impl unique_ptr_654c {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut PlatformEmbeddedFileWriterGeneric) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_d34c)).call(tmp);
        }
    }
}

impl unique_ptr_PlatformEmbeddedFileWriterMac {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut PlatformEmbeddedFileWriterMac) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_PlatformEmbeddedFileWriterMac)).call(tmp);
        }
    }
}

impl unique_ptr_PlatformEmbeddedFileWriterWin {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut PlatformEmbeddedFileWriterWin) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_PlatformEmbeddedFileWriterWin)).call(tmp);
        }
    }
}

impl unique_ptr_PlatformEmbeddedFileWriterZOS {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut PlatformEmbeddedFileWriterZOS) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_PlatformEmbeddedFileWriterZOS)).call(tmp);
        }
    }
}

impl __unique_ptr_array_bounds_stateless {
    #[inline]
    pub unsafe fn __in_bounds_92e7(self, p1: *mut *mut __hash_node_base_9c0e, p2: usize) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_2362 {
    pub __ptr_: *mut *mut __hash_node_base_9c0e,
    pub __deleter_: __bucket_list_deallocator_7561,
}

impl unique_ptr_2362 {
    #[inline]
    pub unsafe fn new_aa9b() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_9c0e>(),
            __deleter_: __bucket_list_deallocator_7561::new(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }

    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_9c0e {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_92e7(__to_address_f360((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }

    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_7561 { &raw mut (*this).__deleter_ }

    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_7561 {
        &raw const (*this).__deleter_
    }

    #[inline]
    pub unsafe fn reset_cfd5(this: *mut Self, __ptr: *mut *mut __hash_node_base_9c0e) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_7561::call(&raw mut (*this).__deleter_, tmp);
        }
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_9c0e>();
        if !tmp.is_null() {
            __bucket_list_deallocator_7561::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

#[inline]
pub unsafe fn make_unique_b33d(
    __args: EmbeddedTargetArch,
    __args_2: EmbeddedTargetOs,
) -> unique_ptr_PlatformEmbeddedFileWriterAIX {
    let p_1 = rt::operator_new(size_of::<PlatformEmbeddedFileWriterAIX>()) as *mut PlatformEmbeddedFileWriterAIX;
    PlatformEmbeddedFileWriterAIX::ctor(p_1, __args, __args_2);
    unique_ptr_PlatformEmbeddedFileWriterAIX::new_7e3e(p_1)
}

#[inline]
pub unsafe fn make_unique_67f9(__args: EmbeddedTargetArch, __args_2: EmbeddedTargetOs) -> unique_ptr_654c {
    unique_ptr_654c::new_8070(rt::new_at(
        rt::operator_new(size_of::<PlatformEmbeddedFileWriterGeneric>()) as *mut PlatformEmbeddedFileWriterGeneric,
        PlatformEmbeddedFileWriterGeneric::new(__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_6be8(
    __args: EmbeddedTargetArch,
    __args_2: EmbeddedTargetOs,
) -> unique_ptr_PlatformEmbeddedFileWriterMac {
    let p_1 = rt::operator_new(size_of::<PlatformEmbeddedFileWriterMac>()) as *mut PlatformEmbeddedFileWriterMac;
    PlatformEmbeddedFileWriterMac::ctor(p_1, __args, __args_2);
    unique_ptr_PlatformEmbeddedFileWriterMac::new_a51b(p_1)
}

#[inline]
pub unsafe fn make_unique_ff32(
    __args: EmbeddedTargetArch,
    __args_2: EmbeddedTargetOs,
) -> unique_ptr_PlatformEmbeddedFileWriterWin {
    let p_1 = rt::operator_new(size_of::<PlatformEmbeddedFileWriterWin>()) as *mut PlatformEmbeddedFileWriterWin;
    PlatformEmbeddedFileWriterWin::ctor(p_1, __args, __args_2);
    unique_ptr_PlatformEmbeddedFileWriterWin::new_17c1(p_1)
}

#[inline]
pub unsafe fn make_unique_b4c5(
    __args: EmbeddedTargetArch,
    __args_2: EmbeddedTargetOs,
) -> unique_ptr_PlatformEmbeddedFileWriterZOS {
    let p_1 = rt::operator_new(size_of::<PlatformEmbeddedFileWriterZOS>()) as *mut PlatformEmbeddedFileWriterZOS;
    PlatformEmbeddedFileWriterZOS::ctor(p_1, __args, __args_2);
    unique_ptr_PlatformEmbeddedFileWriterZOS::new_47a9(p_1)
}
