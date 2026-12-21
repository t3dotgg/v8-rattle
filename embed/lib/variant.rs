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
use crate::lib::memory::Allocate;

impl<const INDEX: usize, T: Copy> __alt<INDEX, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn new_4(p1: in_place_t, __args: Ptr<vector<T, allocator<T>>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        allocator<T>: Allocate<T>,
    {
        Self { __value: vector::<T, allocator<T>>::new_copy(__args) }
    }

    #[inline]
    pub unsafe fn new_5(p1: in_place_t, __args: Ptr<vector<T, allocator<T>>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        allocator<T>: Allocate<T>,
        Ptr<T>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<T>, 0, 0, false>,
    {
        Self { __value: vector::<T, allocator<T>>::new_copy_vector(__args) }
    }
}

impl<T: Copy> NewInPlaceIndexT<Ptr<vector<T, allocator<T>>>, Ptr<vector<T, allocator<T>>>>
    for UnionAvailable_3<3, vector<T, allocator<T>>, 4>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    allocator<T>: Allocate<T>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_index_t<0>, __args: Ptr<vector<T, allocator<T>>>) -> Self {
        UnionAvailable_3::<3, vector<T, allocator<T>>, 4>::with_args_vector(p1, __args)
    }
}

impl<const INDEX: usize, T: Copy, const N: usize> UnionAvailable_3<INDEX, vector<T, allocator<T>>, N> {
    #[inline]
    pub unsafe fn with_args_3(p1: in_place_index_t<0>, __args: Ptr<vector<T, allocator<T>>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        allocator<T>: Allocate<T>,
        Ptr<T>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<T>, 0, 0, false>,
    {
        Self { __head: __alt::<INDEX, vector<T, allocator<T>>>::new_5(IN_PLACE, __args) }
    }
}

impl<T: Copy> UnionAvailable_3<3, vector<T, allocator<T>>, 4> {
    #[inline]
    pub unsafe fn with_args_vector(p1: in_place_index_t<0>, __args: Ptr<vector<T, allocator<T>>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        allocator<T>: Allocate<T>,
    {
        Self { __head: __alt::<3, vector<T, allocator<T>>>::new_4(IN_PLACE, __args) }
    }
}
