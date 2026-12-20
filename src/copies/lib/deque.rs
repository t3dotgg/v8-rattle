// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/deque

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_profiler::AllocationProfile_Node;
use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143, strong_ordering,
};
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_8171f;
use crate::lib::__memory::allocator::{allocator, allocator_pair_Nestability_unique_ptr_Task, allocator_pair_usize_usize};
use crate::lib::__memory::allocator_destructor::__allocator_destructor;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, unique_ptr_DelayedEventBase, unique_ptr_IdleTask, unique_ptr_TurbofanCompilationJob,
    unique_ptr_V8ConsoleMessage, unique_ptr___state_i8_ptr_3d8a,
};
use crate::lib::__split_buffer::{
    __Cr___split_buffer_1b0b7, __Cr___split_buffer_pointer_layout_422cf, __Cr___split_buffer_pointer_layout_dd893,
    __split_buffer_9d88, __split_buffer_pointer_layout_7054,
};
use crate::lib::__utility::exception_guard::{__Cr___make_exception_guard_T_135_366b1, __exception_guard_noexceptions};
use crate::lib::__utility::pair::{pair, pair_Tagged_String__i32};
use crate::lib::__vector::vector::vector_DeserializationUnit;
use crate::lib::deque::{
    __Cr_deque_04573, __Cr_deque_ed089, __Cr_op_eq_T_T_4611b, __Cr_op_eq_T_T_74c59, __Cr_op_sub_T_T_80411,
    __deque_iterator_09fb, __deque_iterator_167a, __deque_iterator_172a, __deque_iterator_2c75, __deque_iterator_3129,
    __deque_iterator_31f5, __deque_iterator_3904, __deque_iterator_CachedScript_11ce,
    __deque_iterator_CompressedEntry_701e, __deque_iterator_HeapEntry_f72d, __deque_iterator_HeapGraphEdge_2df6,
    __deque_iterator_Node_Node_ptr_95e4, __deque_iterator_State_State_ptr_4d3b, __deque_iterator___state_i8_f415,
    __deque_iterator_d6ff, __deque_iterator_eb47, __deque_iterator_f71c, __deque_iterator_fe89,
    __deque_iterator_pair_usize_usize_b982, __deque_iterator_unique_ptr_Task_9da9, deque_State,
    deque_pair_Nestability_unique_ptr_Task, deque_pair_usize_usize,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::regex::__state_i8;
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_e8486;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::codegen::safepoint_table::SafepointTableBuilder_CompressedEntry;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileInputQueue_FlushJobsForIsolate_Lambda;
use crate::src::copies::lib::__algorithm::move_::{move__16c9, move__8742};
use crate::src::copies::lib::__algorithm::move_backward::{move_backward_0746, move_backward_db85};
use crate::src::copies::lib::__algorithm::remove_if::remove_if_c66d;
use crate::src::copies::lib::__iterator::next::next_0973;
use crate::src::handles::handles::Handle;
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl_CachedScript;
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_Nestability;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::profiler::heap_snapshot_generator::{
    HeapEntry, HeapEntry_Type, HeapGraphEdge, HeapGraphEdge_Type, HeapSnapshot,
};
use crate::src::utils::bit_vector::BitVector;
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
use crate::third_party::inspector_protocol::crdtp::json::{Container, State};

impl __deque_iterator_eb47 {
    #[inline]
    pub unsafe fn __Cr_op_post_inc_i32_c2b13(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::__Cr_op_inc_7c36d::<32>(this);
        tmp
    }
}

impl __deque_iterator_fe89 {
    #[inline]
    pub unsafe fn __Cr_op_post_inc_i32_2ff3c(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::__Cr_op_inc_f0405::<32>(this);
        tmp
    }
}

#[inline]
pub unsafe fn op_cmp(__x: __deque_iterator_3904, __y: __deque_iterator_3904) -> strong_ordering {
    if __x.__m_iter_ < __y.__m_iter_ {
        return strong_ordering::less;
    }
    if __x.__m_iter_ == __y.__m_iter_ {
        return if __x.__ptr_ < __y.__ptr_ {
            strong_ordering::less
        } else if __x.__ptr_ > __y.__ptr_ {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        };
    }
    strong_ordering::greater
}

impl rt::Destroy for __Cr_deque_04573<__state_i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_deque_04573<__state_i8>) { __Cr_deque_04573::<__state_i8>::__Cr_dtor_6cf7e(this) }
}

impl rt::Destroy for __Cr_deque_04573<pair_Tagged_String__i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_deque_04573<pair_Tagged_String__i32>) {
        __Cr_deque_04573::<pair_Tagged_String__i32>::__Cr_dtor_9932f::<32, 32>(this)
    }
}

impl rt::Destroy for deque_pair_Nestability_unique_ptr_Task {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque_pair_Nestability_unique_ptr_Task) {
        deque_pair_Nestability_unique_ptr_Task::__Cr_dtor_add0e(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_pair_Tagged_String__i32___deque_block_range {
    pub __begin_: *mut pair_Tagged_String__i32,
    pub __end_: *mut pair_Tagged_String__i32,
}

impl deque_pair_Tagged_String__i32___deque_block_range {
    #[inline]
    pub unsafe fn new(__b: *mut pair_Tagged_String__i32, __e: *mut pair_Tagged_String__i32) -> Self {
        Self { __begin_: __b, __end_: __e }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_pair_Tagged_String__i32___deque_range {
    pub __pos_: __deque_iterator_d6ff,
    pub __end_: __deque_iterator_d6ff,
}

impl deque_pair_Tagged_String__i32___deque_range {
    #[inline]
    pub unsafe fn new(__pos: __deque_iterator_d6ff, __e: __deque_iterator_d6ff) -> Self {
        Self { __pos_: __pos, __end_: __e }
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> Self { *this }

    #[inline]
    pub unsafe fn end(this: *const Self) -> Self { Self::new((*this).__end_, (*this).__end_) }

    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> deque_pair_Tagged_String__i32___deque_block_range {
        if (*this).__pos_.__m_iter_ == (*this).__end_.__m_iter_ {
            return deque_pair_Tagged_String__i32___deque_block_range::new(
                (*this).__pos_.__ptr_,
                (*this).__end_.__ptr_,
            );
        }
        deque_pair_Tagged_String__i32___deque_block_range::new(
            (*this).__pos_.__ptr_,
            (*(*this).__pos_.__m_iter_).add(32),
        )
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).__pos_.__m_iter_ == (*this).__end_.__m_iter_ {
            (*this).__pos_ = (*this).__end_;
        } else {
            (*this).__pos_.__m_iter_ = (*this).__pos_.__m_iter_.add(1);
            (*this).__pos_.__ptr_ = *(*this).__pos_.__m_iter_;
        }
        this
    }
}

#[inline]
pub unsafe fn op_eq(
    __lhs: *const deque_pair_Tagged_String__i32___deque_range,
    __rhs: *const deque_pair_Tagged_String__i32___deque_range,
) -> bool {
    __Cr_op_eq_T_T_4611b::<pair_Tagged_String__i32>((*__lhs).__pos_, (*__rhs).__pos_)
}

#[inline]
pub unsafe fn op_ne(
    __lhs: *const deque_pair_Tagged_String__i32___deque_range,
    __rhs: *const deque_pair_Tagged_String__i32___deque_range,
) -> bool {
    !op_eq(__lhs, __rhs)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_pair_Tagged_String__i32__ConstructTransaction {
    pub __pos_: *mut pair_Tagged_String__i32,
    pub __end_: *mut pair_Tagged_String__i32,
    pub __begin_: *mut pair_Tagged_String__i32,
    pub __base_: *mut __Cr_deque_04573<pair_Tagged_String__i32>,
}

impl rt::Destroy for deque_pair_Tagged_String__i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque_pair_Tagged_String__i32__ConstructTransaction) {
        deque_pair_Tagged_String__i32__ConstructTransaction::dtor(this)
    }
}

impl deque_pair_Tagged_String__i32__ConstructTransaction {
    #[inline]
    pub unsafe fn new(
        __db: *mut __Cr_deque_04573<pair_Tagged_String__i32>,
        __r: deque_pair_Tagged_String__i32___deque_block_range,
    ) -> Self {
        Self { __pos_: __r.__begin_, __end_: __r.__end_, __begin_: __r.__begin_, __base_: __db }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let p_1 = __Cr_deque_04573::<pair_Tagged_String__i32>::__size((*this).__base_);
        *p_1 = (*p_1).wrapping_add(rt::ptr_diff((*this).__pos_, (*this).__begin_) as usize);
    }
}

impl __Cr_deque_04573<__state_i8> {
    #[inline]
    pub unsafe fn __Cr_dtor_6cf7e(this: *mut Self) {
        Self::__Cr_clear_ff3b8(this);
        let mut i = __Cr___split_buffer_pointer_layout_dd893::<*mut __state_i8>::begin(&raw mut (*this).__map_.base);
        let e = __Cr___split_buffer_pointer_layout_dd893::<*mut __state_i8>::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits::<allocator<__state_i8>>::__Cr_deallocate_T_T_usize_3a201(Self::__alloc(this), *i, 5);
            i = i.add(1);
        }
        __Cr___split_buffer_1b0b7::<*mut __state_i8>::__Cr_dtor_2dbef(&raw mut (*this).__map_);
    }

    pub unsafe fn push_back___state_i8_ref(this: *mut Self, __v: *mut __state_i8) {
        let a = Self::__alloc(this);
        if Self::__back_spare::<5>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<5>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<__state_i8>>::construct___state_i8___state_i8_0(
            *a,
            Self::__Cr_end_062c3::<5>(this).op_deref(),
            __v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }

    pub unsafe fn push_front(this: *mut Self, __v: *mut __state_i8) {
        let a = Self::__alloc(this);
        if Self::__front_spare(this) == 0 {
            Self::__add_front_capacity(this);
        }
        // __front_spare() >= 1
        let mut t_4 = Self::__Cr_begin_a401d::<5>(this);
        let a_2 = (*__deque_iterator___state_i8_f415::op_dec::<5>(&raw mut t_4)).op_deref();
        allocator_traits::<allocator<__state_i8>>::construct___state_i8___state_i8_0(*a, a_2, __v);
        (*this).__start_ = (*this).__start_.wrapping_sub(1);
        let p_5 = Self::__size(this);
        *p_5 = (*p_5).wrapping_add(1);
    }

    /// Create front capacity for one block of elements.
    /// Strong guarantee.  Either do it or don't touch anything.
    pub unsafe fn __add_front_capacity(this: *mut Self) {
        let a = Self::__alloc(this);
        // Else if __map_.size() < __map_.capacity() then we need to allocate 1 buffer
        // Else need to allocate 1 buffer, *and* we need to reallocate __map_.
        if Self::__back_spare::<5>(this) >= 5 {
            (*this).__start_ = (*this).__start_.wrapping_add(5);
            let mut pt =
                *__Cr___split_buffer_pointer_layout_dd893::<*mut __state_i8>::back(&raw mut (*this).__map_.base);
            __Cr___split_buffer_1b0b7::<*mut __state_i8>::pop_back(&raw mut (*this).__map_);
            __Cr___split_buffer_1b0b7::<*mut __state_i8>::__Cr_emplace_front_T_919_f8ecf(
                &raw mut (*this).__map_,
                &raw mut pt,
            );
        } else if __Cr___split_buffer_pointer_layout_dd893::<*mut __state_i8>::size(&raw const (*this).__map_.base)
            < __Cr___split_buffer_pointer_layout_dd893::<*mut __state_i8>::capacity(&raw const (*this).__map_.base)
        {
            // we can put the new buffer into the map, but don't shift things around
            // until all buffers are allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __Cr___split_buffer_pointer_layout_dd893::<*mut __state_i8>::__front_spare(
                &raw const (*this).__map_.base,
            ) > 0
            {
                __Cr___split_buffer_1b0b7::<*mut __state_i8>::__Cr_emplace_front_T_919_f8ecf(
                    &raw mut (*this).__map_,
                    &mut allocator_traits::<allocator<__state_i8>>::__Cr_allocate_T_usize_1ae15(a, 5),
                );
            } else {
                __Cr___split_buffer_1b0b7::<*mut __state_i8>::__Cr_emplace_back_T_943_48ad5(
                    &raw mut (*this).__map_,
                    &mut allocator_traits::<allocator<__state_i8>>::__Cr_allocate_T_usize_1ae15(a, 5),
                );
                // Done allocating, reorder capacity
                let mut pt_2 =
                    *__Cr___split_buffer_pointer_layout_dd893::<*mut __state_i8>::back(&raw mut (*this).__map_.base);
                __Cr___split_buffer_1b0b7::<*mut __state_i8>::pop_back(&raw mut (*this).__map_);
                __Cr___split_buffer_1b0b7::<*mut __state_i8>::__Cr_emplace_front_T_919_f8ecf(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
            (*this).__start_ =
                if __Cr___split_buffer_pointer_layout_dd893::<*mut __state_i8>::size(&raw const (*this).__map_.base)
                    == 1
                {
                    (5isize / 2) as usize
                } else {
                    (*this).__start_.wrapping_add(5)
                };
        } else {
            rt::local!(buf, __Cr___split_buffer_1b0b7<*mut __state_i8>);
            __Cr___split_buffer_1b0b7::<*mut __state_i8>::__Cr_ctor_usize_usize_T_facd5(
                buf,
                2usize
                    .wrapping_mul(__Cr___split_buffer_pointer_layout_dd893::<*mut __state_i8>::capacity(
                        &raw const (*this).__map_.base,
                    ))
                    .max(1),
                0,
                *__Cr___split_buffer_pointer_layout_dd893::<*mut __state_i8>::__get_allocator(
                    &raw mut (*this).__map_.base,
                ),
            );
            let _buf = rt::guard(buf);
            let mut hold = unique_ptr___state_i8_ptr_3d8a::new_T_T_176(
                allocator_traits::<allocator<__state_i8>>::__Cr_allocate_T_usize_1ae15(a, 5),
                __allocator_destructor::<allocator<__state_i8>>::new(a, 5),
            );
            let _hold = rt::guard(&raw mut hold);
            __Cr___split_buffer_1b0b7::<*mut __state_i8>::__Cr_emplace_back_T_943_48ad5(
                buf,
                &mut unique_ptr___state_i8_ptr_3d8a::__Cr_get_const_01239(&raw const hold),
            );
            unique_ptr___state_i8_ptr_3d8a::release(&raw mut hold);
            let mut i =
                __Cr___split_buffer_pointer_layout_dd893::<*mut __state_i8>::begin(&raw mut (*this).__map_.base);
            while i != __Cr___split_buffer_pointer_layout_dd893::<*mut __state_i8>::end(&raw mut (*this).__map_.base) {
                __Cr___split_buffer_1b0b7::<*mut __state_i8>::__Cr_emplace_back_T_943_48ad5(buf, i);
                i = i.add(1);
            }
            __Cr___split_buffer_1b0b7::<*mut __state_i8>::__swap_without_allocator(&raw mut (*this).__map_, buf);
            (*this).__start_ =
                if __Cr___split_buffer_pointer_layout_dd893::<*mut __state_i8>::size(&raw const (*this).__map_.base)
                    == 1
                {
                    (5isize / 2) as usize
                } else {
                    (*this).__start_.wrapping_add(5)
                };
        }
    }

    pub unsafe fn __Cr_pop_back_1f0a6(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a = Self::__alloc(this);
        let p = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        allocator_traits::<allocator<__state_i8>>::destroy___state_i8_0(
            *a,
            (*__Cr___split_buffer_pointer_layout_dd893::<*mut __state_i8>::begin(&raw mut (*this).__map_.base)
                .add(p / 5))
            .add(p % 5),
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__Cr___maybe_remove_back_spare_bool_da0c9::<5>(this, true);
    }

    #[inline]
    pub unsafe fn __Cr_clear_ff3b8(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::__Cr_begin_a401d::<5>(this);
        let e = Self::__Cr_end_062c3::<5>(this);
        while !__Cr_op_eq_T_T_4611b::<__state_i8>(i, e) {
            allocator_traits::<allocator<__state_i8>>::destroy___state_i8_0(*a, i.op_deref());
            __deque_iterator___state_i8_f415::__Cr_op_inc_f0405::<5>(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __Cr___split_buffer_pointer_layout_dd893::<*mut __state_i8>::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits::<allocator<__state_i8>>::__Cr_deallocate_T_T_usize_3a201(
                a,
                *__Cr___split_buffer_1b0b7::<*mut __state_i8>::front(&raw mut (*this).__map_),
                5,
            );
            __Cr___split_buffer_1b0b7::<*mut __state_i8>::pop_front(&raw mut (*this).__map_);
        }
        match __Cr___split_buffer_pointer_layout_dd893::<*mut __state_i8>::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (5isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 5;
            }
            _ => {}
        }
    }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn __Cr_dtor_add0e(this: *mut Self) {
        Self::__Cr_clear_62ed8(this);
        let mut i = __split_buffer_pointer_layout_7054::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_7054::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits::<allocator_pair_Nestability_unique_ptr_Task>::__Cr_deallocate_T_T_usize_3a201(
                Self::__alloc(this),
                *i,
                32,
            );
            i = i.add(1);
        }
        __split_buffer_9d88::__Cr_dtor_2dbef(&raw mut (*this).__map_);
    }

    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __deque_iterator_eb47 { Self::begin_const::<32>(this) }

    #[inline]
    pub unsafe fn cend(this: *const Self) -> __deque_iterator_eb47 { Self::end_const::<32>(this) }

    pub unsafe fn push_back_pair_Nestability_unique_ptr_Task_ref(
        this: *mut Self,
        __v: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    ) {
        let a = Self::__alloc(this);
        if Self::__back_spare::<32>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<32>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator_pair_Nestability_unique_ptr_Task>::__Cr_construct_T_T_T_361_f184f(
            *a,
            Self::__Cr_end_062c3::<32>(this).op_deref(),
            __v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }

    pub unsafe fn __Cr_pop_front_3d2d3(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a = Self::__alloc(this);
        allocator_traits::<allocator_pair_Nestability_unique_ptr_Task>::__Cr_destroy_T_T_372_0dd5d::<
            DefaultForegroundTaskRunner_Nestability,
        >(
            *a,
            (*__split_buffer_pointer_layout_7054::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 32))
                .add((*this).__start_ % 32),
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__Cr___maybe_remove_front_spare_bool_95cb7::<32>(this, true);
    }

    pub unsafe fn erase(this: *mut Self, __f: __deque_iterator_eb47) -> __deque_iterator_fe89 {
        rt::check!(!__Cr_op_eq_T_T_74c59::<pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>>(__f, __deque_iterator_eb47::new_331(Self::__Cr_end_062c3::<32>(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"deque:2334: libc++ Hardening assertion __f != end() failed: deque::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let b = Self::__Cr_begin_a401d::<32>(this);
        let pos = __Cr_op_sub_T_T_80411::<pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>, 32>(
            __f,
            __deque_iterator_eb47::new_331(b),
        );
        let p = b.op_add::<32>(pos);
        let a = Self::__alloc(this);
        if pos as usize <= Self::size(this).wrapping_sub(1) / 2 {
            // erase from front
            move_backward_db85(b, p, next_0973(p, 1));
            allocator_traits::<allocator_pair_Nestability_unique_ptr_Task>::__Cr_destroy_T_T_372_0dd5d::<
                DefaultForegroundTaskRunner_Nestability,
            >(*a, b.op_deref());
            let p_1 = Self::__size(this);
            *p_1 = (*p_1).wrapping_sub(1);
            (*this).__start_ = (*this).__start_.wrapping_add(1);
            Self::__Cr___maybe_remove_front_spare_bool_95cb7::<32>(this, true);
        } else {
            // erase from back
            let i = move__8742(next_0973(p, 1), Self::__Cr_end_062c3::<32>(this), p);
            allocator_traits::<allocator_pair_Nestability_unique_ptr_Task>::__Cr_destroy_T_T_372_0dd5d::<
                DefaultForegroundTaskRunner_Nestability,
            >(*a, i.op_deref());
            let p_2 = Self::__size(this);
            *p_2 = (*p_2).wrapping_sub(1);
            Self::__Cr___maybe_remove_back_spare_bool_da0c9::<32>(this, true);
        }
        Self::__Cr_begin_a401d::<32>(this).op_add::<32>(pos)
    }

    #[inline]
    pub unsafe fn __Cr_clear_62ed8(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::__Cr_begin_a401d::<32>(this);
        let e = Self::__Cr_end_062c3::<32>(this);
        while !__Cr_op_eq_T_T_4611b::<pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>>(i, e) {
            allocator_traits::<allocator_pair_Nestability_unique_ptr_Task>::__Cr_destroy_T_T_372_0dd5d::<
                DefaultForegroundTaskRunner_Nestability,
            >(*a, i.op_deref());
            __deque_iterator_fe89::__Cr_op_inc_f0405::<32>(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_7054::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits::<allocator_pair_Nestability_unique_ptr_Task>::__Cr_deallocate_T_T_usize_3a201(
                a,
                *__split_buffer_9d88::front(&raw mut (*this).__map_),
                32,
            );
            __split_buffer_9d88::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_7054::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (32isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 32;
            }
            _ => {}
        }
    }
}

impl __Cr_deque_04573<unique_ptr_IdleTask> {
    #[inline]
    pub unsafe fn __Cr_dtor_7e406(this: *mut Self) {
        Self::__Cr_clear_83c42(this);
        let mut i =
            __Cr___split_buffer_pointer_layout_dd893::<*mut unique_ptr_IdleTask>::begin(&raw mut (*this).__map_.base);
        let e = __Cr___split_buffer_pointer_layout_dd893::<*mut unique_ptr_IdleTask>::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits::<allocator<unique_ptr_IdleTask>>::__Cr_deallocate_T_T_usize_3a201(
                Self::__alloc(this),
                *i,
                64,
            );
            i = i.add(1);
        }
        __Cr___split_buffer_1b0b7::<*mut unique_ptr_IdleTask>::__Cr_dtor_2dbef(&raw mut (*this).__map_);
    }

    pub unsafe fn __Cr_pop_front_76e38(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a = Self::__alloc(this);
        allocator_traits::<allocator<unique_ptr_IdleTask>>::destroy_unique_ptr_IdleTask_0(
            *a,
            (*__Cr___split_buffer_pointer_layout_dd893::<*mut unique_ptr_IdleTask>::begin(
                &raw mut (*this).__map_.base,
            )
            .add((*this).__start_ / 64))
            .add((*this).__start_ % 64),
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__Cr___maybe_remove_front_spare_bool_95cb7::<64>(this, true);
    }

    #[inline]
    pub unsafe fn __Cr_clear_83c42(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::__Cr_begin_a401d::<64>(this);
        let e = Self::__Cr_end_062c3::<64>(this);
        while !__Cr_op_eq_T_T_4611b::<unique_ptr_IdleTask>(i, e) {
            allocator_traits::<allocator<unique_ptr_IdleTask>>::destroy_unique_ptr_IdleTask_0(*a, i.op_deref());
            __deque_iterator_172a::__Cr_op_inc_f0405::<64>(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __Cr___split_buffer_pointer_layout_dd893::<*mut unique_ptr_IdleTask>::size(&raw const (*this).__map_.base)
            > 2
        {
            allocator_traits::<allocator<unique_ptr_IdleTask>>::__Cr_deallocate_T_T_usize_3a201(
                a,
                *__Cr___split_buffer_1b0b7::<*mut unique_ptr_IdleTask>::front(&raw mut (*this).__map_),
                64,
            );
            __Cr___split_buffer_1b0b7::<*mut unique_ptr_IdleTask>::pop_front(&raw mut (*this).__map_);
        }
        match __Cr___split_buffer_pointer_layout_dd893::<*mut unique_ptr_IdleTask>::size(&raw const (*this).__map_.base)
        {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl __Cr_deque_04573<__Cr_unique_ptr_Task_abff1> {
    #[inline]
    pub unsafe fn __Cr_dtor_5194d(this: *mut Self) {
        Self::__Cr_clear_e4ed5(this);
        let mut i = __Cr___split_buffer_pointer_layout_dd893::<*mut __Cr_unique_ptr_Task_abff1>::begin(
            &raw mut (*this).__map_.base,
        );
        let e = __Cr___split_buffer_pointer_layout_dd893::<*mut __Cr_unique_ptr_Task_abff1>::end(
            &raw mut (*this).__map_.base,
        );
        while i != e {
            allocator_traits::<allocator<__Cr_unique_ptr_Task_abff1>>::__Cr_deallocate_T_T_usize_3a201(
                Self::__alloc(this),
                *i,
                64,
            );
            i = i.add(1);
        }
        __Cr___split_buffer_1b0b7::<*mut __Cr_unique_ptr_Task_abff1>::__Cr_dtor_2dbef(&raw mut (*this).__map_);
    }

    pub unsafe fn __Cr_pop_front_1e2ae(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a = Self::__alloc(this);
        allocator_traits::<allocator<__Cr_unique_ptr_Task_abff1>>::destroy_unique_ptr_Task_0(
            *a,
            (*__Cr___split_buffer_pointer_layout_dd893::<*mut __Cr_unique_ptr_Task_abff1>::begin(
                &raw mut (*this).__map_.base,
            )
            .add((*this).__start_ / 64))
            .add((*this).__start_ % 64),
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__Cr___maybe_remove_front_spare_bool_95cb7::<64>(this, true);
    }

    #[inline]
    pub unsafe fn __Cr_clear_e4ed5(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::__Cr_begin_a401d::<64>(this);
        let e = Self::__Cr_end_062c3::<64>(this);
        while !__Cr_op_eq_T_T_4611b::<__Cr_unique_ptr_Task_abff1>(i, e) {
            allocator_traits::<allocator<__Cr_unique_ptr_Task_abff1>>::destroy_unique_ptr_Task_0(*a, i.op_deref());
            __deque_iterator_unique_ptr_Task_9da9::__Cr_op_inc_f0405::<64>(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __Cr___split_buffer_pointer_layout_dd893::<*mut __Cr_unique_ptr_Task_abff1>::size(
            &raw const (*this).__map_.base,
        ) > 2
        {
            allocator_traits::<allocator<__Cr_unique_ptr_Task_abff1>>::__Cr_deallocate_T_T_usize_3a201(
                a,
                *__Cr___split_buffer_1b0b7::<*mut __Cr_unique_ptr_Task_abff1>::front(&raw mut (*this).__map_),
                64,
            );
            __Cr___split_buffer_1b0b7::<*mut __Cr_unique_ptr_Task_abff1>::pop_front(&raw mut (*this).__map_);
        }
        match __Cr___split_buffer_pointer_layout_dd893::<*mut __Cr_unique_ptr_Task_abff1>::size(
            &raw const (*this).__map_.base,
        ) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl __Cr_deque_04573<unique_ptr_TurbofanCompilationJob> {
    #[inline]
    pub unsafe fn __Cr_dtor_be762(this: *mut Self) {
        Self::__Cr_clear_c15ee(this);
        let mut i = __Cr___split_buffer_pointer_layout_dd893::<*mut unique_ptr_TurbofanCompilationJob>::begin(
            &raw mut (*this).__map_.base,
        );
        let e = __Cr___split_buffer_pointer_layout_dd893::<*mut unique_ptr_TurbofanCompilationJob>::end(
            &raw mut (*this).__map_.base,
        );
        while i != e {
            allocator_traits::<allocator<unique_ptr_TurbofanCompilationJob>>::__Cr_deallocate_T_T_usize_3a201(
                Self::__alloc(this),
                *i,
                64,
            );
            i = i.add(1);
        }
        __Cr___split_buffer_1b0b7::<*mut unique_ptr_TurbofanCompilationJob>::__Cr_dtor_2dbef(&raw mut (*this).__map_);
    }

    pub unsafe fn __Cr_pop_front_15a49(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a = Self::__alloc(this);
        allocator_traits::<allocator<unique_ptr_TurbofanCompilationJob>>::destroy_366a(
            *a,
            (*__Cr___split_buffer_pointer_layout_dd893::<*mut unique_ptr_TurbofanCompilationJob>::begin(
                &raw mut (*this).__map_.base,
            )
            .add((*this).__start_ / 64))
            .add((*this).__start_ % 64),
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__Cr___maybe_remove_front_spare_bool_95cb7::<64>(this, true);
    }

    #[inline]
    pub unsafe fn __Cr_clear_c15ee(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::__Cr_begin_a401d::<64>(this);
        let e = Self::__Cr_end_062c3::<64>(this);
        while !__Cr_op_eq_T_T_4611b::<unique_ptr_TurbofanCompilationJob>(i, e) {
            allocator_traits::<allocator<unique_ptr_TurbofanCompilationJob>>::destroy_366a(*a, i.op_deref());
            __deque_iterator_09fb::__Cr_op_inc_f0405::<64>(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __Cr___split_buffer_pointer_layout_dd893::<*mut unique_ptr_TurbofanCompilationJob>::size(
            &raw const (*this).__map_.base,
        ) > 2
        {
            allocator_traits::<allocator<unique_ptr_TurbofanCompilationJob>>::__Cr_deallocate_T_T_usize_3a201(
                a,
                *__Cr___split_buffer_1b0b7::<*mut unique_ptr_TurbofanCompilationJob>::front(&raw mut (*this).__map_),
                64,
            );
            __Cr___split_buffer_1b0b7::<*mut unique_ptr_TurbofanCompilationJob>::pop_front(&raw mut (*this).__map_);
        }
        match __Cr___split_buffer_pointer_layout_dd893::<*mut unique_ptr_TurbofanCompilationJob>::size(
            &raw const (*this).__map_.base,
        ) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl __Cr_deque_04573<unique_ptr_DelayedEventBase> {
    #[inline]
    pub unsafe fn __Cr_dtor_b6e5f(this: *mut Self) {
        Self::__Cr_clear_3da20(this);
        let mut i = __Cr___split_buffer_pointer_layout_dd893::<*mut unique_ptr_DelayedEventBase>::begin(
            &raw mut (*this).__map_.base,
        );
        let e = __Cr___split_buffer_pointer_layout_dd893::<*mut unique_ptr_DelayedEventBase>::end(
            &raw mut (*this).__map_.base,
        );
        while i != e {
            allocator_traits::<allocator<unique_ptr_DelayedEventBase>>::__Cr_deallocate_T_T_usize_3a201(
                Self::__alloc(this),
                *i,
                64,
            );
            i = i.add(1);
        }
        __Cr___split_buffer_1b0b7::<*mut unique_ptr_DelayedEventBase>::__Cr_dtor_2dbef(&raw mut (*this).__map_);
    }

    pub unsafe fn __Cr_pop_front_5a5b9(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a = Self::__alloc(this);
        allocator_traits::<allocator<unique_ptr_DelayedEventBase>>::destroy_unique_ptr_DelayedEventBase_0(
            *a,
            (*__Cr___split_buffer_pointer_layout_dd893::<*mut unique_ptr_DelayedEventBase>::begin(
                &raw mut (*this).__map_.base,
            )
            .add((*this).__start_ / 64))
            .add((*this).__start_ % 64),
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__Cr___maybe_remove_front_spare_bool_95cb7::<64>(this, true);
    }

    #[inline]
    pub unsafe fn __Cr_clear_3da20(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::__Cr_begin_a401d::<64>(this);
        let e = Self::__Cr_end_062c3::<64>(this);
        while !__Cr_op_eq_T_T_4611b::<unique_ptr_DelayedEventBase>(i, e) {
            allocator_traits::<allocator<unique_ptr_DelayedEventBase>>::destroy_unique_ptr_DelayedEventBase_0(
                *a,
                i.op_deref(),
            );
            __deque_iterator_2c75::__Cr_op_inc_f0405::<64>(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __Cr___split_buffer_pointer_layout_dd893::<*mut unique_ptr_DelayedEventBase>::size(
            &raw const (*this).__map_.base,
        ) > 2
        {
            allocator_traits::<allocator<unique_ptr_DelayedEventBase>>::__Cr_deallocate_T_T_usize_3a201(
                a,
                *__Cr___split_buffer_1b0b7::<*mut unique_ptr_DelayedEventBase>::front(&raw mut (*this).__map_),
                64,
            );
            __Cr___split_buffer_1b0b7::<*mut unique_ptr_DelayedEventBase>::pop_front(&raw mut (*this).__map_);
        }
        match __Cr___split_buffer_pointer_layout_dd893::<*mut unique_ptr_DelayedEventBase>::size(
            &raw const (*this).__map_.base,
        ) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl __Cr_deque_04573<unique_ptr_V8ConsoleMessage> {
    #[inline]
    pub unsafe fn __Cr_dtor_c01c7(this: *mut Self) {
        Self::__Cr_clear_a2927(this);
        let mut i = __Cr___split_buffer_pointer_layout_dd893::<*mut unique_ptr_V8ConsoleMessage>::begin(
            &raw mut (*this).__map_.base,
        );
        let e = __Cr___split_buffer_pointer_layout_dd893::<*mut unique_ptr_V8ConsoleMessage>::end(
            &raw mut (*this).__map_.base,
        );
        while i != e {
            allocator_traits::<allocator<unique_ptr_V8ConsoleMessage>>::__Cr_deallocate_T_T_usize_3a201(
                Self::__alloc(this),
                *i,
                64,
            );
            i = i.add(1);
        }
        __Cr___split_buffer_1b0b7::<*mut unique_ptr_V8ConsoleMessage>::__Cr_dtor_2dbef(&raw mut (*this).__map_);
    }

    pub unsafe fn __Cr_pop_front_bc8ef(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a = Self::__alloc(this);
        allocator_traits::<allocator<unique_ptr_V8ConsoleMessage>>::destroy_unique_ptr_V8ConsoleMessage_0(
            *a,
            (*__Cr___split_buffer_pointer_layout_dd893::<*mut unique_ptr_V8ConsoleMessage>::begin(
                &raw mut (*this).__map_.base,
            )
            .add((*this).__start_ / 64))
            .add((*this).__start_ % 64),
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__Cr___maybe_remove_front_spare_bool_95cb7::<64>(this, true);
    }

    #[inline]
    pub unsafe fn __Cr_clear_a2927(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::__Cr_begin_a401d::<64>(this);
        let e = Self::__Cr_end_062c3::<64>(this);
        while !__Cr_op_eq_T_T_4611b::<unique_ptr_V8ConsoleMessage>(i, e) {
            allocator_traits::<allocator<unique_ptr_V8ConsoleMessage>>::destroy_unique_ptr_V8ConsoleMessage_0(
                *a,
                i.op_deref(),
            );
            __deque_iterator_3129::__Cr_op_inc_f0405::<64>(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __Cr___split_buffer_pointer_layout_dd893::<*mut unique_ptr_V8ConsoleMessage>::size(
            &raw const (*this).__map_.base,
        ) > 2
        {
            allocator_traits::<allocator<unique_ptr_V8ConsoleMessage>>::__Cr_deallocate_T_T_usize_3a201(
                a,
                *__Cr___split_buffer_1b0b7::<*mut unique_ptr_V8ConsoleMessage>::front(&raw mut (*this).__map_),
                64,
            );
            __Cr___split_buffer_1b0b7::<*mut unique_ptr_V8ConsoleMessage>::pop_front(&raw mut (*this).__map_);
        }
        match __Cr___split_buffer_pointer_layout_dd893::<*mut unique_ptr_V8ConsoleMessage>::size(
            &raw const (*this).__map_.base,
        ) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl __Cr_deque_04573<vector_DeserializationUnit> {
    #[inline]
    pub unsafe fn __Cr_dtor_f5d23(this: *mut Self) {
        Self::__Cr_clear_0e1a3(this);
        let mut i = __Cr___split_buffer_pointer_layout_dd893::<*mut vector_DeserializationUnit>::begin(
            &raw mut (*this).__map_.base,
        );
        let e = __Cr___split_buffer_pointer_layout_dd893::<*mut vector_DeserializationUnit>::end(
            &raw mut (*this).__map_.base,
        );
        while i != e {
            allocator_traits::<allocator<vector_DeserializationUnit>>::__Cr_deallocate_T_T_usize_3a201(
                Self::__alloc(this),
                *i,
                21,
            );
            i = i.add(1);
        }
        __Cr___split_buffer_1b0b7::<*mut vector_DeserializationUnit>::__Cr_dtor_2dbef(&raw mut (*this).__map_);
    }

    pub unsafe fn emplace_back_vector_DeserializationUnit(
        this: *mut Self,
        __args: *mut vector_DeserializationUnit,
    ) -> *mut vector_DeserializationUnit {
        let a = Self::__alloc(this);
        if Self::__back_spare::<21>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<21>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<vector_DeserializationUnit>>::__Cr_construct_T_T_T_361_26b4f::<DeserializationUnit>(
            *a,
            Self::__Cr_end_062c3::<21>(this).op_deref(),
            __args,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_167a::op_dec::<21>(&mut Self::__Cr_end_062c3::<21>(this))).op_deref()
    }

    pub unsafe fn __Cr_pop_front_95138(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a = Self::__alloc(this);
        allocator_traits::<allocator<vector_DeserializationUnit>>::destroy_vector_DeserializationUnit_0(
            *a,
            (*__Cr___split_buffer_pointer_layout_dd893::<*mut vector_DeserializationUnit>::begin(
                &raw mut (*this).__map_.base,
            )
            .add((*this).__start_ / 21))
            .add((*this).__start_ % 21),
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__Cr___maybe_remove_front_spare_bool_95cb7::<21>(this, true);
    }

    #[inline]
    pub unsafe fn __Cr_clear_0e1a3(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::__Cr_begin_a401d::<21>(this);
        let e = Self::__Cr_end_062c3::<21>(this);
        while !__Cr_op_eq_T_T_4611b::<vector_DeserializationUnit>(i, e) {
            allocator_traits::<allocator<vector_DeserializationUnit>>::destroy_vector_DeserializationUnit_0(
                *a,
                i.op_deref(),
            );
            __deque_iterator_167a::__Cr_op_inc_f0405::<21>(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __Cr___split_buffer_pointer_layout_dd893::<*mut vector_DeserializationUnit>::size(
            &raw const (*this).__map_.base,
        ) > 2
        {
            allocator_traits::<allocator<vector_DeserializationUnit>>::__Cr_deallocate_T_T_usize_3a201(
                a,
                *__Cr___split_buffer_1b0b7::<*mut vector_DeserializationUnit>::front(&raw mut (*this).__map_),
                21,
            );
            __Cr___split_buffer_1b0b7::<*mut vector_DeserializationUnit>::pop_front(&raw mut (*this).__map_);
        }
        match __Cr___split_buffer_pointer_layout_dd893::<*mut vector_DeserializationUnit>::size(
            &raw const (*this).__map_.base,
        ) {
            1 => {
                (*this).__start_ = (21isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 21;
            }
            _ => {}
        }
    }
}

impl __Cr_deque_04573<AllocationProfile_Node> {
    #[inline]
    pub unsafe fn __Cr_dtor_e7082(this: *mut Self) {
        Self::__Cr_clear_ddc2a(this);
        let mut i = __Cr___split_buffer_pointer_layout_dd893::<*mut AllocationProfile_Node>::begin(
            &raw mut (*this).__map_.base,
        );
        let e =
            __Cr___split_buffer_pointer_layout_dd893::<*mut AllocationProfile_Node>::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits::<allocator<AllocationProfile_Node>>::__Cr_deallocate_T_T_usize_3a201(
                Self::__alloc(this),
                *i,
                5,
            );
            i = i.add(1);
        }
        __Cr___split_buffer_1b0b7::<*mut AllocationProfile_Node>::__Cr_dtor_2dbef(&raw mut (*this).__map_);
    }

    pub unsafe fn push_back_Node_ref(this: *mut Self, __v: *mut AllocationProfile_Node) {
        let a = Self::__alloc(this);
        if Self::__back_spare::<5>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<5>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<AllocationProfile_Node>>::construct_Node_Node_0(
            *a,
            Self::__Cr_end_062c3::<5>(this).op_deref(),
            __v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn __Cr_clear_ddc2a(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::__Cr_begin_a401d::<5>(this);
        let e = Self::__Cr_end_062c3::<5>(this);
        while !__Cr_op_eq_T_T_4611b::<AllocationProfile_Node>(i, e) {
            allocator_traits::<allocator<AllocationProfile_Node>>::destroy_Node_0(*a, i.op_deref());
            __deque_iterator_Node_Node_ptr_95e4::__Cr_op_inc_f0405::<5>(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __Cr___split_buffer_pointer_layout_dd893::<*mut AllocationProfile_Node>::size(
            &raw const (*this).__map_.base,
        ) > 2
        {
            allocator_traits::<allocator<AllocationProfile_Node>>::__Cr_deallocate_T_T_usize_3a201(
                a,
                *__Cr___split_buffer_1b0b7::<*mut AllocationProfile_Node>::front(&raw mut (*this).__map_),
                5,
            );
            __Cr___split_buffer_1b0b7::<*mut AllocationProfile_Node>::pop_front(&raw mut (*this).__map_);
        }
        match __Cr___split_buffer_pointer_layout_dd893::<*mut AllocationProfile_Node>::size(
            &raw const (*this).__map_.base,
        ) {
            1 => {
                (*this).__start_ = (5isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 5;
            }
            _ => {}
        }
    }
}

impl __Cr_deque_04573<V8DebuggerAgentImpl_CachedScript> {
    #[inline]
    pub unsafe fn __Cr_dtor_aac45(this: *mut Self) {
        Self::__Cr_clear_a24c0(this);
        let mut i = __Cr___split_buffer_pointer_layout_dd893::<*mut V8DebuggerAgentImpl_CachedScript>::begin(
            &raw mut (*this).__map_.base,
        );
        let e = __Cr___split_buffer_pointer_layout_dd893::<*mut V8DebuggerAgentImpl_CachedScript>::end(
            &raw mut (*this).__map_.base,
        );
        while i != e {
            allocator_traits::<allocator<V8DebuggerAgentImpl_CachedScript>>::__Cr_deallocate_T_T_usize_3a201(
                Self::__alloc(this),
                *i,
                5,
            );
            i = i.add(1);
        }
        __Cr___split_buffer_1b0b7::<*mut V8DebuggerAgentImpl_CachedScript>::__Cr_dtor_2dbef(&raw mut (*this).__map_);
    }

    pub unsafe fn push_back_CachedScript_ref(this: *mut Self, __v: *mut V8DebuggerAgentImpl_CachedScript) {
        let a = Self::__alloc(this);
        if Self::__back_spare::<5>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<5>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<V8DebuggerAgentImpl_CachedScript>>::construct_CachedScript_CachedScript_0(
            *a,
            Self::__Cr_end_062c3::<5>(this).op_deref(),
            __v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }

    pub unsafe fn __Cr_pop_front_c7b95(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a = Self::__alloc(this);
        allocator_traits::<allocator<V8DebuggerAgentImpl_CachedScript>>::destroy_CachedScript_0(
            *a,
            (*__Cr___split_buffer_pointer_layout_dd893::<*mut V8DebuggerAgentImpl_CachedScript>::begin(
                &raw mut (*this).__map_.base,
            )
            .add((*this).__start_ / 5))
            .add((*this).__start_ % 5),
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__Cr___maybe_remove_front_spare_bool_95cb7::<5>(this, true);
    }

    #[inline]
    pub unsafe fn __Cr_clear_a24c0(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::__Cr_begin_a401d::<5>(this);
        let e = Self::__Cr_end_062c3::<5>(this);
        while !__Cr_op_eq_T_T_4611b::<V8DebuggerAgentImpl_CachedScript>(i, e) {
            allocator_traits::<allocator<V8DebuggerAgentImpl_CachedScript>>::destroy_CachedScript_0(*a, i.op_deref());
            __deque_iterator_CachedScript_11ce::__Cr_op_inc_f0405::<5>(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __Cr___split_buffer_pointer_layout_dd893::<*mut V8DebuggerAgentImpl_CachedScript>::size(
            &raw const (*this).__map_.base,
        ) > 2
        {
            allocator_traits::<allocator<V8DebuggerAgentImpl_CachedScript>>::__Cr_deallocate_T_T_usize_3a201(
                a,
                *__Cr___split_buffer_1b0b7::<*mut V8DebuggerAgentImpl_CachedScript>::front(&raw mut (*this).__map_),
                5,
            );
            __Cr___split_buffer_1b0b7::<*mut V8DebuggerAgentImpl_CachedScript>::pop_front(&raw mut (*this).__map_);
        }
        match __Cr___split_buffer_pointer_layout_dd893::<*mut V8DebuggerAgentImpl_CachedScript>::size(
            &raw const (*this).__map_.base,
        ) {
            1 => {
                (*this).__start_ = (5isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 5;
            }
            _ => {}
        }
    }
}

impl __Cr_deque_ed089<DeoptimizationLiteral> {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __deque_iterator_f71c {
        let mp = __Cr___split_buffer_pointer_layout_422cf::<*mut DeoptimizationLiteral>::begin_const(
            &raw const (*this).__map_.base,
        )
        .add((*this).__start_ / 32);
        __deque_iterator_f71c::new(
            mp,
            if __Cr___split_buffer_pointer_layout_422cf::<*mut DeoptimizationLiteral>::empty(
                &raw const (*this).__map_.base,
            ) {
                std::ptr::null_mut::<DeoptimizationLiteral>()
            } else {
                (*mp).add((*this).__start_ % 32)
            },
        )
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __deque_iterator_f71c {
        let p = Self::size(this).wrapping_add((*this).__start_);
        let mp = __Cr___split_buffer_pointer_layout_422cf::<*mut DeoptimizationLiteral>::begin_const(
            &raw const (*this).__map_.base,
        )
        .add(p / 32);
        __deque_iterator_f71c::new(
            mp,
            if __Cr___split_buffer_pointer_layout_422cf::<*mut DeoptimizationLiteral>::empty(
                &raw const (*this).__map_.base,
            ) {
                std::ptr::null_mut::<DeoptimizationLiteral>()
            } else {
                (*mp).add(p % 32)
            },
        )
    }
}

impl __Cr_deque_04573<pair_Tagged_String__i32> {
    #[inline]
    pub unsafe fn __recommend_blocks(__n: usize) -> usize { (__n / 32).wrapping_add((__n % 32 != 0) as usize) }

    pub unsafe fn ctor(this: *mut Self, __il: initializer_list<pair_Tagged_String__i32>) {
        (*this).__map_ = __Cr___split_buffer_1b0b7::<*mut pair_Tagged_String__i32>::new();
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        Self::__append_a3e2(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn new_deque_pair_Tagged_String__i32_ref(__c: *mut Self) -> Self {
        let this = Self {
            __map_: __Cr___split_buffer_1b0b7::<*mut pair_Tagged_String__i32>::new___split_buffer_4b14_ref(
                &raw mut (*__c).__map_,
            ),
            __start_: (*__c).__start_,
            __size_: (*__c).__size_,
        };
        (*__c).__start_ = 0;
        *Self::__size(__c) = 0;
        this
    }

    pub unsafe fn __append_a3e2(
        this: *mut Self,
        __f: *const pair_Tagged_String__i32,
        __l: *const pair_Tagged_String__i32,
    ) {
        Self::__append_with_size_5bc8(
            this,
            __f,
            __Cr_distance_T_T_73_8171f::<pair_Tagged_String__i32>(__f, __l) as usize,
        );
    }

    pub unsafe fn __append_with_size_5bc8(this: *mut Self, mut __f: *const pair_Tagged_String__i32, __n: usize) {
        let a = Self::__alloc(this);
        let back_capacity = Self::__back_spare::<32>(this);
        if __n > back_capacity {
            Self::__add_back_capacity_usize(this, __n.wrapping_sub(back_capacity));
        }
        // __n <= __back_capacity
        let range_1 = deque_pair_Tagged_String__i32___deque_range::new(
            Self::__Cr_end_062c3::<32>(this),
            Self::__Cr_end_062c3::<32>(this).op_add::<32>(__n as isize),
        );
        let mut begin_1 = deque_pair_Tagged_String__i32___deque_range::begin(&raw const range_1);
        let end_1 = deque_pair_Tagged_String__i32___deque_range::end(&raw const range_1);
        while op_ne(&raw const begin_1, &raw const end_1) {
            {
                let br = deque_pair_Tagged_String__i32___deque_range::op_deref(&raw const begin_1);
                let mut tx = deque_pair_Tagged_String__i32__ConstructTransaction::new(this, br);
                let _tx = rt::guard(&raw mut tx);
                while tx.__pos_ != tx.__end_ {
                    allocator_traits::<allocator<pair_Tagged_String__i32>>::__Cr_construct_T_T_T_361_17111::<
                        allocator<pair_Tagged_String__i32>,
                        pair_Tagged_String__i32,
                    >(*a, tx.__pos_, *__f);
                    tx.__pos_ = tx.__pos_.add(1);
                    __f = __f.add(1);
                }
            }
            deque_pair_Tagged_String__i32___deque_range::op_inc(&raw mut begin_1);
        }
    }

    /// Create back capacity for __n elements.
    /// Strong guarantee.  Either do it or don't touch anything.
    pub unsafe fn __add_back_capacity_usize(this: *mut Self, __n: usize) {
        let a = Self::__alloc(this);
        let mut nb =
            Self::__recommend_blocks(__n.wrapping_add(__Cr___split_buffer_pointer_layout_dd893::<
                *mut pair_Tagged_String__i32,
            >::empty(&raw const (*this).__map_.base) as usize));
        // Number of unused blocks at front:
        let mut front_capacity = Self::__front_spare(this) / 32;
        front_capacity = front_capacity.min(nb); // don't take more than you need
        nb = nb.wrapping_sub(front_capacity); // number of blocks need to allocate
        // If __nb == 0, then we have sufficient capacity.
        // Else if __nb <= __map_.capacity() - __map_.size() then we need to allocate __nb buffers
        // Else need to allocate __nb buffers, *and* we need to reallocate __map_.
        if nb == 0 {
            (*this).__start_ = (*this).__start_.wrapping_sub(32usize.wrapping_mul(front_capacity));
            while front_capacity > 0 {
                let mut pt = *__Cr___split_buffer_1b0b7::<*mut pair_Tagged_String__i32>::front(&raw mut (*this).__map_);
                __Cr___split_buffer_1b0b7::<*mut pair_Tagged_String__i32>::pop_front(&raw mut (*this).__map_);
                __Cr___split_buffer_1b0b7::<*mut pair_Tagged_String__i32>::__Cr_emplace_back_T_943_48ad5(
                    &raw mut (*this).__map_,
                    &raw mut pt,
                );
                front_capacity = front_capacity.wrapping_sub(1);
            }
        } else if nb
            <= __Cr___split_buffer_pointer_layout_dd893::<*mut pair_Tagged_String__i32>::capacity(
                &raw const (*this).__map_.base,
            )
            .wrapping_sub(__Cr___split_buffer_pointer_layout_dd893::<*mut pair_Tagged_String__i32>::size(
                &raw const (*this).__map_.base,
            ))
        {
            // we can put the new buffers into the map, but don't shift things around
            // until all buffers are allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            while nb > 0 {
                if __Cr___split_buffer_pointer_layout_dd893::<*mut pair_Tagged_String__i32>::__back_spare(
                    &raw const (*this).__map_.base,
                ) == 0
                {
                    break;
                }
                __Cr___split_buffer_1b0b7::<*mut pair_Tagged_String__i32>::__Cr_emplace_back_T_943_48ad5(
                    &raw mut (*this).__map_,
                    &mut allocator_traits::<allocator<pair_Tagged_String__i32>>::__Cr_allocate_T_usize_1ae15(a, 32),
                );
                nb = nb.wrapping_sub(1);
            }
            while nb > 0 {
                __Cr___split_buffer_1b0b7::<*mut pair_Tagged_String__i32>::__Cr_emplace_front_T_919_f8ecf(
                    &raw mut (*this).__map_,
                    &mut allocator_traits::<allocator<pair_Tagged_String__i32>>::__Cr_allocate_T_usize_1ae15(a, 32),
                );
                nb = nb.wrapping_sub(1);
                front_capacity = front_capacity.wrapping_add(1);
                (*this).__start_ = (*this).__start_.wrapping_add(32isize.wrapping_sub(
                    (__Cr___split_buffer_pointer_layout_dd893::<*mut pair_Tagged_String__i32>::size(
                        &raw const (*this).__map_.base,
                    ) == 1) as isize,
                ) as usize);
            }
            // Done allocating, reorder capacity
            (*this).__start_ = (*this).__start_.wrapping_sub(32usize.wrapping_mul(front_capacity));
            while front_capacity > 0 {
                let mut pt_2 =
                    *__Cr___split_buffer_1b0b7::<*mut pair_Tagged_String__i32>::front(&raw mut (*this).__map_);
                __Cr___split_buffer_1b0b7::<*mut pair_Tagged_String__i32>::pop_front(&raw mut (*this).__map_);
                __Cr___split_buffer_1b0b7::<*mut pair_Tagged_String__i32>::__Cr_emplace_back_T_943_48ad5(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
                front_capacity = front_capacity.wrapping_sub(1);
            }
        } else {
            let ds = front_capacity.wrapping_mul(32);
            rt::local!(buf, __Cr___split_buffer_1b0b7<*mut pair_Tagged_String__i32>);
            __Cr___split_buffer_1b0b7::<*mut pair_Tagged_String__i32>::__Cr_ctor_usize_usize_T_facd5(
                buf,
                2usize
                    .wrapping_mul(__Cr___split_buffer_pointer_layout_dd893::<*mut pair_Tagged_String__i32>::capacity(
                        &raw const (*this).__map_.base,
                    ))
                    .max(nb.wrapping_add(
                        __Cr___split_buffer_pointer_layout_dd893::<*mut pair_Tagged_String__i32>::size(
                            &raw const (*this).__map_.base,
                        ),
                    )),
                __Cr___split_buffer_pointer_layout_dd893::<*mut pair_Tagged_String__i32>::size(
                    &raw const (*this).__map_.base,
                )
                .wrapping_sub(front_capacity),
                *__Cr___split_buffer_pointer_layout_dd893::<*mut pair_Tagged_String__i32>::__get_allocator(
                    &raw mut (*this).__map_.base,
                ),
            );
            let _buf = rt::guard(buf);
            let mut guard =
                rt::room!(__exception_guard_noexceptions<deque_pair_Tagged_String__i32___add_back_capacity_Lambda>);
            __Cr___make_exception_guard_T_135_366b1::<deque_pair_Tagged_String__i32___add_back_capacity_Lambda>(
                &raw mut guard,
                deque_pair_Tagged_String__i32___add_back_capacity_Lambda { this_: this, __buf: buf, __a: a },
            );
            while nb > 0 {
                __Cr___split_buffer_1b0b7::<*mut pair_Tagged_String__i32>::__Cr_emplace_back_T_943_48ad5(
                    buf,
                    &mut allocator_traits::<allocator<pair_Tagged_String__i32>>::__Cr_allocate_T_usize_1ae15(a, 32),
                );
                // ASan: this is an empty container, we have to poison the whole block
                nb = nb.wrapping_sub(1);
            }
            __exception_guard_noexceptions::<deque_pair_Tagged_String__i32___add_back_capacity_Lambda>::__complete(
                &raw mut guard,
            );
            while front_capacity > 0 {
                __Cr___split_buffer_1b0b7::<*mut pair_Tagged_String__i32>::__Cr_emplace_back_T_943_48ad5(
                    buf,
                    __Cr___split_buffer_1b0b7::<*mut pair_Tagged_String__i32>::front(&raw mut (*this).__map_),
                );
                __Cr___split_buffer_1b0b7::<*mut pair_Tagged_String__i32>::pop_front(&raw mut (*this).__map_);
                front_capacity = front_capacity.wrapping_sub(1);
            }
            let mut i = __Cr___split_buffer_pointer_layout_dd893::<*mut pair_Tagged_String__i32>::end(
                &raw mut (*this).__map_.base,
            );
            while i
                != __Cr___split_buffer_pointer_layout_dd893::<*mut pair_Tagged_String__i32>::begin(
                    &raw mut (*this).__map_.base,
                )
            {
                i = i.sub(1);
                __Cr___split_buffer_1b0b7::<*mut pair_Tagged_String__i32>::__Cr_emplace_front_T_919_f8ecf(buf, i);
            }
            __Cr___split_buffer_1b0b7::<*mut pair_Tagged_String__i32>::__swap_without_allocator(
                &raw mut (*this).__map_,
                buf,
            );
            (*this).__start_ = (*this).__start_.wrapping_sub(ds);
        }
    }
}

impl __Cr_deque_ed089<Handle<TrustedObject>> {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __i: usize) -> *const Handle<TrustedObject> {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1547: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p = (*this).__start_.wrapping_add(__i);
        (*__Cr___split_buffer_pointer_layout_422cf::<*mut Handle<TrustedObject>>::begin_const(
            &raw const (*this).__map_.base,
        )
        .add(p / 64))
        .add(p % 64)
    }
}

impl __Cr_deque_04573<HeapEntry> {
    #[inline]
    pub unsafe fn at(this: *mut Self, __i: usize) -> *mut HeapEntry {
        if __i >= Self::size(this) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"deque".as_ptr());
        }
        let p = (*this).__start_.wrapping_add(__i);
        (*__Cr___split_buffer_pointer_layout_dd893::<*mut HeapEntry>::begin(&raw mut (*this).__map_.base).add(p / 12))
            .add(p % 12)
    }

    pub unsafe fn emplace_back_HeapSnapshot_ptr_00c9(
        this: *mut Self,
        __args: *mut *mut HeapSnapshot,
        __args_2: *mut i32,
        __args_3: *mut HeapEntry_Type,
        __args_4: *mut *const i8,
        __args_5: *mut u32,
        __args_6: *mut usize,
        __args_7: *mut u32,
    ) -> *mut HeapEntry {
        let a = Self::__alloc(this);
        if Self::__back_spare::<12>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<12>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<HeapEntry>>::construct_HeapEntry_bc0d(
            *a,
            Self::__Cr_end_062c3::<12>(this).op_deref(),
            *__args,
            *__args_2,
            *__args_3,
            *__args_4,
            *__args_5,
            *__args_6,
            *__args_7,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_HeapEntry_f72d::op_dec::<12>(&mut Self::__Cr_end_062c3::<12>(this))).op_deref()
    }
}

impl deque_pair_usize_usize {
    pub unsafe fn emplace_back_i32_usize_ref(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut usize,
    ) -> *mut pair<usize, usize> {
        let a = Self::__alloc(this);
        if Self::__back_spare::<32>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<32>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator_pair_usize_usize>::construct_pair_usize_usize_i32_usize_ref_0(
            *a,
            Self::__Cr_end_062c3::<32>(this).op_deref(),
            *__args,
            *__args_2,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_pair_usize_usize_b982::op_dec::<32>(&mut Self::__Cr_end_062c3::<32>(this))).op_deref()
    }

    pub unsafe fn emplace_back_usize_ref_usize_ref(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut usize,
    ) -> *mut pair<usize, usize> {
        let a = Self::__alloc(this);
        if Self::__back_spare::<32>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<32>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator_pair_usize_usize>::__Cr_construct_T_T_T_T_361_ee42d::<
            allocator_pair_usize_usize,
            usize,
            usize,
        >(*a, Self::__Cr_end_062c3::<32>(this).op_deref(), *__args, *__args_2);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_pair_usize_usize_b982::op_dec::<32>(&mut Self::__Cr_end_062c3::<32>(this))).op_deref()
    }
}

impl __Cr_deque_04573<HeapGraphEdge> {
    pub unsafe fn emplace_back_Type_ref_cefc(
        this: *mut Self,
        __args: *mut HeapGraphEdge_Type,
        __args_2: *mut *const i8,
        __args_3: *mut *mut HeapEntry,
        __args_4: *mut *mut HeapEntry,
    ) -> *mut HeapGraphEdge {
        let a = Self::__alloc(this);
        if Self::__back_spare::<21>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<21>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<HeapGraphEdge>>::construct_HeapGraphEdge_6e71(
            *a,
            Self::__Cr_end_062c3::<21>(this).op_deref(),
            *__args,
            *__args_2,
            *__args_3,
            *__args_4,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_HeapGraphEdge_2df6::op_dec::<21>(&mut Self::__Cr_end_062c3::<21>(this))).op_deref()
    }

    pub unsafe fn emplace_back_Type_ref_i32_ref_85ef(
        this: *mut Self,
        __args: *mut HeapGraphEdge_Type,
        __args_2: *mut i32,
        __args_3: *mut *mut HeapEntry,
        __args_4: *mut *mut HeapEntry,
    ) -> *mut HeapGraphEdge {
        let a = Self::__alloc(this);
        if Self::__back_spare::<21>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<21>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<HeapGraphEdge>>::construct_HeapGraphEdge_b0d3(
            *a,
            Self::__Cr_end_062c3::<21>(this).op_deref(),
            *__args,
            *__args_2,
            *__args_3,
            *__args_4,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_HeapGraphEdge_2df6::op_dec::<21>(&mut Self::__Cr_end_062c3::<21>(this))).op_deref()
    }
}

impl __Cr_deque_ed089<SafepointTableBuilder_CompressedEntry> {
    pub unsafe fn emplace_back_i32_ref_u32_ref_2b67(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut u32,
        __args_3: *mut u32,
        __args_4: *mut *mut BitVector,
    ) -> *mut SafepointTableBuilder_CompressedEntry {
        let a = Self::__alloc(this);
        if Self::__back_spare::<16>(this) == 0 {
            Self::__add_back_capacity::<16>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<SafepointTableBuilder_CompressedEntry>>::construct_CompressedEntry_d44e(a, Self::end::<16>(this).op_deref(), *__args, *__args_2, *__args_3, *__args_4);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_CompressedEntry_701e::op_dec::<16>(&mut Self::end::<16>(this))).op_deref()
    }
}

impl deque_State {
    pub unsafe fn emplace_back_Container(this: *mut Self, __args: *mut Container) -> *mut State {
        let a = Self::__alloc(this);
        if Self::__back_spare::<64>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<64>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<State>>::construct_State_Container_0(
            *a,
            Self::__Cr_end_062c3::<64>(this).op_deref(),
            *__args,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_State_State_ptr_4d3b::op_dec::<64>(&mut Self::__Cr_end_062c3::<64>(this))).op_deref()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_pair_Tagged_String__i32___add_back_capacity_Lambda {
    pub this_: *mut __Cr_deque_04573<pair_Tagged_String__i32>,
    pub __buf: *mut __Cr___split_buffer_1b0b7<*mut pair_Tagged_String__i32>,
    pub __a: *mut allocator<pair_Tagged_String__i32>,
}

impl __Cr_deque_04573<*mut TurbofanCompilationJob> {
    pub unsafe fn erase___deque_iterator_3904(
        this: *mut Self,
        __f: __deque_iterator_3904,
        __l: __deque_iterator_3904,
    ) -> __deque_iterator_31f5 {
        rt::check!(__Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(op_cmp(__f, __l), _CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"deque:2360: libc++ Hardening assertion __f <= __l failed: deque::erase(first, last) called with an invalid range\n".as_ptr()));
        let n = __Cr_op_sub_T_T_80411::<*mut TurbofanCompilationJob, 64>(__l, __f);
        let mut b = Self::__Cr_begin_a401d::<64>(this);
        let pos = __Cr_op_sub_T_T_80411::<*mut TurbofanCompilationJob, 64>(__f, __deque_iterator_3904::new_331(b));
        let p = b.op_add::<64>(pos);
        if n > 0 {
            if pos as usize <= Self::size(this).wrapping_sub(n as usize) / 2 {
                // erase from front
                let i = move_backward_0746(b, p, p.op_add::<64>(n));
                while !__Cr_op_eq_T_T_4611b::<*mut TurbofanCompilationJob>(b, i) {
                    __deque_iterator_31f5::__Cr_op_inc_f0405::<64>(&raw mut b);
                }
                let p_1 = Self::__size(this);
                *p_1 = (*p_1).wrapping_sub(n as usize);
                (*this).__start_ = (*this).__start_.wrapping_add(n as usize);
                while Self::__Cr___maybe_remove_front_spare_bool_95cb7::<64>(this, true) {}
            } else {
                // erase from back
                let mut i_2 = move__16c9(p.op_add::<64>(n), Self::__Cr_end_062c3::<64>(this), p);
                let e = Self::__Cr_end_062c3::<64>(this);
                while !__Cr_op_eq_T_T_4611b::<*mut TurbofanCompilationJob>(i_2, e) {
                    __deque_iterator_31f5::__Cr_op_inc_f0405::<64>(&raw mut i_2);
                }
                let p_2 = Self::__size(this);
                *p_2 = (*p_2).wrapping_sub(n as usize);
                while Self::__Cr___maybe_remove_back_spare_bool_da0c9::<64>(this, true) {}
            }
        }
        Self::__Cr_begin_a401d::<64>(this).op_add::<64>(pos)
    }
}

#[inline]
pub unsafe fn erase_if_4146(
    __c: *mut __Cr_deque_04573<*mut TurbofanCompilationJob>,
    __pred: OptimizingCompileInputQueue_FlushJobsForIsolate_Lambda,
) -> usize {
    let old_size = __Cr_deque_04573::<*mut TurbofanCompilationJob>::size(__c);
    __Cr_deque_04573::<*mut TurbofanCompilationJob>::erase___deque_iterator_3904(
        __c,
        __deque_iterator_3904::new_331(remove_if_c66d(
            __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_begin_a401d::<64>(__c),
            __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_end_062c3::<64>(__c),
            __pred,
        )),
        __deque_iterator_3904::new_331(__Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_end_062c3::<64>(__c)),
    );
    old_size.wrapping_sub(__Cr_deque_04573::<*mut TurbofanCompilationJob>::size(__c))
}
