// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-list-inl.h, src/zone/zone-list.h

use crate::src::ast::ast::Statement;
use crate::src::regexp::regexp_ast::CharacterRange;
use crate::src::zone::zone_list::{ZoneList_CharacterRange, ZoneList_Statement_ptr};

impl ZoneList_CharacterRange {
    pub unsafe fn Remove(this: *mut Self, mut i: i32) -> CharacterRange {
        let element = *Self::at(this, i);
        (*this).length_ = (*this).length_.wrapping_sub(1);
        while i < (*this).length_ {
            *(*this).data_.offset(i as isize) = *(*this).data_.offset(i.wrapping_add(1) as isize);
            i = i.wrapping_add(1);
        }
        element
    }
}

impl ZoneList_Statement_ptr {
    #[inline]
    pub unsafe fn first(this: *const Self) -> *mut *mut Statement { Self::at(this, 0) }
}
