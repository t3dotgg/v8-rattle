// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/member.h
// What libv8.so has in another form than include/cppgc/member.rs, or alone.

use super::*;

impl<T: Copy> BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy> {
    #[inline(always)]
    pub unsafe fn get_from_gc<U: Copy>(this: *const Self) -> U
    where
        Self: Get<U>,
    {
        <Self as Get<U>>::get(this)
    }
}
