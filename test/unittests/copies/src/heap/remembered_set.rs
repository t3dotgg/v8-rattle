// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/remembered-set.h

use crate::src::heap::mutable_page::{MutablePage, RememberedSetType};
use crate::src::heap::remembered_set::RememberedSet;
use rt::{Place as _, Ptr, Text as _};

impl RememberedSet<{ RememberedSetType::OLD_TO_SHARED as u32 }> {
    /// Given a page and a slot in that page, this function returns true if
    /// the remembered set contains the slot.
    #[inline]
    pub unsafe fn contains(chunk: Ptr<MutablePage>, slot_addr: usize) -> bool {
        // DCHECK(chunk->Contains(slot_addr));
        let slot_set = chunk.slot_set::<{ RememberedSetType::OLD_TO_SHARED as u32 }>();
        if slot_set.is_null() {
            return false;
        }
        let offset = (*chunk).offset(slot_addr);
        slot_set.contains(offset)
    }
}
