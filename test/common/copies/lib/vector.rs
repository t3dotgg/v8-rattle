//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h, third_party/libc++/src/include/__vector/erase.h, third_party/libc++/src/include/__vector/layout.h, third_party/libc++/src/include/__vector/vector.h

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_context::Context;
use crate::include::v8_local_handle::Local;
use crate::include::v8_persistent_handle::Global;
use crate::lib::iterator;
use crate::lib::compare::{CmpUnspecifiedParam, SYNTH_THREE_WAY, le_2, strong_ordering};
use crate::lib::filesystem::path;
use crate::lib::iterator::{
    __wrap_iter, distance_4, eq_wrap_iter_wrap_iter, istreambuf_iterator, sub_wrap_iter, sub_wrap_iter_ptr_wrap_iter,
};
use crate::lib::memory::{AllocatorTraitsStringBasicString, __temp_value, allocator, allocator_traits};
use crate::lib::split_buffer::{SplitBufferSizeLayoutPath, SplitBufferSizeLayoutWasmType, __split_buffer};
use crate::lib::string::basic_string;
use crate::lib::utility::{__exception_guard_noexceptions, __make_exception_guard};
use crate::lib::vector::{
    VectorConstructTransactionEditTypeAllocator, VectorConstructTransactionEditTypeVectorAllocator,
    VectorConstructTransactionExpectationBase, VectorConstructTransactionExpectationBase_2,
    VectorConstructTransactionF64VectorAllocator, VectorConstructTransactionPath,
    VectorConstructTransactionStringAllocator, VectorConstructTransactionTestSuite,
    VectorConstructTransactionV8URLBreakpoint, VectorConstructTransactionWasmValuePairAllocator,
    VectorConstructTransactionWasmValueVariantAllocator, VectorContextGlobalAllocator, VectorDestroyVectorWasmType,
    VectorEditTypeAllocator, VectorEditTypeVectorAllocator, VectorExpectationBasePtrAllocator,
    VectorExpectationBasePtrAllocator_2, VectorExpectationBaseSharedPtrAllocator, VectorF64VectorAllocator,
    VectorGlobalTraceEntry, VectorInstructionStatisticsEntry, VectorLayoutContextGlobalAllocator, VectorLayoutPath,
    VectorLayoutStringAllocator, VectorLayoutWasmType, VectorMemoryTraceEntry, VectorPath, VectorSetupGlobalTask,
    VectorStringAllocator, VectorU16Allocator, VectorWasmType, VectorWasmValuePairAllocator,
    VectorWasmValueVariantAllocator,
};
use crate::test_::common::copies::lib::algorithm::{lexicographical_compare_three_way, move_, remove};
use crate::test_::common::copies::lib::iterator::eq;

#[inline]
pub unsafe fn cmp(__x: *const VectorU16Allocator, __y: *const VectorU16Allocator) -> strong_ordering {
    lexicographical_compare_three_way(
        VectorU16Allocator::begin_const(__x),
        VectorU16Allocator::end_const(__x),
        VectorU16Allocator::begin_const(__y),
        VectorU16Allocator::end_const(__y),
        SYNTH_THREE_WAY,
    )
}

#[inline]
pub unsafe fn erase(__c: *mut VectorContextGlobalAllocator, __v: *const Local<Context>) -> usize {
    let old_size = VectorContextGlobalAllocator::size(__c);
    VectorContextGlobalAllocator::erase_wrap_iter_context(
        __c,
        __wrap_iter::<*const Global<Context>>::from_ptr(remove(
            VectorContextGlobalAllocator::begin(__c),
            VectorContextGlobalAllocator::end(__c),
            __v,
        )),
        __wrap_iter::<*const Global<Context>>::from_ptr(VectorContextGlobalAllocator::end(__c)),
    );
    old_size.wrapping_sub(VectorContextGlobalAllocator::size(__c))
}

impl VectorLayoutPath {
    #[inline]
    pub unsafe fn __relocate_path(this: *mut Self, __buffer: *mut __split_buffer<path>) {
        SplitBufferSizeLayoutPath::__relocate_path(
            __buffer as *mut SplitBufferSizeLayoutPath,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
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

impl rt::Destroy for VectorConstructTransactionWasmValuePairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmValuePairAllocator) {
        VectorConstructTransactionWasmValuePairAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionWasmValueVariantAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmValueVariantAllocator) {
        VectorConstructTransactionWasmValueVariantAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionF64VectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF64VectorAllocator) {
        VectorConstructTransactionF64VectorAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionEditTypeVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionEditTypeVectorAllocator) {
        VectorConstructTransactionEditTypeVectorAllocator::destroy(this)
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

impl VectorWasmType {
    #[inline]
    pub unsafe fn construct_with_first(this: *mut Self, __first: istreambuf_iterator, __last: istreambuf_iterator) {
        (*this).__layout = VectorLayoutWasmType::new();
        Self::__init_with_sentinel(this, __first, __last);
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
        rt::object!(
            v = __split_buffer::<u8>::construct_usize(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutWasmType::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutWasmType::end(v as *mut SplitBufferSizeLayoutWasmType);
        allocator_traits::<allocator<u8>>::construct_u8(
            *VectorLayoutWasmType::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutWasmType::__set_sentinel(v as *mut SplitBufferSizeLayoutWasmType, end);
        VectorLayoutWasmType::__relocate_split_buffer_ref_2(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i8(this: *mut Self, __args: i8) -> *mut u8 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<u8>>::construct_u8(
                *VectorLayoutWasmType::__alloc(&raw mut (*this).__layout),
                VectorLayoutWasmType::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutWasmType::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_i8(this, __args);
        }
        VectorLayoutWasmType::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorStringAllocator {
    #[inline]
    pub unsafe fn construct_with_first_first_string_ptr___wrap_iter_2(
        this: *mut Self,
        __first: __wrap_iter<*const basic_string<i8>>,
        __last: __wrap_iter<*const basic_string<i8>>,
    ) {
        (*this).__layout = VectorLayoutStringAllocator::new();
        let n = distance_4::<__wrap_iter<*const basic_string<i8>>, *const basic_string<i8>>(__first, __last) as usize;
        Self::__init_with_size_7::<__wrap_iter<*const basic_string<i8>>>(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_string_2(this: *mut Self, __args: *mut basic_string<i8>) {
        rt::scoped!(
            VectorConstructTransactionStringAllocator,
            tx = VectorConstructTransactionStringAllocator::new(this, 1)
        );
        AllocatorTraitsStringBasicString::construct_string_string::<*mut basic_string<i8>>(
            *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout),
            tx.__pos,
            __args,
        );
        tx.__pos = tx.__pos.add(1);
    }

    #[inline]
    pub unsafe fn insert_move_string_2(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
        __x: *mut basic_string<i8>,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        Self::emplace_string_2(this, __position, __x)
    }

    #[inline]
    pub unsafe fn emplace_string_2(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
        __args: *mut basic_string<i8>,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        let mut p = VectorLayoutStringAllocator::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<basic_string<i8>>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = VectorLayoutStringAllocator::__end_ptr(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity_string_2(this, __args);
            } else {
                rt::object!(
                    tmp = __temp_value::<basic_string<i8>>::construct_string_2(
                        VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout),
                        __args
                    )
                );
                Self::__move_range_string(this, p, end, p.add(1));
                <basic_string<i8>>::assign_move(p, __temp_value::<basic_string<i8>>::get(tmp));
            }
        } else {
            rt::object!(
                v = __split_buffer::<basic_string<i8>>::construct(
                    Self::__recommend(this, Self::size(this).wrapping_add(1)),
                    rt::ptr_diff(p, VectorLayoutStringAllocator::__begin_ptr(&raw mut (*this).__layout)) as usize,
                    *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout)
                )
            );
            __split_buffer::<basic_string<i8>>::emplace_back_string_2(v, __args);
            p = VectorLayoutStringAllocator::__relocate_with_pivot::<__split_buffer<basic_string<i8>>>(
                &raw mut (*this).__layout,
                v,
                p,
            );
        }
        Self::__make_iter(this, p)
    }
}

impl VectorPath {
    #[inline]
    pub unsafe fn construct_copy_path(this: *mut Self, __x: *const Self) {
        (*this).__layout = VectorLayoutPath::with_a_allocator(
            allocator_traits::<allocator<path>>::select_on_container_copy_construction(
                *VectorLayoutPath::__alloc_const(&raw const (*__x).__layout),
            ),
        );
        Self::__init_with_size_5::<*const path>(
            this,
            VectorLayoutPath::__begin_ptr_const(&raw const (*__x).__layout),
            VectorLayoutPath::__end_ptr_const(&raw const (*__x).__layout),
            Self::size(__x),
        );
    }

    ///
    /// [vector.modifiers], modifiers
    ///
    #[inline]
    pub unsafe fn push_back_path(this: *mut Self, __x: *const path) {
        Self::emplace_back_path::<*const path>(this, __x);
    }

    #[inline]
    pub unsafe fn push_back_move_path(this: *mut Self, __x: *mut path) {
        Self::emplace_back_path::<*mut path>(this, __x);
    }
}

impl rt::Destroy for VectorExpectationBasePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorExpectationBasePtrAllocator) { VectorExpectationBasePtrAllocator::destroy(this) }
}

impl rt::Destroy for VectorPath {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPath) { VectorPath::destroy_2(this) }
}

impl rt::Destroy for VectorWasmValuePairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmValuePairAllocator) { VectorWasmValuePairAllocator::destroy(this) }
}

impl rt::Destroy for VectorExpectationBaseSharedPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorExpectationBaseSharedPtrAllocator) {
        VectorExpectationBaseSharedPtrAllocator::destroy_2(this)
    }
}

impl rt::Destroy for VectorSetupGlobalTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSetupGlobalTask) { VectorSetupGlobalTask::destroy_2(this) }
}

impl rt::Destroy for VectorWasmValueVariantAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmValueVariantAllocator) { VectorWasmValueVariantAllocator::destroy(this) }
}

impl rt::Destroy for VectorF64VectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorF64VectorAllocator) { VectorF64VectorAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorEditTypeVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEditTypeVectorAllocator) { VectorEditTypeVectorAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorExpectationBasePtrAllocator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorExpectationBasePtrAllocator_2) {
        VectorExpectationBasePtrAllocator_2::destroy(this)
    }
}

impl rt::Destroy for VectorEditTypeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEditTypeAllocator) { VectorEditTypeAllocator::destroy(this) }
}

impl rt::Destroy for VectorGlobalTraceEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGlobalTraceEntry) { VectorGlobalTraceEntry::destroy(this) }
}

impl rt::Destroy for VectorInstructionStatisticsEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorInstructionStatisticsEntry) { VectorInstructionStatisticsEntry::destroy(this) }
}

impl rt::Destroy for VectorMemoryTraceEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMemoryTraceEntry) { VectorMemoryTraceEntry::destroy(this) }
}

impl VectorContextGlobalAllocator {
    #[inline]
    pub unsafe fn erase_wrap_iter_context(
        this: *mut Self,
        __first: __wrap_iter<*const Global<Context>>,
        __last: __wrap_iter<*const Global<Context>>,
    ) -> __wrap_iter<*mut Global<Context>> {
        rt::check!(le_2(iterator::cmp::<Global<Context>>(__first, __last), CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = VectorLayoutContextGlobalAllocator::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<Global<Context>>(__first, Self::begin(this)));
        if !eq_wrap_iter_wrap_iter::<Global<Context>>(__first, __last) {
            Self::__destruct_at_end_ptr(
                this,
                move_(
                    p.offset(sub_wrap_iter::<Global<Context>>(__last, __first)),
                    VectorLayoutContextGlobalAllocator::__end_ptr(&raw mut (*this).__layout),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }
}
