// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/scoped-list.h
// What libv8.so has in another form than src/utils/scoped_list.rs, or alone.

use super::*;
use crate::lib::memory::Allocate;

impl<T: Copy, TBacking: Copy> ScopedList<T, TBacking> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        VectorConstructTransaction<TBacking, allocator<TBacking>, vector<TBacking, allocator<TBacking>>>: rt::Destroy,
        SplitBufferConstructTransaction<TBacking, allocator<TBacking>, __split_buffer<TBacking>>: rt::Destroy,
        __split_buffer<TBacking>: rt::Destroy,
        Ptr<TBacking>: ConstructAt,
        allocator<TBacking>: Allocate<TBacking>,
    {
        self.rewind(0);
    }

    #[inline]
    pub unsafe fn rewind(&self, length: i32)
    where
        VectorConstructTransaction<TBacking, allocator<TBacking>, vector<TBacking, allocator<TBacking>>>: rt::Destroy,
        SplitBufferConstructTransaction<TBacking, allocator<TBacking>, __split_buffer<TBacking>>: rt::Destroy,
        __split_buffer<TBacking>: rt::Destroy,
        Ptr<TBacking>: ConstructAt,
        allocator<TBacking>: Allocate<TBacking>,
    {
        self.m().end = self.start.wrapping_add(length as usize);
        self.buffer.resize(self.end);
    }
}
