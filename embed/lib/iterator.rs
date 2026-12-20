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
use crate::lib::utility::PairFn_3;
use crate::src::base::growing_circular_queue::Allocate;

impl<T: Copy> back_insert_iterator<vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn assign_copy_2(this: *mut Self, __value: T) -> *mut Self
    where
        __split_buffer<T>: rt::Destroy,
        allocator<T>: Allocate<T>,
    {
        vector::<T, allocator<T>>::push_back_copy((*this).container, __value);
        this
    }
}

pub type WrapIterFn = __wrap_iter<
    *const PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
>;

pub type WrapIterFn_2 = __wrap_iter<
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapIterFnPtr<_Iter> {
    pub __i: _Iter,
}

impl WrapIterFnPtr<*const Option<unsafe extern "C" fn(*mut Isolate)>> {
    #[inline]
    pub unsafe fn from_ptr(__u: WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut Isolate)>>) -> Self {
        Self { __i: __u.__i }
    }
}

impl WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut Isolate)>> {
    #[inline]
    pub unsafe fn arrow(self) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> { self.__i }

    #[inline]
    pub unsafe fn add(self, __n: isize) -> Self {
        let mut w = self;
        Self::add_assign(&raw mut w, __n);
        w
    }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i = (*this).__i.offset(__n);
        this
    }
}

impl<_Iter: Copy> WrapIterFnPtr<_Iter> {
    #[inline]
    pub unsafe fn with_value(__x: _Iter) -> Self { Self { __i: __x } }
}

#[inline]
pub unsafe fn eq_wrap_iter_fn(
    p1: WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut Isolate)>>,
    p2: WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut Isolate)>>,
) -> bool {
    p1.__i == p2.__i
}

#[inline]
pub unsafe fn eq_wrap_iter_ptr_fn(
    __x: WrapIterFnPtr<*const Option<unsafe extern "C" fn(*mut Isolate)>>,
    __y: WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut Isolate)>>,
) -> bool {
    __x.__i == __y.__i as *const Option<unsafe extern "C" fn(*mut Isolate)>
}

#[inline]
pub unsafe fn sub_wrap_iter_fn(
    __x: WrapIterFnPtr<*const Option<unsafe extern "C" fn(*mut Isolate)>>,
    __y: WrapIterFnPtr<*const Option<unsafe extern "C" fn(*mut Isolate)>>,
) -> isize {
    rt::ptr_diff(__x.__i, __y.__i)
}
