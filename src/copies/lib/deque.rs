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
use crate::lib::algorithm::{move_backward_deque_iterator, move_deque_iterator};
use crate::lib::compare::{CmpUnspecifiedParam, le_2};
use crate::lib::deque::{DequeRecyclingZoneAllocator, __deque_iterator, cmp, sub};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{distance, next};
use crate::lib::memory::{
    AllocatorTraitsDeserializationUnit, AllocatorTraitsString, UniquePtrI8State, __allocator_destructor, allocator,
    allocator_traits,
};
use crate::lib::regex::__state;
use crate::lib::split_buffer::SplitBufferAllocator;
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::utility::{
    PairDefaultForegroundTaskRunnerNestability, __exception_guard_noexceptions, __make_exception_guard, pair,
};
use crate::lib::vector::vector;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::codegen::safepoint_table::CompressedEntry;
use crate::src::copies::lib::algorithm::remove_if_turbofan_compilation_job;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapEntryType, HeapSnapshot};
use crate::src::utils::bit_vector::BitVector;
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_block_range {
    pub __begin: Ptr<pair<Tagged<String>, i32>>,
    pub __end: Ptr<pair<Tagged<String>, i32>>,
}

impl __deque_block_range {
    #[inline]
    pub unsafe fn new(__b: Ptr<pair<Tagged<String>, i32>>, __e: Ptr<pair<Tagged<String>, i32>>) -> Self {
        Self { __begin: __b, __end: __e }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_range {
    pub __pos: __deque_iterator<pair<Tagged<String>, i32>>,
    pub __end: __deque_iterator<pair<Tagged<String>, i32>>,
}

impl __deque_range {
    #[inline]
    pub unsafe fn new(
        __pos: __deque_iterator<pair<Tagged<String>, i32>>,
        __e: __deque_iterator<pair<Tagged<String>, i32>>,
    ) -> Self {
        Self { __pos, __end: __e }
    }

    #[inline]
    pub unsafe fn begin(&self) -> Self { *self }

    #[inline]
    pub unsafe fn end(&self) -> Self { Self::new(self.__end, self.__end) }

    #[inline]
    pub unsafe fn deref(&self) -> __deque_block_range {
        if self.__pos.__m_iter == self.__end.__m_iter {
            return __deque_block_range::new(self.__pos.__ptr, self.__end.__ptr);
        }
        __deque_block_range::new(self.__pos.__ptr, (*self.__pos.__m_iter).add(32))
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        if self.__pos.__m_iter == self.__end.__m_iter {
            self.m().__pos = self.__end;
        } else {
            self.m().__pos.__m_iter = self.__pos.__m_iter.add(1);
            self.m().__pos.__ptr = *self.__pos.__m_iter;
        }
        self.p()
    }
}

#[inline]
pub unsafe fn eq(__lhs: Ptr<__deque_range>, __rhs: Ptr<__deque_range>) -> bool { deque::eq(__lhs.__pos, __rhs.__pos) }

#[inline]
pub unsafe fn ne(__lhs: Ptr<__deque_range>, __rhs: Ptr<__deque_range>) -> bool { !eq(__lhs, __rhs) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DequeConstructTransaction {
    pub __pos: Ptr<pair<Tagged<String>, i32>>,
    pub __end: Ptr<pair<Tagged<String>, i32>>,
    pub __begin: Ptr<pair<Tagged<String>, i32>>,
    pub __base: Ptr<deque::deque<pair<Tagged<String>, i32>>>,
}

impl DequeConstructTransaction {
    #[inline]
    pub unsafe fn new(__db: Ptr<deque::deque<pair<Tagged<String>, i32>>>, __r: __deque_block_range) -> Self {
        Self { __pos: __r.__begin, __end: __r.__end, __begin: __r.__begin, __base: __db }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        let p = self.__base.__size_mut();
        *p.m() = (*p).wrapping_add(rt::ptr_diff(self.__pos, self.__begin) as usize);
    }
}

impl rt::Destroy for DequeConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut DequeConstructTransaction) { DequeConstructTransaction::destroy(&*this) }
}

impl DequeRecyclingZoneAllocator<CompressedEntry> {
    // iterators:

    #[inline]
    pub unsafe fn begin_mut(&self) -> __deque_iterator<CompressedEntry> {
        let mp = self.__map.begin_mut().add(self.__start / 16);
        __deque_iterator::with_value(mp, if self.__map.empty() { Ptr::null() } else { (*mp).add(self.__start % 16) })
    }

    pub unsafe fn emplace_back(
        &self,
        __args: Ptr<i32>,
        __args_2: Ptr<u32>,
        __args_3: Ptr<u32>,
        __args_4: Ptr<Ptr<BitVector>>,
    ) -> Ptr<CompressedEntry> {
        let a = self.__alloc();
        if self.__back_spare::<16>() == 0 {
            self.__add_back_capacity::<16>();
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<CompressedEntry>>::construct_with_4_args(
            a,
            self.end_mut::<16>().deref(),
            *__args,
            *__args_2,
            *__args_3,
            *__args_4,
        );
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_add(1);
        (*Ptr::to(&mut self.end_mut::<16>()).dec::<16>()).deref()
    }
}

impl DequeRecyclingZoneAllocator<DeoptimizationLiteral> {
    #[inline]
    pub unsafe fn begin(&self) -> __deque_iterator<DeoptimizationLiteral> {
        let mp = self.__map.begin().add(self.__start / 32);
        __deque_iterator::with_value(mp, if self.__map.empty() { Ptr::null() } else { (*mp).add(self.__start % 32) })
    }

    #[inline]
    pub unsafe fn end(&self) -> __deque_iterator<DeoptimizationLiteral> {
        let p = self.size().wrapping_add(self.__start);
        let mp = self.__map.begin().add(p / 32);
        __deque_iterator::with_value(mp, if self.__map.empty() { Ptr::null() } else { (*mp).add(p % 32) })
    }

    /// element access:
    #[inline]
    pub unsafe fn index_mut_deoptimization_literal(&self, __i: usize) -> Ptr<DeoptimizationLiteral> {
        rt::check!(
            __i < self.size(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1539: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr() as *mut i8
            )
        );
        let p = self.__start.wrapping_add(__i);
        (*self.__map.begin_mut().add(p / 32)).add(p % 32)
    }
}

impl deque::deque<PairDefaultForegroundTaskRunnerNestability> {
    #[inline]
    pub unsafe fn cbegin(&self) -> __deque_iterator<PairDefaultForegroundTaskRunnerNestability> { self.begin::<32>() }

    #[inline]
    pub unsafe fn cend(&self) -> __deque_iterator<PairDefaultForegroundTaskRunnerNestability> { self.end::<32>() }

    pub unsafe fn erase(
        &self,
        __f: __deque_iterator<PairDefaultForegroundTaskRunnerNestability>,
    ) -> __deque_iterator<PairDefaultForegroundTaskRunnerNestability> {
        rt::check!(!deque::eq(__f, __deque_iterator::new(self.end_mut::<32>())), __libcpp_verbose_abort(c"%s".as_ptr(), c"deque:2334: libc++ Hardening assertion __f != end() failed: deque::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr() as *mut i8));
        let b = self.begin_mut::<32>();
        let pos = sub::<_, 32>(__f, __deque_iterator::new(b));
        let p = b.add::<32>(pos);
        let a = self.__alloc();
        if pos as usize <= self.size().wrapping_sub(1) / 2 {
            // erase from front
            move_backward_deque_iterator::<_, 32>(b, p, next(p, 1));
            allocator_traits::<allocator<PairDefaultForegroundTaskRunnerNestability>>::destroy::<
                PairDefaultForegroundTaskRunnerNestability,
                allocator<PairDefaultForegroundTaskRunnerNestability>,
                (),
            >(*a, b.deref());
            let p_2 = self.__size_mut();
            *p_2.m() = (*p_2).wrapping_sub(1);
            self.m().__start = self.__start.wrapping_add(1);
            self.__maybe_remove_front_spare::<32>(true);
        } else {
            // erase from back
            let i = move_deque_iterator::<_, 32>(next(p, 1), self.end_mut::<32>(), p);
            allocator_traits::<allocator<PairDefaultForegroundTaskRunnerNestability>>::destroy::<
                PairDefaultForegroundTaskRunnerNestability,
                allocator<PairDefaultForegroundTaskRunnerNestability>,
                (),
            >(*a, i.deref());
            let p_2 = self.__size_mut();
            *p_2.m() = (*p_2).wrapping_sub(1);
            self.__maybe_remove_back_spare::<32>(true);
        }
        self.begin_mut::<32>().add::<32>(pos)
    }
}

impl deque::deque<pair<Tagged<String>, i32>> {
    #[inline]
    pub unsafe fn __recommend_blocks(__n: usize) -> usize { (__n / 32).wrapping_add((__n % 32 != 0) as usize) }

    pub unsafe fn from_string(__il: initializer_list<pair<Tagged<String>, i32>>) -> Self {
        let this = Self { __map: SplitBufferAllocator::new(), __start: 0, __size: 0 };
        this.__append(__il.begin(), __il.end());
        this
    }

    #[inline]
    pub unsafe fn new_move(__c: Ptr<Self>) -> Self {
        let this = Self {
            __map: SplitBufferAllocator::<Ptr<pair<Tagged<String>, i32>>>::new_move(__c.__map.p()),
            __start: __c.__start,
            __size: __c.__size,
        };
        __c.m().__start = 0;
        *__c.__size_mut().m() = 0;
        this
    }

    pub unsafe fn __append(&self, __f: Ptr<pair<Tagged<String>, i32>>, __l: Ptr<pair<Tagged<String>, i32>>) {
        self.__append_with_size(__f, distance(__f, __l) as usize);
    }

    pub unsafe fn __append_with_size(&self, mut __f: Ptr<pair<Tagged<String>, i32>>, __n: usize) {
        let a = self.__alloc();
        let back_capacity = self.__back_spare::<32>();
        if __n > back_capacity {
            self.__add_back_capacity_with_n(__n.wrapping_sub(back_capacity));
        }
        // __n <= __back_capacity
        let range = __deque_range::new(self.end_mut::<32>(), self.end_mut::<32>().add::<32>(__n as isize));
        let begin = range.begin();
        let end = range.end();
        while ne(begin.p(), end.p()) {
            {
                let br = begin.deref();
                rt::scoped!(DequeConstructTransaction, tx = DequeConstructTransaction::new(self.p(), br));
                while tx.__pos != tx.__end {
                    AllocatorTraitsString::construct_with_arg::<_, Ptr<pair<Tagged<String>, i32>>, _, _, 0, 0, false>(
                        *a, tx.__pos, *__f,
                    );
                    tx.__pos = tx.__pos.add(1);
                    __f = __f.add(1);
                }
            }
            begin.inc();
        }
    }

    /// Create back capacity for __n elements.
    /// Strong guarantee.  Either do it or don't touch anything.
    pub unsafe fn __add_back_capacity_with_n(&self, __n: usize) {
        let a = self.__alloc();
        let mut nb = Self::__recommend_blocks(__n.wrapping_add(self.__map.empty() as usize));
        // Number of unused blocks at front:
        let mut front_capacity = self.__front_spare() / 32;
        front_capacity = front_capacity.min(nb); // don't take more than you need
        nb = nb.wrapping_sub(front_capacity); // number of blocks need to allocate
        // If __nb == 0, then we have sufficient capacity.
        // Else if __nb <= __map_.capacity() - __map_.size() then we need to allocate __nb buffers
        // Else need to allocate __nb buffers, *and* we need to reallocate __map_.
        if nb == 0 {
            self.m().__start = self.__start.wrapping_sub(32usize.wrapping_mul(front_capacity));
            while front_capacity > 0 {
                let mut pt = *self.__map.front();
                self.__map.pop_front();
                self.__map.emplace_back::<Ptr<pair<Tagged<String>, i32>>>(pt.p());
                front_capacity = front_capacity.wrapping_sub(1);
            }
        } else if nb <= self.__map.capacity().wrapping_sub(self.__map.size()) {
            // we can put the new buffers into the map, but don't shift things around
            // until all buffers are allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            while nb > 0 {
                if self.__map.__back_spare() == 0 {
                    break;
                }
                self.__map
                    .emplace_back::<pair<Tagged<String>, i32>>(Ptr::to(&mut AllocatorTraitsString::allocate(a, 32)));
                nb = nb.wrapping_sub(1);
            }
            while nb > 0 {
                self.__map
                    .emplace_front::<pair<Tagged<String>, i32>>(Ptr::to(&mut AllocatorTraitsString::allocate(a, 32)));
                nb = nb.wrapping_sub(1);
                front_capacity = front_capacity.wrapping_add(1);
                self.m().__start =
                    self.__start.wrapping_add(32isize.wrapping_sub((self.__map.size() == 1) as isize) as usize);
            }
            // Done allocating, reorder capacity
            self.m().__start = self.__start.wrapping_sub(32usize.wrapping_mul(front_capacity));
            while front_capacity > 0 {
                let mut pt = *self.__map.front();
                self.__map.pop_front();
                self.__map.emplace_back::<Ptr<pair<Tagged<String>, i32>>>(pt.p());
                front_capacity = front_capacity.wrapping_sub(1);
            }
        } else {
            let ds = front_capacity.wrapping_mul(32);
            rt::scoped!(
                SplitBufferAllocator<Ptr<pair<Tagged<String>, i32>>>,
                buf = SplitBufferAllocator::with_cap(
                    2usize.wrapping_mul(self.__map.capacity()).max(nb.wrapping_add(self.__map.size())),
                    self.__map.size().wrapping_sub(front_capacity),
                    *self.__map.__get_allocator()
                )
            );
            rt::local!(__exception_guard_noexceptions<AddBackCapacityClosure>, mut guard = __make_exception_guard::<AddBackCapacityClosure, __exception_guard_noexceptions<AddBackCapacityClosure>>(AddBackCapacityClosure { this_: self.p(), __buf: buf.p(), __a: a }));
            while nb > 0 {
                buf.emplace_back::<pair<Tagged<String>, i32>>(Ptr::to(&mut AllocatorTraitsString::allocate(a, 32)));
                // ASan: this is an empty container, we have to poison the whole block
                nb = nb.wrapping_sub(1);
            }
            guard.__complete();
            while front_capacity > 0 {
                buf.emplace_back::<Ptr<pair<Tagged<String>, i32>>>(self.__map.front());
                self.__map.pop_front();
                front_capacity = front_capacity.wrapping_sub(1);
            }
            let mut i = self.__map.end();
            while i != self.__map.begin_mut() {
                i = i.sub(1);
                buf.emplace_front::<Ptr<pair<Tagged<String>, i32>>>(i);
            }
            self.__map.__swap_without_allocator(buf.p());
            self.m().__start = self.__start.wrapping_sub(ds);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddBackCapacityClosure {
    pub this_: Ptr<deque::deque<pair<Tagged<String>, i32>>>,
    pub __buf: Ptr<SplitBufferAllocator<Ptr<pair<Tagged<String>, i32>>>>,
    pub __a: Ptr<allocator<pair<Tagged<String>, i32>>>,
}

impl rt::Destroy for deque::deque<__state> {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque::deque<__state>) { deque::deque::<__state>::destroy_2::<5, 5>(&*this) }
}

impl rt::Destroy for deque::deque<pair<Tagged<String>, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque::deque<pair<Tagged<String>, i32>>) {
        deque::deque::<pair<Tagged<String>, i32>>::destroy::<32, 32>(&*this)
    }
}

impl rt::Destroy for deque::deque<PairDefaultForegroundTaskRunnerNestability> {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque::deque<PairDefaultForegroundTaskRunnerNestability>) {
        deque::deque::<PairDefaultForegroundTaskRunnerNestability>::destroy_2::<32, 32>(&*this)
    }
}

impl DequeRecyclingZoneAllocator<Handle_2<TrustedObject>> {
    #[inline]
    pub unsafe fn index(&self, __i: usize) -> Ptr<Handle_2<TrustedObject>> {
        rt::check!(
            __i < self.size(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1547: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr() as *mut i8
            )
        );
        let p = self.__start.wrapping_add(__i);
        (*self.__map.begin().add(p / 64)).add(p % 64)
    }
}

impl deque::deque<HeapEntry> {
    #[inline]
    pub unsafe fn at(&self, __i: usize) -> Ptr<HeapEntry> {
        if __i >= self.size() {
            __throw_out_of_range_2(c"deque".p());
        }
        let p = self.__start.wrapping_add(__i);
        (*self.__map.begin_mut().add(p / 12)).add(p % 12)
    }

    pub unsafe fn emplace_back_i32(
        &self,
        __args: Ptr<Ptr<HeapSnapshot>>,
        __args_2: Ptr<i32>,
        __args_3: Ptr<HeapEntryType>,
        __args_4: Ptr<Ptr<i8>>,
        __args_5: Ptr<u32>,
        __args_6: Ptr<usize>,
        __args_7: Ptr<u32>,
    ) -> Ptr<HeapEntry> {
        let a = self.__alloc();
        if self.__back_spare::<12>() == 0 {
            self.__add_back_capacity::<12>();
        }
        // __back_spare() >= 1
        allocator_traits::construct_ref_2(
            *a,
            self.end_mut::<12>().deref(),
            *__args,
            *__args_2,
            *__args_3,
            *__args_4,
            *__args_5,
            *__args_6,
            *__args_7,
        );
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_add(1);
        (*Ptr::to(&mut self.end_mut::<12>()).dec::<12>()).deref()
    }
}

impl deque::deque<vector<DeserializationUnit, allocator<DeserializationUnit>>> {
    pub unsafe fn emplace_back_deserialization_unit(
        &self,
        __args: Ptr<vector<DeserializationUnit, allocator<DeserializationUnit>>>,
    ) -> Ptr<vector<DeserializationUnit, allocator<DeserializationUnit>>> {
        let a = self.__alloc();
        if self.__back_spare::<21>() == 0 {
            self.__add_back_capacity::<21>();
        }
        // __back_spare() >= 1
        AllocatorTraitsDeserializationUnit::construct_with_arg::<
            _,
            vector<DeserializationUnit, allocator<DeserializationUnit>>,
            _,
            _,
            0,
            0,
            false,
        >(*a, self.end_mut::<21>().deref(), __args);
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_add(1);
        (*Ptr::to(&mut self.end_mut::<21>()).dec::<21>()).deref()
    }
}

impl deque::deque<__state> {
    pub unsafe fn push_front(&self, __v: Ptr<__state>) {
        let a = self.__alloc();
        if self.__front_spare() == 0 {
            self.__add_front_capacity();
        }
        // __front_spare() >= 1
        let t = self.begin_mut::<5>();
        let a_2 = (*t.dec::<5>()).deref();
        allocator_traits::<allocator<__state>>::construct_with_arg::<_, __state, _, _, 0, 0, false>(*a, a_2, __v);
        self.m().__start = self.__start.wrapping_sub(1);
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_add(1);
    }

    /// Create front capacity for one block of elements.
    /// Strong guarantee.  Either do it or don't touch anything.
    pub unsafe fn __add_front_capacity(&self) {
        let a = self.__alloc();
        // Else if __map_.size() < __map_.capacity() then we need to allocate 1 buffer
        // Else need to allocate 1 buffer, *and* we need to reallocate __map_.
        if self.__back_spare::<5>() >= 5 {
            self.m().__start = self.__start.wrapping_add(5);
            let mut pt = *self.__map.back();
            self.__map.pop_back();
            self.__map.emplace_front::<Ptr<__state>>(pt.p());
        } else if self.__map.size() < self.__map.capacity() {
            // we can put the new buffer into the map, but don't shift things around
            // until all buffers are allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if self.__map.__front_spare() > 0 {
                self.__map
                    .emplace_front::<__state>(Ptr::to(&mut allocator_traits::<allocator<__state>>::allocate(a, 5)));
            } else {
                self.__map
                    .emplace_back::<__state>(Ptr::to(&mut allocator_traits::<allocator<__state>>::allocate(a, 5)));
                // Done allocating, reorder capacity
                let mut pt = *self.__map.back();
                self.__map.pop_back();
                self.__map.emplace_front::<Ptr<__state>>(pt.p());
            }
            self.m().__start =
                if self.__map.size() == 1 { (5isize / 2) as usize } else { self.__start.wrapping_add(5) };
        } else {
            rt::scoped!(
                SplitBufferAllocator<Ptr<__state>>,
                buf = SplitBufferAllocator::with_cap(
                    2usize.wrapping_mul(self.__map.capacity()).max(1),
                    0,
                    *self.__map.__get_allocator()
                )
            );
            rt::scoped!(
                UniquePtrI8State,
                hold = UniquePtrI8State::with_ptr_move(
                    allocator_traits::<allocator<__state>>::allocate(a, 5),
                    __allocator_destructor::new(a, 5)
                )
            );
            buf.emplace_back::<__state>(Ptr::to(&mut hold.get()));
            hold.release();
            let mut i = self.__map.begin_mut();
            while i != self.__map.end() {
                buf.emplace_back::<Ptr<__state>>(i);
                i = i.add(1);
            }
            self.__map.__swap_without_allocator(buf.p());
            self.m().__start =
                if self.__map.size() == 1 { (5isize / 2) as usize } else { self.__start.wrapping_add(5) };
        }
    }

    pub unsafe fn pop_back_i8(&self) {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr() as *mut i8
            )
        );
        let a = self.__alloc();
        let p = self.size().wrapping_add(self.__start).wrapping_sub(1);
        allocator_traits::<allocator<__state>>::destroy::<__state, allocator<__state>, ()>(
            *a,
            (*self.__map.begin_mut().add(p / 5)).add(p % 5),
        );
        let p_2 = self.__size_mut();
        *p_2.m() = (*p_2).wrapping_sub(1);
        self.__maybe_remove_back_spare::<5>(true);
    }
}

impl deque::deque<Ptr<TurbofanCompilationJob>> {
    pub unsafe fn erase_turbofan_compilation_job(
        &self,
        __f: __deque_iterator<Ptr<TurbofanCompilationJob>>,
        __l: __deque_iterator<Ptr<TurbofanCompilationJob>>,
    ) -> __deque_iterator<Ptr<TurbofanCompilationJob>> {
        rt::check!(le_2(cmp(__f, __l), CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort(c"%s".as_ptr(), c"deque:2360: libc++ Hardening assertion __f <= __l failed: deque::erase(first, last) called with an invalid range\n".as_ptr() as *mut i8));
        let n = sub::<_, 64>(__l, __f);
        let b = self.begin_mut::<64>();
        let pos = sub::<_, 64>(__f, __deque_iterator::new(b));
        let p = b.add::<64>(pos);
        if n > 0 {
            if pos as usize <= self.size().wrapping_sub(n as usize) / 2 {
                // erase from front
                let i = move_backward_deque_iterator::<_, 64>(b, p, p.add::<64>(n));
                while !deque::eq(b, i) {
                    b.inc::<64>();
                }
                let p_2 = self.__size_mut();
                *p_2.m() = (*p_2).wrapping_sub(n as usize);
                self.m().__start = self.__start.wrapping_add(n as usize);
                while self.__maybe_remove_front_spare::<64>(true) {}
            } else {
                // erase from back
                let i = move_deque_iterator::<_, 64>(p.add::<64>(n), self.end_mut::<64>(), p);
                let e = self.end_mut::<64>();
                while !deque::eq(i, e) {
                    i.inc::<64>();
                }
                let p_2 = self.__size_mut();
                *p_2.m() = (*p_2).wrapping_sub(n as usize);
                while self.__maybe_remove_back_spare::<64>(true) {}
            }
        }
        self.begin_mut::<64>().add::<64>(pos)
    }
}

#[inline]
pub unsafe fn erase_if(
    __c: Ptr<deque::deque<Ptr<TurbofanCompilationJob>>>,
    __pred: impl Fn(Ptr<TurbofanCompilationJob>) -> bool + Copy,
) -> usize {
    let old_size = __c.size();
    __c.erase_turbofan_compilation_job(
        __deque_iterator::new(remove_if_turbofan_compilation_job(__c.begin_mut::<64>(), __c.end_mut::<64>(), __pred)),
        __deque_iterator::new(__c.end_mut::<64>()),
    );
    old_size.wrapping_sub(__c.size())
}
