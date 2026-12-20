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
    DequeIteratorDeserializationUnit, DequeIteratorString, DequeIteratorV8ConsoleMessage, DequeRecyclingZoneAllocator,
    __deque_iterator, eq_2, sub_2,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{distance, next};
use crate::lib::memory::{
    AllocatorTraitsDeserializationUnit, AllocatorTraitsString, AllocatorTraitsV8ConsoleMessage, UniquePtrI8State,
    __allocator_destructor, allocator, allocator_traits, default_delete, unique_ptr,
};
use crate::lib::regex::__state;
use crate::lib::split_buffer::{
    SplitBufferAllocator, SplitBufferPointerLayoutPtrRecyclingZoneAllocator, __split_buffer_pointer_layout,
};
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::utility::{
    PairDefaultForegroundTaskRunnerNestability, __exception_guard_noexceptions, __make_exception_guard, pair,
};
use crate::lib::vector::vector;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::codegen::safepoint_table::CompressedEntry;
use crate::src::copies::lib::algorithm::remove_if_turbofan_compilation_job;
use crate::src::handles::handles::Handle;
use crate::src::inspector::v8_console_message::V8ConsoleMessage;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapEntryType, HeapSnapshot};
use crate::src::utils::bit_vector::BitVector;
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
use crate::third_party::inspector_protocol::crdtp::json::{Container, State};

#[inline]
pub unsafe fn cmp(
    __x: __deque_iterator<
        *mut TurbofanCompilationJob,
        *const *mut TurbofanCompilationJob,
        *const *const *mut TurbofanCompilationJob,
    >,
    __y: __deque_iterator<
        *mut TurbofanCompilationJob,
        *const *mut TurbofanCompilationJob,
        *const *const *mut TurbofanCompilationJob,
    >,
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
    pub __begin: *mut pair<Tagged<String>, i32>,
    pub __end: *mut pair<Tagged<String>, i32>,
}

impl __deque_block_range {
    #[inline]
    pub unsafe fn new(__b: *mut pair<Tagged<String>, i32>, __e: *mut pair<Tagged<String>, i32>) -> Self {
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
    deque::eq::<pair<Tagged<String>, i32>>((*__lhs).__pos, (*__rhs).__pos)
}

#[inline]
pub unsafe fn ne(__lhs: *const __deque_range, __rhs: *const __deque_range) -> bool { !eq(__lhs, __rhs) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DequeConstructTransaction {
    pub __pos: *mut pair<Tagged<String>, i32>,
    pub __end: *mut pair<Tagged<String>, i32>,
    pub __begin: *mut pair<Tagged<String>, i32>,
    pub __base: *mut deque::deque<pair<Tagged<String>, i32>>,
}

impl DequeConstructTransaction {
    #[inline]
    pub unsafe fn new(__db: *mut deque::deque<pair<Tagged<String>, i32>>, __r: __deque_block_range) -> Self {
        Self { __pos: __r.__begin, __end: __r.__end, __begin: __r.__begin, __base: __db }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        let p = deque::deque::<pair<Tagged<String>, i32>>::__size_mut((*this).__base);
        *p = (*p).wrapping_add(rt::ptr_diff((*this).__pos, (*this).__begin) as usize);
    }
}

impl rt::Destroy for DequeConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut DequeConstructTransaction) { DequeConstructTransaction::destroy(this) }
}

impl deque::deque<unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>> {
    #[inline]
    pub unsafe fn destroy_v8_console_message(this: *mut Self) {
        Self::clear_v8_console_message(this);
        let mut i = __split_buffer_pointer_layout::<*mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>::begin_mut(&raw mut (*this).__map.base);
        let e =
            __split_buffer_pointer_layout::<*mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>::end(
                &raw mut (*this).__map.base,
            );
        while i != e {
            AllocatorTraitsV8ConsoleMessage::deallocate::<unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>(
                Self::__alloc(this),
                *i,
                64,
            );
            i = i.add(1);
        }
        SplitBufferAllocator::<*mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>::destroy(
            &raw mut (*this).__map,
        );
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
        AllocatorTraitsV8ConsoleMessage::destroy_unique_ptr(*a, (*__split_buffer_pointer_layout::<*mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>::begin_mut(&raw mut (*this).__map.base).add((*this).__start / 64)).add((*this).__start % 64));
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_sub(1);
        (*this).__start = (*this).__start.wrapping_add(1);
        Self::__maybe_remove_front_spare::<64>(this, true);
    }

    #[inline]
    pub unsafe fn clear_v8_console_message(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::begin_mut::<64>(this);
        let e = Self::end_mut::<64>(this);
        while !deque::eq::<unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>(i, e) {
            AllocatorTraitsV8ConsoleMessage::destroy_unique_ptr(*a, i.deref());
            DequeIteratorV8ConsoleMessage::inc::<64>(&raw mut i);
        }
        *Self::__size_mut(this) = 0;
        while __split_buffer_pointer_layout::<*mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>::size(
            &raw const (*this).__map.base,
        ) > 2
        {
            AllocatorTraitsV8ConsoleMessage::deallocate::<unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>(
                a,
                *SplitBufferAllocator::<*mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>::front(
                    &raw mut (*this).__map,
                ),
                64,
            );
            SplitBufferAllocator::<*mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>::pop_front(
                &raw mut (*this).__map,
            );
        }
        match __split_buffer_pointer_layout::<*mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>::size(
            &raw const (*this).__map.base,
        ) {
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

impl deque::deque<vector<DeserializationUnit, allocator<DeserializationUnit>>> {
    #[inline]
    pub unsafe fn destroy_deserialization_unit(this: *mut Self) {
        Self::clear_deserialization_unit(this);
        let mut i = __split_buffer_pointer_layout::<*mut vector<DeserializationUnit, allocator<DeserializationUnit>>>::begin_mut(&raw mut (*this).__map.base);
        let e = __split_buffer_pointer_layout::<*mut vector<DeserializationUnit, allocator<DeserializationUnit>>>::end(
            &raw mut (*this).__map.base,
        );
        while i != e {
            AllocatorTraitsDeserializationUnit::deallocate::<vector<DeserializationUnit, allocator<DeserializationUnit>>>(
                Self::__alloc(this),
                *i,
                21,
            );
            i = i.add(1);
        }
        SplitBufferAllocator::<*mut vector<DeserializationUnit, allocator<DeserializationUnit>>>::destroy(
            &raw mut (*this).__map,
        );
    }

    pub unsafe fn emplace_back_deserialization_unit(
        this: *mut Self,
        __args: *mut vector<DeserializationUnit, allocator<DeserializationUnit>>,
    ) -> *mut vector<DeserializationUnit, allocator<DeserializationUnit>> {
        let a = Self::__alloc(this);
        if Self::__back_spare::<21>(this) == 0 {
            Self::__add_back_capacity::<21>(this);
        }
        // __back_spare() >= 1
        AllocatorTraitsDeserializationUnit::construct::<
            vector<DeserializationUnit, allocator<DeserializationUnit>>,
            *mut vector<DeserializationUnit, allocator<DeserializationUnit>>,
            (),
            false,
            (),
            (),
            false,
        >(*a, Self::end_mut::<21>(this).deref(), __args);
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
        (*DequeIteratorDeserializationUnit::dec::<21>(&mut Self::end_mut::<21>(this))).deref()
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
        AllocatorTraitsDeserializationUnit::destroy_vector(*a, (*__split_buffer_pointer_layout::<*mut vector<DeserializationUnit, allocator<DeserializationUnit>>>::begin_mut(&raw mut (*this).__map.base).add((*this).__start / 21)).add((*this).__start % 21));
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_sub(1);
        (*this).__start = (*this).__start.wrapping_add(1);
        Self::__maybe_remove_front_spare::<21>(this, true);
    }

    #[inline]
    pub unsafe fn clear_deserialization_unit(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::begin_mut::<21>(this);
        let e = Self::end_mut::<21>(this);
        while !deque::eq::<vector<DeserializationUnit, allocator<DeserializationUnit>>>(i, e) {
            AllocatorTraitsDeserializationUnit::destroy_vector(*a, i.deref());
            DequeIteratorDeserializationUnit::inc::<21>(&raw mut i);
        }
        *Self::__size_mut(this) = 0;
        while __split_buffer_pointer_layout::<*mut vector<DeserializationUnit, allocator<DeserializationUnit>>>::size(
            &raw const (*this).__map.base,
        ) > 2
        {
            AllocatorTraitsDeserializationUnit::deallocate::<vector<DeserializationUnit, allocator<DeserializationUnit>>>(
                a,
                *SplitBufferAllocator::<*mut vector<DeserializationUnit, allocator<DeserializationUnit>>>::front(
                    &raw mut (*this).__map,
                ),
                21,
            );
            SplitBufferAllocator::<*mut vector<DeserializationUnit, allocator<DeserializationUnit>>>::pop_front(
                &raw mut (*this).__map,
            );
        }
        match __split_buffer_pointer_layout::<*mut vector<DeserializationUnit, allocator<DeserializationUnit>>>::size(
            &raw const (*this).__map.base,
        ) {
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
    pub unsafe fn begin(
        this: *const Self,
    ) -> __deque_iterator<DeoptimizationLiteral, *const DeoptimizationLiteral, *const *const DeoptimizationLiteral>
    {
        let mp = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut DeoptimizationLiteral>::begin(
            &raw const (*this).__map.base,
        )
        .add((*this).__start / 32);
        __deque_iterator::with_m(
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
    pub unsafe fn end(
        this: *const Self,
    ) -> __deque_iterator<DeoptimizationLiteral, *const DeoptimizationLiteral, *const *const DeoptimizationLiteral>
    {
        let p = Self::size(this).wrapping_add((*this).__start);
        let mp = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut DeoptimizationLiteral>::begin(
            &raw const (*this).__map.base,
        )
        .add(p / 32);
        __deque_iterator::with_m(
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

impl deque::deque<PairDefaultForegroundTaskRunnerNestability> {
    #[inline]
    pub unsafe fn cbegin(
        this: *const Self,
    ) -> __deque_iterator<
        PairDefaultForegroundTaskRunnerNestability,
        *const PairDefaultForegroundTaskRunnerNestability,
        *const *const PairDefaultForegroundTaskRunnerNestability,
    > {
        Self::begin::<32>(this)
    }

    #[inline]
    pub unsafe fn cend(
        this: *const Self,
    ) -> __deque_iterator<
        PairDefaultForegroundTaskRunnerNestability,
        *const PairDefaultForegroundTaskRunnerNestability,
        *const *const PairDefaultForegroundTaskRunnerNestability,
    > {
        Self::end::<32>(this)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn erase(
        this: *mut Self,
        __f: __deque_iterator<
            PairDefaultForegroundTaskRunnerNestability,
            *const PairDefaultForegroundTaskRunnerNestability,
            *const *const PairDefaultForegroundTaskRunnerNestability,
        >,
    ) -> __deque_iterator<
        PairDefaultForegroundTaskRunnerNestability,
        *mut PairDefaultForegroundTaskRunnerNestability,
        *mut *mut PairDefaultForegroundTaskRunnerNestability,
    > {
        rt::check!(!eq_2::<PairDefaultForegroundTaskRunnerNestability>(__f, __deque_iterator::<PairDefaultForegroundTaskRunnerNestability, *const PairDefaultForegroundTaskRunnerNestability, *const *const PairDefaultForegroundTaskRunnerNestability>::new(Self::end_mut::<32>(this))), __libcpp_verbose_abort(c"%s".as_ptr(), c"deque:2334: libc++ Hardening assertion __f != end() failed: deque::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let b = Self::begin_mut::<32>(this);
        let pos = sub_2::<PairDefaultForegroundTaskRunnerNestability, 32>(
            __f,
            __deque_iterator::<
                PairDefaultForegroundTaskRunnerNestability,
                *const PairDefaultForegroundTaskRunnerNestability,
                *const *const PairDefaultForegroundTaskRunnerNestability,
            >::new(b),
        );
        let p = b.add::<32>(pos);
        let a = Self::__alloc(this);
        if pos as usize <= Self::size(this).wrapping_sub(1) / 2 {
            // erase from front
            move_backward::<
                __deque_iterator<
                    PairDefaultForegroundTaskRunnerNestability,
                    *mut PairDefaultForegroundTaskRunnerNestability,
                    *mut *mut PairDefaultForegroundTaskRunnerNestability,
                >,
            >(
                b,
                p,
                next::<
                    __deque_iterator<
                        PairDefaultForegroundTaskRunnerNestability,
                        *mut PairDefaultForegroundTaskRunnerNestability,
                        *mut *mut PairDefaultForegroundTaskRunnerNestability,
                    >,
                >(p, 1),
            );
            allocator_traits::<allocator<PairDefaultForegroundTaskRunnerNestability>>::destroy::<
                PairDefaultForegroundTaskRunnerNestability,
                (),
                (),
                0,
            >(*a, b.deref());
            let p_2 = Self::__size_mut(this);
            *p_2 = (*p_2).wrapping_sub(1);
            (*this).__start = (*this).__start.wrapping_add(1);
            Self::__maybe_remove_front_spare::<32>(this, true);
        } else {
            // erase from back
            let i = move_::<
                __deque_iterator<
                    PairDefaultForegroundTaskRunnerNestability,
                    *mut PairDefaultForegroundTaskRunnerNestability,
                    *mut *mut PairDefaultForegroundTaskRunnerNestability,
                >,
                __deque_iterator<
                    PairDefaultForegroundTaskRunnerNestability,
                    *mut PairDefaultForegroundTaskRunnerNestability,
                    *mut *mut PairDefaultForegroundTaskRunnerNestability,
                >,
            >(
                next::<
                    __deque_iterator<
                        PairDefaultForegroundTaskRunnerNestability,
                        *mut PairDefaultForegroundTaskRunnerNestability,
                        *mut *mut PairDefaultForegroundTaskRunnerNestability,
                    >,
                >(p, 1),
                Self::end_mut::<32>(this),
                p,
            );
            allocator_traits::<allocator<PairDefaultForegroundTaskRunnerNestability>>::destroy::<
                PairDefaultForegroundTaskRunnerNestability,
                (),
                (),
                0,
            >(*a, i.deref());
            let p_2 = Self::__size_mut(this);
            *p_2 = (*p_2).wrapping_sub(1);
            Self::__maybe_remove_back_spare::<32>(this, true);
        }
        Self::begin_mut::<32>(this).add::<32>(pos)
    }
}

impl deque::deque<pair<Tagged<String>, i32>> {
    #[inline]
    pub unsafe fn __recommend_blocks(__n: usize) -> usize { __n / 32 + (__n % 32 != 0) as usize }

    pub unsafe fn from_string(__il: initializer_list<pair<Tagged<String>, i32>>) -> Self {
        let mut this =
            Self { __map: SplitBufferAllocator::<*mut pair<Tagged<String>, i32>>::new(), __start: 0, __size: 0 };
        Self::__append(&raw mut this, __il.begin(), __il.end());
        this
    }

    #[inline]
    pub unsafe fn new_move(__c: *mut Self) -> Self {
        let this = Self {
            __map: SplitBufferAllocator::<*mut pair<Tagged<String>, i32>>::new_move(&raw mut (*__c).__map),
            __start: (*__c).__start,
            __size: (*__c).__size,
        };
        (*__c).__start = 0;
        *Self::__size_mut(__c) = 0;
        this
    }

    pub unsafe fn __append(
        this: *mut Self,
        __f: *const pair<Tagged<String>, i32>,
        __l: *const pair<Tagged<String>, i32>,
    ) {
        Self::__append_with_size(this, __f, distance::<*const pair<Tagged<String>, i32>>(__f, __l) as usize);
    }

    pub unsafe fn __append_with_size(this: *mut Self, mut __f: *const pair<Tagged<String>, i32>, __n: usize) {
        let a = Self::__alloc(this);
        let back_capacity = Self::__back_spare::<32>(this);
        if __n > back_capacity {
            Self::__add_back_capacity_with_n(this, __n.wrapping_sub(back_capacity));
        }
        // __n <= __back_capacity
        let range = __deque_range::new(Self::end_mut::<32>(this), Self::end_mut::<32>(this).add::<32>(__n as isize));
        let mut begin = __deque_range::begin(&raw const range);
        let end = __deque_range::end(&raw const range);
        while ne(&raw const begin, &raw const end) {
            {
                let br = __deque_range::deref(&raw const begin);
                rt::scoped!(DequeConstructTransaction, tx = DequeConstructTransaction::new(this, br));
                while tx.__pos != tx.__end {
                    AllocatorTraitsString::construct_ref_3::<
                        allocator<pair<Tagged<String>, i32>>,
                        pair<Tagged<String>, i32>,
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
        let mut nb = Self::__recommend_blocks(
            __n.wrapping_add(__split_buffer_pointer_layout::<*mut pair<Tagged<String>, i32>>::empty(
                &raw const (*this).__map.base,
            ) as usize),
        );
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
                let mut pt = *SplitBufferAllocator::<*mut pair<Tagged<String>, i32>>::front(&raw mut (*this).__map);
                SplitBufferAllocator::<*mut pair<Tagged<String>, i32>>::pop_front(&raw mut (*this).__map);
                SplitBufferAllocator::<*mut pair<Tagged<String>, i32>>::emplace_back(
                    &raw mut (*this).__map,
                    &raw mut pt,
                );
                front_capacity = front_capacity.wrapping_sub(1);
            }
        } else if nb
            <= __split_buffer_pointer_layout::<*mut pair<Tagged<String>, i32>>::capacity(&raw const (*this).__map.base)
                .wrapping_sub(__split_buffer_pointer_layout::<*mut pair<Tagged<String>, i32>>::size(
                    &raw const (*this).__map.base,
                ))
        {
            // we can put the new buffers into the map, but don't shift things around
            // until all buffers are allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            while nb > 0 {
                if __split_buffer_pointer_layout::<*mut pair<Tagged<String>, i32>>::__back_spare(
                    &raw const (*this).__map.base,
                ) == 0
                {
                    break;
                }
                SplitBufferAllocator::<*mut pair<Tagged<String>, i32>>::emplace_back(
                    &raw mut (*this).__map,
                    &mut AllocatorTraitsString::allocate::<pair<Tagged<String>, i32>>(a, 32),
                );
                nb = nb.wrapping_sub(1);
            }
            while nb > 0 {
                SplitBufferAllocator::<*mut pair<Tagged<String>, i32>>::emplace_front(
                    &raw mut (*this).__map,
                    &mut AllocatorTraitsString::allocate::<pair<Tagged<String>, i32>>(a, 32),
                );
                nb = nb.wrapping_sub(1);
                front_capacity = front_capacity.wrapping_add(1);
                (*this).__start = (*this).__start.wrapping_add(
                    (32 - (__split_buffer_pointer_layout::<*mut pair<Tagged<String>, i32>>::size(
                        &raw const (*this).__map.base,
                    ) == 1) as isize) as usize,
                );
            }
            // Done allocating, reorder capacity
            (*this).__start = (*this).__start.wrapping_sub(32usize.wrapping_mul(front_capacity));
            while front_capacity > 0 {
                let mut pt = *SplitBufferAllocator::<*mut pair<Tagged<String>, i32>>::front(&raw mut (*this).__map);
                SplitBufferAllocator::<*mut pair<Tagged<String>, i32>>::pop_front(&raw mut (*this).__map);
                SplitBufferAllocator::<*mut pair<Tagged<String>, i32>>::emplace_back(
                    &raw mut (*this).__map,
                    &raw mut pt,
                );
                front_capacity = front_capacity.wrapping_sub(1);
            }
        } else {
            let ds = front_capacity.wrapping_mul(32);
            rt::scoped!(
                SplitBufferAllocator<*mut pair<Tagged<String>, i32>>,
                buf = SplitBufferAllocator::<*mut pair<Tagged<String>, i32>>::with_cap(
                    2usize
                        .wrapping_mul(__split_buffer_pointer_layout::<*mut pair<Tagged<String>, i32>>::capacity(
                            &raw const (*this).__map.base
                        ))
                        .max(nb.wrapping_add(__split_buffer_pointer_layout::<*mut pair<Tagged<String>, i32>>::size(
                            &raw const (*this).__map.base
                        ))),
                    __split_buffer_pointer_layout::<*mut pair<Tagged<String>, i32>>::size(
                        &raw const (*this).__map.base
                    )
                    .wrapping_sub(front_capacity),
                    *__split_buffer_pointer_layout::<*mut pair<Tagged<String>, i32>>::__get_allocator(
                        &raw mut (*this).__map.base
                    )
                )
            );
            let mut guard = rt::room!(__exception_guard_noexceptions<AddBackCapacityClosure>);
            __make_exception_guard::<__exception_guard_noexceptions<AddBackCapacityClosure>, AddBackCapacityClosure>(
                &raw mut guard,
                AddBackCapacityClosure { this_: this, __buf: &raw mut buf, __a: a },
            );
            while nb > 0 {
                SplitBufferAllocator::<*mut pair<Tagged<String>, i32>>::emplace_back(
                    &raw mut buf,
                    &mut AllocatorTraitsString::allocate::<pair<Tagged<String>, i32>>(a, 32),
                );
                // ASan: this is an empty container, we have to poison the whole block
                nb = nb.wrapping_sub(1);
            }
            __exception_guard_noexceptions::<AddBackCapacityClosure>::__complete(&raw mut guard);
            while front_capacity > 0 {
                SplitBufferAllocator::<*mut pair<Tagged<String>, i32>>::emplace_back(
                    &raw mut buf,
                    SplitBufferAllocator::<*mut pair<Tagged<String>, i32>>::front(&raw mut (*this).__map),
                );
                SplitBufferAllocator::<*mut pair<Tagged<String>, i32>>::pop_front(&raw mut (*this).__map);
                front_capacity = front_capacity.wrapping_sub(1);
            }
            let mut i =
                __split_buffer_pointer_layout::<*mut pair<Tagged<String>, i32>>::end(&raw mut (*this).__map.base);
            while i
                != __split_buffer_pointer_layout::<*mut pair<Tagged<String>, i32>>::begin_mut(
                    &raw mut (*this).__map.base,
                )
            {
                i = i.sub(1);
                SplitBufferAllocator::<*mut pair<Tagged<String>, i32>>::emplace_front(&raw mut buf, i);
            }
            SplitBufferAllocator::<*mut pair<Tagged<String>, i32>>::__swap_without_allocator(
                &raw mut (*this).__map,
                &raw mut buf,
            );
            (*this).__start = (*this).__start.wrapping_sub(ds);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddBackCapacityClosure {
    pub this_: *mut deque::deque<pair<Tagged<String>, i32>>,
    pub __buf: *mut SplitBufferAllocator<*mut pair<Tagged<String>, i32>>,
    pub __a: *mut allocator<pair<Tagged<String>, i32>>,
}

impl rt::Destroy for deque::deque<__state> {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque::deque<__state>) { deque::deque::<__state>::destroy_2::<5, 5>(this) }
}

impl rt::Destroy for deque::deque<pair<Tagged<String>, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque::deque<pair<Tagged<String>, i32>>) {
        deque::deque::<pair<Tagged<String>, i32>>::destroy::<32, 32>(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for deque::deque<PairDefaultForegroundTaskRunnerNestability> {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque::deque<PairDefaultForegroundTaskRunnerNestability>) {
        deque::deque::<PairDefaultForegroundTaskRunnerNestability>::destroy_2::<32, 32>(this)
    }
}

impl DequeRecyclingZoneAllocator<Handle<TrustedObject>> {
    #[inline]
    pub unsafe fn index(this: *const Self, __i: usize) -> *const Handle<TrustedObject> {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1547: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p = (*this).__start.wrapping_add(__i);
        (*SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut Handle<TrustedObject>>::begin(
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
        (*__split_buffer_pointer_layout::<*mut HeapEntry>::begin_mut(&raw mut (*this).__map.base).add(p / 12))
            .add(p % 12)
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
            *a,
            Self::end_mut::<12>(this).deref(),
            *__args,
            *__args_2,
            *__args_3,
            *__args_4,
            *__args_5,
            *__args_6,
            *__args_7,
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
        (*__deque_iterator::<HeapEntry, *mut HeapEntry, *mut *mut HeapEntry>::dec::<12>(&mut Self::end_mut::<12>(this)))
            .deref()
    }
}

impl DequeRecyclingZoneAllocator<CompressedEntry> {
    pub unsafe fn emplace_back(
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
        >(a, Self::end_mut::<16>(this).deref(), *__args, *__args_2, *__args_3, *__args_4);
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
        (*__deque_iterator::<CompressedEntry, *mut CompressedEntry, *mut *mut CompressedEntry>::dec::<16>(
            &mut Self::end_mut::<16>(this),
        ))
        .deref()
    }
}

impl deque::deque<State> {
    pub unsafe fn emplace_back_container(this: *mut Self, __args: *mut Container) -> *mut State {
        let a = Self::__alloc(this);
        if Self::__back_spare::<64>(this) == 0 {
            Self::__add_back_capacity::<64>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<State>>::construct::<State, Container, (), false, (), (), false>(
            *a,
            Self::end_mut::<64>(this).deref(),
            *__args,
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
        (*__deque_iterator::<State, *mut State, *mut *mut State>::dec::<64>(&mut Self::end_mut::<64>(this))).deref()
    }
}

impl deque::deque<__state> {
    pub unsafe fn push_front(this: *mut Self, __v: *mut __state) {
        let a = Self::__alloc(this);
        if Self::__front_spare(this) == 0 {
            Self::__add_front_capacity(this);
        }
        // __front_spare() >= 1
        let mut t = Self::begin_mut::<5>(this);
        let a_2 = (*__deque_iterator::<__state, *mut __state, *mut *mut __state>::dec::<5>(&raw mut t)).deref();
        allocator_traits::<allocator<__state>>::construct::<__state, *mut __state, (), false, (), (), false>(
            *a, a_2, __v,
        );
        (*this).__start = (*this).__start.wrapping_sub(1);
        let p = Self::__size_mut(this);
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
            SplitBufferAllocator::<*mut __state>::pop_back(&raw mut (*this).__map);
            SplitBufferAllocator::<*mut __state>::emplace_front(&raw mut (*this).__map, &raw mut pt);
        } else if __split_buffer_pointer_layout::<*mut __state>::size(&raw const (*this).__map.base)
            < __split_buffer_pointer_layout::<*mut __state>::capacity(&raw const (*this).__map.base)
        {
            // we can put the new buffer into the map, but don't shift things around
            // until all buffers are allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout::<*mut __state>::__front_spare(&raw const (*this).__map.base) > 0 {
                SplitBufferAllocator::<*mut __state>::emplace_front(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<allocator<__state>>::allocate::<__state>(a, 5),
                );
            } else {
                SplitBufferAllocator::<*mut __state>::emplace_back(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<allocator<__state>>::allocate::<__state>(a, 5),
                );
                // Done allocating, reorder capacity
                let mut pt = *__split_buffer_pointer_layout::<*mut __state>::back(&raw mut (*this).__map.base);
                SplitBufferAllocator::<*mut __state>::pop_back(&raw mut (*this).__map);
                SplitBufferAllocator::<*mut __state>::emplace_front(&raw mut (*this).__map, &raw mut pt);
            }
            (*this).__start = if __split_buffer_pointer_layout::<*mut __state>::size(&raw const (*this).__map.base) == 1
            {
                (5isize / 2) as usize
            } else {
                (*this).__start.wrapping_add(5)
            };
        } else {
            rt::scoped!(
                SplitBufferAllocator<*mut __state>,
                buf = SplitBufferAllocator::<*mut __state>::with_cap(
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
                UniquePtrI8State,
                hold = UniquePtrI8State::with_p_move(
                    allocator_traits::<allocator<__state>>::allocate::<__state>(a, 5),
                    __allocator_destructor::<allocator<__state>>::new(a, 5)
                )
            );
            SplitBufferAllocator::<*mut __state>::emplace_back(
                &raw mut buf,
                &mut UniquePtrI8State::get(&raw const hold),
            );
            UniquePtrI8State::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout::<*mut __state>::begin_mut(&raw mut (*this).__map.base);
            while i != __split_buffer_pointer_layout::<*mut __state>::end(&raw mut (*this).__map.base) {
                SplitBufferAllocator::<*mut __state>::emplace_back(&raw mut buf, i);
                i = i.add(1);
            }
            SplitBufferAllocator::<*mut __state>::__swap_without_allocator(&raw mut (*this).__map, &raw mut buf);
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
            (*__split_buffer_pointer_layout::<*mut __state>::begin_mut(&raw mut (*this).__map.base).add(p / 5))
                .add(p % 5),
        );
        let p_2 = Self::__size_mut(this);
        *p_2 = (*p_2).wrapping_sub(1);
        Self::__maybe_remove_back_spare::<5>(this, true);
    }
}

impl deque::deque<*mut TurbofanCompilationJob> {
    pub unsafe fn erase_turbofan_compilation_job(
        this: *mut Self,
        __f: __deque_iterator<
            *mut TurbofanCompilationJob,
            *const *mut TurbofanCompilationJob,
            *const *const *mut TurbofanCompilationJob,
        >,
        __l: __deque_iterator<
            *mut TurbofanCompilationJob,
            *const *mut TurbofanCompilationJob,
            *const *const *mut TurbofanCompilationJob,
        >,
    ) -> __deque_iterator<
        *mut TurbofanCompilationJob,
        *mut *mut TurbofanCompilationJob,
        *mut *mut *mut TurbofanCompilationJob,
    > {
        rt::check!(le_2(cmp(__f, __l), CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort(c"%s".as_ptr(), c"deque:2360: libc++ Hardening assertion __f <= __l failed: deque::erase(first, last) called with an invalid range\n".as_ptr()));
        let n = sub_2::<*mut TurbofanCompilationJob, 64>(__l, __f);
        let mut b = Self::begin_mut::<64>(this);
        let pos = sub_2::<*mut TurbofanCompilationJob, 64>(
            __f,
            __deque_iterator::<
                *mut TurbofanCompilationJob,
                *const *mut TurbofanCompilationJob,
                *const *const *mut TurbofanCompilationJob,
            >::new(b),
        );
        let p = b.add::<64>(pos);
        if n > 0 {
            if pos as usize <= Self::size(this).wrapping_sub(n as usize) / 2 {
                // erase from front
                let mut i = move_backward::<
                    __deque_iterator<
                        *mut TurbofanCompilationJob,
                        *mut *mut TurbofanCompilationJob,
                        *mut *mut *mut TurbofanCompilationJob,
                    >,
                >(b, p, p.add::<64>(n));
                while !deque::eq::<*mut TurbofanCompilationJob>(b, i) {
                    __deque_iterator::<
                        *mut TurbofanCompilationJob,
                        *mut *mut TurbofanCompilationJob,
                        *mut *mut *mut TurbofanCompilationJob,
                    >::inc::<64>(&raw mut b);
                }
                let p_2 = Self::__size_mut(this);
                *p_2 = (*p_2).wrapping_sub(n as usize);
                (*this).__start = (*this).__start.wrapping_add(n as usize);
                while Self::__maybe_remove_front_spare::<64>(this, true) {}
            } else {
                // erase from back
                let mut i = move_::<
                    __deque_iterator<
                        *mut TurbofanCompilationJob,
                        *mut *mut TurbofanCompilationJob,
                        *mut *mut *mut TurbofanCompilationJob,
                    >,
                    __deque_iterator<
                        *mut TurbofanCompilationJob,
                        *mut *mut TurbofanCompilationJob,
                        *mut *mut *mut TurbofanCompilationJob,
                    >,
                >(p.add::<64>(n), Self::end_mut::<64>(this), p);
                let e = Self::end_mut::<64>(this);
                while !deque::eq::<*mut TurbofanCompilationJob>(i, e) {
                    __deque_iterator::<
                        *mut TurbofanCompilationJob,
                        *mut *mut TurbofanCompilationJob,
                        *mut *mut *mut TurbofanCompilationJob,
                    >::inc::<64>(&raw mut i);
                }
                let p_2 = Self::__size_mut(this);
                *p_2 = (*p_2).wrapping_sub(n as usize);
                while Self::__maybe_remove_back_spare::<64>(this, true) {}
            }
        }
        Self::begin_mut::<64>(this).add::<64>(pos)
    }
}

#[inline]
pub unsafe fn erase_if(
    __c: *mut deque::deque<*mut TurbofanCompilationJob>,
    __pred: impl Fn(*mut TurbofanCompilationJob) -> bool + Copy,
) -> usize {
    let old_size = deque::deque::<*mut TurbofanCompilationJob>::size(__c);
    deque::deque::<*mut TurbofanCompilationJob>::erase_turbofan_compilation_job(
        __c,
        __deque_iterator::<
            *mut TurbofanCompilationJob,
            *const *mut TurbofanCompilationJob,
            *const *const *mut TurbofanCompilationJob,
        >::new(remove_if_turbofan_compilation_job(
            deque::deque::<*mut TurbofanCompilationJob>::begin_mut::<64>(__c),
            deque::deque::<*mut TurbofanCompilationJob>::end_mut::<64>(__c),
            __pred,
        )),
        __deque_iterator::<
            *mut TurbofanCompilationJob,
            *const *mut TurbofanCompilationJob,
            *const *const *mut TurbofanCompilationJob,
        >::new(deque::deque::<*mut TurbofanCompilationJob>::end_mut::<64>(__c)),
    );
    old_size.wrapping_sub(deque::deque::<*mut TurbofanCompilationJob>::size(__c))
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/lib/deque.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
