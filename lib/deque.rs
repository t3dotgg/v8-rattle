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
use crate::lib::compare::strong_ordering;
use crate::lib::memory::{
    ConstructAt, ConstructAtChunkSourceChunk, ConstructAtF64, ConstructAtJsonObject, DestroyAt, __allocator_destructor,
    allocator, allocator_traits, default_delete, unique_ptr, unique_ptr_2,
};
use crate::lib::split_buffer::{SplitBufferAllocator, SplitBufferConstructTransaction};
use crate::lib::stack::NewMove;
use crate::lib::utility::{pair, swap_mut};
use crate::src::base::iterator::New;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg::Block;
#[cfg(feature = "v8")]
use crate::lib::split_buffer::SplitBufferRecyclingZoneAllocator;
#[cfg(feature = "v8")]
use crate::lib::utility::PairDefaultForegroundTaskRunnerNestability;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::SnapshotTableSnapshotData;
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle_2;
#[cfg(feature = "v8")]
use crate::src::objects::module::{InState2, ModuleStatus};
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::SourceTextModule;
#[cfg(feature = "v8")]
use crate::src::objects::string::String;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::Tagged;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge, HeapGraphEdgeType};
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator<_ValueType> {
    pub __m_iter: Ptr<Ptr<_ValueType>>,
    pub __ptr: Ptr<_ValueType>,
}

#[cfg(feature = "v8")]
pub type DequeIteratorSourceTextModule = __deque_iterator<
    Handle_2<InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>>,
>;

impl<_ValueType: Copy> __deque_iterator<_ValueType> {
    #[inline]
    pub unsafe fn new(__it: Self) -> Self { Self { __m_iter: __it.__m_iter, __ptr: __it.__ptr } }

    #[inline]
    pub unsafe fn deref(self) -> Ptr<_ValueType> { self.__ptr }

    #[inline]
    pub unsafe fn arrow(self) -> Ptr<_ValueType> { self.__ptr }

    #[inline]
    pub unsafe fn inc<const N: isize>(&self) -> Ptr<Self> {
        self.m().__ptr = self.__ptr.add(1);
        if rt::ptr_diff(self.__ptr, *self.__m_iter) == N {
            self.m().__m_iter = self.__m_iter.add(1);
            self.m().__ptr = *self.__m_iter;
        }
        self.p()
    }

    #[inline]
    pub unsafe fn dec<const N: usize>(&self) -> Ptr<Self> {
        if self.__ptr == *self.__m_iter {
            self.m().__m_iter = self.__m_iter.sub(1);
            self.m().__ptr = (*self.__m_iter).add(N);
        }
        self.m().__ptr = self.__ptr.sub(1);
        self.p()
    }

    #[inline]
    pub unsafe fn add_assign<const N: isize>(&self, mut __n: isize) -> Ptr<Self> {
        if __n != 0 {
            __n = __n.wrapping_add(rt::ptr_diff(self.__ptr, *self.__m_iter));
            // (__n < 0)
            if __n > 0 {
                self.m().__m_iter = self.__m_iter.offset(__n / N);
                self.m().__ptr = (*self.__m_iter).offset(__n % N);
            } else {
                let z: isize = (N - 1).wrapping_sub(__n);
                self.m().__m_iter = self.__m_iter.offset((z / N).wrapping_neg());
                self.m().__ptr = (*self.__m_iter).offset((N - 1).wrapping_sub(z % N));
            }
        }
        self.p()
    }

    #[inline]
    pub unsafe fn add<const N: isize>(self, __n: isize) -> Self {
        let t = self;
        t.add_assign::<N>(__n);
        t
    }

    #[inline]
    pub unsafe fn with_value(__m: Ptr<Ptr<_ValueType>>, __p: Ptr<_ValueType>) -> Self {
        Self { __m_iter: __m, __ptr: __p }
    }
}

#[cfg(feature = "v8")]
impl __deque_iterator<PairDefaultForegroundTaskRunnerNestability> {
    #[inline]
    pub unsafe fn post_inc(&self, p1: i32) -> Self {
        let tmp = *self;
        self.inc::<32>();
        tmp
    }
}

impl<T: Copy> __deque_iterator<Ptr<T>> {
    #[inline]
    pub unsafe fn sub_assign(&self, __n: isize) -> Ptr<Self> { self.add_assign::<64>(__n.wrapping_neg()) }

    #[inline]
    pub unsafe fn sub(self, __n: isize) -> Self {
        let t = self;
        t.sub_assign(__n);
        t
    }

    #[inline]
    pub unsafe fn index(self, __n: isize) -> Ptr<Ptr<T>> { self.add::<64>(__n).deref() }
}

#[inline]
pub unsafe fn sub<_ValueType: Copy, const N: isize>(
    __x: __deque_iterator<_ValueType>,
    __y: __deque_iterator<_ValueType>,
) -> isize {
    if !eq(__x, __y) {
        return rt::ptr_diff(__x.__m_iter, __y.__m_iter)
            .wrapping_mul(N)
            .wrapping_add(rt::ptr_diff(__x.__ptr, *__x.__m_iter))
            .wrapping_sub(rt::ptr_diff(__y.__ptr, *__y.__m_iter));
    }
    0
}

#[inline]
pub unsafe fn eq<_ValueType: Copy>(__x: __deque_iterator<_ValueType>, __y: __deque_iterator<_ValueType>) -> bool {
    __x.__ptr == __y.__ptr
}

#[inline]
pub unsafe fn cmp<T: Copy>(__x: __deque_iterator<Ptr<T>>, __y: __deque_iterator<Ptr<T>>) -> strong_ordering {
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

rt::leads!([_ValueType: Copy] __deque_iterator<_ValueType> => _ValueType, |this| this.arrow());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __segmented_iterator_traits<_Iterator> {
    pub _empty: u8,
    pub _of: PhantomData<_Iterator>,
}

impl<T: Copy> __segmented_iterator_traits<__deque_iterator<T>> {
    #[inline]
    pub unsafe fn __segment(__iter: __deque_iterator<T>) -> Ptr<Ptr<T>> { __iter.__m_iter }

    #[inline]
    pub unsafe fn __local(__iter: __deque_iterator<T>) -> Ptr<T> { __iter.__ptr }

    #[inline]
    pub unsafe fn __begin(__iter: Ptr<Ptr<T>>) -> Ptr<T> { *__iter }

    #[inline]
    pub unsafe fn __end<const N: usize>(__iter: Ptr<Ptr<T>>) -> Ptr<T> { (*__iter).add(N) }

    #[inline]
    pub unsafe fn __compose<const N: usize>(mut __segment: Ptr<Ptr<T>>, __local: Ptr<T>) -> __deque_iterator<T> {
        if !__segment.is_null() && __local == Self::__end::<N>(__segment) {
            __segment = __segment.add(1);
            return __deque_iterator::with_value(__segment, *__segment);
        }
        __deque_iterator::with_value(__segment, __local)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque<_Tp> {
    pub __map: SplitBufferAllocator<Ptr<_Tp>>,
    pub __start: usize,
    pub __size: usize,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DequeRecyclingZoneAllocator<_Tp> {
    pub __map: SplitBufferRecyclingZoneAllocator<Ptr<_Tp>>,
    pub __start: usize,
    pub __size: usize,
    pub __alloc: RecyclingZoneAllocator<_Tp>,
}

#[cfg(feature = "v8")]
pub type DequeSourceTextModule = DequeRecyclingZoneAllocator<
    Handle_2<InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>>,
>;

impl<_Tp: Copy> deque<_Tp> {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn new() -> Self { Self { __map: SplitBufferAllocator::new(), __start: 0, __size: 0 } }

    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(&self) {
        self.clear_2::<N, M>();
        let mut i = self.__map.begin_mut();
        let e = self.__map.end();
        while i != e {
            allocator_traits::<allocator<_Tp>>::deallocate(self.__alloc(), *i, N);
            i = i.add(1);
        }
        self.__map.destroy();
    }

    #[inline]
    pub unsafe fn destroy_2<const N: usize, const M: isize>(&self)
    where
        Ptr<_Tp>: DestroyAt<()>,
    {
        self.clear::<N, M>();
        let mut i = self.__map.begin_mut();
        let e = self.__map.end();
        while i != e {
            allocator_traits::<allocator<_Tp>>::deallocate(self.__alloc(), *i, N);
            i = i.add(1);
        }
        self.__map.destroy();
    }

    #[inline]
    pub unsafe fn destroy_3<const N: usize>(&self)
    where
        Self: Clear,
    {
        <Self as Clear>::clear(self);
        let mut i: Ptr<Ptr<_Tp>> = self.__map.begin_mut();
        let e: Ptr<Ptr<_Tp>> = self.__map.end();
        while i != e {
            allocator_traits::deallocate_2(self.__alloc(), *i, N);
            i = i.add(1);
        }
        self.__map.destroy_2();
    }

    #[inline]
    pub unsafe fn __alloc(&self) -> Ptr<allocator<_Tp>> { self.__map.p().cast() }

    // iterators:

    #[inline]
    pub unsafe fn begin_mut<const N: usize>(&self) -> __deque_iterator<_Tp> {
        let mp = self.__map.begin_mut().add(self.__start / N);
        __deque_iterator::with_value(mp, if self.__map.empty() { Ptr::null() } else { (*mp).add(self.__start % N) })
    }

    #[inline]
    pub unsafe fn begin<const N: usize>(&self) -> __deque_iterator<_Tp> {
        let mp = self.__map.begin().add(self.__start / N);
        __deque_iterator::with_value(mp, if self.__map.empty() { Ptr::null() } else { (*mp).add(self.__start % N) })
    }

    #[inline]
    pub unsafe fn end_mut<const N: usize>(&self) -> __deque_iterator<_Tp> {
        let p = self.size().wrapping_add(self.__start);
        let mp = self.__map.begin_mut().add(p / N);
        __deque_iterator::with_value(mp, if self.__map.empty() { Ptr::null() } else { (*mp).add(p % N) })
    }

    #[inline]
    pub unsafe fn end_mut_2<const N: usize>(&self) -> __deque_iterator<_Tp> {
        let p: usize = self.size().wrapping_add(self.__start);
        let mp: Ptr<Ptr<_Tp>> = self.__map.begin_mut().add(p / N);
        __deque_iterator::with_value(mp, if self.__map.empty() { Ptr::null() } else { (*mp).add(p % N) })
    }

    #[inline]
    pub unsafe fn end<const N: usize>(&self) -> __deque_iterator<_Tp> {
        let p = self.size().wrapping_add(self.__start);
        let mp = self.__map.begin().add(p / N);
        __deque_iterator::with_value(mp, if self.__map.empty() { Ptr::null() } else { (*mp).add(p % N) })
    }

    /// capacity:
    #[inline]
    pub unsafe fn size(&self) -> usize { *self.__size() }

    #[inline]
    pub unsafe fn __size_mut(&self) -> Ptr<usize> { self.__size.p() }

    #[inline]
    pub unsafe fn __size(&self) -> Ptr<usize> { self.__size.p() }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.size() == 0 }

    #[inline]
    pub unsafe fn __capacity<const N: usize>(&self) -> usize {
        if self.__map.size() == 0 { 0 } else { self.__map.size().wrapping_mul(N).wrapping_sub(1) }
    }

    #[inline]
    pub unsafe fn __front_spare(&self) -> usize { self.__start }

    #[inline]
    pub unsafe fn __front_spare_blocks<const N: usize>(&self) -> usize { self.__front_spare() / N }

    #[inline]
    pub unsafe fn __back_spare<const N: usize>(&self) -> usize {
        self.__capacity::<N>().wrapping_sub(self.__start.wrapping_add(self.size()))
    }

    #[inline]
    pub unsafe fn __back_spare_blocks<const N: usize>(&self) -> usize { self.__back_spare::<N>() / N }

    #[inline]
    pub unsafe fn __maybe_remove_front_spare<const N: usize>(&self, __keep_one: bool) -> bool {
        if self.__front_spare_blocks::<N>() >= 2 || (!__keep_one && self.__front_spare_blocks::<N>() != 0) {
            allocator_traits::<allocator<_Tp>>::deallocate(self.__alloc(), *self.__map.front(), N);
            self.__map.pop_front();
            self.m().__start = self.__start.wrapping_sub(N);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn __maybe_remove_back_spare<const N: usize>(&self, __keep_one: bool) -> bool {
        if self.__back_spare_blocks::<N>() >= 2 || (!__keep_one && self.__back_spare_blocks::<N>() != 0) {
            allocator_traits::<allocator<_Tp>>::deallocate(self.__alloc(), *self.__map.back(), N);
            self.__map.pop_back();
            return true;
        }
        false
    }

    /// element access:
    #[inline]
    pub unsafe fn index_mut<const N: usize>(&self, __i: usize) -> Ptr<_Tp> {
        rt::check!(
            __i < self.size(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1539: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr() as *mut i8
            )
        );
        let p = self.__start.wrapping_add(__i);
        (*self.__map.begin_mut().add(p / N)).add(p % N)
    }

    #[inline]
    pub unsafe fn index<const N: usize>(&self, __i: usize) -> Ptr<_Tp> {
        rt::check!(
            __i < self.size(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1547: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr() as *mut i8
            )
        );
        let p = self.__start.wrapping_add(__i);
        (*self.__map.begin().add(p / N)).add(p % N)
    }

    #[inline]
    pub unsafe fn front<const N: usize>(&self) -> Ptr<_Tp> {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr() as *mut i8
            )
        );
        (*self.__map.begin_mut().add(self.__start / N)).add(self.__start % N)
    }

    #[inline]
    pub unsafe fn back_mut<const N: usize>(&self) -> Ptr<_Tp> {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr() as *mut i8
            )
        );
        let p = self.size().wrapping_add(self.__start).wrapping_sub(1);
        (*self.__map.begin_mut().add(p / N)).add(p % N)
    }

    #[cfg(feature = "v8")]
    pub unsafe fn push_back_copy<const N: usize>(&self, __v: Ptr<_Tp>)
    where
        SplitBufferConstructTransaction<Ptr<_Tp>, allocator<Ptr<_Tp>>, SplitBufferAllocator<Ptr<_Tp>>>: rt::Destroy,
        SplitBufferAllocator<Ptr<_Tp>>: rt::Destroy,
        unique_ptr_2<Ptr<_Tp>, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        Ptr<Ptr<_Tp>>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<Ptr<_Tp>>, 0, 0, false>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
    {
        let a = self.__alloc();
        if self.__back_spare::<N>() == 0 {
            self.__add_back_capacity::<N>();
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<_Tp>>::construct_with_arg::<_, Ptr<_Tp>, _, _, 0, 0, false>(
            *a,
            self.end_mut::<N>().deref(),
            *__v,
        );
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_add(1);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn push_back_move<const N: usize>(&self, __v: Ptr<_Tp>)
    where
        SplitBufferConstructTransaction<Ptr<_Tp>, allocator<Ptr<_Tp>>, SplitBufferAllocator<Ptr<_Tp>>>: rt::Destroy,
        SplitBufferAllocator<Ptr<_Tp>>: rt::Destroy,
        unique_ptr_2<Ptr<_Tp>, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        Ptr<Ptr<_Tp>>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<Ptr<_Tp>>, 0, 0, false>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Tp, 0, 0, false>,
    {
        let a = self.__alloc();
        if self.__back_spare::<N>() == 0 {
            self.__add_back_capacity::<N>();
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<_Tp>>::construct_with_arg::<_, _Tp, _, _, 0, 0, false>(
            *a,
            self.end_mut::<N>().deref(),
            *__v,
        );
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_add(1);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn push_back<const N: usize>(&self, __v: Ptr<_Tp>)
    where
        SplitBufferConstructTransaction<Ptr<_Tp>, allocator<Ptr<_Tp>>, SplitBufferAllocator<Ptr<_Tp>>>: rt::Destroy,
        SplitBufferAllocator<Ptr<_Tp>>: rt::Destroy,
        unique_ptr_2<Ptr<_Tp>, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        Ptr<Ptr<_Tp>>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<Ptr<_Tp>>, 0, 0, false>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>,
    {
        let a = self.__alloc();
        if self.__back_spare::<N>() == 0 {
            self.__add_back_capacity::<N>();
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<_Tp>>::construct_with_arg::<_, _Tp, _, _, 0, 0, false>(
            *a,
            self.end_mut::<N>().deref(),
            __v,
        );
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_add(1);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn emplace_back<const N: usize>(&self) -> Ptr<_Tp>
    where
        SplitBufferConstructTransaction<Ptr<_Tp>, allocator<Ptr<_Tp>>, SplitBufferAllocator<Ptr<_Tp>>>: rt::Destroy,
        SplitBufferAllocator<Ptr<_Tp>>: rt::Destroy,
        unique_ptr_2<Ptr<_Tp>, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        Ptr<Ptr<_Tp>>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<Ptr<_Tp>>, 0, 0, false>,
        Ptr<_Tp>: ConstructAt,
    {
        let a = self.__alloc();
        if self.__back_spare::<N>() == 0 {
            self.__add_back_capacity::<N>();
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<_Tp>>::construct::<_Tp, allocator<_Tp>>(*a, self.end_mut::<N>().deref());
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_add(1);
        (*Ptr::to(&mut self.end_mut::<N>()).dec::<N>()).deref()
    }

    #[cfg(feature = "v8")]
    pub unsafe fn emplace_back_2<_Args0: Copy, T: Copy, const N: usize>(&self, __args: Ptr<T>) -> Ptr<_Tp>
    where
        SplitBufferConstructTransaction<Ptr<_Tp>, allocator<Ptr<_Tp>>, SplitBufferAllocator<Ptr<_Tp>>>: rt::Destroy,
        SplitBufferAllocator<Ptr<_Tp>>: rt::Destroy,
        unique_ptr_2<Ptr<_Tp>, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        Ptr<Ptr<_Tp>>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<Ptr<_Tp>>, 0, 0, false>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<T, _Args0, 0, 0, false>,
    {
        let a = self.__alloc();
        if self.__back_spare::<N>() == 0 {
            self.__add_back_capacity::<N>();
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<_Tp>>::construct_with_arg::<_, _Args0, _, _, 0, 0, false>(
            *a,
            self.end_mut::<N>().deref(),
            *__args,
        );
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_add(1);
        (*Ptr::to(&mut self.end_mut::<N>()).dec::<N>()).deref()
    }

    /// Create back capacity for one block of elements.
    /// Strong guarantee.  Either do it or don't touch anything.
    #[cfg(feature = "v8")]
    pub unsafe fn __add_back_capacity<const N: usize>(&self)
    where
        SplitBufferConstructTransaction<Ptr<_Tp>, allocator<Ptr<_Tp>>, SplitBufferAllocator<Ptr<_Tp>>>: rt::Destroy,
        SplitBufferAllocator<Ptr<_Tp>>: rt::Destroy,
        unique_ptr_2<Ptr<_Tp>, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        Ptr<Ptr<_Tp>>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<Ptr<_Tp>>, 0, 0, false>,
    {
        let a = self.__alloc();
        // Else if __nb <= __map_.capacity() - __map_.size() then we need to allocate __nb buffers
        // Else need to allocate 1 buffer, *and* we need to reallocate __map_.
        if self.__front_spare() >= N {
            self.m().__start = self.__start.wrapping_sub(N);
            let mut pt = *self.__map.front();
            self.__map.pop_front();
            self.__map.emplace_back::<Ptr<_Tp>>(pt.p());
        } else if self.__map.size() < self.__map.capacity() {
            // we can put the new buffer into the map, but don't shift things around
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if self.__map.__back_spare() != 0 {
                self.__map.emplace_back::<_Tp>(Ptr::to(&mut allocator_traits::<allocator<_Tp>>::allocate(a, N)));
            } else {
                self.__map.emplace_front::<_Tp>(Ptr::to(&mut allocator_traits::<allocator<_Tp>>::allocate(a, N)));
                // Done allocating, reorder capacity
                let mut pt = *self.__map.front();
                self.__map.pop_front();
                self.__map.emplace_back::<Ptr<_Tp>>(pt.p());
            }
        } else {
            rt::scoped!(
                SplitBufferAllocator<Ptr<_Tp>>,
                buf = SplitBufferAllocator::with_cap(
                    2usize.wrapping_mul(self.__map.capacity()).max(1),
                    self.__map.size(),
                    *self.__map.__get_allocator()
                )
            );
            rt::scoped!(
                unique_ptr_2<Ptr<_Tp>, __allocator_destructor<allocator<_Tp>>, _Tp>,
                hold = unique_ptr_2::<Ptr<_Tp>, __allocator_destructor<allocator<_Tp>>, _Tp>::with_ptr_move(
                    allocator_traits::<allocator<_Tp>>::allocate(a, N),
                    __allocator_destructor::new(a, N)
                )
            );
            buf.emplace_back::<_Tp>(Ptr::to(&mut hold.get()));
            hold.release();
            let mut i = self.__map.end();
            while i != self.__map.begin_mut() {
                i = i.sub(1);
                buf.emplace_front::<Ptr<_Tp>>(i);
            }
            self.__map.__swap_without_allocator(buf.p());
        }
    }

    pub unsafe fn __add_back_capacity_2<const N: usize>(&self)
    where
        SplitBufferConstructTransaction<Ptr<_Tp>, allocator<Ptr<_Tp>>, SplitBufferAllocator<Ptr<_Tp>>>: rt::Destroy,
        SplitBufferAllocator<Ptr<_Tp>>: rt::Destroy,
        unique_ptr_2<Ptr<_Tp>, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        Ptr<Ptr<_Tp>>: ConstructAtJsonObject<Ptr<_Tp>, Ptr<_Tp>>,
    {
        let a: Ptr<allocator<_Tp>> = self.__alloc();
        // Else if __nb <= __map_.capacity() - __map_.size() then we need to allocate __nb buffers
        // Else need to allocate 1 buffer, *and* we need to reallocate __map_.
        if self.__front_spare() >= N {
            self.m().__start = self.__start.wrapping_sub(N);
            let mut pt = *self.__map.front();
            self.__map.pop_front();
            SplitBufferAllocator::<Ptr<_Tp>>::emplace_back_2::<Ptr<_Tp>>(&self.__map, pt.p());
        } else if self.__map.size() < self.__map.capacity() {
            // we can put the new buffer into the map, but don't shift things around
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if self.__map.__back_spare() != 0 {
                self.__map.emplace_back_2::<_Tp>(Ptr::to(&mut allocator_traits::allocate_2(a, N)));
            } else {
                self.__map.emplace_front_2::<_Tp>(Ptr::to(&mut allocator_traits::allocate_2(a, N)));
                // Done allocating, reorder capacity
                let mut pt = *self.__map.front();
                self.__map.pop_front();
                SplitBufferAllocator::<Ptr<_Tp>>::emplace_back_2::<Ptr<_Tp>>(&self.__map, pt.p());
            }
        } else {
            rt::scoped!(
                SplitBufferAllocator<Ptr<_Tp>>,
                buf = SplitBufferAllocator::with_cap_2(
                    2usize.wrapping_mul(self.__map.capacity()).max(1),
                    self.__map.size(),
                    *self.__map.__get_allocator()
                )
            );
            rt::scoped!(
                unique_ptr_2<Ptr<_Tp>, __allocator_destructor<allocator<_Tp>>, _Tp>,
                hold = unique_ptr_2::<Ptr<_Tp>, __allocator_destructor<allocator<_Tp>>, _Tp>::with_ptr_move(
                    allocator_traits::allocate_2(a, N),
                    __allocator_destructor::new(a, N)
                )
            );
            buf.emplace_back_2::<_Tp>(Ptr::to(&mut hold.get()));
            hold.release();
            let mut i: Ptr<Ptr<_Tp>> = self.__map.end();
            while i != self.__map.begin_mut() {
                i = i.sub(1);
                SplitBufferAllocator::<Ptr<_Tp>>::emplace_front_2::<Ptr<_Tp>>(&buf, i);
            }
            self.__map.__swap_without_allocator(buf.p());
        }
    }

    pub unsafe fn pop_front_2<const N: usize>(&self) {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr() as *mut i8
            )
        );
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_sub(1);
        self.m().__start = self.__start.wrapping_add(1);
        self.__maybe_remove_front_spare::<N>(true);
    }

    pub unsafe fn pop_front<const N: usize>(&self)
    where
        Ptr<_Tp>: DestroyAt<()>,
    {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr() as *mut i8
            )
        );
        let a = self.__alloc();
        allocator_traits::<allocator<_Tp>>::destroy::<_Tp, allocator<_Tp>, ()>(
            *a,
            (*self.__map.begin_mut().add(self.__start / N)).add(self.__start % N),
        );
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_sub(1);
        self.m().__start = self.__start.wrapping_add(1);
        self.__maybe_remove_front_spare::<N>(true);
    }

    pub unsafe fn pop_back<const N: usize>(&self) {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr() as *mut i8
            )
        );
        self.size().wrapping_add(self.__start).wrapping_sub(1);
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_sub(1);
        self.__maybe_remove_back_spare::<N>(true);
    }

    #[inline]
    pub unsafe fn swap(&self, __c: Ptr<Self>) {
        self.__map.swap(__c.__map.p());
        swap_mut(self.__start.p(), __c.__start.p());
        swap_mut(self.__size_mut(), __c.__size_mut());
    }

    #[inline]
    pub unsafe fn clear_2<const N: usize, const M: isize>(&self) {
        let a = self.__alloc();
        *self.__size_mut().m() = 0;
        while self.__map.size() > 2 {
            allocator_traits::<allocator<_Tp>>::deallocate(a, *self.__map.front(), N);
            self.__map.pop_front();
        }
        match self.__map.size() {
            1 => {
                self.m().__start = (M / 2) as usize;
            }
            2 => {
                self.m().__start = N;
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn clear<const N: usize, const M: isize>(&self)
    where
        Ptr<_Tp>: DestroyAt<()>,
    {
        let a = self.__alloc();
        let i = self.begin_mut::<N>();
        let e = self.end_mut::<N>();
        while !eq(i, e) {
            allocator_traits::<allocator<_Tp>>::destroy::<_Tp, allocator<_Tp>, ()>(*a, i.deref());
            i.inc::<M>();
        }
        *self.__size_mut().m() = 0;
        while self.__map.size() > 2 {
            allocator_traits::<allocator<_Tp>>::deallocate(a, *self.__map.front(), N);
            self.__map.pop_front();
        }
        match self.__map.size() {
            1 => {
                self.m().__start = (M / 2) as usize;
            }
            2 => {
                self.m().__start = N;
            }
            _ => {}
        }
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> DequeRecyclingZoneAllocator<_Tp> {
    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(&self) {
        self.clear::<N, M>();
        let mut i = self.__map.begin_mut();
        let e = self.__map.end();
        while i != e {
            allocator_traits::<RecyclingZoneAllocator<_Tp>>::deallocate(self.__alloc(), *i, N);
            i = i.add(1);
        }
        self.__map.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, __a: RecyclingZoneAllocator<_Tp>) {
        self.m().__map = SplitBufferRecyclingZoneAllocator::new(
            RecyclingZoneAllocator::<Ptr<_Tp>>::from_recycling_zone_allocator(__a),
        );
        self.m().__start = 0;
        self.m().__size = 0;
        self.m().__alloc = __a;
    }

    #[inline]
    pub unsafe fn __alloc(&self) -> Ptr<RecyclingZoneAllocator<_Tp>> { self.__alloc.p() }

    #[inline]
    pub unsafe fn end_mut<const N: usize>(&self) -> __deque_iterator<_Tp> {
        let p = self.size().wrapping_add(self.__start);
        let mp = self.__map.begin_mut().add(p / N);
        __deque_iterator::with_value(mp, if self.__map.empty() { Ptr::null() } else { (*mp).add(p % N) })
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { *self.__size() }

    #[inline]
    pub unsafe fn __size_mut(&self) -> Ptr<usize> { self.__size.p() }

    #[inline]
    pub unsafe fn __size(&self) -> Ptr<usize> { self.__size.p() }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.size() == 0 }

    #[inline]
    pub unsafe fn __capacity<const N: usize>(&self) -> usize {
        if self.__map.size() == 0 { 0 } else { self.__map.size().wrapping_mul(N).wrapping_sub(1) }
    }

    #[inline]
    pub unsafe fn __front_spare(&self) -> usize { self.__start }

    #[inline]
    pub unsafe fn __front_spare_blocks<const N: usize>(&self) -> usize { self.__front_spare() / N }

    #[inline]
    pub unsafe fn __back_spare<const N: usize>(&self) -> usize {
        self.__capacity::<N>().wrapping_sub(self.__start.wrapping_add(self.size()))
    }

    #[inline]
    pub unsafe fn __back_spare_blocks<const N: usize>(&self) -> usize { self.__back_spare::<N>() / N }

    #[inline]
    pub unsafe fn __maybe_remove_front_spare<const N: usize>(&self, __keep_one: bool) -> bool {
        if self.__front_spare_blocks::<N>() >= 2 || (!__keep_one && self.__front_spare_blocks::<N>() != 0) {
            allocator_traits::<RecyclingZoneAllocator<_Tp>>::deallocate(self.__alloc(), *self.__map.front(), N);
            self.__map.pop_front();
            self.m().__start = self.__start.wrapping_sub(N);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn __maybe_remove_back_spare<const N: usize>(&self, __keep_one: bool) -> bool {
        if self.__back_spare_blocks::<N>() >= 2 || (!__keep_one && self.__back_spare_blocks::<N>() != 0) {
            allocator_traits::<RecyclingZoneAllocator<_Tp>>::deallocate(self.__alloc(), *self.__map.back(), N);
            self.__map.pop_back();
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn construct_move(&self, __c: Ptr<Self>) {
        self.m().__map = SplitBufferRecyclingZoneAllocator::new_move(__c.__map.p());
        self.m().__start = __c.__start;
        self.m().__size = __c.__size;
        self.m().__alloc = __c.__alloc;
        __c.m().__start = 0;
        *__c.__size_mut().m() = 0;
    }

    #[inline]
    pub unsafe fn index_mut(&self, __i: usize) -> Ptr<_Tp> {
        rt::check!(
            __i < self.size(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1539: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr() as *mut i8
            )
        );
        let p = self.__start.wrapping_add(__i);
        (*self.__map.begin_mut().add(p / 64)).add(p % 64)
    }

    #[inline]
    pub unsafe fn front<const N: usize>(&self) -> Ptr<_Tp> {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr() as *mut i8
            )
        );
        (*self.__map.begin_mut().add(self.__start / N)).add(self.__start % N)
    }

    #[inline]
    pub unsafe fn back<const N: usize>(&self) -> Ptr<_Tp> {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr() as *mut i8
            )
        );
        let p = self.size().wrapping_add(self.__start).wrapping_sub(1);
        (*self.__map.begin_mut().add(p / N)).add(p % N)
    }

    pub unsafe fn push_back_copy<const N: usize>(&self, __v: Ptr<_Tp>)
    where
        SplitBufferConstructTransaction<
            Ptr<_Tp>,
            RecyclingZoneAllocator<Ptr<_Tp>>,
            SplitBufferRecyclingZoneAllocator<Ptr<_Tp>>,
        >: rt::Destroy,
        unique_ptr_2<Ptr<_Tp>, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
        Ptr<Ptr<_Tp>>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<Ptr<_Tp>>, 0, 0, false>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
    {
        let a = self.__alloc();
        if self.__back_spare::<N>() == 0 {
            self.__add_back_capacity::<N>();
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::construct_with_arg::<_, Ptr<_Tp>, _, _, 0, 0, false>(
            a,
            self.end_mut::<N>().deref(),
            *__v,
        );
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_add(1);
    }

    pub unsafe fn push_back<const N: usize>(&self, __v: Ptr<_Tp>)
    where
        SplitBufferConstructTransaction<
            Ptr<_Tp>,
            RecyclingZoneAllocator<Ptr<_Tp>>,
            SplitBufferRecyclingZoneAllocator<Ptr<_Tp>>,
        >: rt::Destroy,
        unique_ptr_2<Ptr<_Tp>, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
        Ptr<Ptr<_Tp>>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<Ptr<_Tp>>, 0, 0, false>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Tp, 0, 0, false>,
    {
        let a = self.__alloc();
        if self.__back_spare::<N>() == 0 {
            self.__add_back_capacity::<N>();
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::construct_with_arg::<_, _Tp, _, _, 0, 0, false>(
            a,
            self.end_mut::<N>().deref(),
            *__v,
        );
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_add(1);
    }

    pub unsafe fn push_back_2<const N: usize>(&self, __v: Ptr<_Tp>)
    where
        SplitBufferConstructTransaction<
            Ptr<_Tp>,
            RecyclingZoneAllocator<Ptr<_Tp>>,
            SplitBufferRecyclingZoneAllocator<Ptr<_Tp>>,
        >: rt::Destroy,
        unique_ptr_2<Ptr<_Tp>, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
        Ptr<Ptr<_Tp>>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<Ptr<_Tp>>, 0, 0, false>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>,
    {
        let a = self.__alloc();
        if self.__back_spare::<N>() == 0 {
            self.__add_back_capacity::<N>();
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::construct_with_arg::<_, _Tp, _, _, 0, 0, false>(
            a,
            self.end_mut::<N>().deref(),
            __v,
        );
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_add(1);
    }

    pub unsafe fn emplace_back_snapshot_table_entry<const N: usize>(&self, __args: Ptr<_Tp>) -> Ptr<_Tp>
    where
        SplitBufferConstructTransaction<
            Ptr<_Tp>,
            RecyclingZoneAllocator<Ptr<_Tp>>,
            SplitBufferRecyclingZoneAllocator<Ptr<_Tp>>,
        >: rt::Destroy,
        unique_ptr_2<Ptr<_Tp>, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
        Ptr<Ptr<_Tp>>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<Ptr<_Tp>>, 0, 0, false>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Tp, 0, 0, false>,
    {
        let a = self.__alloc();
        if self.__back_spare::<N>() == 0 {
            self.__add_back_capacity::<N>();
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::construct_with_arg::<_, _Tp, _, _, 0, 0, false>(
            a,
            self.end_mut::<N>().deref(),
            *__args,
        );
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_add(1);
        (*Ptr::to(&mut self.end_mut::<N>()).dec::<N>()).deref()
    }

    pub unsafe fn emplace_back_snapshot_table_entry_2<const N: usize>(&self, __args: Ptr<_Tp>) -> Ptr<_Tp>
    where
        SplitBufferConstructTransaction<
            Ptr<_Tp>,
            RecyclingZoneAllocator<Ptr<_Tp>>,
            SplitBufferRecyclingZoneAllocator<Ptr<_Tp>>,
        >: rt::Destroy,
        unique_ptr_2<Ptr<_Tp>, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
        Ptr<Ptr<_Tp>>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<Ptr<_Tp>>, 0, 0, false>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>,
    {
        let a = self.__alloc();
        if self.__back_spare::<N>() == 0 {
            self.__add_back_capacity::<N>();
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::construct_with_arg::<_, _Tp, _, _, 0, 0, false>(
            a,
            self.end_mut::<N>().deref(),
            __args,
        );
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_add(1);
        (*Ptr::to(&mut self.end_mut::<N>()).dec::<N>()).deref()
    }

    pub unsafe fn __add_back_capacity<const N: usize>(&self)
    where
        SplitBufferConstructTransaction<
            Ptr<_Tp>,
            RecyclingZoneAllocator<Ptr<_Tp>>,
            SplitBufferRecyclingZoneAllocator<Ptr<_Tp>>,
        >: rt::Destroy,
        unique_ptr_2<Ptr<_Tp>, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
        Ptr<Ptr<_Tp>>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<Ptr<_Tp>>, 0, 0, false>,
    {
        let a = self.__alloc();
        // Else if __nb <= __map_.capacity() - __map_.size() then we need to allocate __nb buffers
        // Else need to allocate 1 buffer, *and* we need to reallocate __map_.
        if self.__front_spare() >= N {
            self.m().__start = self.__start.wrapping_sub(N);
            let mut pt = *self.__map.front();
            self.__map.pop_front();
            self.__map.emplace_back::<Ptr<_Tp>>(pt.p());
        } else if self.__map.size() < self.__map.capacity() {
            // we can put the new buffer into the map, but don't shift things around
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if self.__map.__back_spare() != 0 {
                self.__map
                    .emplace_back::<_Tp>(Ptr::to(&mut allocator_traits::<RecyclingZoneAllocator<_Tp>>::allocate(a, N)));
            } else {
                self.__map.emplace_front::<_Tp>(Ptr::to(
                    &mut allocator_traits::<RecyclingZoneAllocator<_Tp>>::allocate(a, N),
                ));
                // Done allocating, reorder capacity
                let mut pt = *self.__map.front();
                self.__map.pop_front();
                self.__map.emplace_back::<Ptr<_Tp>>(pt.p());
            }
        } else {
            rt::scoped!(
                SplitBufferRecyclingZoneAllocator<Ptr<_Tp>>,
                buf = SplitBufferRecyclingZoneAllocator::with_cap(
                    2usize.wrapping_mul(self.__map.capacity()).max(1),
                    self.__map.size(),
                    *self.__map.__get_allocator()
                )
            );
            rt::scoped!(
                unique_ptr_2<Ptr<_Tp>, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>,
                hold =
                    unique_ptr_2::<Ptr<_Tp>, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>::with_ptr_move(
                        allocator_traits::<RecyclingZoneAllocator<_Tp>>::allocate(a, N),
                        __allocator_destructor::new(a, N)
                    )
            );
            buf.emplace_back::<_Tp>(Ptr::to(&mut hold.get()));
            hold.release();
            let mut i = self.__map.end();
            while i != self.__map.begin_mut() {
                i = i.sub(1);
                buf.emplace_front::<Ptr<_Tp>>(i);
            }
            self.__map.__swap_without_allocator(buf.p());
        }
    }

    pub unsafe fn pop_front<const N: usize>(&self) {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr() as *mut i8
            )
        );
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_sub(1);
        self.m().__start = self.__start.wrapping_add(1);
        self.__maybe_remove_front_spare::<N>(true);
    }

    pub unsafe fn pop_back<const N: usize>(&self) {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr() as *mut i8
            )
        );
        self.size().wrapping_add(self.__start).wrapping_sub(1);
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_sub(1);
        self.__maybe_remove_back_spare::<N>(true);
    }

    #[inline]
    pub unsafe fn clear<const N: usize, const M: isize>(&self) {
        let a = self.__alloc();
        *self.__size_mut().m() = 0;
        while self.__map.size() > 2 {
            allocator_traits::<RecyclingZoneAllocator<_Tp>>::deallocate(a, *self.__map.front(), N);
            self.__map.pop_front();
        }
        match self.__map.size() {
            1 => {
                self.m().__start = (M / 2) as usize;
            }
            2 => {
                self.m().__start = N;
            }
            _ => {}
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> DequeRecyclingZoneAllocator<Ptr<T>> {
    #[inline]
    pub unsafe fn begin_mut(&self) -> __deque_iterator<Ptr<T>> {
        let mp = self.__map.begin_mut().add(self.__start / 64);
        __deque_iterator::with_value(mp, if self.__map.empty() { Ptr::null() } else { (*mp).add(self.__start % 64) })
    }
}

pub trait Clear: Sized {
    unsafe fn clear(&self);
}

#[cfg(feature = "v8")]
rt::forward!(deque<pair<Tagged<String>, i32>> as NewMove: new_move(__c: Ptr<deque<pair<Tagged<String>, i32>>>) -> Self = Self::new_move);

impl deque<pair<usize, usize>> {
    #[cfg(feature = "v8")]
    pub unsafe fn emplace_back_usize<_Args0: Copy, T: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<usize>,
    ) -> Ptr<pair<usize, usize>>
    where
        pair<usize, usize>: New<T, usize, _Args0, Ptr<usize>>,
    {
        let a = self.__alloc();
        if self.__back_spare::<32>() == 0 {
            self.__add_back_capacity::<32>();
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<pair<usize, usize>>>::construct_with_2_args::<_, _Args0, Ptr<usize>, _, _, _>(
            *a,
            self.end_mut::<32>().deref(),
            *__args,
            *__args_2,
        );
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_add(1);
        (*Ptr::to(&mut self.end_mut::<32>()).dec::<32>()).deref()
    }
}

#[cfg(feature = "v8")]
impl deque<HeapGraphEdge> {
    pub unsafe fn emplace_back_ref<T: Copy>(
        &self,
        __args: Ptr<HeapGraphEdgeType>,
        __args_2: Ptr<T>,
        __args_3: Ptr<Ptr<HeapEntry>>,
        __args_4: Ptr<Ptr<HeapEntry>>,
    ) -> Ptr<HeapGraphEdge>
    where
        Ptr<HeapGraphEdge>: ConstructAtF64<HeapGraphEdgeType, T, Ptr<HeapEntry>, Ptr<HeapEntry>, (), (), ()>,
    {
        let a = self.__alloc();
        if self.__back_spare::<21>() == 0 {
            self.__add_back_capacity::<21>();
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<HeapGraphEdge>>::construct_with_4_args_allocator_ref::<
            Ptr<HeapGraphEdgeType>,
            Ptr<T>,
            Ptr<HeapEntry>,
            Ptr<Ptr<HeapEntry>>,
            HeapGraphEdgeType,
            T,
            Ptr<HeapEntry>,
            Ptr<HeapEntry>,
        >(*a, self.end_mut::<21>().deref(), *__args, *__args_2, *__args_3, *__args_4);
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_add(1);
        (*Ptr::to(&mut self.end_mut::<21>()).dec::<21>()).deref()
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> DequeRecyclingZoneAllocator<SnapshotTableSnapshotData<T, U>> {
    pub unsafe fn emplace_back(
        &self,
        __args: Ptr<Ptr<SnapshotTableSnapshotData<T, U>>>,
        __args_2: Ptr<usize>,
    ) -> Ptr<SnapshotTableSnapshotData<T, U>>
    where
        SplitBufferConstructTransaction<
            Ptr<SnapshotTableSnapshotData<T, U>>,
            RecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<T, U>>>,
            SplitBufferRecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<T, U>>>,
        >: rt::Destroy,
        unique_ptr_2<
            Ptr<SnapshotTableSnapshotData<T, U>>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<T, U>>>,
            SnapshotTableSnapshotData<T, U>,
        >: rt::Destroy,
    {
        let a = self.__alloc();
        if self.__back_spare::<16>() == 0 {
            self.__add_back_capacity::<16>();
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<SnapshotTableSnapshotData<T, U>>>::construct_with_2_args_ref(
            a,
            self.end_mut::<16>().deref(),
            *__args,
            *__args_2,
        );
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_add(1);
        (*Ptr::to(&mut self.end_mut::<16>()).dec::<16>()).deref()
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(deque<string> as Clear: clear(&self) = Self::clear_string);
#[cfg(feature = "torque_base")]
rt::forward!(deque<Ptr<Block>> as Clear: clear(&self) = Self::clear_block);

#[inline]
pub unsafe fn swap<T: Copy>(
    __x: Ptr<deque<unique_ptr<T, default_delete<T>>>>,
    __y: Ptr<deque<unique_ptr<T, default_delete<T>>>>,
) {
    __x.swap(__y);
}
