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
use crate::include::v8_platform::{
    PageAllocator_SharedMemory, PageAllocator_SharedMemoryMapping, PageAllocator_SharedMemory_vtable,
    VirtualAddressSpace, VirtualAddressSpace_vtable,
};
use crate::lib::__hash_table::{
    __bucket_list_deallocator_0095, __bucket_list_deallocator_5add, __bucket_list_deallocator_6f60,
    __bucket_list_deallocator_b6cf, __bucket_list_deallocator_fb24, __hash_node_459f, __hash_node_9506,
    __hash_node_base_5e66, __hash_node_base_9383, __hash_node_base___hash_node_string_void_ptr_ptr,
    __hash_node_base___hash_node_usize_void_ptr_ptr, __hash_node_base_db03, __hash_node_destructor_1372,
    __hash_node_destructor_3557, __hash_node_destructor_73da, __hash_node_destructor_a84b, __hash_node_string_void_ptr,
    __hash_node_usize_void_ptr,
};
use crate::lib::__memory::allocator_destructor::__allocator_destructor_allocator_string;
use crate::lib::__memory::pointer_traits::{__to_address_8637, __to_address_e366};
use crate::lib::__tree::{
    __tree_2d39___tree_deleter, __tree_node_2ade, __tree_node_6122, __tree_node_7f6d, __tree_node_Region_ptr_void_ptr,
    __tree_node_destructor_659f, __tree_node_destructor_a339, __tree_node_destructor_de30, __tree_node_destructor_ed72,
    __tree_node_destructor_f96f, __tree_node_string_void_ptr,
};
use crate::lib::__utility::private_constructor_tag::__private_constructor_tag;
use crate::lib::__vector::vector::vector_MemoryRegion;
use crate::lib::string::string;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::base::free_deleter::FreeDeleter;
use crate::src::base::page_allocator::{
    PageAllocator, SharedMemory, SharedMemoryMapping, SharedMemoryMapping_vtable, SharedMemory_vtable,
};
use crate::src::base::synchronization_point_support::SynchronizationPointSupport_SyncPointState;
use crate::third_party::abseil_cpp::absl::container::inlined_vector::Payloads;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::status_builder::StatusBuilder_Rep;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Payloads {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Rep {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_vector_MemoryRegion {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_default_delete_SharedMemory_5ebf0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_default_delete_SharedMemoryMapping_71401 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_VirtualAddressSpace {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_default_delete_SharedMemory_2a423 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_default_delete_SharedMemoryMapping_fc002 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_SyncPointState {
    pub _empty: u8,
}

impl __Cr_default_delete_SharedMemory_5ebf0 {
    #[inline]
    pub unsafe fn new_SharedMemory_0(p1: __Cr_default_delete_SharedMemory_2a423) -> Self { Self { _empty: 0 } }
}

impl __Cr_default_delete_SharedMemoryMapping_71401 {
    #[inline]
    pub unsafe fn new_SharedMemoryMapping_0(p1: __Cr_default_delete_SharedMemoryMapping_fc002) -> Self {
        Self { _empty: 0 }
    }
}

impl default_delete_Payloads {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Payloads) {
        if !__ptr.is_null() {
            Payloads::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_Rep {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut StatusBuilder_Rep) {
        if !__ptr.is_null() {
            StatusBuilder_Rep::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_vector_MemoryRegion {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut vector_MemoryRegion) {
        if !__ptr.is_null() {
            vector_MemoryRegion::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_SharedMemory_5ebf0 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut PageAllocator_SharedMemory) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PageAllocator_SharedMemory_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_VirtualAddressSpace {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut VirtualAddressSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const VirtualAddressSpace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_SharedMemory_2a423 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut SharedMemory) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SharedMemory_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_SharedMemoryMapping_fc002 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut SharedMemoryMapping) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SharedMemoryMapping_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_SyncPointState {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut SynchronizationPointSupport_SyncPointState) {
        if !__ptr.is_null() {
            SynchronizationPointSupport_SyncPointState::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_i8_array {
    pub _empty: u8,
}

impl default_delete_i8_array {
    #[inline]
    pub unsafe fn call_i8_0(self, __ptr: *mut i8) {
        if !__ptr.is_null() {
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr__IO_FILE_fn {
    pub __ptr_: *mut _IO_FILE,
    pub __deleter_: Option<unsafe fn(*mut _IO_FILE) -> i32>,
}

impl rt::Destroy for unique_ptr__IO_FILE_fn {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr__IO_FILE_fn) { unique_ptr__IO_FILE_fn::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Payloads {
    pub __ptr_: *mut Payloads,
}

impl rt::Destroy for unique_ptr_Payloads {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Payloads) { unique_ptr_Payloads::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Rep {
    pub __ptr_: *mut StatusBuilder_Rep,
}

impl rt::Destroy for unique_ptr_Rep {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Rep) { unique_ptr_Rep::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_i8_ptr_FreeDeleter {
    pub __ptr_: *mut *mut i8,
}

impl rt::Destroy for unique_ptr_i8_ptr_FreeDeleter {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_i8_ptr_FreeDeleter) { unique_ptr_i8_ptr_FreeDeleter::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_i8_FreeDeleter {
    pub __ptr_: *mut i8,
}

impl rt::Destroy for unique_ptr_i8_FreeDeleter {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_i8_FreeDeleter) { unique_ptr_i8_FreeDeleter::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_2c64 {
    pub __ptr_: *mut __hash_node_459f,
    pub __deleter_: __hash_node_destructor_a84b,
}

impl rt::Destroy for unique_ptr_2c64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2c64) { unique_ptr_2c64::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ab0b {
    pub __ptr_: *mut __hash_node_9506,
    pub __deleter_: __hash_node_destructor_73da,
}

impl rt::Destroy for unique_ptr_ab0b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ab0b) { unique_ptr_ab0b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_3daf {
    pub __ptr_: *mut __hash_node_string_void_ptr,
    pub __deleter_: __hash_node_destructor_3557,
}

impl rt::Destroy for unique_ptr_3daf {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3daf) { unique_ptr_3daf::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_8e8c {
    pub __ptr_: *mut __hash_node_usize_void_ptr,
    pub __deleter_: __hash_node_destructor_1372,
}

impl rt::Destroy for unique_ptr_8e8c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8e8c) { unique_ptr_8e8c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_adb2 {
    pub __ptr_: *mut __tree_node_7f6d,
    pub __deleter_: __tree_2d39___tree_deleter,
}

impl rt::Destroy for unique_ptr_adb2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_adb2) { unique_ptr_adb2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_473f {
    pub __ptr_: *mut __tree_node_7f6d,
    pub __deleter_: __tree_node_destructor_de30,
}

impl rt::Destroy for unique_ptr_473f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_473f) { unique_ptr_473f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_83a8 {
    pub __ptr_: *mut __tree_node_6122,
    pub __deleter_: __tree_node_destructor_659f,
}

impl rt::Destroy for unique_ptr_83a8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_83a8) { unique_ptr_83a8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_f3c8 {
    pub __ptr_: *mut __tree_node_2ade,
    pub __deleter_: __tree_node_destructor_f96f,
}

impl rt::Destroy for unique_ptr_f3c8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f3c8) { unique_ptr_f3c8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_23fa {
    pub __ptr_: *mut __tree_node_string_void_ptr,
    pub __deleter_: __tree_node_destructor_ed72,
}

impl rt::Destroy for unique_ptr_23fa {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_23fa) { unique_ptr_23fa::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_f54b {
    pub __ptr_: *mut __tree_node_Region_ptr_void_ptr,
    pub __deleter_: __tree_node_destructor_a339,
}

impl rt::Destroy for unique_ptr_f54b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f54b) { unique_ptr_f54b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_string_ptr_7010 {
    pub __ptr_: *mut string,
    pub __deleter_: __allocator_destructor_allocator_string,
}

impl rt::Destroy for unique_ptr_string_ptr_7010 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_string_ptr_7010) { unique_ptr_string_ptr_7010::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_vector_MemoryRegion {
    pub __ptr_: *mut vector_MemoryRegion,
}

impl rt::Destroy for unique_ptr_vector_MemoryRegion {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_vector_MemoryRegion) { unique_ptr_vector_MemoryRegion::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_unique_ptr_SharedMemory_2ba76 {
    pub __ptr_: *mut PageAllocator_SharedMemory,
}

impl rt::Destroy for __Cr_unique_ptr_SharedMemory_2ba76 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_SharedMemory_2ba76) { __Cr_unique_ptr_SharedMemory_2ba76::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_unique_ptr_SharedMemoryMapping_ef776 {
    pub __ptr_: *mut PageAllocator_SharedMemoryMapping,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_VirtualAddressSpace {
    pub __ptr_: *mut VirtualAddressSpace,
}

impl rt::Destroy for unique_ptr_VirtualAddressSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_VirtualAddressSpace) { unique_ptr_VirtualAddressSpace::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_unique_ptr_SharedMemory_191dd {
    pub __ptr_: *mut SharedMemory,
}

impl rt::Destroy for __Cr_unique_ptr_SharedMemory_191dd {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_SharedMemory_191dd) { __Cr_unique_ptr_SharedMemory_191dd::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_unique_ptr_SharedMemoryMapping_8d999 {
    pub __ptr_: *mut SharedMemoryMapping,
}

impl rt::Destroy for __Cr_unique_ptr_SharedMemoryMapping_8d999 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_SharedMemoryMapping_8d999) {
        __Cr_unique_ptr_SharedMemoryMapping_8d999::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_SyncPointState {
    pub __ptr_: *mut SynchronizationPointSupport_SyncPointState,
}

impl rt::Destroy for unique_ptr_SyncPointState {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SyncPointState) { unique_ptr_SyncPointState::dtor(this) }
}

impl unique_ptr_Payloads {
    #[inline]
    pub unsafe fn new_default_delete_Payloads_0() -> Self { Self { __ptr_: std::ptr::null_mut::<Payloads>() } }
}

impl unique_ptr_Rep {
    #[inline]
    pub unsafe fn new_default_delete_Rep_0() -> Self { Self { __ptr_: std::ptr::null_mut::<StatusBuilder_Rep>() } }
}

impl __Cr_unique_ptr_SharedMemory_2ba76 {
    #[inline]
    pub unsafe fn new_default_delete_SharedMemory_0() -> Self {
        Self { __ptr_: std::ptr::null_mut::<PageAllocator_SharedMemory>() }
    }
}

impl __Cr_unique_ptr_SharedMemoryMapping_ef776 {
    #[inline]
    pub unsafe fn new_d7d8() -> Self { Self { __ptr_: std::ptr::null_mut::<PageAllocator_SharedMemoryMapping>() } }
}

impl unique_ptr_VirtualAddressSpace {
    #[inline]
    pub unsafe fn new_5621() -> Self { Self { __ptr_: std::ptr::null_mut::<VirtualAddressSpace>() } }
}

impl unique_ptr_SyncPointState {
    #[inline]
    pub unsafe fn new_default_delete_SyncPointState_0() -> Self {
        Self { __ptr_: std::ptr::null_mut::<SynchronizationPointSupport_SyncPointState>() }
    }
}

impl unique_ptr_Payloads {
    #[inline]
    pub unsafe fn new_default_delete_Payloads_0_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<Payloads>() }
    }
}

impl unique_ptr_vector_MemoryRegion {
    #[inline]
    pub unsafe fn new_06bd(p1: *mut rt::c_void) -> Self { Self { __ptr_: std::ptr::null_mut::<vector_MemoryRegion>() } }
}

impl unique_ptr_VirtualAddressSpace {
    #[inline]
    pub unsafe fn new_9081(p1: *mut rt::c_void) -> Self { Self { __ptr_: std::ptr::null_mut::<VirtualAddressSpace>() } }
}

impl unique_ptr_Payloads {
    #[inline]
    pub unsafe fn new_default_delete_Payloads_0_Payloads_ptr(__p: *mut Payloads) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Rep {
    #[inline]
    pub unsafe fn new_default_delete_Rep_0_Rep_ptr(__p: *mut StatusBuilder_Rep) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_i8_ptr_FreeDeleter {
    #[inline]
    pub unsafe fn new_FreeDeleter_0(__p: *mut *mut i8) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_i8_FreeDeleter {
    #[inline]
    pub unsafe fn new_FreeDeleter_0(__p: *mut i8) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_vector_MemoryRegion {
    #[inline]
    pub unsafe fn new_249b(__p: *mut vector_MemoryRegion) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_VirtualAddressSpace {
    #[inline]
    pub unsafe fn new_c13c(__p: *mut VirtualAddressSpace) -> Self { Self { __ptr_: __p } }
}

impl __Cr_unique_ptr_SharedMemory_191dd {
    #[inline]
    pub unsafe fn new_default_delete_SharedMemory_0(__p: *mut SharedMemory) -> Self { Self { __ptr_: __p } }
}

impl __Cr_unique_ptr_SharedMemoryMapping_8d999 {
    #[inline]
    pub unsafe fn new_cacb(__p: *mut SharedMemoryMapping) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_SyncPointState {
    #[inline]
    pub unsafe fn new_default_delete_SyncPointState_0_SyncPointState_ptr(
        __p: *mut SynchronizationPointSupport_SyncPointState,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr__IO_FILE_fn {
    #[inline]
    pub unsafe fn new_fn_0(__p: *mut _IO_FILE, __d: Option<unsafe fn(*mut _IO_FILE) -> i32>) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_ab0b {
    #[inline]
    pub unsafe fn new_78ce(__p: *mut __hash_node_9506, __d: __hash_node_destructor_73da) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_8e8c {
    #[inline]
    pub unsafe fn new_7399(__p: *mut __hash_node_usize_void_ptr, __d: __hash_node_destructor_1372) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_83a8 {
    #[inline]
    pub unsafe fn new_0527(__p: *mut __tree_node_6122, __d: __tree_node_destructor_659f) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_f54b {
    #[inline]
    pub unsafe fn new_9994(__p: *mut __tree_node_Region_ptr_void_ptr, __d: __tree_node_destructor_a339) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_Payloads {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Rep {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_vector_MemoryRegion {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_VirtualAddressSpace {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl __Cr_unique_ptr_SharedMemory_2ba76 {
    #[inline]
    pub unsafe fn new_SharedMemory_a329(__u: *mut __Cr_unique_ptr_SharedMemory_191dd) -> Self {
        let this = Self { __ptr_: __Cr_unique_ptr_SharedMemory_191dd::release(__u) as *mut PageAllocator_SharedMemory };
        _ = __Cr_default_delete_SharedMemory_5ebf0::new_SharedMemory_0(
            *__Cr_unique_ptr_SharedMemory_191dd::get_deleter(__u),
        );
        this
    }
}

impl __Cr_unique_ptr_SharedMemoryMapping_ef776 {
    #[inline]
    pub unsafe fn new_0fe3(__u: *mut __Cr_unique_ptr_SharedMemoryMapping_8d999) -> Self {
        let this = Self {
            __ptr_: __Cr_unique_ptr_SharedMemoryMapping_8d999::release(__u) as *mut PageAllocator_SharedMemoryMapping,
        };
        _ = __Cr_default_delete_SharedMemoryMapping_71401::new_SharedMemoryMapping_0(
            *__Cr_unique_ptr_SharedMemoryMapping_8d999::get_deleter(__u),
        );
        this
    }
}

impl unique_ptr_Payloads {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_Rep {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Rep_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_SyncPointState {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr__IO_FILE_fn {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<_IO_FILE>()); }
}

impl unique_ptr_Payloads {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Payloads>()); }
}

impl unique_ptr_Rep {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<StatusBuilder_Rep>()); }
}

impl unique_ptr_i8_ptr_FreeDeleter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<*mut i8>()); }
}

impl unique_ptr_i8_FreeDeleter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<i8>()); }
}

impl unique_ptr_2c64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_459f>()); }
}

impl unique_ptr_ab0b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_9506>()); }
}

impl unique_ptr_3daf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_string_void_ptr>()); }
}

impl unique_ptr_8e8c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_usize_void_ptr>()); }
}

impl unique_ptr_adb2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_7f6d>()); }
}

impl unique_ptr_473f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_7f6d>()); }
}

impl unique_ptr_83a8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_6122>()); }
}

impl unique_ptr_f3c8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_2ade>()); }
}

impl unique_ptr_23fa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_string_void_ptr>()); }
}

impl unique_ptr_f54b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_Region_ptr_void_ptr>()); }
}

impl unique_ptr_string_ptr_7010 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<string>()); }
}

impl unique_ptr_vector_MemoryRegion {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<vector_MemoryRegion>()); }
}

impl __Cr_unique_ptr_SharedMemory_2ba76 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<PageAllocator_SharedMemory>()); }
}

impl unique_ptr_VirtualAddressSpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<VirtualAddressSpace>()); }
}

impl __Cr_unique_ptr_SharedMemory_191dd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<SharedMemory>()); }
}

impl __Cr_unique_ptr_SharedMemoryMapping_8d999 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<SharedMemoryMapping>()); }
}

impl unique_ptr_SyncPointState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<SynchronizationPointSupport_SyncPointState>());
    }
}

impl unique_ptr_Rep {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::reset(this, std::ptr::null_mut::<StatusBuilder_Rep>());
        this
    }
}

impl unique_ptr_Payloads {
    #[inline]
    pub unsafe fn op_deref_Payloads_ptr_0(self) -> *mut Payloads { self.__ptr_ }
}

impl unique_ptr_Rep {
    #[inline]
    pub unsafe fn op_deref_Rep_ptr_0(self) -> *mut StatusBuilder_Rep { self.__ptr_ }
}

impl unique_ptr_ab0b {
    #[inline]
    pub unsafe fn op_deref_2c22(this: *const Self) -> *mut __hash_node_9506 { (*this).__ptr_ }
}

impl unique_ptr_8e8c {
    #[inline]
    pub unsafe fn op_deref___hash_node_usize_void_ptr_ptr_0(this: *const Self) -> *mut __hash_node_usize_void_ptr {
        (*this).__ptr_
    }
}

impl unique_ptr_83a8 {
    #[inline]
    pub unsafe fn op_deref_542d(this: *const Self) -> *mut __tree_node_6122 { (*this).__ptr_ }
}

impl unique_ptr_f54b {
    #[inline]
    pub unsafe fn op_deref_c524(this: *const Self) -> *mut __tree_node_Region_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_vector_MemoryRegion {
    #[inline]
    pub unsafe fn op_deref_vector_MemoryRegion_ptr_0(self) -> *mut vector_MemoryRegion { self.__ptr_ }
}

impl unique_ptr_Payloads {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Payloads { self.__ptr_ }
}

impl unique_ptr_Rep {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut StatusBuilder_Rep { self.__ptr_ }
}

impl unique_ptr_ab0b {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_bf1b2(this: *const Self) -> *mut __hash_node_9506 { (*this).__ptr_ }
}

impl unique_ptr_8e8c {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_usize_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_vector_MemoryRegion {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut vector_MemoryRegion { self.__ptr_ }
}

impl unique_ptr_VirtualAddressSpace {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut VirtualAddressSpace { self.__ptr_ }
}

impl unique_ptr_SyncPointState {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut SynchronizationPointSupport_SyncPointState { self.__ptr_ }
}

impl unique_ptr_Payloads {
    #[inline]
    pub unsafe fn get(self) -> *mut Payloads { self.__ptr_ }
}

impl unique_ptr_i8_ptr_FreeDeleter {
    #[inline]
    pub unsafe fn get(self) -> *mut *mut i8 { self.__ptr_ }
}

impl unique_ptr_i8_FreeDeleter {
    #[inline]
    pub unsafe fn get(self) -> *mut i8 { self.__ptr_ }
}

impl unique_ptr_ab0b {
    #[inline]
    pub unsafe fn __Cr_get_const_cb69d(this: *const Self) -> *mut __hash_node_9506 { (*this).__ptr_ }
}

impl unique_ptr_8e8c {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_usize_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_83a8 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_6122 { (*this).__ptr_ }
}

impl unique_ptr_f54b {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_Region_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_SyncPointState {
    #[inline]
    pub unsafe fn get(self) -> *mut SynchronizationPointSupport_SyncPointState { self.__ptr_ }
}

impl unique_ptr_Payloads {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Payloads { this as *mut default_delete_Payloads }
}

impl unique_ptr_Rep {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Rep { this as *mut default_delete_Rep }
}

impl unique_ptr_ab0b {
    #[inline]
    pub unsafe fn __Cr_get_deleter_7e84a(this: *mut Self) -> *mut __hash_node_destructor_73da {
        &raw mut (*this).__deleter_
    }
}

impl unique_ptr_8e8c {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_1372 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_83a8 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_659f { &raw mut (*this).__deleter_ }
}

impl unique_ptr_f54b {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_a339 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_vector_MemoryRegion {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_vector_MemoryRegion {
        this as *mut default_delete_vector_MemoryRegion
    }
}

impl unique_ptr_VirtualAddressSpace {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_VirtualAddressSpace {
        this as *mut default_delete_VirtualAddressSpace
    }
}

impl __Cr_unique_ptr_SharedMemory_191dd {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __Cr_default_delete_SharedMemory_2a423 {
        this as *mut __Cr_default_delete_SharedMemory_2a423
    }
}

impl __Cr_unique_ptr_SharedMemoryMapping_8d999 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __Cr_default_delete_SharedMemoryMapping_fc002 {
        this as *mut __Cr_default_delete_SharedMemoryMapping_fc002
    }
}

impl unique_ptr_Payloads {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_Rep {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_i8_ptr_FreeDeleter {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_vector_MemoryRegion {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_SyncPointState {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr__IO_FILE_fn {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut _IO_FILE {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<_IO_FILE>();
        t
    }
}

impl unique_ptr_Payloads {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Payloads {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Payloads>();
        t
    }
}

impl unique_ptr_Rep {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut StatusBuilder_Rep {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<StatusBuilder_Rep>();
        t
    }
}

impl unique_ptr_ab0b {
    #[inline]
    pub unsafe fn __Cr_release_5a675(this: *mut Self) -> *mut __hash_node_9506 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_9506>();
        t
    }
}

impl unique_ptr_8e8c {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_usize_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_usize_void_ptr>();
        t
    }
}

impl unique_ptr_83a8 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_6122 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_6122>();
        t
    }
}

impl unique_ptr_f54b {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_Region_ptr_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_Region_ptr_void_ptr>();
        t
    }
}

impl unique_ptr_vector_MemoryRegion {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut vector_MemoryRegion {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<vector_MemoryRegion>();
        t
    }
}

impl unique_ptr_VirtualAddressSpace {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut VirtualAddressSpace {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<VirtualAddressSpace>();
        t
    }
}

impl __Cr_unique_ptr_SharedMemory_191dd {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut SharedMemory {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<SharedMemory>();
        t
    }
}

impl __Cr_unique_ptr_SharedMemoryMapping_8d999 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut SharedMemoryMapping {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<SharedMemoryMapping>();
        t
    }
}

impl unique_ptr_SyncPointState {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut SynchronizationPointSupport_SyncPointState {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<SynchronizationPointSupport_SyncPointState>();
        t
    }
}

impl unique_ptr__IO_FILE_fn {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut _IO_FILE) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            rt::known((*this).__deleter_)(tmp);
        }
    }
}

impl unique_ptr_Payloads {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Payloads) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Payloads)).call(tmp);
        }
    }
}

impl unique_ptr_Rep {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut StatusBuilder_Rep) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Rep)).call(tmp);
        }
    }
}

impl unique_ptr_i8_ptr_FreeDeleter {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut *mut i8) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const FreeDeleter)).call(tmp as *mut rt::c_void);
        }
    }
}

impl unique_ptr_i8_FreeDeleter {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut i8) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const FreeDeleter)).call(tmp as *mut rt::c_void);
        }
    }
}

impl unique_ptr_2c64 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_459f) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_a84b::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_ab0b {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_9506) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_73da::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_3daf {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_string_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_3557::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_8e8c {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_usize_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_1372::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_adb2 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_7f6d) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_2d39___tree_deleter::__Cr_call___tree_node_7f6d_ptr_1308f(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_473f {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_7f6d) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_de30::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_83a8 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_6122) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_659f::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_f3c8 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_2ade) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_f96f::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_23fa {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_string_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_ed72::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_f54b {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_Region_ptr_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_a339::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_string_ptr_7010 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut string) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __allocator_destructor_allocator_string::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_vector_MemoryRegion {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut vector_MemoryRegion) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_vector_MemoryRegion)).call(tmp);
        }
    }
}

impl __Cr_unique_ptr_SharedMemory_2ba76 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut PageAllocator_SharedMemory) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const __Cr_default_delete_SharedMemory_5ebf0)).call(tmp);
        }
    }
}

impl unique_ptr_VirtualAddressSpace {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut VirtualAddressSpace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_VirtualAddressSpace)).call(tmp);
        }
    }
}

impl __Cr_unique_ptr_SharedMemory_191dd {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut SharedMemory) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const __Cr_default_delete_SharedMemory_2a423)).call(tmp);
        }
    }
}

impl __Cr_unique_ptr_SharedMemoryMapping_8d999 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut SharedMemoryMapping) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const __Cr_default_delete_SharedMemoryMapping_fc002)).call(tmp);
        }
    }
}

impl unique_ptr_SyncPointState {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut SynchronizationPointSupport_SyncPointState) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_SyncPointState)).call(tmp);
        }
    }
}

// Bounds checking in unique_ptr<T[]>
// ==================================
//
// We provide some helper classes that allow bounds checking when accessing a unique_ptr<T[]>.
// There are a few cases where bounds checking can be implemented:
//
// 1. When an array cookie exists at the beginning of the array allocation, we are
//    able to reuse that cookie to extract the size of the array and perform bounds checking.
//    An array cookie is a size inserted at the beginning of the allocation by the compiler.
//    That size is inserted implicitly when doing `new T[n]` in some cases (as of writing this
//    exactly when the array elements are not trivially destructible), and its main purpose is
//    to allow the runtime to destroy the `n` array elements when doing `delete[] array`.
//    When we are able to use array cookies, we reuse information already available in the
//    current runtime, so bounds checking does not require changing libc++'s ABI.
//
//    However, note that we cannot assume the presence of an array cookie when a custom deleter
//    is used, because the unique_ptr could have been created from an allocation that wasn't
//    obtained via `new T[n]` (since it may not be deleted with `delete[] arr`).
//
// 2. When the "bounded unique_ptr" ABI configuration (controlled by `_LIBCPP_ABI_BOUNDED_UNIQUE_PTR`)
//    is enabled, we store the size of the allocation (when it is known) so we can check it when
//    indexing into the `unique_ptr`. That changes the layout of `std::unique_ptr<T[]>`, which is
//    an ABI break from the default configuration.
//
//    Note that even under this ABI configuration, we can't always know the size of the unique_ptr.
//    Indeed, the size of the allocation can only be known when the unique_ptr is created via
//    make_unique or a similar API. For example, it can't be known when constructed from an arbitrary
//    pointer, in which case we are not able to check the bounds on access:
//
//      unique_ptr<T[], MyDeleter> ptr(new T[3]);
//
//    When we don't know the size of the allocation via the API used to create the unique_ptr, we
//    try to fall back to using an array cookie when available.
//
//    Finally, note that when this ABI configuration is enabled, we have no choice but to always
//    make space for the size to be stored in the unique_ptr. Indeed, while we might want to avoid
//    storing the size when an array cookie is available, knowing whether an array cookie is available
//    requires the type stored in the unique_ptr to be complete, while unique_ptr can normally
//    accommodate incomplete types.
//
// (1) Implementation where we rely on the array cookie to know the size of the allocation, if
//     an array cookie exists.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unique_ptr_array_bounds_stateless {
    pub _empty: u8,
}

impl __unique_ptr_array_bounds_stateless {
    #[inline]
    pub unsafe fn new(p1: usize) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn __in_bounds_4d47(self, p1: *mut *mut __hash_node_base_9383, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_d173(
        self,
        p1: *mut *mut __hash_node_base___hash_node_usize_void_ptr_ptr,
        p2: usize,
    ) -> bool {
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_i8_array {
    pub __ptr_: *mut i8,
}

impl rt::Destroy for unique_ptr_i8_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_i8_array) { unique_ptr_i8_array::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_d3c8 {
    pub __ptr_: *mut *mut __hash_node_base_db03,
    pub __deleter_: __bucket_list_deallocator_fb24,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ff13 {
    pub __ptr_: *mut *mut __hash_node_base_5e66,
    pub __deleter_: __bucket_list_deallocator_b6cf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_4f2c {
    pub __ptr_: *mut *mut __hash_node_base_9383,
    pub __deleter_: __bucket_list_deallocator_6f60,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_f517 {
    pub __ptr_: *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr,
    pub __deleter_: __bucket_list_deallocator_0095,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_fd02 {
    pub __ptr_: *mut *mut __hash_node_base___hash_node_usize_void_ptr_ptr,
    pub __deleter_: __bucket_list_deallocator_5add,
}

impl unique_ptr_4f2c {
    #[inline]
    pub unsafe fn new_23e5() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_9383>(),
            __deleter_: __bucket_list_deallocator_6f60::__Cr_new_0783b(),
        }
    }
}

impl unique_ptr_fd02 {
    #[inline]
    pub unsafe fn new_8501() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base___hash_node_usize_void_ptr_ptr>(),
            __deleter_: __bucket_list_deallocator_5add::new(),
        }
    }
}

impl unique_ptr_i8_array {
    // Private constructor used by make_unique & friends to pass the size that was allocated
    #[inline]
    pub unsafe fn new_faa5(p1: __private_constructor_tag, __ptr: *mut i8, __size: usize) -> Self {
        let this = Self { __ptr_: __ptr };
        _ = __unique_ptr_array_bounds_stateless::new(__size);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_d3c8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_4f2c {
    #[inline]
    pub unsafe fn __Cr_dtor_4f6bf(this: *mut Self) {
        Self::__Cr_reset_mutrtcvoid_92ad5(this, std::ptr::null_mut::<rt::c_void>());
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e41bf(this: *mut Self) {
        Self::__Cr_reset_mutrtcvoid_ed769(this, std::ptr::null_mut::<rt::c_void>());
    }
}

impl unique_ptr_f517 {
    #[inline]
    pub unsafe fn __Cr_dtor_3ef55(this: *mut Self) {
        Self::__Cr_reset_mutrtcvoid_6a803(this, std::ptr::null_mut::<rt::c_void>());
    }
}

impl unique_ptr_fd02 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_4f2c {
    #[inline]
    pub unsafe fn __Cr_op_index_usize_const_9336c(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_9383 {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_4d47(__to_address_e366((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_fd02 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base___hash_node_usize_void_ptr_ptr {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_d173(__to_address_8637((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_i8_array {
    #[inline]
    pub unsafe fn get(self) -> *mut i8 { self.__ptr_ }
}

impl unique_ptr_4f2c {
    #[inline]
    pub unsafe fn __Cr_get_deleter_f11d7(this: *mut Self) -> *mut __bucket_list_deallocator_6f60 {
        &raw mut (*this).__deleter_
    }
}

impl unique_ptr_fd02 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_5add { &raw mut (*this).__deleter_ }
}

impl unique_ptr_4f2c {
    #[inline]
    pub unsafe fn __Cr_get_deleter_const_e8595(this: *const Self) -> *const __bucket_list_deallocator_6f60 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_fd02 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_5add {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_4f2c {
    #[inline]
    pub unsafe fn reset_1e7b(this: *mut Self, __ptr: *mut *mut __hash_node_base_9383) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_6f60::__Cr_call___hash_node_base_9383_ptr_ptr_ae64c(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_fd02 {
    #[inline]
    pub unsafe fn reset_08d5(this: *mut Self, __ptr: *mut *mut __hash_node_base___hash_node_usize_void_ptr_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_5add::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_i8_array {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<i8>();
        if !tmp.is_null() {
            (*(this as *const default_delete_i8_array)).call_i8_0(tmp);
        }
    }
}

impl unique_ptr_d3c8 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_db03>();
        if !tmp.is_null() {
            __bucket_list_deallocator_fb24::__Cr_call___hash_node_base_db03_ptr_ptr_6c04b(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_4f2c {
    #[inline]
    pub unsafe fn __Cr_reset_mutrtcvoid_92ad5(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_9383>();
        if !tmp.is_null() {
            __bucket_list_deallocator_6f60::__Cr_call___hash_node_base_9383_ptr_ptr_ae64c(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_mutrtcvoid_ed769(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_9383>();
        if !tmp.is_null() {
            __bucket_list_deallocator_6f60::__Cr_call___hash_node_base_9383_ptr_ptr_d6905(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_f517 {
    #[inline]
    pub unsafe fn __Cr_reset_mutrtcvoid_6a803(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base___hash_node_string_void_ptr_ptr>();
        if !tmp.is_null() {
            __bucket_list_deallocator_0095::__Cr_call___hash_node_base___hash_node_string_void_ptr_pt_5d552(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_fd02 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base___hash_node_usize_void_ptr_ptr>();
        if !tmp.is_null() {
            __bucket_list_deallocator_5add::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

#[inline]
pub unsafe fn op_eq_Payloads_default_delete_Payloads(__x: unique_ptr_Payloads, p2: *mut rt::c_void) -> bool {
    !__x.to_bool()
}

#[inline]
pub unsafe fn op_eq_Rep_default_delete_Rep(__x: unique_ptr_Rep, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn make_unique_Payloads_0() -> unique_ptr_Payloads {
    unique_ptr_Payloads::new_default_delete_Payloads_0_Payloads_ptr(rt::new_at(
        rt::operator_new(size_of::<Payloads>()) as *mut Payloads,
        Payloads::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_Payloads_Payloads_ref_0(__args: *mut Payloads) -> unique_ptr_Payloads {
    let p_1 = rt::operator_new(size_of::<Payloads>()) as *mut Payloads;
    Payloads::ctor(p_1, __args);
    unique_ptr_Payloads::new_default_delete_Payloads_0_Payloads_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_Rep_Status_0(__args: *mut Status) -> unique_ptr_Rep {
    let p_1 = rt::operator_new(size_of::<StatusBuilder_Rep>()) as *mut StatusBuilder_Rep;
    StatusBuilder_Rep::absl_ctor_Status_ref_eebd6(p_1, __args);
    unique_ptr_Rep::new_default_delete_Rep_0_Rep_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_Rep_Rep_ref_0(__args: *mut StatusBuilder_Rep) -> unique_ptr_Rep {
    let p_1 = rt::operator_new(size_of::<StatusBuilder_Rep>()) as *mut StatusBuilder_Rep;
    StatusBuilder_Rep::ctor(p_1, __args);
    unique_ptr_Rep::new_default_delete_Rep_0_Rep_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_vector_MemoryRegion_0() -> unique_ptr_vector_MemoryRegion {
    unique_ptr_vector_MemoryRegion::new_249b(rt::new_at(
        rt::operator_new(size_of::<vector_MemoryRegion>()) as *mut vector_MemoryRegion,
        vector_MemoryRegion::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_SharedMemory_e8fb(
    __args: *mut PageAllocator,
    __args_2: *mut rt::c_void,
    __args_3: usize,
) -> __Cr_unique_ptr_SharedMemory_191dd {
    __Cr_unique_ptr_SharedMemory_191dd::new_default_delete_SharedMemory_0(rt::new_at(
        rt::operator_new(size_of::<SharedMemory>()) as *mut SharedMemory,
        SharedMemory::new(__args, __args_2, __args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_f549(
    __args: *mut PageAllocator,
    __args_2: *mut rt::c_void,
    __args_3: usize,
) -> __Cr_unique_ptr_SharedMemoryMapping_8d999 {
    __Cr_unique_ptr_SharedMemoryMapping_8d999::new_cacb(rt::new_at(
        rt::operator_new(size_of::<SharedMemoryMapping>()) as *mut SharedMemoryMapping,
        SharedMemoryMapping::new(__args, __args_2, __args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_SyncPointState_0() -> unique_ptr_SyncPointState {
    let p_1 = rt::operator_new(size_of::<SynchronizationPointSupport_SyncPointState>())
        as *mut SynchronizationPointSupport_SyncPointState;
    *p_1 = rt::zeroed!(SynchronizationPointSupport_SyncPointState);
    SynchronizationPointSupport_SyncPointState::ctor(p_1);
    unique_ptr_SyncPointState::new_default_delete_SyncPointState_0_SyncPointState_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_i8_array_0(__n: usize) -> unique_ptr_i8_array {
    let p_1 = rt::operator_new(rt::array_size::<i8>(__n, 0)) as *mut i8;
    p_1.write_bytes(0, __n);
    unique_ptr_i8_array::new_faa5(rt::zeroed!(__private_constructor_tag), p_1, __n)
}
