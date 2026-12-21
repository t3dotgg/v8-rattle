// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-list-inl.h

use crate::src::regexp::regexp_ast::CharacterRange;
use crate::src::zone::zone_list::ZoneList;
use rt::{Place as _, Ptr, Text as _};

impl ZoneList<CharacterRange> {
    /// Removes the i'th element without deleting it even if T is a
    /// pointer type; moves all elements above i "down". Returns the
    /// removed element.  This function's complexity is linear in the
    /// size of the list.
    pub unsafe fn remove(&self, mut i: i32) -> CharacterRange {
        let element = *self.at(i);
        self.m().length = self.length.wrapping_sub(1);
        while i < self.length {
            *self.data.offset(i as isize).m() = *self.data.offset((i + 1) as isize);
            i += 1;
        }
        element
    }
}
