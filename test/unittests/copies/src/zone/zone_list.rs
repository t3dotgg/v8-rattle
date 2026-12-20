// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-list-inl.h

use crate::src::regexp::regexp_ast::CharacterRange;
use crate::src::zone::zone_list::ZoneList;

impl ZoneList<CharacterRange> {
    /// Removes the i'th element without deleting it even if T is a
    /// pointer type; moves all elements above i "down". Returns the
    /// removed element.  This function's complexity is linear in the
    /// size of the list.
    pub unsafe fn internal_Remove_i32_70d5e(this: *mut Self, mut i: i32) -> CharacterRange {
        let element = *Self::at(this, i);
        (*this).length_ = (*this).length_.wrapping_sub(1);
        while i < (*this).length_ {
            *(*this).data_.offset(i as isize) = *(*this).data_.offset(i.wrapping_add(1) as isize);
            i = i.wrapping_add(1);
        }
        element
    }
}
