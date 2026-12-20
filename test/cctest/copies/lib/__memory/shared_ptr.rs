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

use crate::imports::__get_deleter;
use crate::include::v8_array_buffer::BackingStore;
use crate::include::v8_isolate::{Isolate, IsolateGroup};
use crate::lib::__memory::allocation_guard::{
    __allocation_guard_1b79, __allocation_guard_79f8, __allocation_guard_aa61, __allocation_guard_af5b,
    __allocation_guard_ea07, __allocation_guard_feac,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::shared_count::__shared_weak_count;
use crate::lib::__memory::shared_ptr::{
    __Cr___shared_ptr_emplace_Resolver_allocator_Resolver_vtable_60c23, __shared_ptr_emplace,
    __shared_ptr_emplace_DummyAllocator_319b_vtable, __shared_ptr_emplace_MetricsRecorder_fc58_vtable,
    __shared_ptr_emplace_NullptrAllocator_99a0_vtable, __shared_ptr_emplace_e341_vtable,
    __shared_ptr_emplace_usize_allocator_usize_vtable, __shared_ptr_pointer_20c1, __shared_ptr_pointer_20c1_vtable,
    __shared_ptr_pointer_BackingStore_ptr_55d8, __shared_ptr_pointer_BackingStore_ptr_55d8_vtable,
    __shared_ptr_pointer_e4e3, __shared_ptr_pointer_e4e3_vtable, shared_ptr, shared_ptr___shared_ptr_default_delete,
};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_BackingStore_0847e, __Cr_unique_ptr_MockTaskRunner_4a30b,
    __Cr_unique_ptr_MockTaskRunner_b73b9,
};
use crate::lib::typeinfo::type_info;
use crate::test_::cctest::heap::heap_utils::MockTaskRunner;
use crate::test_::cctest::test_api::{
    CustomInSandboxAllocator, MetricsRecorder, TestWasmAbortStreamingAfterContextDisposal_Resolver,
};
use crate::test_::cctest::test_api_array_buffer::{DummyAllocator, NullptrAllocator};
use crate::test_::cctest::test_profile_generator::MockPlatform_MockTaskRunner;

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
    __shared_ptr_pointer_BackingStore_ptr_55d8::__Cr___on_zero_shared_ca789(p0)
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
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_20c1_VTABLE_0(p0: *mut __shared_ptr_pointer_20c1) {
    __shared_ptr_pointer_20c1::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_20c1_VTABLE_1(p0: *mut __shared_ptr_pointer_20c1) {
    __shared_ptr_pointer_20c1::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_20c1_VTABLE_2(p0: *mut __shared_ptr_pointer_20c1) {
    __shared_ptr_pointer_20c1::__Cr___on_zero_shared_349e3(p0)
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
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_e4e3_VTABLE_0(p0: *mut __shared_ptr_pointer_e4e3) {
    __shared_ptr_pointer_e4e3::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_e4e3_VTABLE_1(p0: *mut __shared_ptr_pointer_e4e3) {
    __shared_ptr_pointer_e4e3::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_e4e3_VTABLE_2(p0: *mut __shared_ptr_pointer_e4e3) {
    __shared_ptr_pointer_e4e3::__Cr___on_zero_shared_8902d(p0)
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
            _of: std::marker::PhantomData,
        },
    },));

impl __shared_ptr_pointer_BackingStore_ptr_55d8 {
    #[inline]
    pub unsafe fn __Cr_new_BackingStore_ptr_default_delete_BackingStore_al_32f46(
        __p: *mut BackingStore,
        __d: __Cr_default_delete_b7b17<BackingStore>,
        __a: allocator<BackingStore>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr =
            &raw const __shared_ptr_pointer_BackingStore_ptr_55d8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_ca789(this: *mut Self) {
        __Cr_default_delete_b7b17::<BackingStore> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_BackingStore_ptr_const_35d0f((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_20c1 {
    #[inline]
    pub unsafe fn __Cr_new_MockTaskRunner_ptr___shared_ptr_default_delete__3dd16(
        __p: *mut MockTaskRunner,
        __d: shared_ptr___shared_ptr_default_delete<MockTaskRunner, MockTaskRunner>,
        __a: allocator<MockTaskRunner>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_20c1_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_349e3(this: *mut Self) {
        __Cr_default_delete_b7b17::<MockTaskRunner> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_MockTaskRunner_ptr_const_41b01((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_e4e3 {
    #[inline]
    pub unsafe fn __Cr_new_MockTaskRunner_ptr___shared_ptr_default_delete__42fc5(
        __p: *mut MockPlatform_MockTaskRunner,
        __d: shared_ptr___shared_ptr_default_delete<MockPlatform_MockTaskRunner, MockPlatform_MockTaskRunner>,
        __a: allocator<MockPlatform_MockTaskRunner>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_e4e3_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_8902d(this: *mut Self) {
        __Cr_default_delete_b7b17::<MockPlatform_MockTaskRunner> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_MockTaskRunner_ptr_const_445b8((*this).__ptr_);
    }
}

unsafe extern "C" fn __shared_ptr_emplace_MetricsRecorder_fc58_VTABLE_0(
    p0: *mut __shared_ptr_emplace<MetricsRecorder, 40>,
) {
    __shared_ptr_emplace::<MetricsRecorder, 40>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MetricsRecorder_fc58_VTABLE_1(
    p0: *mut __shared_ptr_emplace<MetricsRecorder, 40>,
) {
    __shared_ptr_emplace::<MetricsRecorder, 40>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_MetricsRecorder_fc58_VTABLE_2(
    p0: *mut __shared_ptr_emplace<MetricsRecorder, 40>,
) {
    __shared_ptr_emplace::<MetricsRecorder, 40>::__Cr___on_zero_shared_11a7d(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MetricsRecorder_fc58_VTABLE_3(
    p0: *const __shared_ptr_emplace<MetricsRecorder, 40>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_MetricsRecorder_fc58_VTABLE_4(
    p0: *mut __shared_ptr_emplace<MetricsRecorder, 40>,
) {
    __shared_ptr_emplace::<MetricsRecorder, 40>::__Cr___on_zero_shared_weak_336c3(p0)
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
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_e341_VTABLE_0(p0: *mut __shared_ptr_emplace<CustomInSandboxAllocator, 24>) {
    __shared_ptr_emplace::<CustomInSandboxAllocator, 24>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_e341_VTABLE_1(p0: *mut __shared_ptr_emplace<CustomInSandboxAllocator, 24>) {
    __shared_ptr_emplace::<CustomInSandboxAllocator, 24>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_e341_VTABLE_2(p0: *mut __shared_ptr_emplace<CustomInSandboxAllocator, 24>) {
    __shared_ptr_emplace::<CustomInSandboxAllocator, 24>::__Cr___on_zero_shared_acb21(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_e341_VTABLE_3(
    p0: *const __shared_ptr_emplace<CustomInSandboxAllocator, 24>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_e341_VTABLE_4(p0: *mut __shared_ptr_emplace<CustomInSandboxAllocator, 24>) {
    __shared_ptr_emplace::<CustomInSandboxAllocator, 24>::__Cr___on_zero_shared_weak_336c3(p0)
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
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_DummyAllocator_319b_VTABLE_0(
    p0: *mut __shared_ptr_emplace<DummyAllocator, 24>,
) {
    __shared_ptr_emplace::<DummyAllocator, 24>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_DummyAllocator_319b_VTABLE_1(
    p0: *mut __shared_ptr_emplace<DummyAllocator, 24>,
) {
    __shared_ptr_emplace::<DummyAllocator, 24>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_DummyAllocator_319b_VTABLE_2(
    p0: *mut __shared_ptr_emplace<DummyAllocator, 24>,
) {
    __shared_ptr_emplace::<DummyAllocator, 24>::__Cr___on_zero_shared_5e3c1(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_DummyAllocator_319b_VTABLE_3(
    p0: *const __shared_ptr_emplace<DummyAllocator, 24>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_DummyAllocator_319b_VTABLE_4(
    p0: *mut __shared_ptr_emplace<DummyAllocator, 24>,
) {
    __shared_ptr_emplace::<DummyAllocator, 24>::__Cr___on_zero_shared_weak_336c3(p0)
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
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_NullptrAllocator_99a0_VTABLE_0(
    p0: *mut __shared_ptr_emplace<NullptrAllocator, 8>,
) {
    __shared_ptr_emplace::<NullptrAllocator, 8>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_NullptrAllocator_99a0_VTABLE_1(
    p0: *mut __shared_ptr_emplace<NullptrAllocator, 8>,
) {
    __shared_ptr_emplace::<NullptrAllocator, 8>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_NullptrAllocator_99a0_VTABLE_2(
    p0: *mut __shared_ptr_emplace<NullptrAllocator, 8>,
) {
    __shared_ptr_emplace::<NullptrAllocator, 8>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_NullptrAllocator_99a0_VTABLE_3(
    p0: *const __shared_ptr_emplace<NullptrAllocator, 8>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_NullptrAllocator_99a0_VTABLE_4(
    p0: *mut __shared_ptr_emplace<NullptrAllocator, 8>,
) {
    __shared_ptr_emplace::<NullptrAllocator, 8>::__Cr___on_zero_shared_weak_336c3(p0)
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
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_0(
    p0: *mut __shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposal_Resolver, 8>,
) {
    __shared_ptr_emplace::<TestWasmAbortStreamingAfterContextDisposal_Resolver, 8>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_1(
    p0: *mut __shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposal_Resolver, 8>,
) {
    __shared_ptr_emplace::<TestWasmAbortStreamingAfterContextDisposal_Resolver, 8>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_2(
    p0: *mut __shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposal_Resolver, 8>,
) {
    __shared_ptr_emplace::<TestWasmAbortStreamingAfterContextDisposal_Resolver, 8>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_3(
    p0: *const __shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposal_Resolver, 8>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_4(
    p0: *mut __shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposal_Resolver, 8>,
) {
    __shared_ptr_emplace::<TestWasmAbortStreamingAfterContextDisposal_Resolver, 8>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE: rt::Const<(
    rt::VTable<__Cr___shared_ptr_emplace_Resolver_allocator_Resolver_vtable_60c23>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __Cr___shared_ptr_emplace_Resolver_allocator_Resolver_vtable_60c23 {
        destroy: __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_0,
        delete: __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_usize_allocator_usize_VTABLE_0(p0: *mut __shared_ptr_emplace<usize, 8>) {
    __shared_ptr_emplace::<usize, 8>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_usize_allocator_usize_VTABLE_1(p0: *mut __shared_ptr_emplace<usize, 8>) {
    __shared_ptr_emplace::<usize, 8>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_usize_allocator_usize_VTABLE_2(p0: *mut __shared_ptr_emplace<usize, 8>) {
    __shared_ptr_emplace::<usize, 8>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_usize_allocator_usize_VTABLE_3(
    p0: *const __shared_ptr_emplace<usize, 8>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_usize_allocator_usize_VTABLE_4(p0: *mut __shared_ptr_emplace<usize, 8>) {
    __shared_ptr_emplace::<usize, 8>::__Cr___on_zero_shared_weak_336c3(p0)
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
        _of: std::marker::PhantomData,
    },
},));

impl __shared_ptr_emplace<MetricsRecorder, 40> {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr_ref_allocator_MetricsRecorder(
        this: *mut Self,
        __a: allocator<MetricsRecorder>,
        __args: *mut Isolate,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_MetricsRecorder_fc58_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<MetricsRecorder>>::construct_MetricsRecorder_aecb(
            allocator::<MetricsRecorder> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_11a7d(this: *mut Self) {
        allocator_traits::<allocator<MetricsRecorder>>::__Cr_destroy_MetricsRecorder_0_allocator_MetricsRecorder_ref_MetricsRecorder_p_544af(allocator::<MetricsRecorder> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace<CustomInSandboxAllocator, 24> {
    #[inline]
    pub unsafe fn ctor_IsolateGroup_ref(
        this: *mut Self,
        __a: allocator<CustomInSandboxAllocator>,
        __args: *mut IsolateGroup,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_e341_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<CustomInSandboxAllocator>>::construct_1f81(
            allocator::<CustomInSandboxAllocator> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_acb21(this: *mut Self) {
        allocator_traits::<allocator<CustomInSandboxAllocator>>::destroy_CustomInSandboxAllocator_0(
            allocator::<CustomInSandboxAllocator> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<DummyAllocator, 24> {
    #[inline]
    pub unsafe fn ctor_allocator_DummyAllocator(this: *mut Self, __a: allocator<DummyAllocator>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_DummyAllocator_319b_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<DummyAllocator>>::construct_DummyAllocator_0(
            allocator::<DummyAllocator> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_5e3c1(this: *mut Self) {
        allocator_traits::<allocator<DummyAllocator>>::destroy_DummyAllocator_0(
            allocator::<DummyAllocator> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<NullptrAllocator, 8> {
    #[inline]
    pub unsafe fn ctor_allocator_NullptrAllocator(this: *mut Self, __a: allocator<NullptrAllocator>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_NullptrAllocator_99a0_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<NullptrAllocator>>::construct_NullptrAllocator_0(
            allocator::<NullptrAllocator> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposal_Resolver, 8> {
    #[inline]
    pub unsafe fn __Cr_ctor_allocator_Resolver_136_7c8d2(
        this: *mut Self,
        __a: allocator<TestWasmAbortStreamingAfterContextDisposal_Resolver>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<TestWasmAbortStreamingAfterContextDisposal_Resolver>>::__Cr_construct_Resolver_0_allocator_Resolver_ref_Resolver_ptr_361_35213(allocator::<TestWasmAbortStreamingAfterContextDisposal_Resolver> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace<usize, 8> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: allocator<usize>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_usize_allocator_usize_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<usize>>::construct_usize_ptr::<allocator<usize>>(
            allocator::<usize> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl shared_ptr<MockTaskRunner, *mut MockTaskRunner> {
    #[inline]
    pub unsafe fn __Cr_new_MockTaskRunner_0_MockTaskRunner_ptr_300_9d622(__p: *mut MockTaskRunner) -> Self {
        let mut hold = __Cr_unique_ptr_MockTaskRunner_4a30b::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_20c1>()) as *mut __shared_ptr_pointer_20c1,
                __shared_ptr_pointer_20c1::__Cr_new_MockTaskRunner_ptr___shared_ptr_default_delete__3dd16(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<MockTaskRunner, MockTaskRunner>),
                    rt::zeroed!(allocator<MockTaskRunner>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_MockTaskRunner_4a30b::release(&raw mut hold);
        this
    }
}

impl shared_ptr<MockPlatform_MockTaskRunner, *mut MockPlatform_MockTaskRunner> {
    #[inline]
    pub unsafe fn __Cr_new_MockTaskRunner_0_MockTaskRunner_ptr_300_c9b04(
        __p: *mut MockPlatform_MockTaskRunner,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_MockTaskRunner_b73b9::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_e4e3>()) as *mut __shared_ptr_pointer_e4e3,
                __shared_ptr_pointer_e4e3::__Cr_new_MockTaskRunner_ptr___shared_ptr_default_delete__42fc5(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<MockPlatform_MockTaskRunner, MockPlatform_MockTaskRunner>),
                    rt::zeroed!(allocator<MockPlatform_MockTaskRunner>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_MockTaskRunner_b73b9::release(&raw mut hold);
        this
    }
}

impl shared_ptr<BackingStore, *mut BackingStore> {
    #[inline]
    pub unsafe fn new_BackingStore_1b9f(__r: *mut __Cr_unique_ptr_BackingStore_0847e) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(rt::operator_new(size_of::<__shared_ptr_pointer_BackingStore_ptr_55d8>()) as *mut __shared_ptr_pointer_BackingStore_ptr_55d8, __shared_ptr_pointer_BackingStore_ptr_55d8::__Cr_new_BackingStore_ptr_default_delete_BackingStore_al_32f46((*__r).get(), *__Cr_unique_ptr_BackingStore_0847e::get_deleter(__r), rt::zeroed!(allocator<BackingStore>)))
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_BackingStore_ptr_55d8>()
        } as *mut __shared_weak_count;
        __Cr_unique_ptr_BackingStore_0847e::release(__r);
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

//
// std::allocate_shared and std::make_shared
//

pub unsafe fn __allocate_shared_impl_0a35(
    __alloc: allocator<MetricsRecorder>,
    __args: *mut Isolate,
) -> shared_ptr<MetricsRecorder, *mut MetricsRecorder> {
    rt::local!(guard, __allocation_guard_aa61);
    __allocation_guard_aa61::__Cr_ctor_T_usize_52_dbd29::<MetricsRecorder>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<MetricsRecorder, 40>::ctor_Isolate_ptr_ref_allocator_MetricsRecorder(
        __allocation_guard_aa61::__get(guard),
        __alloc,
        __args,
    );
    let control_block = __allocation_guard_aa61::__release_ptr(guard);
    shared_ptr::<MetricsRecorder, *mut MetricsRecorder>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<MetricsRecorder, 40>,
    >(__shared_ptr_emplace::<MetricsRecorder, 40>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_8719(
    __alloc: allocator<CustomInSandboxAllocator>,
    __args: *mut IsolateGroup,
) -> shared_ptr<CustomInSandboxAllocator, *mut CustomInSandboxAllocator> {
    rt::local!(guard, __allocation_guard_feac);
    __allocation_guard_feac::__Cr_ctor_T_usize_52_dbd29::<CustomInSandboxAllocator>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<CustomInSandboxAllocator, 24>::ctor_IsolateGroup_ref(
        __allocation_guard_feac::__get(guard),
        __alloc,
        __args,
    );
    let control_block = __allocation_guard_feac::__release_ptr(guard);
    shared_ptr::<CustomInSandboxAllocator, *mut CustomInSandboxAllocator>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<CustomInSandboxAllocator, 24>>(__shared_ptr_emplace::<CustomInSandboxAllocator, 24>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_6523(
    __alloc: allocator<DummyAllocator>,
) -> shared_ptr<DummyAllocator, *mut DummyAllocator> {
    rt::local!(guard, __allocation_guard_ea07);
    __allocation_guard_ea07::__Cr_ctor_T_usize_52_dbd29::<DummyAllocator>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<DummyAllocator, 24>::ctor_allocator_DummyAllocator(
        __allocation_guard_ea07::__get(guard),
        __alloc,
    );
    let control_block = __allocation_guard_ea07::__release_ptr(guard);
    shared_ptr::<DummyAllocator, *mut DummyAllocator>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<DummyAllocator, 24>,
    >(__shared_ptr_emplace::<DummyAllocator, 24>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_413a(
    __alloc: allocator<NullptrAllocator>,
) -> shared_ptr<NullptrAllocator, *mut NullptrAllocator> {
    rt::local!(guard, __allocation_guard_1b79);
    __allocation_guard_1b79::__Cr_ctor_T_usize_52_dbd29::<NullptrAllocator>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<NullptrAllocator, 8>::ctor_allocator_NullptrAllocator(
        __allocation_guard_1b79::__get(guard),
        __alloc,
    );
    let control_block = __allocation_guard_1b79::__release_ptr(guard);
    shared_ptr::<NullptrAllocator, *mut NullptrAllocator>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<NullptrAllocator, 8>,
    >(__shared_ptr_emplace::<NullptrAllocator, 8>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_b86b(
    __alloc: allocator<TestWasmAbortStreamingAfterContextDisposal_Resolver>,
) -> shared_ptr<
    TestWasmAbortStreamingAfterContextDisposal_Resolver,
    *mut TestWasmAbortStreamingAfterContextDisposal_Resolver,
> {
    rt::local!(guard, __allocation_guard_79f8);
    __allocation_guard_79f8::__Cr_ctor_T_usize_52_dbd29::<TestWasmAbortStreamingAfterContextDisposal_Resolver>(
        guard, __alloc, 1,
    );
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<TestWasmAbortStreamingAfterContextDisposal_Resolver, 8>::__Cr_ctor_allocator_Resolver_136_7c8d2(__allocation_guard_79f8::__get(guard), __alloc);
    let control_block = __allocation_guard_79f8::__release_ptr(guard);
    shared_ptr::<
        TestWasmAbortStreamingAfterContextDisposal_Resolver,
        *mut TestWasmAbortStreamingAfterContextDisposal_Resolver,
    >::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposal_Resolver, 8>,
    >(
        __shared_ptr_emplace::<TestWasmAbortStreamingAfterContextDisposal_Resolver, 8>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_52aa(__alloc: allocator<usize>) -> shared_ptr<usize, *mut usize> {
    rt::local!(guard, __allocation_guard_af5b);
    __allocation_guard_af5b::__Cr_ctor_T_usize_52_dbd29::<usize>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<usize, 8>::ctor(__allocation_guard_af5b::__get(guard), __alloc);
    let control_block = __allocation_guard_af5b::__release_ptr(guard);
    shared_ptr::<usize, *mut usize>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<usize, 8>>(
        __shared_ptr_emplace::<usize, 8>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn allocate_shared_MetricsRecorder_c080(
    __a: allocator<MetricsRecorder>,
    __args: *mut Isolate,
) -> shared_ptr<MetricsRecorder, *mut MetricsRecorder> {
    __allocate_shared_impl_0a35(__a, __args)
}

pub unsafe fn allocate_shared_b5b2(
    __a: allocator<CustomInSandboxAllocator>,
    __args: *mut IsolateGroup,
) -> shared_ptr<CustomInSandboxAllocator, *mut CustomInSandboxAllocator> {
    __allocate_shared_impl_8719(__a, __args)
}

pub unsafe fn allocate_shared_DummyAllocator_2fca(
    __a: allocator<DummyAllocator>,
) -> shared_ptr<DummyAllocator, *mut DummyAllocator> {
    __allocate_shared_impl_6523(__a)
}

pub unsafe fn allocate_shared_NullptrAllocator_69cf(
    __a: allocator<NullptrAllocator>,
) -> shared_ptr<NullptrAllocator, *mut NullptrAllocator> {
    __allocate_shared_impl_413a(__a)
}

pub unsafe fn allocate_shared_Resolver_allocator_Resolver_0(
    __a: allocator<TestWasmAbortStreamingAfterContextDisposal_Resolver>,
) -> shared_ptr<
    TestWasmAbortStreamingAfterContextDisposal_Resolver,
    *mut TestWasmAbortStreamingAfterContextDisposal_Resolver,
> {
    __allocate_shared_impl_b86b(__a)
}

pub unsafe fn allocate_shared_usize_allocator_usize_0(__a: allocator<usize>) -> shared_ptr<usize, *mut usize> {
    __allocate_shared_impl_52aa(__a)
}

pub unsafe fn make_shared_MetricsRecorder_7164(
    __args: *mut Isolate,
) -> shared_ptr<MetricsRecorder, *mut MetricsRecorder> {
    allocate_shared_MetricsRecorder_c080(rt::zeroed!(allocator<MetricsRecorder>), __args)
}

pub unsafe fn make_shared_0832(
    __args: *mut IsolateGroup,
) -> shared_ptr<CustomInSandboxAllocator, *mut CustomInSandboxAllocator> {
    allocate_shared_b5b2(rt::zeroed!(allocator<CustomInSandboxAllocator>), __args)
}

pub unsafe fn make_shared_DummyAllocator_0() -> shared_ptr<DummyAllocator, *mut DummyAllocator> {
    allocate_shared_DummyAllocator_2fca(rt::zeroed!(allocator<DummyAllocator>))
}

pub unsafe fn make_shared_NullptrAllocator_0() -> shared_ptr<NullptrAllocator, *mut NullptrAllocator> {
    allocate_shared_NullptrAllocator_69cf(rt::zeroed!(allocator<NullptrAllocator>))
}

pub unsafe fn make_shared_Resolver_0() -> shared_ptr<
    TestWasmAbortStreamingAfterContextDisposal_Resolver,
    *mut TestWasmAbortStreamingAfterContextDisposal_Resolver,
> {
    allocate_shared_Resolver_allocator_Resolver_0(rt::zeroed!(
        allocator<TestWasmAbortStreamingAfterContextDisposal_Resolver>
    ))
}

pub unsafe fn make_shared_usize_0() -> shared_ptr<usize, *mut usize> {
    allocate_shared_usize_allocator_usize_0(rt::zeroed!(allocator<usize>))
}
