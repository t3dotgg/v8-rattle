// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/label.h

use crate::include::v8_maybe::New;
use crate::src::base::logging::unreachable;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// -----------------------------------------------------------------------------
// Labels represent pc locations; they are typically jump or call targets.
// After declaration, a label can be freely used to denote known or (yet)
// unknown pc location. Assembler::bind() is used to bind a label to the
// current pc. A label can be bound only once.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Label {
    /// pos encodes both the binding state (via its sign)
    /// and the binding position (via its value) of a label.
    ///
    /// pos <  0  bound label, pos() returns the jump target position
    /// pos == 0  unused label
    /// pos >  0  linked label, pos() returns the last reference position
    pub pos: i32,
    /// Behaves like |pos| in the "> 0" case, but for near jumps to this label.
    pub near_link_pos: i32,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LabelDistance {
    /// near jump: 8 bit displacement (signed)
    Near,
    /// far jump: 32 bit displacement (signed)
    Far,
}

impl LabelDistance {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::Far as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Label {
    #[inline]
    pub unsafe fn new() -> Self { Self { pos: 0, near_link_pos: 0 } }

    #[inline(always)]
    pub unsafe fn unuse(&self) { self.m().pos = 0; }

    #[inline(always)]
    pub unsafe fn unuse_near(&self) { self.m().near_link_pos = 0; }

    #[inline(always)]
    pub unsafe fn is_bound(self) -> bool { self.pos < 0 }

    #[inline(always)]
    pub unsafe fn is_unused(self) -> bool { self.pos == 0 && self.near_link_pos == 0 }

    #[inline(always)]
    pub unsafe fn is_linked(self) -> bool { self.pos > 0 }

    #[inline(always)]
    pub unsafe fn is_near_linked(self) -> bool { self.near_link_pos > 0 }

    /// Returns the position of bound or linked labels. Cannot be used
    /// for unused labels.
    #[inline]
    pub unsafe fn pos(self) -> i32 {
        if self.pos < 0 {
            return self.pos.wrapping_neg().wrapping_sub(1);
        }
        if self.pos > 0 {
            return self.pos.wrapping_sub(1);
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn near_link_pos(self) -> i32 { self.near_link_pos.wrapping_sub(1) }

    #[inline]
    pub unsafe fn bind_to(&self, pos: i32) {
        self.m().pos = pos.wrapping_neg().wrapping_sub(1);
        rt::dcheck!(self.is_bound());
    }

    #[inline]
    pub unsafe fn link_to(&self, pos: i32, distance: LabelDistance) {
        if matches!(distance, LabelDistance::Near) {
            self.m().near_link_pos = pos.wrapping_add(1);
            rt::dcheck!(self.is_near_linked());
        } else {
            self.m().pos = pos.wrapping_add(1);
            rt::dcheck!(self.is_linked());
        }
    }
}

rt::forward!(Label as New: new() -> Self = Self::new);
