//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h, third_party/libc++/src/include/__vector/erase.h, third_party/libc++/src/include/__vector/vector.h

use std::marker::PhantomData;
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
use crate::lib::memory::{__temp_value, allocator, allocator_traits};
use crate::lib::split_buffer::{__split_buffer, __split_buffer_size_layout};
use crate::lib::string::string;
use crate::lib::utility::{__exception_guard_noexceptions, __make_exception_guard};
use crate::lib::vector::{
    GlobalTrace, MemoryTrace, VectorConstructTransactionEditTypeAllocator, VectorConstructTransactionEditTypeVector,
    VectorConstructTransactionExpectationBase, VectorConstructTransactionExpectationBase_2,
    VectorConstructTransactionF64Vector, VectorConstructTransactionPath, VectorConstructTransactionStringAllocator,
    VectorConstructTransactionTestSuite, VectorConstructTransactionV8URLBreakpoint,
    VectorConstructTransactionWasmValuePair, VectorConstructTransactionWasmValueVariant, VectorContextGlobal,
    VectorDestroyVectorJsType, VectorDestroyVectorString, VectorEditType, VectorExpectationBase, VectorF64Vector,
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
        vector::begin(__x),
        vector::end(__x),
        vector::begin(__y),
        vector::end(__y),
        SYNTH_THREE_WAY,
    )
}

#[inline]
pub unsafe fn erase(__c: *mut VectorContextGlobal, __v: *const Local<Context>) -> usize {
    let old_size = VectorContextGlobal::size(__c);
    VectorContextGlobal::erase_wrap_iter_context(
        __c,
        __wrap_iter::from_ptr(remove(VectorContextGlobal::begin_mut(__c), VectorContextGlobal::end_mut(__c), __v)),
        __wrap_iter::from_ptr(VectorContextGlobal::end_mut(__c)),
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
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        Self::__init_with_sentinel(&raw mut this, __first, __last);
        this
    }

    #[inline]
    pub unsafe fn __init_with_sentinel(this: *mut Self, mut __first: istreambuf_iterator, __last: istreambuf_iterator) {
        let mut guard = rt::room!(__exception_guard_noexceptions<VectorDestroyVectorJsType>);
        __make_exception_guard(&raw mut guard, VectorDestroyVectorJsType::new(this));
        while !eq(&raw const __first, &raw const __last) {
            Self::emplace_back_i8(this, istreambuf_iterator::deref(&raw const __first));
            istreambuf_iterator::inc(&raw mut __first);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i8(this: *mut Self, __args: i8) -> *mut u8 {
        rt::scoped!(
            __split_buffer<u8>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg_u8(*__vector_layout::__alloc_mut(&raw mut (*this).__layout), end, __args);
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i8(this: *mut Self, __args: i8) -> *mut u8 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg_u8(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_i8(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<string, allocator<string>> {
    #[inline]
    pub unsafe fn with_first_first_str(__first: *const *const i8, __last: *const *const i8) -> Self {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = distance(__first, __last) as usize;
        Self::__init_with_size_string_basic_string(&raw mut this, __first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn front_mut_string(this: *mut Self) -> *mut string {
        rt::check!(
            !Self::empty_string(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:435: libc++ Hardening assertion !empty() failed: front() called on an empty vector\n"
                    .as_ptr()
            )
        );
        __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
    }

    #[inline]
    pub unsafe fn insert_string_2(
        this: *mut Self,
        __position: __wrap_iter<*const string>,
        __x: *mut string,
    ) -> __wrap_iter<*mut string> {
        Self::emplace_string_2(this, __position, __x)
    }

    #[inline]
    pub unsafe fn __init_with_size_string_basic_string(
        this: *mut Self,
        __first: *const *const i8,
        __last: *const *const i8,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<VectorDestroyVectorString>);
        __make_exception_guard(&raw mut guard, VectorDestroyVectorString::new(this));
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_string_basic_string_str(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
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
            __vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline]
    pub unsafe fn emplace_string_2(
        this: *mut Self,
        __position: __wrap_iter<*const string>,
        __args: *mut string,
    ) -> __wrap_iter<*mut string> {
        let mut p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if Self::size_string(this) != Self::capacity(this) {
            let end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity(this, __args);
            } else {
                rt::object!(
                    tmp = __temp_value::<string>::construct_allocator(
                        __vector_layout::__alloc_mut(&raw mut (*this).__layout),
                        __args
                    )
                );
                Self::__move_range_2(this, p, end, p.add(1));
                string::assign_move(p, __temp_value::get(tmp));
            }
        } else {
            rt::scoped!(
                __split_buffer<string>,
                v = __split_buffer::new(
                    Self::__recommend(this, Self::size_string(this).wrapping_add(1)),
                    rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __split_buffer::emplace_back(&raw mut v, __args);
            p = __vector_layout::__relocate_with_pivot(&raw mut (*this).__layout, &raw mut v, p);
        }
        Self::__make_iter(this, p)
    }
}

impl rt::Destroy for vector<*const ExpectationBase, allocator<*const ExpectationBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const ExpectationBase, allocator<*const ExpectationBase>>) {
        vector::destroy(this)
    }
}

impl rt::Destroy for vector<path, allocator<path>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<path, allocator<path>>) { vector::destroy_2(this) }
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
        vector::destroy(this)
    }
}

impl rt::Destroy for vector<EditType, allocator<EditType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<EditType, allocator<EditType>>) { vector::destroy(this) }
}

impl rt::Destroy for GlobalTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalTrace) { GlobalTrace::destroy(this) }
}

impl rt::Destroy for vector<InstructionStatisticsEntry, allocator<InstructionStatisticsEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<InstructionStatisticsEntry, allocator<InstructionStatisticsEntry>>) {
        vector::destroy(this)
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
        rt::check!(le_2(iterator::cmp(__first, __last), CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = VectorLayoutContextGlobal::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__first, Self::begin_mut(this)));
        if !eq_wrap_iter_wrap_iter(__first, __last) {
            Self::__destruct_at_end_ptr(
                this,
                move_(
                    p.offset(sub_wrap_iter(__last, __first)),
                    VectorLayoutContextGlobal::__end_ptr_mut(&raw mut (*this).__layout),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }
}
