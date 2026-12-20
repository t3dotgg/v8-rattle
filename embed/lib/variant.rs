// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__variant/monostate.h, third_party/libc++/src/include/variant
// What libv8.so has in another form than lib/variant.rs, or alone.

use super::*;
use crate::lib::memory::DestroyAt;
use crate::src::base::growing_circular_queue::Allocate;

impl<const INDEX: usize, T: Copy> __alt<INDEX, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        *mut T: DestroyAt<(), 0>,
    {
        vector::<T, allocator<T>>::destroy_2(&raw mut (*this).__value);
    }

    #[inline]
    pub unsafe fn new_vector(p1: in_place_t, __args: *const vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        allocator<T>: Allocate<T>,
    {
        Self { __value: vector::<T, allocator<T>>::new_copy(__args) }
    }
}

impl<T: Copy> UnionAvailable_3<3, vector<T, allocator<T>>, 4> {
    #[inline]
    pub unsafe fn with_args_vector_2(p1: in_place_index_t<0>, __args: *const vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        allocator<T>: Allocate<T>,
    {
        Self { __head: __alt::<3, vector<T, allocator<T>>>::new_vector(IN_PLACE, __args) }
    }
}

impl<_Traits: Copy> DestroyClosure<_Traits> {
    #[inline]
    pub unsafe fn call_alt_2<const N: usize, T: Copy>(this: *const Self, __alt: *mut __alt<N, vector<T, allocator<T>>>)
    where
        *mut T: DestroyAt<(), 0>,
    {
        __alt::<N, vector<T, allocator<T>>>::destroy_2(__alt);
    }
}
