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

use crate::imports::__libcpp_verbose_abort;
use crate::lib::deque;
use crate::lib::algorithm::{move_, move_backward};
use crate::lib::compare::{CmpUnspecifiedParam, le_2, strong_ordering};
use crate::lib::deque::{
    DequeDefaultForegroundTaskRunnerNestability, DequeIteratorCompressedEntry,
    DequeIteratorDefaultForegroundTaskRunnerNestabilityPair,
    DequeIteratorDefaultForegroundTaskRunnerNestabilityPairRef, DequeIteratorDeoptimizationLiteral,
    DequeIteratorDeserializationUnit, DequeIteratorHeapEntryRef, DequeIteratorI8, DequeIteratorState,
    DequeIteratorString, DequeIteratorTurbofanCompilationJobPtr, DequeIteratorTurbofanCompilationJobPtrRef,
    DequeIteratorV8ConsoleMessage, DequeRecyclingZoneAllocator, eq_2, sub_2,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{distance, next};
use crate::lib::memory::{
    AllocatorDefaultForegroundTaskRunnerNestabilityPair, UniquePtrI8StatePtr, UniquePtrTask, UniquePtrV8ConsoleMessage,
    __allocator_destructor, allocator, allocator_traits,
};
use crate::lib::regex::__state;
use crate::lib::split_buffer::{
    SplitBufferPointerLayoutPtrRecyclingZoneAllocator, SplitBufferPtrAllocator, __split_buffer_pointer_layout,
};
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::utility::{PairStringTagged, __exception_guard_noexceptions, __make_exception_guard, pair};
use crate::lib::vector::VectorDeserializationUnit;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::codegen::safepoint_table::CompressedEntry;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::FlushJobsForIsolateClosure;
use crate::src::copies::lib::algorithm::remove_if_turbofan_compilation_job;
use crate::src::handles::handles::Handle;
use crate::src::inspector::v8_debugger_agent_impl::CachedScript;
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunnerNestability;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapEntryType, HeapSnapshot};
use crate::src::utils::bit_vector::BitVector;
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
use crate::third_party::inspector_protocol::crdtp::json::{Container, State};

#[inline]
pub unsafe fn cmp(
    __x: DequeIteratorTurbofanCompilationJobPtr,
    __y: DequeIteratorTurbofanCompilationJobPtr,
) -> strong_ordering {
    if __x.__m_iter < __y.__m_iter {
        return strong_ordering::LESS;
    }
    if __x.__m_iter == __y.__m_iter {
        return if __x.__ptr < __y.__ptr {
            strong_ordering::LESS
        } else if __x.__ptr > __y.__ptr {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        };
    }
    strong_ordering::GREATER
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_block_range {
    pub __begin: *mut PairStringTagged,
    pub __end: *mut PairStringTagged,
}

impl __deque_block_range {
    #[inline]
    pub unsafe fn new(__b: *mut PairStringTagged, __e: *mut PairStringTagged) -> Self {
        Self { __begin: __b, __end: __e }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_range {
    pub __pos: DequeIteratorString,
    pub __end: DequeIteratorString,
}

impl __deque_range {
    #[inline]
    pub unsafe fn new(__pos: DequeIteratorString, __e: DequeIteratorString) -> Self { Self { __pos, __end: __e } }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> Self { *this }

    #[inline]
    pub unsafe fn end(this: *const Self) -> Self { Self::new((*this).__end, (*this).__end) }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> __deque_block_range {
        if (*this).__pos.__m_iter == (*this).__end.__m_iter {
            return __deque_block_range::new((*this).__pos.__ptr, (*this).__end.__ptr);
        }
        __deque_block_range::new((*this).__pos.__ptr, (*(*this).__pos.__m_iter).add(32))
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        if (*this).__pos.__m_iter == (*this).__end.__m_iter {
            (*this).__pos = (*this).__end;
        } else {
            (*this).__pos.__m_iter = (*this).__pos.__m_iter.add(1);
            (*this).__pos.__ptr = *(*this).__pos.__m_iter;
        }
        this
    }
}

#[inline]
pub unsafe fn eq(__lhs: *const __deque_range, __rhs: *const __deque_range) -> bool {
    deque::eq::<PairStringTagged>((*__lhs).__pos, (*__rhs).__pos)
}

#[inline]
pub unsafe fn ne(__lhs: *const __deque_range, __rhs: *const __deque_range) -> bool { !eq(__lhs, __rhs) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DequeConstructTransaction {
    pub __pos: *mut PairStringTagged,
    pub __end: *mut PairStringTagged,
    pub __begin: *mut PairStringTagged,
    pub __base: *mut deque::deque<PairStringTagged>,
}

impl DequeConstructTransaction {
    #[inline]
    pub unsafe fn new(__db: *mut deque::deque<PairStringTagged>, __r: __deque_block_range) -> Self {
        Self { __pos: __r.__begin, __end: __r.__end, __begin: __r.__begin, __base: __db }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        let p = deque::deque::<PairStringTagged>::__size((*this).__base);
        *p = (*p).wrapping_add(rt::ptr_diff((*this).__pos, (*this).__begin) as usize);
    }
}

impl rt::Destroy for DequeConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut DequeConstructTransaction) { DequeConstructTransaction::destroy(this) }
}

impl deque::deque<UniquePtrV8ConsoleMessage> {
    #[inline]
    pub unsafe fn destroy_v8_console_message(this: *mut Self) {
        Self::clear_v8_console_message(this);
        let mut i = __split_buffer_pointer_layout::<*mut UniquePtrV8ConsoleMessage>::begin(&raw mut (*this).__map.base);
        let e = __split_buffer_pointer_layout::<*mut UniquePtrV8ConsoleMessage>::end(&raw mut (*this).__map.base);
        while i != e {
            allocator_traits::<allocator<UniquePtrV8ConsoleMessage>>::deallocate::<UniquePtrV8ConsoleMessage>(
                Self::__alloc(this),
                *i,
                64,
            );
            i = i.add(1);
        }
        SplitBufferPtrAllocator::<*mut UniquePtrV8ConsoleMessage>::destroy(&raw mut (*this).__map);
    }

    pub unsafe fn pop_front_v8_console_message(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a = Self::__alloc(this);
        allocator_traits::<allocator<UniquePtrV8ConsoleMessage>>::destroy_unique_ptr(
            *a,
            (*__split_buffer_pointer_layout::<*mut UniquePtrV8ConsoleMessage>::begin(&raw mut (*this).__map.base)
                .add((*this).__start / 64))
            .add((*this).__start % 64),
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_sub(1);
        (*this).__start = (*this).__start.wrapping_add(1);
        Self::__maybe_remove_front_spare::<64>(this, true);
    }

    #[inline]
    pub unsafe fn clear_v8_console_message(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::begin::<64>(this);
        let e = Self::end::<64>(this);
        while !deque::eq::<UniquePtrV8ConsoleMessage>(i, e) {
            allocator_traits::<allocator<UniquePtrV8ConsoleMessage>>::destroy_unique_ptr(*a, i.deref());
            DequeIteratorV8ConsoleMessage::inc::<64>(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout::<*mut UniquePtrV8ConsoleMessage>::size(&raw const (*this).__map.base) > 2 {
            allocator_traits::<allocator<UniquePtrV8ConsoleMessage>>::deallocate::<UniquePtrV8ConsoleMessage>(
                a,
                *SplitBufferPtrAllocator::<*mut UniquePtrV8ConsoleMessage>::front(&raw mut (*this).__map),
                64,
            );
            SplitBufferPtrAllocator::<*mut UniquePtrV8ConsoleMessage>::pop_front(&raw mut (*this).__map);
        }
        match __split_buffer_pointer_layout::<*mut UniquePtrV8ConsoleMessage>::size(&raw const (*this).__map.base) {
            1 => {
                (*this).__start = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start = 64;
            }
            _ => {}
        }
    }
}

impl deque::deque<VectorDeserializationUnit> {
    #[inline]
    pub unsafe fn destroy_deserialization_unit(this: *mut Self) {
        Self::clear_deserialization_unit(this);
        let mut i = __split_buffer_pointer_layout::<*mut VectorDeserializationUnit>::begin(&raw mut (*this).__map.base);
        let e = __split_buffer_pointer_layout::<*mut VectorDeserializationUnit>::end(&raw mut (*this).__map.base);
        while i != e {
            allocator_traits::<allocator<VectorDeserializationUnit>>::deallocate::<VectorDeserializationUnit>(
                Self::__alloc(this),
                *i,
                21,
            );
            i = i.add(1);
        }
        SplitBufferPtrAllocator::<*mut VectorDeserializationUnit>::destroy(&raw mut (*this).__map);
    }

    pub unsafe fn emplace_back_deserialization_unit(
        this: *mut Self,
        __args: *mut VectorDeserializationUnit,
    ) -> *mut VectorDeserializationUnit {
        let a = Self::__alloc(this);
        if Self::__back_spare::<21>(this) == 0 {
            Self::__add_back_capacity::<21>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<VectorDeserializationUnit>>::construct_allocator_ref_6::<
            VectorDeserializationUnit,
            *mut VectorDeserializationUnit,
            false,
        >(*a, Self::end::<21>(this).deref(), __args);
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
        (*DequeIteratorDeserializationUnit::dec::<21>(&mut Self::end::<21>(this))).deref()
    }

    pub unsafe fn pop_front_deserialization_unit(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a = Self::__alloc(this);
        allocator_traits::<allocator<VectorDeserializationUnit>>::destroy_vector(
            *a,
            (*__split_buffer_pointer_layout::<*mut VectorDeserializationUnit>::begin(&raw mut (*this).__map.base)
                .add((*this).__start / 21))
            .add((*this).__start % 21),
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_sub(1);
        (*this).__start = (*this).__start.wrapping_add(1);
        Self::__maybe_remove_front_spare::<21>(this, true);
    }

    #[inline]
    pub unsafe fn clear_deserialization_unit(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::begin::<21>(this);
        let e = Self::end::<21>(this);
        while !deque::eq::<VectorDeserializationUnit>(i, e) {
            allocator_traits::<allocator<VectorDeserializationUnit>>::destroy_vector(*a, i.deref());
            DequeIteratorDeserializationUnit::inc::<21>(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout::<*mut VectorDeserializationUnit>::size(&raw const (*this).__map.base) > 2 {
            allocator_traits::<allocator<VectorDeserializationUnit>>::deallocate::<VectorDeserializationUnit>(
                a,
                *SplitBufferPtrAllocator::<*mut VectorDeserializationUnit>::front(&raw mut (*this).__map),
                21,
            );
            SplitBufferPtrAllocator::<*mut VectorDeserializationUnit>::pop_front(&raw mut (*this).__map);
        }
        match __split_buffer_pointer_layout::<*mut VectorDeserializationUnit>::size(&raw const (*this).__map.base) {
            1 => {
                (*this).__start = (21isize / 2) as usize;
            }
            2 => {
                (*this).__start = 21;
            }
            _ => {}
        }
    }
}

impl DequeRecyclingZoneAllocator<DeoptimizationLiteral> {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> DequeIteratorDeoptimizationLiteral {
        let mp = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut DeoptimizationLiteral>::begin_const(
            &raw const (*this).__map.base,
        )
        .add((*this).__start / 32);
        DequeIteratorDeoptimizationLiteral::with_m(
            mp,
            if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut DeoptimizationLiteral>::empty(
                &raw const (*this).__map.base,
            ) {
                std::ptr::null_mut::<DeoptimizationLiteral>()
            } else {
                (*mp).add((*this).__start % 32)
            },
        )
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> DequeIteratorDeoptimizationLiteral {
        let p = Self::size(this).wrapping_add((*this).__start);
        let mp = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut DeoptimizationLiteral>::begin_const(
            &raw const (*this).__map.base,
        )
        .add(p / 32);
        DequeIteratorDeoptimizationLiteral::with_m(
            mp,
            if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut DeoptimizationLiteral>::empty(
                &raw const (*this).__map.base,
            ) {
                std::ptr::null_mut::<DeoptimizationLiteral>()
            } else {
                (*mp).add(p % 32)
            },
        )
    }
}

impl DequeDefaultForegroundTaskRunnerNestability {
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> DequeIteratorDefaultForegroundTaskRunnerNestabilityPair {
        Self::begin_const::<32>(this)
    }

    #[inline]
    pub unsafe fn cend(this: *const Self) -> DequeIteratorDefaultForegroundTaskRunnerNestabilityPair {
        Self::end_const::<32>(this)
    }

    pub unsafe fn erase(
        this: *mut Self,
        __f: DequeIteratorDefaultForegroundTaskRunnerNestabilityPair,
    ) -> DequeIteratorDefaultForegroundTaskRunnerNestabilityPairRef {
        rt::check!(!eq_2::<pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask>>(__f, DequeIteratorDefaultForegroundTaskRunnerNestabilityPair::new(Self::end::<32>(this))), __libcpp_verbose_abort(c"%s".as_ptr(), c"deque:2334: libc++ Hardening assertion __f != end() failed: deque::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let b = Self::begin::<32>(this);
        let pos = sub_2::<pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask>, 32>(
            __f,
            DequeIteratorDefaultForegroundTaskRunnerNestabilityPair::new(b),
        );
        let p = b.add::<32>(pos);
        let a = Self::__alloc(this);
        if pos as usize <= Self::size(this).wrapping_sub(1) / 2 {
            // erase from front
            move_backward::<DequeIteratorDefaultForegroundTaskRunnerNestabilityPairRef, 32>(
                b,
                p,
                next::<DequeIteratorDefaultForegroundTaskRunnerNestabilityPairRef>(p, 1),
            );
            allocator_traits::<AllocatorDefaultForegroundTaskRunnerNestabilityPair>::destroy::<
                pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask>,
                (),
                (),
                0,
            >(*a, b.deref());
            let p_2 = Self::__size(this);
            *p_2 = (*p_2).wrapping_sub(1);
            (*this).__start = (*this).__start.wrapping_add(1);
            Self::__maybe_remove_front_spare::<32>(this, true);
        } else {
            // erase from back
            let i =
                move_::<
                    DequeIteratorDefaultForegroundTaskRunnerNestabilityPairRef,
                    DequeIteratorDefaultForegroundTaskRunnerNestabilityPairRef,
                    32,
                >(
                    next::<DequeIteratorDefaultForegroundTaskRunnerNestabilityPairRef>(p, 1), Self::end::<32>(this), p
                );
            allocator_traits::<AllocatorDefaultForegroundTaskRunnerNestabilityPair>::destroy::<
                pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask>,
                (),
                (),
                0,
            >(*a, i.deref());
            let p_2 = Self::__size(this);
            *p_2 = (*p_2).wrapping_sub(1);
            Self::__maybe_remove_back_spare::<32>(this, true);
        }
        Self::begin::<32>(this).add::<32>(pos)
    }
}

impl deque::deque<PairStringTagged> {
    #[inline]
    pub unsafe fn __recommend_blocks(__n: usize) -> usize { __n / 32 + (__n % 32 != 0) as usize }

    pub unsafe fn construct(this: *mut Self, __il: initializer_list<PairStringTagged>) {
        (*this).__map = SplitBufferPtrAllocator::<*mut PairStringTagged>::new();
        (*this).__start = 0;
        (*this).__size = 0;
        Self::__append(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn new_move(__c: *mut Self) -> Self {
        let this = Self {
            __map: SplitBufferPtrAllocator::<*mut PairStringTagged>::new_move(&raw mut (*__c).__map),
            __start: (*__c).__start,
            __size: (*__c).__size,
        };
        (*__c).__start = 0;
        *Self::__size(__c) = 0;
        this
    }

    pub unsafe fn __append(this: *mut Self, __f: *const PairStringTagged, __l: *const PairStringTagged) {
        Self::__append_with_size(this, __f, distance::<*const PairStringTagged>(__f, __l) as usize);
    }

    pub unsafe fn __append_with_size(this: *mut Self, mut __f: *const PairStringTagged, __n: usize) {
        let a = Self::__alloc(this);
        let back_capacity = Self::__back_spare::<32>(this);
        if __n > back_capacity {
            Self::__add_back_capacity_with_n(this, __n.wrapping_sub(back_capacity));
        }
        // __n <= __back_capacity
        let range = __deque_range::new(Self::end::<32>(this), Self::end::<32>(this).add::<32>(__n as isize));
        let mut begin = __deque_range::begin(&raw const range);
        let end = __deque_range::end(&raw const range);
        while ne(&raw const begin, &raw const end) {
            {
                let br = __deque_range::deref(&raw const begin);
                rt::scoped!(DequeConstructTransaction, tx = DequeConstructTransaction::new(this, br));
                while tx.__pos != tx.__end {
                    allocator_traits::<allocator<PairStringTagged>>::construct_ref_3::<
                        allocator<PairStringTagged>,
                        PairStringTagged,
                    >(*a, tx.__pos, *__f);
                    tx.__pos = tx.__pos.add(1);
                    __f = __f.add(1);
                }
            }
            __deque_range::inc(&raw mut begin);
        }
    }

    /// Create back capacity for __n elements.
    /// Strong guarantee.  Either do it or don't touch anything.
    pub unsafe fn __add_back_capacity_with_n(this: *mut Self, __n: usize) {
        let a = Self::__alloc(this);
        let mut nb = Self::__recommend_blocks(__n.wrapping_add(
            __split_buffer_pointer_layout::<*mut PairStringTagged>::empty(&raw const (*this).__map.base) as usize,
        ));
        // Number of unused blocks at front:
        let mut front_capacity = Self::__front_spare(this) / 32;
        front_capacity = front_capacity.min(nb); // don't take more than you need
        nb = nb.wrapping_sub(front_capacity); // number of blocks need to allocate
        // If __nb == 0, then we have sufficient capacity.
        // Else if __nb <= __map_.capacity() - __map_.size() then we need to allocate __nb buffers
        // Else need to allocate __nb buffers, *and* we need to reallocate __map_.
        if nb == 0 {
            (*this).__start = (*this).__start.wrapping_sub(32usize.wrapping_mul(front_capacity));
            while front_capacity > 0 {
                let mut pt = *SplitBufferPtrAllocator::<*mut PairStringTagged>::front(&raw mut (*this).__map);
                SplitBufferPtrAllocator::<*mut PairStringTagged>::pop_front(&raw mut (*this).__map);
                SplitBufferPtrAllocator::<*mut PairStringTagged>::emplace_back(&raw mut (*this).__map, &raw mut pt);
                front_capacity = front_capacity.wrapping_sub(1);
            }
        } else if nb
            <= __split_buffer_pointer_layout::<*mut PairStringTagged>::capacity(&raw const (*this).__map.base)
                .wrapping_sub(__split_buffer_pointer_layout::<*mut PairStringTagged>::size(
                    &raw const (*this).__map.base,
                ))
        {
            // we can put the new buffers into the map, but don't shift things around
            // until all buffers are allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            while nb > 0 {
                if __split_buffer_pointer_layout::<*mut PairStringTagged>::__back_spare(&raw const (*this).__map.base)
                    == 0
                {
                    break;
                }
                SplitBufferPtrAllocator::<*mut PairStringTagged>::emplace_back(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<allocator<PairStringTagged>>::allocate::<PairStringTagged>(a, 32),
                );
                nb = nb.wrapping_sub(1);
            }
            while nb > 0 {
                SplitBufferPtrAllocator::<*mut PairStringTagged>::emplace_front(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<allocator<PairStringTagged>>::allocate::<PairStringTagged>(a, 32),
                );
                nb = nb.wrapping_sub(1);
                front_capacity = front_capacity.wrapping_add(1);
                (*this).__start = (*this).__start.wrapping_add(
                    (32 - (__split_buffer_pointer_layout::<*mut PairStringTagged>::size(&raw const (*this).__map.base)
                        == 1) as isize) as usize,
                );
            }
            // Done allocating, reorder capacity
            (*this).__start = (*this).__start.wrapping_sub(32usize.wrapping_mul(front_capacity));
            while front_capacity > 0 {
                let mut pt = *SplitBufferPtrAllocator::<*mut PairStringTagged>::front(&raw mut (*this).__map);
                SplitBufferPtrAllocator::<*mut PairStringTagged>::pop_front(&raw mut (*this).__map);
                SplitBufferPtrAllocator::<*mut PairStringTagged>::emplace_back(&raw mut (*this).__map, &raw mut pt);
                front_capacity = front_capacity.wrapping_sub(1);
            }
        } else {
            let ds = front_capacity.wrapping_mul(32);
            rt::object!(
                buf = SplitBufferPtrAllocator::<*mut PairStringTagged>::construct(
                    2usize
                        .wrapping_mul(__split_buffer_pointer_layout::<*mut PairStringTagged>::capacity(
                            &raw const (*this).__map.base
                        ))
                        .max(nb.wrapping_add(__split_buffer_pointer_layout::<*mut PairStringTagged>::size(
                            &raw const (*this).__map.base
                        ))),
                    __split_buffer_pointer_layout::<*mut PairStringTagged>::size(&raw const (*this).__map.base)
                        .wrapping_sub(front_capacity),
                    *__split_buffer_pointer_layout::<*mut PairStringTagged>::__get_allocator(
                        &raw mut (*this).__map.base
                    )
                )
            );
            let mut guard = rt::room!(__exception_guard_noexceptions<AddBackCapacityClosure>);
            __make_exception_guard::<__exception_guard_noexceptions<AddBackCapacityClosure>, AddBackCapacityClosure>(
                &raw mut guard,
                AddBackCapacityClosure { this_: this, __buf: buf, __a: a },
            );
            while nb > 0 {
                SplitBufferPtrAllocator::<*mut PairStringTagged>::emplace_back(
                    buf,
                    &mut allocator_traits::<allocator<PairStringTagged>>::allocate::<PairStringTagged>(a, 32),
                );
                // ASan: this is an empty container, we have to poison the whole block
                nb = nb.wrapping_sub(1);
            }
            __exception_guard_noexceptions::<AddBackCapacityClosure>::__complete(&raw mut guard);
            while front_capacity > 0 {
                SplitBufferPtrAllocator::<*mut PairStringTagged>::emplace_back(
                    buf,
                    SplitBufferPtrAllocator::<*mut PairStringTagged>::front(&raw mut (*this).__map),
                );
                SplitBufferPtrAllocator::<*mut PairStringTagged>::pop_front(&raw mut (*this).__map);
                front_capacity = front_capacity.wrapping_sub(1);
            }
            let mut i = __split_buffer_pointer_layout::<*mut PairStringTagged>::end(&raw mut (*this).__map.base);
            while i != __split_buffer_pointer_layout::<*mut PairStringTagged>::begin(&raw mut (*this).__map.base) {
                i = i.sub(1);
                SplitBufferPtrAllocator::<*mut PairStringTagged>::emplace_front(buf, i);
            }
            SplitBufferPtrAllocator::<*mut PairStringTagged>::__swap_without_allocator(&raw mut (*this).__map, buf);
            (*this).__start = (*this).__start.wrapping_sub(ds);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddBackCapacityClosure {
    pub this_: *mut deque::deque<PairStringTagged>,
    pub __buf: *mut SplitBufferPtrAllocator<*mut PairStringTagged>,
    pub __a: *mut allocator<PairStringTagged>,
}

impl rt::Destroy for deque::deque<__state> {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque::deque<__state>) { deque::deque::<__state>::destroy_2::<5, 5>(this) }
}

impl rt::Destroy for deque::deque<PairStringTagged> {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque::deque<PairStringTagged>) {
        deque::deque::<PairStringTagged>::destroy::<32, 32>(this)
    }
}

impl rt::Destroy for DequeDefaultForegroundTaskRunnerNestability {
    #[inline(always)]
    unsafe fn destroy(this: *mut DequeDefaultForegroundTaskRunnerNestability) {
        DequeDefaultForegroundTaskRunnerNestability::destroy_2::<32, 32>(this)
    }
}

impl DequeRecyclingZoneAllocator<Handle<TrustedObject>> {
    #[inline]
    pub unsafe fn index_const(this: *const Self, __i: usize) -> *const Handle<TrustedObject> {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1547: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p = (*this).__start.wrapping_add(__i);
        (*SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut Handle<TrustedObject>>::begin_const(
            &raw const (*this).__map.base,
        )
        .add(p / 64))
        .add(p % 64)
    }
}

impl deque::deque<HeapEntry> {
    #[inline]
    pub unsafe fn at(this: *mut Self, __i: usize) -> *mut HeapEntry {
        if __i >= Self::size(this) {
            __throw_out_of_range_2(c"deque".as_ptr());
        }
        let p = (*this).__start.wrapping_add(__i);
        (*__split_buffer_pointer_layout::<*mut HeapEntry>::begin(&raw mut (*this).__map.base).add(p / 12)).add(p % 12)
    }

    pub unsafe fn emplace_back_heap_snapshot(
        this: *mut Self,
        __args: *mut *mut HeapSnapshot,
        __args_2: *mut i32,
        __args_3: *mut HeapEntryType,
        __args_4: *mut *const i8,
        __args_5: *mut u32,
        __args_6: *mut usize,
        __args_7: *mut u32,
    ) -> *mut HeapEntry {
        let a = Self::__alloc(this);
        if Self::__back_spare::<12>(this) == 0 {
            Self::__add_back_capacity::<12>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<HeapEntry>>::construct_ref_0::<
            HeapSnapshot,
            HeapEntryType,
            *const i8,
            u32,
            usize,
            u32,
        >(
            *a, Self::end::<12>(this).deref(), *__args, *__args_2, *__args_3, *__args_4, *__args_5, *__args_6, *__args_7
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
        (*DequeIteratorHeapEntryRef::dec::<12>(&mut Self::end::<12>(this))).deref()
    }
}

impl deque::deque<CachedScript> {
    pub unsafe fn push_back_move_cached_script(this: *mut Self, __v: *mut CachedScript) {
        let a = Self::__alloc(this);
        if Self::__back_spare::<5>(this) == 0 {
            Self::__add_back_capacity::<5>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<CachedScript>>::construct_ref_4::<
            allocator<CachedScript>,
            CachedScript,
            *mut CachedScript,
            0,
            0,
        >(*a, Self::end::<5>(this).deref(), __v);
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
    }
}

impl DequeRecyclingZoneAllocator<CompressedEntry> {
    pub unsafe fn emplace_back_i32(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut u32,
        __args_3: *mut u32,
        __args_4: *mut *mut BitVector,
    ) -> *mut CompressedEntry {
        let a = Self::__alloc(this);
        if Self::__back_spare::<16>(this) == 0 {
            Self::__add_back_capacity::<16>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<CompressedEntry>>::construct_0_ref::<
            *mut RecyclingZoneAllocator<CompressedEntry>,
            CompressedEntry,
            i32,
            u32,
            u32,
            *mut BitVector,
        >(a, Self::end::<16>(this).deref(), *__args, *__args_2, *__args_3, *__args_4);
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
        (*DequeIteratorCompressedEntry::dec::<16>(&mut Self::end::<16>(this))).deref()
    }
}

impl deque::deque<State> {
    pub unsafe fn emplace_back_container(this: *mut Self, __args: *mut Container) -> *mut State {
        let a = Self::__alloc(this);
        if Self::__back_spare::<64>(this) == 0 {
            Self::__add_back_capacity::<64>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<State>>::construct_allocator_ref_6::<State, Container, false>(
            *a,
            Self::end::<64>(this).deref(),
            *__args,
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
        (*DequeIteratorState::dec::<64>(&mut Self::end::<64>(this))).deref()
    }
}

impl deque::deque<__state> {
    pub unsafe fn push_front(this: *mut Self, __v: *mut __state) {
        let a = Self::__alloc(this);
        if Self::__front_spare(this) == 0 {
            Self::__add_front_capacity(this);
        }
        // __front_spare() >= 1
        let mut t = Self::begin::<5>(this);
        let a_2 = (*DequeIteratorI8::dec::<5>(&raw mut t)).deref();
        allocator_traits::<allocator<__state>>::construct_allocator_ref_6::<__state, *mut __state, false>(*a, a_2, __v);
        (*this).__start = (*this).__start.wrapping_sub(1);
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
    }

    /// Create front capacity for one block of elements.
    /// Strong guarantee.  Either do it or don't touch anything.
    pub unsafe fn __add_front_capacity(this: *mut Self) {
        let a = Self::__alloc(this);
        // Else if __map_.size() < __map_.capacity() then we need to allocate 1 buffer
        // Else need to allocate 1 buffer, *and* we need to reallocate __map_.
        if Self::__back_spare::<5>(this) >= 5 {
            (*this).__start = (*this).__start.wrapping_add(5);
            let mut pt = *__split_buffer_pointer_layout::<*mut __state>::back(&raw mut (*this).__map.base);
            SplitBufferPtrAllocator::<*mut __state>::pop_back(&raw mut (*this).__map);
            SplitBufferPtrAllocator::<*mut __state>::emplace_front(&raw mut (*this).__map, &raw mut pt);
        } else if __split_buffer_pointer_layout::<*mut __state>::size(&raw const (*this).__map.base)
            < __split_buffer_pointer_layout::<*mut __state>::capacity(&raw const (*this).__map.base)
        {
            // we can put the new buffer into the map, but don't shift things around
            // until all buffers are allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout::<*mut __state>::__front_spare(&raw const (*this).__map.base) > 0 {
                SplitBufferPtrAllocator::<*mut __state>::emplace_front(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<allocator<__state>>::allocate::<__state>(a, 5),
                );
            } else {
                SplitBufferPtrAllocator::<*mut __state>::emplace_back(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<allocator<__state>>::allocate::<__state>(a, 5),
                );
                // Done allocating, reorder capacity
                let mut pt = *__split_buffer_pointer_layout::<*mut __state>::back(&raw mut (*this).__map.base);
                SplitBufferPtrAllocator::<*mut __state>::pop_back(&raw mut (*this).__map);
                SplitBufferPtrAllocator::<*mut __state>::emplace_front(&raw mut (*this).__map, &raw mut pt);
            }
            (*this).__start = if __split_buffer_pointer_layout::<*mut __state>::size(&raw const (*this).__map.base) == 1
            {
                (5isize / 2) as usize
            } else {
                (*this).__start.wrapping_add(5)
            };
        } else {
            rt::object!(
                buf = SplitBufferPtrAllocator::<*mut __state>::construct(
                    2usize
                        .wrapping_mul(__split_buffer_pointer_layout::<*mut __state>::capacity(
                            &raw const (*this).__map.base
                        ))
                        .max(1),
                    0,
                    *__split_buffer_pointer_layout::<*mut __state>::__get_allocator(&raw mut (*this).__map.base)
                )
            );
            rt::scoped!(
                UniquePtrI8StatePtr,
                hold = UniquePtrI8StatePtr::with_p_move(
                    allocator_traits::<allocator<__state>>::allocate::<__state>(a, 5),
                    __allocator_destructor::<allocator<__state>>::new(a, 5)
                )
            );
            SplitBufferPtrAllocator::<*mut __state>::emplace_back(buf, &mut UniquePtrI8StatePtr::get(&raw const hold));
            UniquePtrI8StatePtr::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout::<*mut __state>::begin(&raw mut (*this).__map.base);
            while i != __split_buffer_pointer_layout::<*mut __state>::end(&raw mut (*this).__map.base) {
                SplitBufferPtrAllocator::<*mut __state>::emplace_back(buf, i);
                i = i.add(1);
            }
            SplitBufferPtrAllocator::<*mut __state>::__swap_without_allocator(&raw mut (*this).__map, buf);
            (*this).__start = if __split_buffer_pointer_layout::<*mut __state>::size(&raw const (*this).__map.base) == 1
            {
                (5isize / 2) as usize
            } else {
                (*this).__start.wrapping_add(5)
            };
        }
    }

    pub unsafe fn pop_back_i8(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a = Self::__alloc(this);
        let p = Self::size(this).wrapping_add((*this).__start).wrapping_sub(1);
        allocator_traits::<allocator<__state>>::destroy::<__state, (), (), 0>(
            *a,
            (*__split_buffer_pointer_layout::<*mut __state>::begin(&raw mut (*this).__map.base).add(p / 5)).add(p % 5),
        );
        let p_2 = Self::__size(this);
        *p_2 = (*p_2).wrapping_sub(1);
        Self::__maybe_remove_back_spare::<5>(this, true);
    }
}

impl deque::deque<*mut TurbofanCompilationJob> {
    pub unsafe fn erase_turbofan_compilation_job(
        this: *mut Self,
        __f: DequeIteratorTurbofanCompilationJobPtr,
        __l: DequeIteratorTurbofanCompilationJobPtr,
    ) -> DequeIteratorTurbofanCompilationJobPtrRef {
        rt::check!(le_2(cmp(__f, __l), CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort(c"%s".as_ptr(), c"deque:2360: libc++ Hardening assertion __f <= __l failed: deque::erase(first, last) called with an invalid range\n".as_ptr()));
        let n = sub_2::<*mut TurbofanCompilationJob, 64>(__l, __f);
        let mut b = Self::begin::<64>(this);
        let pos = sub_2::<*mut TurbofanCompilationJob, 64>(__f, DequeIteratorTurbofanCompilationJobPtr::new(b));
        let p = b.add::<64>(pos);
        if n > 0 {
            if pos as usize <= Self::size(this).wrapping_sub(n as usize) / 2 {
                // erase from front
                let mut i = move_backward::<DequeIteratorTurbofanCompilationJobPtrRef, 64>(b, p, p.add::<64>(n));
                while !deque::eq::<*mut TurbofanCompilationJob>(b, i) {
                    DequeIteratorTurbofanCompilationJobPtrRef::inc::<64>(&raw mut b);
                }
                let p_2 = Self::__size(this);
                *p_2 = (*p_2).wrapping_sub(n as usize);
                (*this).__start = (*this).__start.wrapping_add(n as usize);
                while Self::__maybe_remove_front_spare::<64>(this, true) {}
            } else {
                // erase from back
                let mut i = move_::<
                    DequeIteratorTurbofanCompilationJobPtrRef,
                    DequeIteratorTurbofanCompilationJobPtrRef,
                    64,
                >(p.add::<64>(n), Self::end::<64>(this), p);
                let e = Self::end::<64>(this);
                while !deque::eq::<*mut TurbofanCompilationJob>(i, e) {
                    DequeIteratorTurbofanCompilationJobPtrRef::inc::<64>(&raw mut i);
                }
                let p_2 = Self::__size(this);
                *p_2 = (*p_2).wrapping_sub(n as usize);
                while Self::__maybe_remove_back_spare::<64>(this, true) {}
            }
        }
        Self::begin::<64>(this).add::<64>(pos)
    }
}

#[inline]
pub unsafe fn erase_if(
    __c: *mut deque::deque<*mut TurbofanCompilationJob>,
    __pred: FlushJobsForIsolateClosure,
) -> usize {
    let old_size = deque::deque::<*mut TurbofanCompilationJob>::size(__c);
    deque::deque::<*mut TurbofanCompilationJob>::erase_turbofan_compilation_job(
        __c,
        DequeIteratorTurbofanCompilationJobPtr::new(remove_if_turbofan_compilation_job(
            deque::deque::<*mut TurbofanCompilationJob>::begin::<64>(__c),
            deque::deque::<*mut TurbofanCompilationJob>::end::<64>(__c),
            __pred,
        )),
        DequeIteratorTurbofanCompilationJobPtr::new(deque::deque::<*mut TurbofanCompilationJob>::end::<64>(__c)),
    );
    old_size.wrapping_sub(deque::deque::<*mut TurbofanCompilationJob>::size(__c))
}
