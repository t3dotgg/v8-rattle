// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-segment.cc, src/zone/zone-segment.h

use crate::src::zone::zone::Zone;

impl Segment {
    /// Zap the contents of the segment (but not the header).
    pub unsafe fn ZapContents(this: *mut Self) {}

    /// Zaps the header and makes the segment unusable this way.
    pub unsafe fn ZapHeader(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Segment {
    pub zone_: *mut Zone,
    pub next_: *mut Segment,
    pub size_: usize,
}

impl Segment {
    #[inline]
    pub unsafe fn set_zone(this: *mut Self, zone: *mut Zone) { (*this).zone_ = zone; }

    #[inline]
    pub unsafe fn next(this: *const Self) -> *mut Self { (*this).next_ }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, next: *mut Self) { (*this).next_ = next; }

    /// {total_size} returns the allocated size including the bookkeeping bytes of
    /// the {Segment}.
    #[inline]
    pub unsafe fn total_size(this: *const Self) -> usize { (*this).size_ }

    #[inline]
    pub unsafe fn start(this: *const Self) -> usize { Self::address(this, size_of::<Self>()) }

    #[inline]
    pub unsafe fn end(this: *const Self) -> usize { Self::address(this, (*this).size_) }

    #[inline]
    pub unsafe fn new(size: usize) -> Self {
        Self { zone_: std::ptr::null_mut::<Zone>(), next_: std::ptr::null_mut::<Self>(), size_: size }
    }

    /// Computes the address of the nth byte in this segment.
    #[inline]
    pub unsafe fn address(this: *const Self, n: usize) -> usize { (this as usize).wrapping_add(n) }
}
