// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/queue
// What libv8.so has in another form than lib/queue.rs, or alone.

use super::*;
use crate::lib::memory::Allocate;
use crate::lib::utility::PairFn;

pub type QueueFn = queue<
    PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>>,
    deque<PairFn<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>>>,
>;

impl<_Tp: Copy, _Compare: Copy> priority_queue<_Tp, vector<_Tp, allocator<_Tp>>, _Compare> {
    #[inline]
    pub unsafe fn push_move(&self, __v: _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Tp, 0, 0, false>,
        allocator<_Tp>: Allocate<_Tp>,
        __wrap_iter<Ptr<_Tp>>: SiftUpRarityStateEntry<_Compare>,
    {
        self.c.push_back_move(__v);
        push_heap(self.c.begin_mut(), self.c.end_mut(), self.comp);
    }
}
