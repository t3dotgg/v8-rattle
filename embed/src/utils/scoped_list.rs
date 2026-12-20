// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/scoped-list.h
// What libv8.so has in another form than src/utils/scoped_list.rs, or alone.

use super::*;
use crate::src::base::growing_circular_queue::Allocate;

impl<T: Copy, TBacking: Copy> ScopedList<T, TBacking> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        VectorConstructTransaction<TBacking, allocator<TBacking>, vector<TBacking, allocator<TBacking>>>: rt::Destroy,
        SplitBufferConstructTransaction<TBacking, allocator<TBacking>, __split_buffer<TBacking>>: rt::Destroy,
        __split_buffer<TBacking>: rt::Destroy,
        allocator_traits<allocator<TBacking>>: Construct<allocator<TBacking>, TBacking>,
        allocator<TBacking>: Allocate<TBacking>,
    {
        Self::rewind(this, 0);
    }

    #[inline]
    pub unsafe fn rewind(this: *mut Self, length: i32)
    where
        VectorConstructTransaction<TBacking, allocator<TBacking>, vector<TBacking, allocator<TBacking>>>: rt::Destroy,
        SplitBufferConstructTransaction<TBacking, allocator<TBacking>, __split_buffer<TBacking>>: rt::Destroy,
        __split_buffer<TBacking>: rt::Destroy,
        allocator_traits<allocator<TBacking>>: Construct<allocator<TBacking>, TBacking>,
        allocator<TBacking>: Allocate<TBacking>,
    {
        (*this).end = (*this).start.wrapping_add(length as usize);
        vector::<TBacking, allocator<TBacking>>::resize((*this).buffer, (*this).end);
    }
}
