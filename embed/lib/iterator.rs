// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/access.h, third_party/libc++/src/include/__iterator/advance.h, third_party/libc++/src/include/__iterator/back_insert_iterator.h, third_party/libc++/src/include/__iterator/data.h, third_party/libc++/src/include/__iterator/distance.h, third_party/libc++/src/include/__iterator/erase_if_container.h, third_party/libc++/src/include/__iterator/insert_iterator.h, third_party/libc++/src/include/__iterator/istreambuf_iterator.h, third_party/libc++/src/include/__iterator/iter_move.h, third_party/libc++/src/include/__iterator/iter_swap.h, third_party/libc++/src/include/__iterator/iterator_traits.h, third_party/libc++/src/include/__iterator/move_iterator.h, third_party/libc++/src/include/__iterator/next.h, third_party/libc++/src/include/__iterator/ostreambuf_iterator.h, third_party/libc++/src/include/__iterator/prev.h, third_party/libc++/src/include/__iterator/reverse_access.h, third_party/libc++/src/include/__iterator/reverse_iterator.h, third_party/libc++/src/include/__iterator/size.h, third_party/libc++/src/include/__iterator/wrap_iter.h
// What libv8.so has in another form than lib/iterator.rs, or alone.

use super::*;
use crate::lib::memory::Allocate;
use crate::lib::utility::PairFn;

impl<T: Copy> back_insert_iterator<vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn assign_copy(&self, __value: T) -> Ptr<Self>
    where
        __split_buffer<T>: rt::Destroy,
        Ptr<T>: ConstructAtChunkSourceChunk<T, Ptr<T>, 0, 0, false>,
        allocator<T>: Allocate<T>,
    {
        self.container.push_back_copy(__value);
        self.p()
    }
}

impl<T: Copy> AssignWithValue<T> for back_insert_iterator<vector<T, allocator<T>>>
where
    __split_buffer<T>: rt::Destroy,
    Ptr<T>: ConstructAtChunkSourceChunk<T, Ptr<T>, 0, 0, false>,
    allocator<T>: Allocate<T>,
{
    #[inline(always)]
    unsafe fn assign(&self, __value: T) -> Ptr<back_insert_iterator<vector<T, allocator<T>>>> {
        back_insert_iterator::<vector<T, allocator<T>>>::assign_copy(self, __value)
    }
}

pub type WrapIterFnPair =
    __wrap_iter<Ptr<PairFn<Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapIterFnPtr {
    pub __i: Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>,
}

impl WrapIterFnPtr {
    #[inline]
    pub unsafe fn from_ptr(__u: WrapIterFnPtr) -> Self { Self { __i: __u.__i } }

    #[inline]
    pub unsafe fn arrow(self) -> Ptr<Option<unsafe extern "C" fn(*mut Isolate)>> { self.__i }

    #[inline]
    pub unsafe fn add(self, __n: isize) -> Self {
        let w = self;
        w.add_assign(__n);
        w
    }

    #[inline]
    pub unsafe fn add_assign(&self, __n: isize) -> Ptr<Self> {
        self.m().__i = self.__i.offset(__n);
        self.p()
    }

    #[inline]
    pub unsafe fn with_value(__x: Ptr<Option<unsafe extern "C" fn(*mut Isolate)>>) -> Self { Self { __i: __x } }
}

#[inline]
pub unsafe fn eq_wrap_iter_fn(p1: WrapIterFnPtr, p2: WrapIterFnPtr) -> bool { p1.__i == p2.__i }

#[inline]
pub unsafe fn eq_wrap_iter_ptr_fn(__x: WrapIterFnPtr, __y: WrapIterFnPtr) -> bool { __x.__i == __y.__i }

#[inline]
pub unsafe fn sub_wrap_iter_fn(__x: WrapIterFnPtr, __y: WrapIterFnPtr) -> isize { rt::ptr_diff(__x.__i, __y.__i) }
