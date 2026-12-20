// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/label.h

use crate::src::base::logging::V8_Fatal;

// -----------------------------------------------------------------------------
// Labels represent pc locations; they are typically jump or call targets.
// After declaration, a label can be freely used to denote known or (yet)
// unknown pc location. Assembler::bind() is used to bind a label to the
// current pc. A label can be bound only once.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Label {
    /// pos_ encodes both the binding state (via its sign)
    /// and the binding position (via its value) of a label.
    ///
    /// pos_ <  0  bound label, pos() returns the jump target position
    /// pos_ == 0  unused label
    /// pos_ >  0  linked label, pos() returns the last reference position
    pub pos_: i32,
    /// Behaves like |pos_| in the "> 0" case, but for near jumps to this label.
    pub near_link_pos_: i32,
}

pub type Label_Distance = u32;
impl Label {
    /// near jump: 8 bit displacement (signed)
    pub const kNear: Label_Distance = 0;
    /// far jump: 32 bit displacement (signed)
    pub const kFar: Label_Distance = 1;

    #[inline]
    pub unsafe fn new() -> Self { Self { pos_: 0, near_link_pos_: 0 } }

    #[inline(always)]
    pub unsafe fn Unuse(this: *mut Self) { (*this).pos_ = 0; }

    #[inline(always)]
    pub unsafe fn UnuseNear(this: *mut Self) { (*this).near_link_pos_ = 0; }

    #[inline(always)]
    pub unsafe fn is_bound(self) -> bool { self.pos_ < 0 }

    #[inline(always)]
    pub unsafe fn is_unused(self) -> bool { self.pos_ == 0 && self.near_link_pos_ == 0 }

    #[inline(always)]
    pub unsafe fn is_linked(self) -> bool { self.pos_ > 0 }

    #[inline(always)]
    pub unsafe fn is_near_linked(self) -> bool { self.near_link_pos_ > 0 }

    /// Returns the position of bound or linked labels. Cannot be used
    /// for unused labels.
    #[inline]
    pub unsafe fn pos(self) -> i32 {
        if self.pos_ < 0 {
            return self.pos_.wrapping_neg().wrapping_sub(1);
        }
        if self.pos_ > 0 {
            return self.pos_.wrapping_sub(1);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn near_link_pos(self) -> i32 { self.near_link_pos_.wrapping_sub(1) }

    #[inline]
    pub unsafe fn bind_to(this: *mut Self, pos: i32) { (*this).pos_ = pos.wrapping_neg().wrapping_sub(1); }

    #[inline]
    pub unsafe fn link_to(this: *mut Self, pos: i32, distance: Label_Distance) {
        if distance == Self::kNear {
            (*this).near_link_pos_ = pos.wrapping_add(1);
        } else {
            (*this).pos_ = pos.wrapping_add(1);
        }
    }
}
