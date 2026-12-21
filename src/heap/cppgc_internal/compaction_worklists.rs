// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/compaction-worklists.cc, src/heap/cppgc-internal/compaction-worklists.h

use crate::src::heap::base::worklist::Worklist;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactionWorklists {
    pub movable_slots_worklist: Worklist<Ptr<Ptr<rt::c_void>>, 256>,
}

impl CompactionWorklists {
    #[inline]
    pub unsafe fn destroy(&self) { self.movable_slots_worklist.destroy(); }

    #[inline]
    pub unsafe fn construct(&self) { self.movable_slots_worklist.construct(); }

    #[inline]
    pub unsafe fn movable_slots_worklist(&self) -> Ptr<Worklist<Ptr<Ptr<rt::c_void>>, 256>> {
        self.movable_slots_worklist.p()
    }

    pub unsafe fn clear_for_testing(&self) { self.movable_slots_worklist.clear(); }
}
