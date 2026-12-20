// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/compaction-worklists.cc, src/heap/cppgc-internal/compaction-worklists.h

use crate::src::heap::base::worklist::Worklist_void_ptr_ptr_256;

impl CompactionWorklists {
    pub unsafe fn ClearForTesting(this: *mut Self) {
        Worklist_void_ptr_ptr_256::Clear(&raw mut (*this).movable_slots_worklist_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactionWorklists {
    pub movable_slots_worklist_: Worklist_void_ptr_ptr_256,
}

impl CompactionWorklists {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Worklist_void_ptr_ptr_256::dtor(&raw mut (*this).movable_slots_worklist_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) { Worklist_void_ptr_ptr_256::ctor(&raw mut (*this).movable_slots_worklist_); }

    #[inline]
    pub unsafe fn movable_slots_worklist(this: *mut Self) -> *mut Worklist_void_ptr_ptr_256 {
        &raw mut (*this).movable_slots_worklist_
    }
}
