// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/compaction-worklists.cc, src/heap/cppgc-internal/compaction-worklists.h

use crate::include::v8_maybe::Dtor;
use crate::lib::memory::Construct;
use crate::src::heap::base::worklist::Worklist;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactionWorklists {
    pub movable_slots_worklist: Worklist<*mut *const rt::c_void, 256>,
}

impl CompactionWorklists {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Worklist::destroy(&raw mut (*this).movable_slots_worklist); }
}

rt::forward!(CompactionWorklists as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl CompactionWorklists {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { Worklist::construct(&raw mut (*this).movable_slots_worklist); }

    #[inline]
    pub unsafe fn movable_slots_worklist(this: *mut Self) -> *mut Worklist<*mut *const rt::c_void, 256> {
        &raw mut (*this).movable_slots_worklist
    }
}

rt::forward!(CompactionWorklists as Construct: construct(this: *mut Self) = Self::construct);

impl CompactionWorklists {
    pub unsafe fn clear_for_testing(this: *mut Self) { Worklist::clear(&raw mut (*this).movable_slots_worklist); }
}
