//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h, third_party/libc++/src/include/__vector/erase.h, third_party/libc++/src/include/__vector/vector.h

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_context::Context;
use crate::include::v8_local_handle::Local;
use crate::include::v8_persistent_handle::Global;
use crate::lib::iterator;
use crate::lib::compare::{CmpUnspecifiedParam, SYNTH_THREE_WAY, le_2, strong_ordering};
use crate::lib::filesystem::path;
use crate::lib::iterator::{
    __wrap_iter, distance, eq_wrap_iter_wrap_iter, istreambuf_iterator, sub_wrap_iter, sub_wrap_iter_ptr_wrap_iter,
};
use crate::lib::memory::{allocator, allocator_traits};
use crate::lib::split_buffer::{__split_buffer, __split_buffer_size_layout};
use crate::lib::string::string;
use crate::lib::utility::{__exception_guard_noexceptions, __make_exception_guard};
use crate::lib::vector::{
    GlobalTrace, MemoryTrace, VectorConstructTransactionEditTypeAllocator, VectorConstructTransactionEditTypeVector,
    VectorConstructTransactionExpectationBase, VectorConstructTransactionExpectationBase_2,
    VectorConstructTransactionF64Vector, VectorConstructTransactionPath, VectorConstructTransactionStringAllocator,
    VectorConstructTransactionTestSuite, VectorConstructTransactionV8URLBreakpoint,
    VectorConstructTransactionWasmValuePair, VectorConstructTransactionWasmValueVariant, VectorContextGlobal,
    VectorDestroyVectorString, VectorDestroyVectorWasmType, VectorEditType, VectorExpectationBase, VectorF64Vector,
    VectorLayoutContextGlobal, VectorSetupGlobalTask, VectorWasmValuePair, VectorWasmValueVariant, __vector_layout,
    vector,
};
use crate::test_::common::copies::lib::algorithm::{lexicographical_compare_three_way, move_, remove};
use crate::test_::common::copies::lib::iterator::eq;
use crate::test_::common::copies::lib::memory::__uninitialized_allocator_copy;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;
use crate::tools::wasm::module_inspector::InstructionStatisticsEntry;

#[inline]
pub unsafe fn cmp(__x: *const vector<u16, allocator<u16>>, __y: *const vector<u16, allocator<u16>>) -> strong_ordering {
    lexicographical_compare_three_way(
        vector::<u16, allocator<u16>>::begin(__x),
        vector::<u16, allocator<u16>>::end(__x),
        vector::<u16, allocator<u16>>::begin(__y),
        vector::<u16, allocator<u16>>::end(__y),
        SYNTH_THREE_WAY,
    )
}

#[inline]
pub unsafe fn erase(__c: *mut VectorContextGlobal, __v: *const Local<Context>) -> usize {
    let old_size = VectorContextGlobal::size(__c);
    VectorContextGlobal::erase_wrap_iter_context(
        __c,
        __wrap_iter::<*const Global<Context>>::from_ptr(remove(
            VectorContextGlobal::begin_mut(__c),
            VectorContextGlobal::end_mut(__c),
            __v,
        )),
        __wrap_iter::<*const Global<Context>>::from_ptr(VectorContextGlobal::end_mut(__c)),
    );
    old_size.wrapping_sub(VectorContextGlobal::size(__c))
}

impl rt::Destroy for VectorConstructTransactionExpectationBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionExpectationBase) {
        VectorConstructTransactionExpectationBase::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionPath {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPath) { VectorConstructTransactionPath::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionWasmValuePair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmValuePair) {
        VectorConstructTransactionWasmValuePair::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionWasmValueVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmValueVariant) {
        VectorConstructTransactionWasmValueVariant::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionF64Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF64Vector) {
        VectorConstructTransactionF64Vector::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionEditTypeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionEditTypeVector) {
        VectorConstructTransactionEditTypeVector::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTestSuite {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTestSuite) {
        VectorConstructTransactionTestSuite::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionExpectationBase_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionExpectationBase_2) {
        VectorConstructTransactionExpectationBase_2::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionEditTypeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionEditTypeAllocator) {
        VectorConstructTransactionEditTypeAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionV8URLBreakpoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionV8URLBreakpoint) {
        VectorConstructTransactionV8URLBreakpoint::destroy(this)
    }
}

impl vector<u8, allocator<u8>> {
    #[inline]
    pub unsafe fn with_first(__first: istreambuf_iterator, __last: istreambuf_iterator) -> Self {
        let mut this = Self { __layout: __vector_layout::<u8, allocator<u8>>::new(), _of: std::marker::PhantomData };
        Self::__init_with_sentinel(&raw mut this, __first, __last);
        this
    }

    #[inline]
    pub unsafe fn __init_with_sentinel(this: *mut Self, mut __first: istreambuf_iterator, __last: istreambuf_iterator) {
        let mut guard = rt::room!(__exception_guard_noexceptions<VectorDestroyVectorWasmType>);
        __make_exception_guard::<
            __exception_guard_noexceptions<VectorDestroyVectorWasmType>,
            VectorDestroyVectorWasmType,
        >(&raw mut guard, VectorDestroyVectorWasmType::new(this));
        while !eq(&raw const __first, &raw const __last) {
            Self::emplace_back_i8(this, istreambuf_iterator::deref(&raw const __first));
            istreambuf_iterator::inc(&raw mut __first);
        }
        __exception_guard_noexceptions::<VectorDestroyVectorWasmType>::__complete(&raw mut guard);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i8(this: *mut Self, __args: i8) -> *mut u8 {
        rt::scoped!(
            __split_buffer<u8>,
            v = __split_buffer::<u8>::new_usize_2(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<u8, allocator<u8>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<u8>, u8>::end(&raw mut v.base);
        allocator_traits::<allocator<u8>>::construct_u8(
            *__vector_layout::<u8, allocator<u8>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<u8>, u8>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<u8, allocator<u8>>::__relocate_split_buffer_3(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i8(this: *mut Self, __args: i8) -> *mut u8 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<u8>>::construct_u8(
                *__vector_layout::<u8, allocator<u8>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<u8, allocator<u8>>::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::<u8, allocator<u8>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_i8(this, __args);
        }
        __vector_layout::<u8, allocator<u8>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<string, allocator<string>> {
    #[inline]
    pub unsafe fn with_first_first_str(__first: *const *const i8, __last: *const *const i8) -> Self {
        let mut this =
            Self { __layout: __vector_layout::<string, allocator<string>>::new(), _of: std::marker::PhantomData };
        let n = distance::<*const *const i8>(__first, __last) as usize;
        Self::__init_with_size_string_basic_string(&raw mut this, __first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn __init_with_size_string_basic_string(
        this: *mut Self,
        __first: *const *const i8,
        __last: *const *const i8,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<VectorDestroyVectorString>);
        __make_exception_guard::<__exception_guard_noexceptions<VectorDestroyVectorString>, VectorDestroyVectorString>(
            &raw mut guard,
            VectorDestroyVectorString::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_string_basic_string_str(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<VectorDestroyVectorString>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_string_basic_string_str(
        this: *mut Self,
        __first: *const *const i8,
        __last: *const *const i8,
        __n: usize,
    ) {
        rt::scoped!(
            VectorConstructTransactionStringAllocator,
            tx = VectorConstructTransactionStringAllocator::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy(
            __vector_layout::<string, allocator<string>>::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }
}

impl rt::Destroy for vector<*const ExpectationBase, allocator<*const ExpectationBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const ExpectationBase, allocator<*const ExpectationBase>>) {
        vector::<*const ExpectationBase, allocator<*const ExpectationBase>>::destroy(this)
    }
}

impl rt::Destroy for vector<path, allocator<path>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<path, allocator<path>>) { vector::<path, allocator<path>>::destroy_2(this) }
}

impl rt::Destroy for VectorWasmValuePair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmValuePair) { VectorWasmValuePair::destroy(this) }
}

impl rt::Destroy for VectorExpectationBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorExpectationBase) { VectorExpectationBase::destroy_2(this) }
}

impl rt::Destroy for VectorSetupGlobalTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSetupGlobalTask) { VectorSetupGlobalTask::destroy_2(this) }
}

impl rt::Destroy for VectorWasmValueVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmValueVariant) { VectorWasmValueVariant::destroy(this) }
}

impl rt::Destroy for VectorF64Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorF64Vector) { VectorF64Vector::destroy_2(this) }
}

impl rt::Destroy for VectorEditType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEditType) { VectorEditType::destroy_2(this) }
}

impl rt::Destroy for vector<*mut ExpectationBase, allocator<*mut ExpectationBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut ExpectationBase, allocator<*mut ExpectationBase>>) {
        vector::<*mut ExpectationBase, allocator<*mut ExpectationBase>>::destroy(this)
    }
}

impl rt::Destroy for vector<EditType, allocator<EditType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<EditType, allocator<EditType>>) {
        vector::<EditType, allocator<EditType>>::destroy(this)
    }
}

impl rt::Destroy for GlobalTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalTrace) { GlobalTrace::destroy(this) }
}

impl rt::Destroy for vector<InstructionStatisticsEntry, allocator<InstructionStatisticsEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<InstructionStatisticsEntry, allocator<InstructionStatisticsEntry>>) {
        vector::<InstructionStatisticsEntry, allocator<InstructionStatisticsEntry>>::destroy(this)
    }
}

impl rt::Destroy for MemoryTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut MemoryTrace) { MemoryTrace::destroy(this) }
}

impl VectorContextGlobal {
    #[inline]
    pub unsafe fn erase_wrap_iter_context(
        this: *mut Self,
        __first: __wrap_iter<*const Global<Context>>,
        __last: __wrap_iter<*const Global<Context>>,
    ) -> __wrap_iter<*mut Global<Context>> {
        rt::check!(le_2(iterator::cmp::<Global<Context>>(__first, __last), CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = VectorLayoutContextGlobal::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<Global<Context>>(__first, Self::begin_mut(this)));
        if !eq_wrap_iter_wrap_iter::<Global<Context>>(__first, __last) {
            Self::__destruct_at_end_ptr(
                this,
                move_(
                    p.offset(sub_wrap_iter::<Global<Context>>(__last, __first)),
                    VectorLayoutContextGlobal::__end_ptr_mut(&raw mut (*this).__layout),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }
}
