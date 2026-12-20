// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/shared_ptr.h

use crate::imports::{__Cr_dtor_ae4bc, __Cr_lock_ee4ed, __get_deleter, __release_weak};
use crate::include::v8_array_buffer::{ArrayBuffer_Allocator, BackingStore};
use crate::include::v8_isolate::{Isolate, IsolateGroup};
use crate::include::v8_metrics::Recorder;
use crate::include::v8_platform::{Allocator, TaskRunner};
use crate::lib::__memory::allocator::{allocator_string, allocator_usize};
use crate::lib::__memory::allocator_traits::{allocator_traits_allocator_string, allocator_traits_allocator_usize};
use crate::lib::__memory::shared_count::__shared_weak_count;
use crate::lib::__memory::shared_ptr::{
    __Cr_shared_ptr_Allocator_aebb4, __Cr_shared_ptr_Allocator_b4011, __Cr_shared_ptr_BackingStore_e6e27,
    __Cr_shared_ptr_Recorder_1edf9, __Cr_shared_ptr_Recorder_807f7, __shared_ptr_emplace_string_allocator_string,
    __shared_ptr_emplace_string_allocator_string_VTABLE, shared_ptr_CompilationResultResolver, shared_ptr_TaskRunner,
    shared_ptr_string,
};
use crate::lib::string::string;
use crate::lib::typeinfo::type_info;
use crate::src::copies::lib::__memory::allocation_guard::__allocation_guard_c650;
use crate::src::copies::lib::__memory::pointer_traits::__to_address_8f85;
use crate::src::copies::lib::__memory::unique_ptr::__Cr_unique_ptr_BackingStore_0847e;
use crate::src::copies::lib::__utility::swap::swap___shared_weak_count_ptr;
use crate::src::wasm::wasm_engine::CompilationResultResolver;
use crate::test_::cctest::copies::lib::__memory::allocation_guard::{
    __allocation_guard_1b79, __allocation_guard_79f8, __allocation_guard_aa61, __allocation_guard_af5b,
    __allocation_guard_ea07, __allocation_guard_feac,
};
use crate::test_::cctest::copies::lib::__memory::allocator::{
    __Cr_allocator_MockTaskRunner_7db93, __Cr_allocator_MockTaskRunner_d9ddb, allocator_1217, allocator_3a3d,
    allocator_52c1, allocator_62a5, allocator_7ea1, allocator_9cf5, allocator_BackingStore,
    allocator_CustomInSandboxAllocator, allocator_DummyAllocator, allocator_MetricsRecorder,
    allocator_NullptrAllocator, allocator_Resolver, allocator_b803, allocator_cd3f, allocator_db56,
};
use crate::test_::cctest::copies::lib::__memory::allocator_traits::{
    allocator_traits_47e2, allocator_traits_5254, allocator_traits_5296, allocator_traits_6125, allocator_traits_6389,
    allocator_traits_6b7a, allocator_traits_allocator_DummyAllocator, allocator_traits_allocator_MetricsRecorder,
    allocator_traits_allocator_NullptrAllocator, allocator_traits_allocator_Resolver, allocator_traits_d444,
};
use crate::test_::cctest::copies::lib::__memory::pointer_traits::{
    __to_address_04ce, __to_address_164f, __to_address_2467, __to_address_8836, __to_address_89f3, __to_address_e574,
    pointer_traits_58c0, pointer_traits_5e9e, pointer_traits_626f, pointer_traits_6fff, pointer_traits_7033,
    pointer_traits_8d42, pointer_traits_9923, pointer_traits_a3fd, pointer_traits_e9f9,
};
use crate::test_::cctest::copies::lib::__memory::unique_ptr::{
    __Cr_default_delete_MockTaskRunner_541c0, __Cr_default_delete_MockTaskRunner_98a9b,
    __Cr_unique_ptr_MockTaskRunner_4a30b, __Cr_unique_ptr_MockTaskRunner_b73b9,
};
use crate::test_::cctest::copies::lib::__utility::swap::{
    swap_BackingStore_ptr, swap_DummyAllocator_ptr, swap_NullptrAllocator_ptr,
};
use crate::test_::cctest::heap::heap_utils::MockTaskRunner;
use crate::test_::cctest::test_api::{
    CustomInSandboxAllocator, MetricsRecorder, TestWasmAbortStreamingAfterContextDisposal_Resolver,
};
use crate::test_::cctest::test_api_array_buffer::{DummyAllocator, NullptrAllocator};
use crate::test_::cctest::test_profile_generator::MockPlatform_MockTaskRunner;
use crate::test_::shared::copies::lib::__memory::unique_ptr::default_delete_BackingStore;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_BackingStore_ptr_55d8 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut BackingStore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_BackingStore_ptr_55d8_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_BackingStore_ptr_55d8),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_BackingStore_ptr_55d8),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_BackingStore_ptr_55d8),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_BackingStore_ptr_55d8, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_BackingStore_ptr_55d8),
}

unsafe extern "C" fn __shared_ptr_pointer_BackingStore_ptr_55d8_VTABLE_0(
    p0: *mut __shared_ptr_pointer_BackingStore_ptr_55d8,
) {
    __shared_ptr_pointer_BackingStore_ptr_55d8::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_BackingStore_ptr_55d8_VTABLE_1(
    p0: *mut __shared_ptr_pointer_BackingStore_ptr_55d8,
) {
    __shared_ptr_pointer_BackingStore_ptr_55d8::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_BackingStore_ptr_55d8_VTABLE_2(
    p0: *mut __shared_ptr_pointer_BackingStore_ptr_55d8,
) {
    __shared_ptr_pointer_BackingStore_ptr_55d8::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_BackingStore_ptr_55d8_VTABLE_3(
    p0: *const __shared_ptr_pointer_BackingStore_ptr_55d8,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_BackingStore_ptr_55d8_VTABLE_4(
    p0: *mut __shared_ptr_pointer_BackingStore_ptr_55d8,
) {
    __shared_ptr_pointer_BackingStore_ptr_55d8::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_BackingStore_ptr_55d8_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_BackingStore_ptr_55d8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_BackingStore_ptr_55d8_vtable {
        destroy: __shared_ptr_pointer_BackingStore_ptr_55d8_VTABLE_0,
        delete: __shared_ptr_pointer_BackingStore_ptr_55d8_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_BackingStore_ptr_55d8_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_BackingStore_ptr_55d8_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_BackingStore_ptr_55d8_VTABLE_4,
    },
},));

impl __shared_ptr_pointer_BackingStore_ptr_55d8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_20c1 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut MockTaskRunner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_20c1_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_20c1),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_20c1),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_20c1),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_20c1, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_20c1),
}

unsafe extern "C" fn __shared_ptr_pointer_20c1_VTABLE_0(p0: *mut __shared_ptr_pointer_20c1) {
    __shared_ptr_pointer_20c1::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_20c1_VTABLE_1(p0: *mut __shared_ptr_pointer_20c1) {
    __shared_ptr_pointer_20c1::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_20c1_VTABLE_2(p0: *mut __shared_ptr_pointer_20c1) {
    __shared_ptr_pointer_20c1::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_20c1_VTABLE_3(
    p0: *const __shared_ptr_pointer_20c1,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_20c1_VTABLE_4(p0: *mut __shared_ptr_pointer_20c1) {
    __shared_ptr_pointer_20c1::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_20c1_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_20c1_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_20c1_vtable {
            destroy: __shared_ptr_pointer_20c1_VTABLE_0,
            delete: __shared_ptr_pointer_20c1_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_20c1_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_20c1_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_20c1_VTABLE_4,
        },
    },));

impl __shared_ptr_pointer_20c1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_e4e3 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut MockPlatform_MockTaskRunner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_e4e3_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_e4e3),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_e4e3),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_e4e3),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_e4e3, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_e4e3),
}

unsafe extern "C" fn __shared_ptr_pointer_e4e3_VTABLE_0(p0: *mut __shared_ptr_pointer_e4e3) {
    __shared_ptr_pointer_e4e3::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_e4e3_VTABLE_1(p0: *mut __shared_ptr_pointer_e4e3) {
    __shared_ptr_pointer_e4e3::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_e4e3_VTABLE_2(p0: *mut __shared_ptr_pointer_e4e3) {
    __shared_ptr_pointer_e4e3::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_e4e3_VTABLE_3(
    p0: *const __shared_ptr_pointer_e4e3,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_e4e3_VTABLE_4(p0: *mut __shared_ptr_pointer_e4e3) {
    __shared_ptr_pointer_e4e3::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_e4e3_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_e4e3_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_e4e3_vtable {
            destroy: __shared_ptr_pointer_e4e3_VTABLE_0,
            delete: __shared_ptr_pointer_e4e3_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_e4e3_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_e4e3_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_e4e3_VTABLE_4,
        },
    },));

impl __shared_ptr_pointer_e4e3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

impl __shared_ptr_pointer_BackingStore_ptr_55d8 {
    #[inline]
    pub unsafe fn new(__p: *mut BackingStore, __d: default_delete_BackingStore, __a: allocator_BackingStore) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr =
            &raw const __shared_ptr_pointer_BackingStore_ptr_55d8_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_20c1 {
    #[inline]
    pub unsafe fn new(
        __p: *mut MockTaskRunner,
        __d: __Cr_shared_ptr_MockTaskRunner___shared_ptr_default_delete_MockTaskRunner_MockTaskRunner_ecb57,
        __a: __Cr_allocator_MockTaskRunner_d9ddb,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_20c1_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_e4e3 {
    #[inline]
    pub unsafe fn new(
        __p: *mut MockPlatform_MockTaskRunner,
        __d: __Cr_shared_ptr_MockTaskRunner___shared_ptr_default_delete_MockTaskRunner_MockTaskRunner_ab770,
        __a: __Cr_allocator_MockTaskRunner_7db93,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_e4e3_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_BackingStore_ptr_55d8 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_BackingStore)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_20c1 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_MockTaskRunner_98a9b)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_e4e3 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_MockTaskRunner_541c0)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_BackingStore_ptr_55d8 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_1217::new_BackingStore(*(this as *mut allocator_BackingStore));
        allocator_1217::deallocate(&raw mut a, pointer_traits_e9f9::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_20c1 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_9cf5::new_MockTaskRunner(*(this as *mut __Cr_allocator_MockTaskRunner_d9ddb));
        allocator_9cf5::deallocate(&raw mut a, pointer_traits_6fff::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_e4e3 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_52c1::new_MockTaskRunner(*(this as *mut __Cr_allocator_MockTaskRunner_7db93));
        allocator_52c1::deallocate(&raw mut a, pointer_traits_5e9e::pointer_to(this), 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_MetricsRecorder_fc58 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 40],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_MetricsRecorder_fc58_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_MetricsRecorder_fc58),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_MetricsRecorder_fc58),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_MetricsRecorder_fc58),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_MetricsRecorder_fc58, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_MetricsRecorder_fc58),
}

unsafe extern "C" fn __shared_ptr_emplace_MetricsRecorder_fc58_VTABLE_0(
    p0: *mut __shared_ptr_emplace_MetricsRecorder_fc58,
) {
    __shared_ptr_emplace_MetricsRecorder_fc58::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MetricsRecorder_fc58_VTABLE_1(
    p0: *mut __shared_ptr_emplace_MetricsRecorder_fc58,
) {
    __shared_ptr_emplace_MetricsRecorder_fc58::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_MetricsRecorder_fc58_VTABLE_2(
    p0: *mut __shared_ptr_emplace_MetricsRecorder_fc58,
) {
    __shared_ptr_emplace_MetricsRecorder_fc58::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MetricsRecorder_fc58_VTABLE_3(
    p0: *const __shared_ptr_emplace_MetricsRecorder_fc58,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_MetricsRecorder_fc58_VTABLE_4(
    p0: *mut __shared_ptr_emplace_MetricsRecorder_fc58,
) {
    __shared_ptr_emplace_MetricsRecorder_fc58::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_emplace_MetricsRecorder_fc58_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_MetricsRecorder_fc58_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_MetricsRecorder_fc58_vtable {
        destroy: __shared_ptr_emplace_MetricsRecorder_fc58_VTABLE_0,
        delete: __shared_ptr_emplace_MetricsRecorder_fc58_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_MetricsRecorder_fc58_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_MetricsRecorder_fc58_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_MetricsRecorder_fc58_VTABLE_4,
    },
},));

impl __shared_ptr_emplace_MetricsRecorder_fc58 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_e341 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 24],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_e341_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_e341),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_e341),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_e341),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_e341, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_e341),
}

unsafe extern "C" fn __shared_ptr_emplace_e341_VTABLE_0(p0: *mut __shared_ptr_emplace_e341) {
    __shared_ptr_emplace_e341::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_e341_VTABLE_1(p0: *mut __shared_ptr_emplace_e341) {
    __shared_ptr_emplace_e341::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_e341_VTABLE_2(p0: *mut __shared_ptr_emplace_e341) {
    __shared_ptr_emplace_e341::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_e341_VTABLE_3(
    p0: *const __shared_ptr_emplace_e341,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_e341_VTABLE_4(p0: *mut __shared_ptr_emplace_e341) {
    __shared_ptr_emplace_e341::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_emplace_e341_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_e341_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_e341_vtable {
            destroy: __shared_ptr_emplace_e341_VTABLE_0,
            delete: __shared_ptr_emplace_e341_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_e341_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_e341_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_e341_VTABLE_4,
        },
    },));

impl __shared_ptr_emplace_e341 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_DummyAllocator_319b {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 24],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_DummyAllocator_319b_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_DummyAllocator_319b),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_DummyAllocator_319b),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_DummyAllocator_319b),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_DummyAllocator_319b, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_DummyAllocator_319b),
}

unsafe extern "C" fn __shared_ptr_emplace_DummyAllocator_319b_VTABLE_0(
    p0: *mut __shared_ptr_emplace_DummyAllocator_319b,
) {
    __shared_ptr_emplace_DummyAllocator_319b::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_DummyAllocator_319b_VTABLE_1(
    p0: *mut __shared_ptr_emplace_DummyAllocator_319b,
) {
    __shared_ptr_emplace_DummyAllocator_319b::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_DummyAllocator_319b_VTABLE_2(
    p0: *mut __shared_ptr_emplace_DummyAllocator_319b,
) {
    __shared_ptr_emplace_DummyAllocator_319b::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_DummyAllocator_319b_VTABLE_3(
    p0: *const __shared_ptr_emplace_DummyAllocator_319b,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_DummyAllocator_319b_VTABLE_4(
    p0: *mut __shared_ptr_emplace_DummyAllocator_319b,
) {
    __shared_ptr_emplace_DummyAllocator_319b::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_emplace_DummyAllocator_319b_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_DummyAllocator_319b_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_DummyAllocator_319b_vtable {
        destroy: __shared_ptr_emplace_DummyAllocator_319b_VTABLE_0,
        delete: __shared_ptr_emplace_DummyAllocator_319b_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_DummyAllocator_319b_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_DummyAllocator_319b_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_DummyAllocator_319b_VTABLE_4,
    },
},));

impl __shared_ptr_emplace_DummyAllocator_319b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_NullptrAllocator_99a0 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_NullptrAllocator_99a0_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_NullptrAllocator_99a0),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_NullptrAllocator_99a0),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_NullptrAllocator_99a0),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_NullptrAllocator_99a0, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_NullptrAllocator_99a0),
}

unsafe extern "C" fn __shared_ptr_emplace_NullptrAllocator_99a0_VTABLE_0(
    p0: *mut __shared_ptr_emplace_NullptrAllocator_99a0,
) {
    __shared_ptr_emplace_NullptrAllocator_99a0::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_NullptrAllocator_99a0_VTABLE_1(
    p0: *mut __shared_ptr_emplace_NullptrAllocator_99a0,
) {
    __shared_ptr_emplace_NullptrAllocator_99a0::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_NullptrAllocator_99a0_VTABLE_2(
    p0: *mut __shared_ptr_emplace_NullptrAllocator_99a0,
) {
    __shared_ptr_emplace_NullptrAllocator_99a0::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_NullptrAllocator_99a0_VTABLE_3(
    p0: *const __shared_ptr_emplace_NullptrAllocator_99a0,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_NullptrAllocator_99a0_VTABLE_4(
    p0: *mut __shared_ptr_emplace_NullptrAllocator_99a0,
) {
    __shared_ptr_emplace_NullptrAllocator_99a0::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_emplace_NullptrAllocator_99a0_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_NullptrAllocator_99a0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_NullptrAllocator_99a0_vtable {
        destroy: __shared_ptr_emplace_NullptrAllocator_99a0_VTABLE_0,
        delete: __shared_ptr_emplace_NullptrAllocator_99a0_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_NullptrAllocator_99a0_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_NullptrAllocator_99a0_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_NullptrAllocator_99a0_VTABLE_4,
    },
},));

impl __shared_ptr_emplace_NullptrAllocator_99a0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_Resolver_allocator_Resolver {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_Resolver_allocator_Resolver_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_Resolver_allocator_Resolver),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_Resolver_allocator_Resolver),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_Resolver_allocator_Resolver),
    pub __get_deleter: unsafe extern "C" fn(
        *const __shared_ptr_emplace_Resolver_allocator_Resolver,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_Resolver_allocator_Resolver),
}

unsafe extern "C" fn __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_0(
    p0: *mut __shared_ptr_emplace_Resolver_allocator_Resolver,
) {
    __shared_ptr_emplace_Resolver_allocator_Resolver::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_1(
    p0: *mut __shared_ptr_emplace_Resolver_allocator_Resolver,
) {
    __shared_ptr_emplace_Resolver_allocator_Resolver::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_2(
    p0: *mut __shared_ptr_emplace_Resolver_allocator_Resolver,
) {
    __shared_ptr_emplace_Resolver_allocator_Resolver::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_3(
    p0: *const __shared_ptr_emplace_Resolver_allocator_Resolver,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_4(
    p0: *mut __shared_ptr_emplace_Resolver_allocator_Resolver,
) {
    __shared_ptr_emplace_Resolver_allocator_Resolver::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_Resolver_allocator_Resolver_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_Resolver_allocator_Resolver_vtable {
        destroy: __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_0,
        delete: __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_4,
    },
},));

impl __shared_ptr_emplace_Resolver_allocator_Resolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_usize_allocator_usize {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_usize_allocator_usize_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_usize_allocator_usize),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_usize_allocator_usize),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_usize_allocator_usize),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_usize_allocator_usize, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_usize_allocator_usize),
}

unsafe extern "C" fn __shared_ptr_emplace_usize_allocator_usize_VTABLE_0(
    p0: *mut __shared_ptr_emplace_usize_allocator_usize,
) {
    __shared_ptr_emplace_usize_allocator_usize::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_usize_allocator_usize_VTABLE_1(
    p0: *mut __shared_ptr_emplace_usize_allocator_usize,
) {
    __shared_ptr_emplace_usize_allocator_usize::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_usize_allocator_usize_VTABLE_2(
    p0: *mut __shared_ptr_emplace_usize_allocator_usize,
) {
    __shared_ptr_emplace_usize_allocator_usize::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_usize_allocator_usize_VTABLE_3(
    p0: *const __shared_ptr_emplace_usize_allocator_usize,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_usize_allocator_usize_VTABLE_4(
    p0: *mut __shared_ptr_emplace_usize_allocator_usize,
) {
    __shared_ptr_emplace_usize_allocator_usize::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_emplace_usize_allocator_usize_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_usize_allocator_usize_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_usize_allocator_usize_vtable {
        destroy: __shared_ptr_emplace_usize_allocator_usize_VTABLE_0,
        delete: __shared_ptr_emplace_usize_allocator_usize_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_usize_allocator_usize_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_usize_allocator_usize_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_usize_allocator_usize_VTABLE_4,
    },
},));

impl __shared_ptr_emplace_usize_allocator_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

impl __shared_ptr_emplace_MetricsRecorder_fc58 {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr_ref(this: *mut Self, __a: allocator_MetricsRecorder, __args: *mut Isolate) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_MetricsRecorder_fc58_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_MetricsRecorder::construct_MetricsRecorder_aecb(
            *(this as *mut allocator_MetricsRecorder),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_e341 {
    #[inline]
    pub unsafe fn ctor_IsolateGroup_ref(
        this: *mut Self,
        __a: allocator_CustomInSandboxAllocator,
        __args: *mut IsolateGroup,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_e341_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_6b7a::construct_1f81(
            *(this as *mut allocator_CustomInSandboxAllocator),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_DummyAllocator_319b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: allocator_DummyAllocator) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_DummyAllocator_319b_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_DummyAllocator::construct_DummyAllocator_0(
            *(this as *mut allocator_DummyAllocator),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_NullptrAllocator_99a0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: allocator_NullptrAllocator) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_NullptrAllocator_99a0_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_NullptrAllocator::construct_NullptrAllocator_0(
            *(this as *mut allocator_NullptrAllocator),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_Resolver_allocator_Resolver {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: allocator_Resolver) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_Resolver::construct_Resolver_0(
            *(this as *mut allocator_Resolver),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_allocator_string_i8_array_ref_136_aaadc(
        this: *mut Self,
        __a: allocator_string,
        __args: *const [i8; 16],
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_string_allocator_string_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_string::__Cr_construct_string_i8_array_ref_0_allocator_string_ref_string_ptr_i8_array_ref_36_1b76e(*(this as *mut allocator_string), Self::__get_elem(this), __args);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_allocator_string_i8_array_ref_136_11d07(
        this: *mut Self,
        __a: allocator_string,
        __args: *const [i8; 22],
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_string_allocator_string_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_string::__Cr_construct_string_i8_array_ref_0_allocator_string_ref_string_ptr_i8_array_ref_36_97cb6(*(this as *mut allocator_string), Self::__get_elem(this), __args);
    }
}

impl __shared_ptr_emplace_usize_allocator_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: allocator_usize) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_usize_allocator_usize_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_usize::construct_usize_0(*(this as *mut allocator_usize), Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace_MetricsRecorder_fc58 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut MetricsRecorder {
        &raw mut (*this).__buffer_ as *mut MetricsRecorder
    }
}

impl __shared_ptr_emplace_e341 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut CustomInSandboxAllocator {
        &raw mut (*this).__buffer_ as *mut CustomInSandboxAllocator
    }
}

impl __shared_ptr_emplace_DummyAllocator_319b {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut DummyAllocator {
        &raw mut (*this).__buffer_ as *mut DummyAllocator
    }
}

impl __shared_ptr_emplace_NullptrAllocator_99a0 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut NullptrAllocator {
        &raw mut (*this).__buffer_ as *mut NullptrAllocator
    }
}

impl __shared_ptr_emplace_Resolver_allocator_Resolver {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut TestWasmAbortStreamingAfterContextDisposal_Resolver {
        &raw mut (*this).__buffer_ as *mut TestWasmAbortStreamingAfterContextDisposal_Resolver
    }
}

impl __shared_ptr_emplace_usize_allocator_usize {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut usize { &raw mut (*this).__buffer_ as *mut usize }
}

impl __shared_ptr_emplace_MetricsRecorder_fc58 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_MetricsRecorder::destroy_MetricsRecorder_0(
            *(this as *mut allocator_MetricsRecorder),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_e341 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_6b7a::destroy_CustomInSandboxAllocator_0(
            *(this as *mut allocator_CustomInSandboxAllocator),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_DummyAllocator_319b {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_DummyAllocator::destroy_DummyAllocator_0(
            *(this as *mut allocator_DummyAllocator),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_NullptrAllocator_99a0 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __shared_ptr_emplace_Resolver_allocator_Resolver {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __shared_ptr_emplace_usize_allocator_usize {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __shared_ptr_emplace_MetricsRecorder_fc58 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_7ea1::new_MetricsRecorder(*(this as *mut allocator_MetricsRecorder));
        allocator_traits_6125::deallocate(&raw mut tmp, pointer_traits_8d42::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_e341 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_b803::new_CustomInSandboxAllocator(*(this as *mut allocator_CustomInSandboxAllocator));
        allocator_traits_d444::deallocate(&raw mut tmp, pointer_traits_626f::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_DummyAllocator_319b {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_cd3f::new_DummyAllocator(*(this as *mut allocator_DummyAllocator));
        allocator_traits_6389::deallocate(&raw mut tmp, pointer_traits_9923::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_NullptrAllocator_99a0 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_3a3d::new_NullptrAllocator(*(this as *mut allocator_NullptrAllocator));
        allocator_traits_5254::deallocate(&raw mut tmp, pointer_traits_7033::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_Resolver_allocator_Resolver {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_62a5::new_Resolver(*(this as *mut allocator_Resolver));
        allocator_traits_5296::deallocate(&raw mut tmp, pointer_traits_58c0::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_usize_allocator_usize {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_db56::new_usize(*(this as *mut allocator_usize));
        allocator_traits_47e2::deallocate(&raw mut tmp, pointer_traits_a3fd::pointer_to(this), 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_MetricsRecorder {
    pub __ptr_: *mut MetricsRecorder,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_MetricsRecorder {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_MetricsRecorder) { shared_ptr_MetricsRecorder::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_CustomInSandboxAllocator {
    pub __ptr_: *mut CustomInSandboxAllocator,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_CustomInSandboxAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_CustomInSandboxAllocator) {
        shared_ptr_CustomInSandboxAllocator::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_DummyAllocator {
    pub __ptr_: *mut DummyAllocator,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_DummyAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_DummyAllocator) { shared_ptr_DummyAllocator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_NullptrAllocator {
    pub __ptr_: *mut NullptrAllocator,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_NullptrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_NullptrAllocator) { shared_ptr_NullptrAllocator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_Resolver {
    pub __ptr_: *mut TestWasmAbortStreamingAfterContextDisposal_Resolver,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_Resolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_Resolver) { shared_ptr_Resolver::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_usize {
    pub __ptr_: *mut usize,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_usize) { shared_ptr_usize::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_MockTaskRunner_345f9 {
    pub __ptr_: *mut MockTaskRunner,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_MockTaskRunner_cbfce {
    pub __ptr_: *mut MockPlatform_MockTaskRunner,
    pub __cntrl_: *mut __shared_weak_count,
}

impl shared_ptr_MetricsRecorder {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<MetricsRecorder>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_CustomInSandboxAllocator {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<CustomInSandboxAllocator>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_DummyAllocator {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<DummyAllocator>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_NullptrAllocator {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<NullptrAllocator>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_Resolver {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<TestWasmAbortStreamingAfterContextDisposal_Resolver>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_usize {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<usize>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl __Cr_shared_ptr_BackingStore_e6e27 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<BackingStore>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_usize {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<usize>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl __Cr_shared_ptr_MockTaskRunner_345f9 {
    #[inline]
    pub unsafe fn new_MockTaskRunner_0(__p: *mut MockTaskRunner) -> Self {
        let mut hold = __Cr_unique_ptr_MockTaskRunner_4a30b::new_default_delete_MockTaskRunner_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_20c1>()) as *mut __shared_ptr_pointer_20c1,
                __shared_ptr_pointer_20c1::new(
                    __p,
                    rt::zeroed!(
                        __Cr_shared_ptr_MockTaskRunner___shared_ptr_default_delete_MockTaskRunner_MockTaskRunner_ecb57
                    ),
                    rt::zeroed!(__Cr_allocator_MockTaskRunner_d9ddb),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_MockTaskRunner_4a30b::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_MockTaskRunner_cbfce {
    #[inline]
    pub unsafe fn new_MockTaskRunner_0(__p: *mut MockPlatform_MockTaskRunner) -> Self {
        let mut hold = __Cr_unique_ptr_MockTaskRunner_b73b9::new_default_delete_MockTaskRunner_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_e4e3>()) as *mut __shared_ptr_pointer_e4e3,
                __shared_ptr_pointer_e4e3::new(
                    __p,
                    rt::zeroed!(
                        __Cr_shared_ptr_MockTaskRunner___shared_ptr_default_delete_MockTaskRunner_MockTaskRunner_ab770
                    ),
                    rt::zeroed!(__Cr_allocator_MockTaskRunner_7db93),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_MockTaskRunner_b73b9::release(&raw mut hold);
        this
    }
}

impl shared_ptr_string {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_string_ref_7bded(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_usize {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_usize_ref_71416(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Allocator_aebb4 {
    #[inline]
    pub unsafe fn new_CustomInSandboxAllocator_0(__r: shared_ptr_CustomInSandboxAllocator) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut Allocator, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Allocator_b4011 {
    #[inline]
    pub unsafe fn new_DummyAllocator_0(__r: shared_ptr_DummyAllocator) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut ArrayBuffer_Allocator, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }

    #[inline]
    pub unsafe fn new_NullptrAllocator_0(__r: shared_ptr_NullptrAllocator) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut ArrayBuffer_Allocator, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_TaskRunner {
    #[inline]
    pub unsafe fn __Cr_new_MockTaskRunner_0_shared_ptr_MockTaskRunner_ref_407_8daa0(
        __r: __Cr_shared_ptr_MockTaskRunner_345f9,
    ) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut TaskRunner, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_MockTaskRunner_0_shared_ptr_MockTaskRunner_ref_407_144d8(
        __r: __Cr_shared_ptr_MockTaskRunner_cbfce,
    ) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut TaskRunner, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Recorder_1edf9 {
    #[inline]
    pub unsafe fn __Cr_new_MetricsRecorder_0_shared_ptr_MetricsRecorder_ref_407_58e76(
        __r: shared_ptr_MetricsRecorder,
    ) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut Recorder, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_string {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_string_ref_654b5(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<string>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_usize {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_usize_ref_7c0d5(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<usize>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_CompilationResultResolver {
    #[inline]
    pub unsafe fn new_Resolver_0_418(__r: *mut shared_ptr_Resolver) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_ as *mut CompilationResultResolver, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<TestWasmAbortStreamingAfterContextDisposal_Resolver>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_BackingStore_e6e27 {
    #[inline]
    pub unsafe fn new_BackingStore_1b9f(__r: *mut __Cr_unique_ptr_BackingStore_0847e) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_BackingStore_ptr_55d8>())
                    as *mut __shared_ptr_pointer_BackingStore_ptr_55d8,
                __shared_ptr_pointer_BackingStore_ptr_55d8::new(
                    (*__r).get(),
                    *__Cr_unique_ptr_BackingStore_0847e::get_deleter(__r),
                    rt::zeroed!(allocator_BackingStore),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_BackingStore_ptr_55d8>()
        } as *mut __shared_weak_count;
        __Cr_unique_ptr_BackingStore_0847e::release(__r);
        this
    }
}

impl shared_ptr_MetricsRecorder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_CustomInSandboxAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_DummyAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_NullptrAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_Resolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_MockTaskRunner_345f9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_MockTaskRunner_cbfce {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_Allocator_b4011 {
    #[inline]
    pub unsafe fn __Cr_op_assign_shared_ptr_Allocator_ref_2db9d(this: *mut Self, __r: Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_Allocator_ref_27440(__r)).0, this);
        this
    }

    #[inline]
    pub unsafe fn op_assign_DummyAllocator_0(this: *mut Self, __r: shared_ptr_DummyAllocator) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_DummyAllocator_0(__r)).0, this);
        this
    }

    #[inline]
    pub unsafe fn op_assign_NullptrAllocator_0(this: *mut Self, __r: shared_ptr_NullptrAllocator) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_NullptrAllocator_0(__r)).0, this);
        this
    }
}

impl __Cr_shared_ptr_BackingStore_e6e27 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_BackingStore_ref_6bc6e(__r)).0, this);
        this
    }

    #[inline]
    pub unsafe fn op_assign_BackingStore_b143(
        this: *mut Self,
        __r: *mut __Cr_unique_ptr_BackingStore_0847e,
    ) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_BackingStore_1b9f(__r)).0, this);
        this
    }
}

impl shared_ptr_DummyAllocator {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_DummyAllocator_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_NullptrAllocator {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_NullptrAllocator_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl __Cr_shared_ptr_BackingStore_e6e27 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_BackingStore_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_DummyAllocator {
    #[inline]
    pub unsafe fn reset(this: *mut Self) { Self::swap(&mut rt::scoped(Self::new()).0, this); }
}

impl shared_ptr_NullptrAllocator {
    #[inline]
    pub unsafe fn reset(this: *mut Self) { Self::swap(&mut rt::scoped(Self::new()).0, this); }
}

impl __Cr_shared_ptr_Allocator_b4011 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) { Self::swap(&mut rt::scoped(Self::new()).0, this); }
}

impl __Cr_shared_ptr_BackingStore_e6e27 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) { Self::swap(&mut rt::scoped(Self::new()).0, this); }
}

impl shared_ptr_string {
    #[inline]
    pub unsafe fn get(self) -> *mut string { self.__ptr_ }
}

impl shared_ptr_usize {
    #[inline]
    pub unsafe fn get(self) -> *mut usize { self.__ptr_ }
}

impl __Cr_shared_ptr_BackingStore_e6e27 {
    #[inline]
    pub unsafe fn get(self) -> *mut BackingStore { self.__ptr_ }
}

impl __Cr_shared_ptr_Recorder_807f7 {
    #[inline]
    pub unsafe fn get(self) -> *mut crate::src::logging::metrics::Recorder { self.__ptr_ }
}

impl shared_ptr_MetricsRecorder {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut MetricsRecorder { self.__ptr_ }
}

impl shared_ptr_CustomInSandboxAllocator {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut CustomInSandboxAllocator { self.__ptr_ }
}

impl shared_ptr_DummyAllocator {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut DummyAllocator { self.__ptr_ }
}

impl __Cr_shared_ptr_MockTaskRunner_345f9 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut MockTaskRunner { self.__ptr_ }
}

impl __Cr_shared_ptr_MockTaskRunner_cbfce {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut MockPlatform_MockTaskRunner { self.__ptr_ }
}

impl shared_ptr_usize {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl __Cr_shared_ptr_Recorder_807f7 {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_MetricsRecorder {
    #[inline]
    pub unsafe fn __create_with_control_block_MetricsRecorder_35fb(
        __p: *mut MetricsRecorder,
        __cntrl: *mut __shared_ptr_emplace_MetricsRecorder_fc58,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_CustomInSandboxAllocator {
    #[inline]
    pub unsafe fn __create_with_control_block_e09d(
        __p: *mut CustomInSandboxAllocator,
        __cntrl: *mut __shared_ptr_emplace_e341,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_DummyAllocator {
    #[inline]
    pub unsafe fn __create_with_control_block_DummyAllocator_70d3(
        __p: *mut DummyAllocator,
        __cntrl: *mut __shared_ptr_emplace_DummyAllocator_319b,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_NullptrAllocator {
    #[inline]
    pub unsafe fn __create_with_control_block_NullptrAllocator_5e26(
        __p: *mut NullptrAllocator,
        __cntrl: *mut __shared_ptr_emplace_NullptrAllocator_99a0,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_Resolver {
    #[inline]
    pub unsafe fn __create_with_control_block_Resolver_d2d0(
        __p: *mut TestWasmAbortStreamingAfterContextDisposal_Resolver,
        __cntrl: *mut __shared_ptr_emplace_Resolver_allocator_Resolver,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_usize {
    #[inline]
    pub unsafe fn __create_with_control_block_usize_388e(
        __p: *mut usize,
        __cntrl: *mut __shared_ptr_emplace_usize_allocator_usize,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_MockTaskRunner___shared_ptr_default_delete_MockTaskRunner_MockTaskRunner_ecb57 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_MockTaskRunner___shared_ptr_default_delete_MockTaskRunner_MockTaskRunner_ab770 {
    pub _empty: u8,
}

pub unsafe fn __allocate_shared_impl_0a35(
    __alloc: *const allocator_MetricsRecorder,
    __args: *mut *mut Isolate,
) -> shared_ptr_MetricsRecorder {
    let mut guard = rt::room!(__allocation_guard_aa61);
    __allocation_guard_aa61::ctor_allocator_MetricsRecorder(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_aa61::__get(&raw const guard);
    __shared_ptr_emplace_MetricsRecorder_fc58::ctor_Isolate_ptr_ref(p_1, *__alloc, *__args);
    p_1;
    let control_block = __allocation_guard_aa61::__release_ptr(&raw mut guard);
    shared_ptr_MetricsRecorder::__create_with_control_block_MetricsRecorder_35fb(
        __shared_ptr_emplace_MetricsRecorder_fc58::__get_elem(control_block),
        __to_address_e574(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_8719(
    __alloc: *const allocator_CustomInSandboxAllocator,
    __args: *mut IsolateGroup,
) -> shared_ptr_CustomInSandboxAllocator {
    let mut guard = rt::room!(__allocation_guard_feac);
    __allocation_guard_feac::ctor_b179(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_feac::__get(&raw const guard);
    __shared_ptr_emplace_e341::ctor_IsolateGroup_ref(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_feac::__release_ptr(&raw mut guard);
    shared_ptr_CustomInSandboxAllocator::__create_with_control_block_e09d(
        __shared_ptr_emplace_e341::__get_elem(control_block),
        __to_address_164f(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_6523(__alloc: *const allocator_DummyAllocator) -> shared_ptr_DummyAllocator {
    let mut guard = rt::room!(__allocation_guard_ea07);
    __allocation_guard_ea07::ctor_allocator_DummyAllocator(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_ea07::__get(&raw const guard);
    __shared_ptr_emplace_DummyAllocator_319b::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_ea07::__release_ptr(&raw mut guard);
    shared_ptr_DummyAllocator::__create_with_control_block_DummyAllocator_70d3(
        __shared_ptr_emplace_DummyAllocator_319b::__get_elem(control_block),
        __to_address_8836(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_413a(__alloc: *const allocator_NullptrAllocator) -> shared_ptr_NullptrAllocator {
    let mut guard = rt::room!(__allocation_guard_1b79);
    __allocation_guard_1b79::ctor_allocator_NullptrAllocator(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_1b79::__get(&raw const guard);
    __shared_ptr_emplace_NullptrAllocator_99a0::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_1b79::__release_ptr(&raw mut guard);
    shared_ptr_NullptrAllocator::__create_with_control_block_NullptrAllocator_5e26(
        __shared_ptr_emplace_NullptrAllocator_99a0::__get_elem(control_block),
        __to_address_2467(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_b86b(__alloc: *const allocator_Resolver) -> shared_ptr_Resolver {
    let mut guard = rt::room!(__allocation_guard_79f8);
    __allocation_guard_79f8::ctor_allocator_Resolver(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_79f8::__get(&raw const guard);
    __shared_ptr_emplace_Resolver_allocator_Resolver::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_79f8::__release_ptr(&raw mut guard);
    shared_ptr_Resolver::__create_with_control_block_Resolver_d2d0(
        __shared_ptr_emplace_Resolver_allocator_Resolver::__get_elem(control_block),
        __to_address_89f3(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_cfb9(
    __alloc: *const allocator_string,
    __args: *const [i8; 16],
) -> shared_ptr_string {
    let mut guard = rt::room!(__allocation_guard_c650);
    __allocation_guard_c650::ctor_allocator_string(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_c650::__get(&raw const guard);
    __shared_ptr_emplace_string_allocator_string::__Cr_ctor_i8_array_ref_allocator_string_i8_array_ref_136_aaadc(
        p_1, *__alloc, __args,
    );
    p_1;
    let control_block = __allocation_guard_c650::__release_ptr(&raw mut guard);
    shared_ptr_string::__create_with_control_block_string_138b(
        __shared_ptr_emplace_string_allocator_string::__get_elem(control_block),
        __to_address_8f85(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_e1dc(
    __alloc: *const allocator_string,
    __args: *const [i8; 22],
) -> shared_ptr_string {
    let mut guard = rt::room!(__allocation_guard_c650);
    __allocation_guard_c650::ctor_allocator_string(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_c650::__get(&raw const guard);
    __shared_ptr_emplace_string_allocator_string::__Cr_ctor_i8_array_ref_allocator_string_i8_array_ref_136_11d07(
        p_1, *__alloc, __args,
    );
    p_1;
    let control_block = __allocation_guard_c650::__release_ptr(&raw mut guard);
    shared_ptr_string::__create_with_control_block_string_138b(
        __shared_ptr_emplace_string_allocator_string::__get_elem(control_block),
        __to_address_8f85(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_52aa(__alloc: *const allocator_usize) -> shared_ptr_usize {
    let mut guard = rt::room!(__allocation_guard_af5b);
    __allocation_guard_af5b::ctor_allocator_usize(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_af5b::__get(&raw const guard);
    __shared_ptr_emplace_usize_allocator_usize::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_af5b::__release_ptr(&raw mut guard);
    shared_ptr_usize::__create_with_control_block_usize_388e(
        __shared_ptr_emplace_usize_allocator_usize::__get_elem(control_block),
        __to_address_04ce(control_block),
    )
}

pub unsafe fn allocate_shared_MetricsRecorder_c080(
    __a: allocator_MetricsRecorder,
    __args: *mut *mut Isolate,
) -> shared_ptr_MetricsRecorder {
    __allocate_shared_impl_0a35(&{ __a }, __args)
}

pub unsafe fn allocate_shared_b5b2(
    __a: allocator_CustomInSandboxAllocator,
    __args: *mut IsolateGroup,
) -> shared_ptr_CustomInSandboxAllocator {
    __allocate_shared_impl_8719(&{ __a }, __args)
}

pub unsafe fn allocate_shared_DummyAllocator_2fca(__a: allocator_DummyAllocator) -> shared_ptr_DummyAllocator {
    __allocate_shared_impl_6523(&{ __a })
}

pub unsafe fn allocate_shared_NullptrAllocator_69cf(__a: allocator_NullptrAllocator) -> shared_ptr_NullptrAllocator {
    __allocate_shared_impl_413a(&{ __a })
}

pub unsafe fn allocate_shared_Resolver_allocator_Resolver_0(__a: allocator_Resolver) -> shared_ptr_Resolver {
    __allocate_shared_impl_b86b(&{ __a })
}

pub unsafe fn allocate_shared_string_82cb(__a: allocator_string, __args: *const [i8; 16]) -> shared_ptr_string {
    __allocate_shared_impl_cfb9(&{ __a }, __args)
}

pub unsafe fn allocate_shared_string_522f(__a: allocator_string, __args: *const [i8; 22]) -> shared_ptr_string {
    __allocate_shared_impl_e1dc(&{ __a }, __args)
}

pub unsafe fn allocate_shared_usize_allocator_usize_0(__a: allocator_usize) -> shared_ptr_usize {
    __allocate_shared_impl_52aa(&{ __a })
}

pub unsafe fn make_shared_MetricsRecorder_7164(__args: *mut *mut Isolate) -> shared_ptr_MetricsRecorder {
    allocate_shared_MetricsRecorder_c080(rt::zeroed!(allocator_MetricsRecorder), __args)
}

pub unsafe fn make_shared_0832(__args: *mut IsolateGroup) -> shared_ptr_CustomInSandboxAllocator {
    allocate_shared_b5b2(rt::zeroed!(allocator_CustomInSandboxAllocator), __args)
}

pub unsafe fn make_shared_DummyAllocator_0() -> shared_ptr_DummyAllocator {
    allocate_shared_DummyAllocator_2fca(rt::zeroed!(allocator_DummyAllocator))
}

pub unsafe fn make_shared_NullptrAllocator_0() -> shared_ptr_NullptrAllocator {
    allocate_shared_NullptrAllocator_69cf(rt::zeroed!(allocator_NullptrAllocator))
}

pub unsafe fn make_shared_Resolver_0() -> shared_ptr_Resolver {
    allocate_shared_Resolver_allocator_Resolver_0(rt::zeroed!(allocator_Resolver))
}

pub unsafe fn __Cr_make_shared_string_i8_array_ref_0_i8_array_ref_684_5840d(
    __args: *const [i8; 16],
) -> shared_ptr_string {
    allocate_shared_string_82cb(rt::zeroed!(allocator_string), __args)
}

pub unsafe fn __Cr_make_shared_string_i8_array_ref_0_i8_array_ref_684_8b683(
    __args: *const [i8; 22],
) -> shared_ptr_string {
    allocate_shared_string_522f(rt::zeroed!(allocator_string), __args)
}

pub unsafe fn make_shared_usize_0() -> shared_ptr_usize {
    allocate_shared_usize_allocator_usize_0(rt::zeroed!(allocator_usize))
}

#[inline]
pub unsafe fn op_eq_usize(__x: shared_ptr_usize, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weak_ptr_DummyAllocator {
    pub __ptr_: *mut DummyAllocator,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for weak_ptr_DummyAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut weak_ptr_DummyAllocator) { weak_ptr_DummyAllocator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weak_ptr_NullptrAllocator {
    pub __ptr_: *mut NullptrAllocator,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for weak_ptr_NullptrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut weak_ptr_NullptrAllocator) { weak_ptr_NullptrAllocator::dtor(this) }
}

impl weak_ptr_DummyAllocator {
    #[inline]
    pub unsafe fn new_DummyAllocator_0(__r: shared_ptr_DummyAllocator) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }
}

impl weak_ptr_NullptrAllocator {
    #[inline]
    pub unsafe fn new_NullptrAllocator_0(__r: shared_ptr_NullptrAllocator) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }
}

impl weak_ptr_DummyAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __release_weak((*this).__cntrl_);
        }
    }
}

impl weak_ptr_NullptrAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __release_weak((*this).__cntrl_);
        }
    }
}

impl weak_ptr_DummyAllocator {
    #[inline]
    pub unsafe fn expired(self) -> bool {
        self.__cntrl_.is_null() || __shared_weak_count::use_count(self.__cntrl_) == 0
    }
}

impl weak_ptr_NullptrAllocator {
    #[inline]
    pub unsafe fn expired(self) -> bool {
        self.__cntrl_.is_null() || __shared_weak_count::use_count(self.__cntrl_) == 0
    }
}

impl weak_ptr_DummyAllocator {
    #[inline]
    pub unsafe fn lock(this: *const Self) -> shared_ptr_DummyAllocator {
        let mut r = shared_ptr_DummyAllocator::new();
        let ___r = rt::guard(&raw mut r);
        r.__cntrl_ = if !(*this).__cntrl_.is_null() { __Cr_lock_ee4ed((*this).__cntrl_) } else { (*this).__cntrl_ };
        if !r.__cntrl_.is_null() {
            r.__ptr_ = (*this).__ptr_;
        }
        ___r.forget();
        r
    }
}
