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
use crate::include::v8_inspector::{V8InspectorSession, V8Inspector_Channel};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_Function;
use crate::lib::__memory::shared_count::__shared_weak_count;
use crate::lib::__memory::shared_ptr::{
    __throw_bad_weak_ptr, shared_ptr_CompilationResultResolver, shared_ptr_NativeModule, shared_ptr_V8InspectorSession,
    shared_ptr_WasmModule, shared_ptr___empty_state_i8, weak_ptr_NativeModule,
};
use crate::lib::regex::__empty_state_i8;
use crate::lib::typeinfo::type_info;
use crate::opaque::__dir_stream;
use crate::src::copies::lib::__utility::swap::{swap_NativeModule_ptr, swap___shared_weak_count_ptr};
use crate::src::wasm::c_api::{FuncData, FuncData_Kind, ManagedData};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::CompilationResultResolver;
use crate::test_::common::copies::lib::__memory::allocation_guard::{
    __allocation_guard_8f39, __allocation_guard_92ce, __allocation_guard_a78a, __allocation_guard_abbc,
    __allocation_guard_edcf,
};
use crate::test_::common::copies::lib::__memory::allocator::{
    allocator_1f49, allocator_5014, allocator_7bf0, allocator_8cef, allocator_AsyncFuzzerResolver,
    allocator_CardinalityInterface, allocator_Expectation, allocator_FrontendChannelImpl, allocator_FuncData,
    allocator_ManagedData, allocator_TestResolver, allocator_a1d9, allocator_cb97, allocator_f4e8,
};
use crate::test_::common::copies::lib::__memory::allocator_traits::{
    allocator_traits_a4d0, allocator_traits_allocator_AsyncFuzzerResolver,
    allocator_traits_allocator_FrontendChannelImpl, allocator_traits_allocator_FuncData,
    allocator_traits_allocator_ManagedData, allocator_traits_allocator_TestResolver, allocator_traits_cea6,
    allocator_traits_db7a, allocator_traits_e0e0, allocator_traits_f9c6,
};
use crate::test_::common::copies::lib::__memory::pointer_traits::{
    pointer_traits_3537, pointer_traits_45c8, pointer_traits_9e68, pointer_traits_af34, pointer_traits_c78a,
    pointer_traits_f2c8, pointer_traits_f2e3,
};
use crate::test_::common::copies::lib::__memory::unique_ptr::{
    default_delete_Expectation, default_delete_const_CardinalityInterface, unique_ptr_Expectation,
    unique_ptr_const_CardinalityInterface,
};
use crate::test_::common::copies::lib::__utility::swap::{
    swap_ExpectationBase_ptr, swap_FrontendChannelImpl_ptr, swap_V8InspectorSession_ptr,
    swap_const_CardinalityInterface_ptr,
};
use crate::test_::fuzzer::wasm::async_::AsyncFuzzerResolver;
use crate::test_::fuzzer::wasm::streaming::TestResolver;
use crate::test_::inspector::frontend_channel::FrontendChannelImpl;
use crate::test_::inspector::task_runner::TaskRunner;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_cardinalities::CardinalityInterface;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{Expectation, ExpectationBase};
use crate::third_party::wasm_api::wasm::{FuncType, Store};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_f09c {
    pub base: __shared_weak_count,
    pub __ptr_: *const CardinalityInterface,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_f09c_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_f09c),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_f09c),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_f09c),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_f09c, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_f09c),
}

unsafe extern "C" fn __shared_ptr_pointer_f09c_VTABLE_0(p0: *mut __shared_ptr_pointer_f09c) {
    __shared_ptr_pointer_f09c::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_f09c_VTABLE_1(p0: *mut __shared_ptr_pointer_f09c) {
    __shared_ptr_pointer_f09c::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_f09c_VTABLE_2(p0: *mut __shared_ptr_pointer_f09c) {
    __shared_ptr_pointer_f09c::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_f09c_VTABLE_3(
    p0: *const __shared_ptr_pointer_f09c,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_f09c_VTABLE_4(p0: *mut __shared_ptr_pointer_f09c) {
    __shared_ptr_pointer_f09c::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_f09c_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_f09c_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_f09c_vtable {
            destroy: __shared_ptr_pointer_f09c_VTABLE_0,
            delete: __shared_ptr_pointer_f09c_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_f09c_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_f09c_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_f09c_VTABLE_4,
        },
    },));

impl __shared_ptr_pointer_f09c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_Expectation_ptr_f419 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut Expectation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_Expectation_ptr_f419_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_Expectation_ptr_f419),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_Expectation_ptr_f419),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_Expectation_ptr_f419),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_Expectation_ptr_f419, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_Expectation_ptr_f419),
}

unsafe extern "C" fn __shared_ptr_pointer_Expectation_ptr_f419_VTABLE_0(
    p0: *mut __shared_ptr_pointer_Expectation_ptr_f419,
) {
    __shared_ptr_pointer_Expectation_ptr_f419::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Expectation_ptr_f419_VTABLE_1(
    p0: *mut __shared_ptr_pointer_Expectation_ptr_f419,
) {
    __shared_ptr_pointer_Expectation_ptr_f419::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_Expectation_ptr_f419_VTABLE_2(
    p0: *mut __shared_ptr_pointer_Expectation_ptr_f419,
) {
    __shared_ptr_pointer_Expectation_ptr_f419::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Expectation_ptr_f419_VTABLE_3(
    p0: *const __shared_ptr_pointer_Expectation_ptr_f419,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_Expectation_ptr_f419_VTABLE_4(
    p0: *mut __shared_ptr_pointer_Expectation_ptr_f419,
) {
    __shared_ptr_pointer_Expectation_ptr_f419::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_Expectation_ptr_f419_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_Expectation_ptr_f419_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_Expectation_ptr_f419_vtable {
        destroy: __shared_ptr_pointer_Expectation_ptr_f419_VTABLE_0,
        delete: __shared_ptr_pointer_Expectation_ptr_f419_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_Expectation_ptr_f419_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_Expectation_ptr_f419_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_Expectation_ptr_f419_VTABLE_4,
    },
},));

impl __shared_ptr_pointer_Expectation_ptr_f419 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

impl __shared_ptr_pointer_f09c {
    #[inline]
    pub unsafe fn new(
        __p: *const CardinalityInterface,
        __d: shared_ptr_const_CardinalityInterface___shared_ptr_default_delete_0f52,
        __a: allocator_CardinalityInterface,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_f09c_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_Expectation_ptr_f419 {
    #[inline]
    pub unsafe fn new(
        __p: *mut Expectation,
        __d: shared_ptr_Expectation___shared_ptr_default_delete_Expectation_Expectation,
        __a: allocator_Expectation,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_Expectation_ptr_f419_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_f09c {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_const_CardinalityInterface)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_Expectation_ptr_f419 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_Expectation)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_f09c {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_cb97::new_CardinalityInterface(*(this as *mut allocator_CardinalityInterface));
        allocator_cb97::deallocate(&raw mut a, pointer_traits_9e68::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_Expectation_ptr_f419 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_8cef::new_Expectation(*(this as *mut allocator_Expectation));
        allocator_8cef::deallocate(&raw mut a, pointer_traits_f2c8::pointer_to(this), 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_ddb2 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 48],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_ddb2_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_ddb2),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_ddb2),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_ddb2),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_ddb2, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_ddb2),
}

unsafe extern "C" fn __shared_ptr_emplace_ddb2_VTABLE_0(p0: *mut __shared_ptr_emplace_ddb2) {
    __shared_ptr_emplace_ddb2::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_ddb2_VTABLE_1(p0: *mut __shared_ptr_emplace_ddb2) {
    __shared_ptr_emplace_ddb2::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_ddb2_VTABLE_2(p0: *mut __shared_ptr_emplace_ddb2) {
    __shared_ptr_emplace_ddb2::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_ddb2_VTABLE_3(
    p0: *const __shared_ptr_emplace_ddb2,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_ddb2_VTABLE_4(p0: *mut __shared_ptr_emplace_ddb2) {
    __shared_ptr_emplace_ddb2::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_emplace_ddb2_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_ddb2_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_ddb2_vtable {
            destroy: __shared_ptr_emplace_ddb2_VTABLE_0,
            delete: __shared_ptr_emplace_ddb2_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_ddb2_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_ddb2_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_ddb2_VTABLE_4,
        },
    },));

impl __shared_ptr_emplace_ddb2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_f0f1 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_f0f1_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_f0f1),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_f0f1),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_f0f1),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_f0f1, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_f0f1),
}

unsafe extern "C" fn __shared_ptr_emplace_f0f1_VTABLE_0(p0: *mut __shared_ptr_emplace_f0f1) {
    __shared_ptr_emplace_f0f1::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_f0f1_VTABLE_1(p0: *mut __shared_ptr_emplace_f0f1) {
    __shared_ptr_emplace_f0f1::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_f0f1_VTABLE_2(p0: *mut __shared_ptr_emplace_f0f1) {
    __shared_ptr_emplace_f0f1::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_f0f1_VTABLE_3(
    p0: *const __shared_ptr_emplace_f0f1,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_f0f1_VTABLE_4(p0: *mut __shared_ptr_emplace_f0f1) {
    __shared_ptr_emplace_f0f1::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_emplace_f0f1_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_f0f1_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_f0f1_vtable {
            destroy: __shared_ptr_emplace_f0f1_VTABLE_0,
            delete: __shared_ptr_emplace_f0f1_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_f0f1_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_f0f1_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_f0f1_VTABLE_4,
        },
    },));

impl __shared_ptr_emplace_f0f1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_TestResolver_7f9d {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_TestResolver_7f9d_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_TestResolver_7f9d),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_TestResolver_7f9d),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_TestResolver_7f9d),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_TestResolver_7f9d, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_TestResolver_7f9d),
}

unsafe extern "C" fn __shared_ptr_emplace_TestResolver_7f9d_VTABLE_0(p0: *mut __shared_ptr_emplace_TestResolver_7f9d) {
    __shared_ptr_emplace_TestResolver_7f9d::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_7f9d_VTABLE_1(p0: *mut __shared_ptr_emplace_TestResolver_7f9d) {
    __shared_ptr_emplace_TestResolver_7f9d::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_7f9d_VTABLE_2(p0: *mut __shared_ptr_emplace_TestResolver_7f9d) {
    __shared_ptr_emplace_TestResolver_7f9d::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_7f9d_VTABLE_3(
    p0: *const __shared_ptr_emplace_TestResolver_7f9d,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_7f9d_VTABLE_4(p0: *mut __shared_ptr_emplace_TestResolver_7f9d) {
    __shared_ptr_emplace_TestResolver_7f9d::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_emplace_TestResolver_7f9d_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_TestResolver_7f9d_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_TestResolver_7f9d_vtable {
        destroy: __shared_ptr_emplace_TestResolver_7f9d_VTABLE_0,
        delete: __shared_ptr_emplace_TestResolver_7f9d_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_TestResolver_7f9d_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_TestResolver_7f9d_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_TestResolver_7f9d_VTABLE_4,
    },
},));

impl __shared_ptr_emplace_TestResolver_7f9d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_FuncData_allocator_FuncData {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 48],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_FuncData_allocator_FuncData_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_FuncData_allocator_FuncData),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_FuncData_allocator_FuncData),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_FuncData_allocator_FuncData),
    pub __get_deleter: unsafe extern "C" fn(
        *const __shared_ptr_emplace_FuncData_allocator_FuncData,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_FuncData_allocator_FuncData),
}

unsafe extern "C" fn __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE_0(
    p0: *mut __shared_ptr_emplace_FuncData_allocator_FuncData,
) {
    __shared_ptr_emplace_FuncData_allocator_FuncData::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE_1(
    p0: *mut __shared_ptr_emplace_FuncData_allocator_FuncData,
) {
    __shared_ptr_emplace_FuncData_allocator_FuncData::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE_2(
    p0: *mut __shared_ptr_emplace_FuncData_allocator_FuncData,
) {
    __shared_ptr_emplace_FuncData_allocator_FuncData::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE_3(
    p0: *const __shared_ptr_emplace_FuncData_allocator_FuncData,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE_4(
    p0: *mut __shared_ptr_emplace_FuncData_allocator_FuncData,
) {
    __shared_ptr_emplace_FuncData_allocator_FuncData::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_FuncData_allocator_FuncData_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_FuncData_allocator_FuncData_vtable {
        destroy: __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE_0,
        delete: __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE_4,
    },
},));

impl __shared_ptr_emplace_FuncData_allocator_FuncData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_ManagedData_b81a {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_ManagedData_b81a_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_ManagedData_b81a),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_ManagedData_b81a),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_ManagedData_b81a),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_ManagedData_b81a, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_ManagedData_b81a),
}

unsafe extern "C" fn __shared_ptr_emplace_ManagedData_b81a_VTABLE_0(p0: *mut __shared_ptr_emplace_ManagedData_b81a) {
    __shared_ptr_emplace_ManagedData_b81a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_ManagedData_b81a_VTABLE_1(p0: *mut __shared_ptr_emplace_ManagedData_b81a) {
    __shared_ptr_emplace_ManagedData_b81a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_ManagedData_b81a_VTABLE_2(p0: *mut __shared_ptr_emplace_ManagedData_b81a) {
    __shared_ptr_emplace_ManagedData_b81a::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_ManagedData_b81a_VTABLE_3(
    p0: *const __shared_ptr_emplace_ManagedData_b81a,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_ManagedData_b81a_VTABLE_4(p0: *mut __shared_ptr_emplace_ManagedData_b81a) {
    __shared_ptr_emplace_ManagedData_b81a::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_emplace_ManagedData_b81a_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_ManagedData_b81a_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_ManagedData_b81a_vtable {
        destroy: __shared_ptr_emplace_ManagedData_b81a_VTABLE_0,
        delete: __shared_ptr_emplace_ManagedData_b81a_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_ManagedData_b81a_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_ManagedData_b81a_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_ManagedData_b81a_VTABLE_4,
    },
},));

impl __shared_ptr_emplace_ManagedData_b81a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

impl __shared_ptr_emplace_ddb2 {
    #[inline]
    pub unsafe fn ctor_TaskRunner_ptr_3f4e(
        this: *mut Self,
        __a: allocator_FrontendChannelImpl,
        __args: *mut TaskRunner,
        __args_3: i32,
        __args_4: *mut Isolate,
        __args_5: Local_Function,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_ddb2_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_FrontendChannelImpl::construct_d74e(
            *(this as *mut allocator_FrontendChannelImpl),
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }
}

impl __shared_ptr_emplace_f0f1 {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr_ref_bool_ptr(
        this: *mut Self,
        __a: allocator_AsyncFuzzerResolver,
        __args: *mut crate::src::execution::isolate::Isolate,
        __args_3: *mut bool,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_f0f1_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_AsyncFuzzerResolver::construct_51a3(
            *(this as *mut allocator_AsyncFuzzerResolver),
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace_TestResolver_7f9d {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr_ref(
        this: *mut Self,
        __a: allocator_TestResolver,
        __args: *mut crate::src::execution::isolate::Isolate,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_TestResolver_7f9d_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_TestResolver::construct_TestResolver_Isolate_ptr_ref_0(
            *(this as *mut allocator_TestResolver),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_FuncData_allocator_FuncData {
    #[inline]
    pub unsafe fn ctor_Store_ptr_ref_ef33(
        this: *mut Self,
        __a: allocator_FuncData,
        __args: *mut Store,
        __args_3: *const FuncType,
        __args_4: FuncData_Kind,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_FuncData::construct_FuncData_6498(
            *(this as *mut allocator_FuncData),
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
        );
    }
}

impl __shared_ptr_emplace_ManagedData_b81a {
    #[inline]
    pub unsafe fn ctor_void_ptr_ref_fn_ref(
        this: *mut Self,
        __a: allocator_ManagedData,
        __args: *mut rt::c_void,
        __args_3: Option<unsafe fn(*mut rt::c_void)>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_ManagedData_b81a_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_ManagedData::construct_ManagedData_c52d(
            *(this as *mut allocator_ManagedData),
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace_ddb2 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut FrontendChannelImpl {
        &raw mut (*this).__buffer_ as *mut FrontendChannelImpl
    }
}

impl __shared_ptr_emplace_f0f1 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut AsyncFuzzerResolver {
        &raw mut (*this).__buffer_ as *mut AsyncFuzzerResolver
    }
}

impl __shared_ptr_emplace_TestResolver_7f9d {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut TestResolver { &raw mut (*this).__buffer_ as *mut TestResolver }
}

impl __shared_ptr_emplace_FuncData_allocator_FuncData {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut FuncData { &raw mut (*this).__buffer_ as *mut FuncData }
}

impl __shared_ptr_emplace_ManagedData_b81a {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut ManagedData { &raw mut (*this).__buffer_ as *mut ManagedData }
}

impl __shared_ptr_emplace_ddb2 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_FrontendChannelImpl::destroy_FrontendChannelImpl_0(
            *(this as *mut allocator_FrontendChannelImpl),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_f0f1 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_AsyncFuzzerResolver::destroy_AsyncFuzzerResolver_0(
            *(this as *mut allocator_AsyncFuzzerResolver),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_TestResolver_7f9d {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_TestResolver::destroy_TestResolver_0(
            *(this as *mut allocator_TestResolver),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_FuncData_allocator_FuncData {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_FuncData::destroy_FuncData_0(
            *(this as *mut allocator_FuncData),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_ManagedData_b81a {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_ManagedData::destroy_ManagedData_0(
            *(this as *mut allocator_ManagedData),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_ddb2 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_a1d9::new_FrontendChannelImpl(*(this as *mut allocator_FrontendChannelImpl));
        allocator_traits_a4d0::deallocate(&raw mut tmp, pointer_traits_af34::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_f0f1 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_f4e8::new_AsyncFuzzerResolver(*(this as *mut allocator_AsyncFuzzerResolver));
        allocator_traits_e0e0::deallocate(&raw mut tmp, pointer_traits_f2e3::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_TestResolver_7f9d {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_1f49::new_TestResolver(*(this as *mut allocator_TestResolver));
        allocator_traits_f9c6::deallocate(&raw mut tmp, pointer_traits_45c8::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_FuncData_allocator_FuncData {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_5014::new_FuncData(*(this as *mut allocator_FuncData));
        allocator_traits_db7a::deallocate(&raw mut tmp, pointer_traits_c78a::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_ManagedData_b81a {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_7bf0::new_ManagedData(*(this as *mut allocator_ManagedData));
        allocator_traits_cea6::deallocate(&raw mut tmp, pointer_traits_3537::pointer_to(this), 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_const_CardinalityInterface {
    pub __ptr_: *const CardinalityInterface,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_const_CardinalityInterface {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_const_CardinalityInterface) {
        shared_ptr_const_CardinalityInterface::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr___dir_stream {
    pub __ptr_: *mut __dir_stream,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_Expectation {
    pub __ptr_: *mut Expectation,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ExpectationBase {
    pub __ptr_: *mut ExpectationBase,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_ExpectationBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_ExpectationBase) { shared_ptr_ExpectationBase::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_FrontendChannelImpl {
    pub __ptr_: *mut FrontendChannelImpl,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_FrontendChannelImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_FrontendChannelImpl) { shared_ptr_FrontendChannelImpl::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_AsyncFuzzerResolver {
    pub __ptr_: *mut AsyncFuzzerResolver,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_AsyncFuzzerResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_AsyncFuzzerResolver) { shared_ptr_AsyncFuzzerResolver::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_TestResolver {
    pub __ptr_: *mut TestResolver,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_TestResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_TestResolver) { shared_ptr_TestResolver::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_Channel {
    pub __ptr_: *mut V8Inspector_Channel,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_Channel {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_Channel) { shared_ptr_Channel::dtor(this) }
}

impl rt::Destroy for shared_ptr_V8InspectorSession {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_V8InspectorSession) { shared_ptr_V8InspectorSession::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_FuncData {
    pub __ptr_: *mut FuncData,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_FuncData {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_FuncData) { shared_ptr_FuncData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ManagedData {
    pub __ptr_: *mut ManagedData,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_ManagedData {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_ManagedData) { shared_ptr_ManagedData::dtor(this) }
}

impl shared_ptr___dir_stream {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<__dir_stream>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<ExpectationBase>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_FrontendChannelImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<FrontendChannelImpl>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_AsyncFuzzerResolver {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<AsyncFuzzerResolver>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_TestResolver {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<TestResolver>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_V8InspectorSession {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<V8InspectorSession>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_FuncData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<FuncData>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_ManagedData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<ManagedData>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_const_CardinalityInterface {
    #[inline]
    pub unsafe fn new_const_CardinalityInterface_0(__p: *const CardinalityInterface) -> Self {
        let mut hold = unique_ptr_const_CardinalityInterface::new_8c3f(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_f09c>()) as *mut __shared_ptr_pointer_f09c,
                __shared_ptr_pointer_f09c::new(
                    __p,
                    rt::zeroed!(shared_ptr_const_CardinalityInterface___shared_ptr_default_delete_0f52),
                    rt::zeroed!(allocator_CardinalityInterface),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_const_CardinalityInterface::release(&raw mut hold);
        this
    }
}

impl shared_ptr_Expectation {
    #[inline]
    pub unsafe fn new_Expectation_0(__p: *mut Expectation) -> Self {
        let mut hold = unique_ptr_Expectation::new_default_delete_Expectation_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_Expectation_ptr_f419>())
                    as *mut __shared_ptr_pointer_Expectation_ptr_f419,
                __shared_ptr_pointer_Expectation_ptr_f419::new(
                    __p,
                    rt::zeroed!(shared_ptr_Expectation___shared_ptr_default_delete_Expectation_Expectation),
                    rt::zeroed!(allocator_Expectation),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_Expectation::release(&raw mut hold);
        this
    }
}

impl shared_ptr_FrontendChannelImpl {
    #[inline]
    pub unsafe fn new_FrontendChannelImpl(__r: Self, __p: *mut FrontendChannelImpl) -> Self {
        let this = Self { __ptr_: __p, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_const_CardinalityInterface {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr___dir_stream {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr___dir_stream_ref_f9fbe(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn new_shared_ptr_ExpectationBase_ref(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_FuncData {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_FuncData_ref_b79a0(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_CompilationResultResolver {
    #[inline]
    pub unsafe fn new_AsyncFuzzerResolver_0(__r: shared_ptr_AsyncFuzzerResolver) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut CompilationResultResolver, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TestResolver_0_shared_ptr_TestResolver_ref_407_3746e(__r: shared_ptr_TestResolver) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut CompilationResultResolver, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr___empty_state_i8 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr___empty_state_i8_ref_9c047(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<__empty_state_i8>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr___dir_stream {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr___dir_stream_ref_803f9(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<__dir_stream>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_FrontendChannelImpl {
    #[inline]
    pub unsafe fn new_shared_ptr_FrontendChannelImpl_ref(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<FrontendChannelImpl>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_Channel {
    #[inline]
    pub unsafe fn new(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<V8Inspector_Channel>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_V8InspectorSession {
    #[inline]
    pub unsafe fn new_shared_ptr_V8InspectorSession_ref(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<V8InspectorSession>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_FuncData {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_FuncData_ref_0f60c(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<FuncData>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_ManagedData {
    #[inline]
    pub unsafe fn new_shared_ptr_ManagedData_ref(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<ManagedData>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_Channel {
    #[inline]
    pub unsafe fn new_FrontendChannelImpl_0(__r: *mut shared_ptr_FrontendChannelImpl) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_ as *mut V8Inspector_Channel, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<FrontendChannelImpl>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_FrontendChannelImpl {
    #[inline]
    pub unsafe fn new_FrontendChannelImpl_0(__r: weak_ptr_FrontendChannelImpl) -> Self {
        let this = Self {
            __ptr_: __r.__ptr_,
            __cntrl_: if !__r.__cntrl_.is_null() { __Cr_lock_ee4ed(__r.__cntrl_) } else { __r.__cntrl_ },
        };
        if this.__cntrl_.is_null() {
            __throw_bad_weak_ptr();
        }
        this
    }
}

impl shared_ptr_const_CardinalityInterface {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr___dir_stream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_Expectation {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_FrontendChannelImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_AsyncFuzzerResolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_TestResolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_Channel {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_V8InspectorSession {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_FuncData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_ManagedData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_const_CardinalityInterface {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new(__r)).0, this);
        this
    }
}

impl shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_shared_ptr_ExpectationBase_ref(__r)).0, this);
        this
    }
}

impl shared_ptr_WasmModule {
    #[inline]
    pub unsafe fn __Cr_op_assign_shared_ptr_WasmModule_ref_63dee(this: *mut Self, __r: Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_WasmModule_ref_3b1c6(__r)).0, this);
        this
    }
}

impl shared_ptr___empty_state_i8 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr___empty_state_i8_ref_9c047(__r)).0, this);
        this
    }
}

impl shared_ptr_V8InspectorSession {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_shared_ptr_V8InspectorSession_ref(__r)).0, this);
        this
    }
}

impl shared_ptr_const_CardinalityInterface {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_const_CardinalityInterface_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_ExpectationBase_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_V8InspectorSession {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_V8InspectorSession_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self) { Self::swap(&mut rt::scoped(Self::new()).0, this); }
}

impl shared_ptr___dir_stream {
    #[inline]
    pub unsafe fn get(self) -> *mut __dir_stream { self.__ptr_ }
}

impl shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn get(self) -> *mut ExpectationBase { self.__ptr_ }
}

impl shared_ptr_V8InspectorSession {
    #[inline]
    pub unsafe fn get(self) -> *mut V8InspectorSession { self.__ptr_ }
}

impl shared_ptr_FuncData {
    #[inline]
    pub unsafe fn get(self) -> *mut FuncData { self.__ptr_ }
}

impl shared_ptr_ManagedData {
    #[inline]
    pub unsafe fn get(self) -> *mut ManagedData { self.__ptr_ }
}

impl shared_ptr_Expectation {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Expectation { self.__ptr_ }
}

impl shared_ptr_const_CardinalityInterface {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const CardinalityInterface { self.__ptr_ }
}

impl shared_ptr_Expectation {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Expectation { self.__ptr_ }
}

impl shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ExpectationBase { self.__ptr_ }
}

impl shared_ptr_FrontendChannelImpl {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut FrontendChannelImpl { self.__ptr_ }
}

impl shared_ptr_TestResolver {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut TestResolver { self.__ptr_ }
}

impl shared_ptr_Channel {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut V8Inspector_Channel { self.__ptr_ }
}

impl shared_ptr_FuncData {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut FuncData { self.__ptr_ }
}

impl shared_ptr___dir_stream {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_V8InspectorSession {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_FrontendChannelImpl {
    #[inline]
    pub unsafe fn __create_with_control_block_6ae3(
        __p: *mut FrontendChannelImpl,
        __cntrl: *mut __shared_ptr_emplace_ddb2,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        Self::__enable_weak_this_f0c3(
            &raw mut r,
            if r.__ptr_.is_null() {
                std::ptr::null_mut::<enable_shared_from_this_FrontendChannelImpl>()
            } else {
                &raw mut (*r.__ptr_).base_enable_shared_from_this_FrontendChannelImpl
            },
            r.__ptr_,
        );
        ___r.forget();
        r
    }
}

impl shared_ptr_AsyncFuzzerResolver {
    #[inline]
    pub unsafe fn __create_with_control_block_df96(
        __p: *mut AsyncFuzzerResolver,
        __cntrl: *mut __shared_ptr_emplace_f0f1,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_TestResolver {
    #[inline]
    pub unsafe fn __create_with_control_block_TestResolver_c873(
        __p: *mut TestResolver,
        __cntrl: *mut __shared_ptr_emplace_TestResolver_7f9d,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_FuncData {
    #[inline]
    pub unsafe fn __create_with_control_block_FuncData_0e8a(
        __p: *mut FuncData,
        __cntrl: *mut __shared_ptr_emplace_FuncData_allocator_FuncData,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_ManagedData {
    #[inline]
    pub unsafe fn __create_with_control_block_ManagedData_6179(
        __p: *mut ManagedData,
        __cntrl: *mut __shared_ptr_emplace_ManagedData_b81a,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_FrontendChannelImpl {
    #[inline]
    pub unsafe fn __enable_weak_this_f0c3(
        this: *mut Self,
        __e: *const enable_shared_from_this_FrontendChannelImpl,
        __ptr: *mut FrontendChannelImpl,
    ) {
        if !__e.is_null() && (*(__e as *mut enable_shared_from_this_FrontendChannelImpl)).__weak_this_.expired() {
            weak_ptr_FrontendChannelImpl::op_assign_FrontendChannelImpl_0(
                &raw mut (*(__e as *mut enable_shared_from_this_FrontendChannelImpl)).__weak_this_,
                rt::scoped(Self::new_FrontendChannelImpl(*this, __ptr)).0,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_const_CardinalityInterface___shared_ptr_default_delete_0f52 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_Expectation___shared_ptr_default_delete_Expectation_Expectation {
    pub _empty: u8,
}

pub unsafe fn __allocate_shared_impl_3fb8(
    __alloc: allocator_FrontendChannelImpl,
    __args: *mut TaskRunner,
    __args_3: i32,
    __args_4: *mut Isolate,
    __args_5: Local_Function,
) -> shared_ptr_FrontendChannelImpl {
    rt::local!(guard, __allocation_guard_92ce);
    __allocation_guard_92ce::ctor_allocator_FrontendChannelImpl(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_92ce::__get(guard);
    __shared_ptr_emplace_ddb2::ctor_TaskRunner_ptr_3f4e(p_1, __alloc, __args, __args_3, __args_4, __args_5);
    p_1;
    let control_block = __allocation_guard_92ce::__release_ptr(guard);
    shared_ptr_FrontendChannelImpl::__create_with_control_block_6ae3(
        __shared_ptr_emplace_ddb2::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_704e(
    __alloc: allocator_AsyncFuzzerResolver,
    __args: *mut crate::src::execution::isolate::Isolate,
    __args_3: *mut bool,
) -> shared_ptr_AsyncFuzzerResolver {
    rt::local!(guard, __allocation_guard_a78a);
    __allocation_guard_a78a::ctor_allocator_AsyncFuzzerResolver(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_a78a::__get(guard);
    __shared_ptr_emplace_f0f1::ctor_Isolate_ptr_ref_bool_ptr(p_1, __alloc, __args, __args_3);
    p_1;
    let control_block = __allocation_guard_a78a::__release_ptr(guard);
    shared_ptr_AsyncFuzzerResolver::__create_with_control_block_df96(
        __shared_ptr_emplace_f0f1::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_b4c8(
    __alloc: allocator_TestResolver,
    __args: *mut crate::src::execution::isolate::Isolate,
) -> shared_ptr_TestResolver {
    rt::local!(guard, __allocation_guard_edcf);
    __allocation_guard_edcf::ctor_allocator_TestResolver(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_edcf::__get(guard);
    __shared_ptr_emplace_TestResolver_7f9d::ctor_Isolate_ptr_ref(p_1, __alloc, __args);
    p_1;
    let control_block = __allocation_guard_edcf::__release_ptr(guard);
    shared_ptr_TestResolver::__create_with_control_block_TestResolver_c873(
        __shared_ptr_emplace_TestResolver_7f9d::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_8998(
    __alloc: allocator_FuncData,
    __args: *mut Store,
    __args_3: *const FuncType,
    __args_4: FuncData_Kind,
) -> shared_ptr_FuncData {
    rt::local!(guard, __allocation_guard_abbc);
    __allocation_guard_abbc::ctor_allocator_FuncData(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_abbc::__get(guard);
    __shared_ptr_emplace_FuncData_allocator_FuncData::ctor_Store_ptr_ref_ef33(p_1, __alloc, __args, __args_3, __args_4);
    p_1;
    let control_block = __allocation_guard_abbc::__release_ptr(guard);
    shared_ptr_FuncData::__create_with_control_block_FuncData_0e8a(
        __shared_ptr_emplace_FuncData_allocator_FuncData::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_5c6f(
    __alloc: allocator_ManagedData,
    __args: *mut rt::c_void,
    __args_3: Option<unsafe fn(*mut rt::c_void)>,
) -> shared_ptr_ManagedData {
    rt::local!(guard, __allocation_guard_8f39);
    __allocation_guard_8f39::ctor_allocator_ManagedData(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_8f39::__get(guard);
    __shared_ptr_emplace_ManagedData_b81a::ctor_void_ptr_ref_fn_ref(p_1, __alloc, __args, __args_3);
    p_1;
    let control_block = __allocation_guard_8f39::__release_ptr(guard);
    shared_ptr_ManagedData::__create_with_control_block_ManagedData_6179(
        __shared_ptr_emplace_ManagedData_b81a::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn allocate_shared_acee(
    __a: allocator_FrontendChannelImpl,
    __args: *mut TaskRunner,
    __args_3: i32,
    __args_4: *mut Isolate,
    __args_5: Local_Function,
) -> shared_ptr_FrontendChannelImpl {
    __allocate_shared_impl_3fb8(__a, __args, __args_3, __args_4, __args_5)
}

pub unsafe fn allocate_shared_bc75(
    __a: allocator_AsyncFuzzerResolver,
    __args: *mut crate::src::execution::isolate::Isolate,
    __args_3: *mut bool,
) -> shared_ptr_AsyncFuzzerResolver {
    __allocate_shared_impl_704e(__a, __args, __args_3)
}

pub unsafe fn allocate_shared_TestResolver_0b32(
    __a: allocator_TestResolver,
    __args: *mut crate::src::execution::isolate::Isolate,
) -> shared_ptr_TestResolver {
    __allocate_shared_impl_b4c8(__a, __args)
}

pub unsafe fn allocate_shared_FuncData_a6fe(
    __a: allocator_FuncData,
    __args: *mut Store,
    __args_3: *const FuncType,
    __args_4: FuncData_Kind,
) -> shared_ptr_FuncData {
    __allocate_shared_impl_8998(__a, __args, __args_3, __args_4)
}

pub unsafe fn allocate_shared_ManagedData_e02a(
    __a: allocator_ManagedData,
    __args: *mut rt::c_void,
    __args_3: Option<unsafe fn(*mut rt::c_void)>,
) -> shared_ptr_ManagedData {
    __allocate_shared_impl_5c6f(__a, __args, __args_3)
}

pub unsafe fn make_shared_e741(
    __args: *mut TaskRunner,
    __args_2: i32,
    __args_3: *mut Isolate,
    __args_4: Local_Function,
) -> shared_ptr_FrontendChannelImpl {
    allocate_shared_acee(rt::zeroed!(allocator_FrontendChannelImpl), __args, __args_2, __args_3, __args_4)
}

pub unsafe fn make_shared_0845(
    __args: *mut crate::src::execution::isolate::Isolate,
    __args_2: *mut bool,
) -> shared_ptr_AsyncFuzzerResolver {
    allocate_shared_bc75(rt::zeroed!(allocator_AsyncFuzzerResolver), __args, __args_2)
}

pub unsafe fn make_shared_TestResolver_Isolate_ptr_ref_0(
    __args: *mut crate::src::execution::isolate::Isolate,
) -> shared_ptr_TestResolver {
    allocate_shared_TestResolver_0b32(rt::zeroed!(allocator_TestResolver), __args)
}

pub unsafe fn make_shared_FuncData_2bcc(
    __args: *mut Store,
    __args_2: *const FuncType,
    __args_3: FuncData_Kind,
) -> shared_ptr_FuncData {
    allocate_shared_FuncData_a6fe(rt::zeroed!(allocator_FuncData), __args, __args_2, __args_3)
}

pub unsafe fn make_shared_ManagedData_6e50(
    __args: *mut rt::c_void,
    __args_2: Option<unsafe fn(*mut rt::c_void)>,
) -> shared_ptr_ManagedData {
    allocate_shared_ManagedData_e02a(rt::zeroed!(allocator_ManagedData), __args, __args_2)
}

#[inline]
pub unsafe fn op_eq___dir_stream___dir_stream(__x: shared_ptr___dir_stream, __y: shared_ptr___dir_stream) -> bool {
    __x.get() == __y.get()
}

#[inline]
pub unsafe fn op_eq_ExpectationBase_ExpectationBase(
    __x: shared_ptr_ExpectationBase,
    __y: shared_ptr_ExpectationBase,
) -> bool {
    __x.get() == __y.get()
}

#[inline]
pub unsafe fn op_eq_ExpectationBase(__x: shared_ptr_ExpectationBase, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weak_ptr_FrontendChannelImpl {
    pub __ptr_: *mut FrontendChannelImpl,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for weak_ptr_FrontendChannelImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut weak_ptr_FrontendChannelImpl) { weak_ptr_FrontendChannelImpl::dtor(this) }
}

impl weak_ptr_FrontendChannelImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<FrontendChannelImpl>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl weak_ptr_NativeModule {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<NativeModule>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl weak_ptr_FrontendChannelImpl {
    #[inline]
    pub unsafe fn new_FrontendChannelImpl_0(__r: shared_ptr_FrontendChannelImpl) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __release_weak((*this).__cntrl_);
        }
    }

    #[inline]
    pub unsafe fn op_assign_FrontendChannelImpl_0(this: *mut Self, __r: shared_ptr_FrontendChannelImpl) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_FrontendChannelImpl_0(__r)).0, this);
        this
    }
}

impl weak_ptr_NativeModule {
    #[inline]
    pub unsafe fn op_assign_NativeModule_0(this: *mut Self, __r: shared_ptr_NativeModule) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_NativeModule_0(__r)).0, this);
        this
    }
}

impl weak_ptr_FrontendChannelImpl {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_FrontendChannelImpl_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl weak_ptr_NativeModule {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_NativeModule_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl weak_ptr_FrontendChannelImpl {
    #[inline]
    pub unsafe fn expired(self) -> bool {
        self.__cntrl_.is_null() || __shared_weak_count::use_count(self.__cntrl_) == 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct enable_shared_from_this_FrontendChannelImpl {
    pub __weak_this_: weak_ptr_FrontendChannelImpl,
}

impl enable_shared_from_this_FrontendChannelImpl {
    #[inline]
    pub unsafe fn new() -> Self { Self { __weak_this_: weak_ptr_FrontendChannelImpl::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { weak_ptr_FrontendChannelImpl::dtor(&raw mut (*this).__weak_this_); }

    #[inline]
    pub unsafe fn shared_from_this(this: *mut Self) -> shared_ptr_FrontendChannelImpl {
        shared_ptr_FrontendChannelImpl::new_FrontendChannelImpl_0((*this).__weak_this_)
    }
}
