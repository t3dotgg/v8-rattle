// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-segment.cc, src/zone/zone-segment.h

use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Segment {
    pub zone: Ptr<Zone>,
    pub next: Ptr<Segment>,
    pub size: usize,
}

impl Segment {
    #[inline]
    pub unsafe fn set_zone(&self, zone: Ptr<Zone>) { self.m().zone = zone; }

    #[inline]
    pub unsafe fn next(&self) -> Ptr<Self> { self.next }

    #[inline]
    pub unsafe fn set_next(&self, next: Ptr<Self>) { self.m().next = next; }

    /// {total_size} returns the allocated size including the bookkeeping bytes of
    /// the {Segment}.
    #[inline]
    pub unsafe fn total_size(&self) -> usize { self.size }

    #[inline]
    pub unsafe fn start(&self) -> usize { self.address(size_of::<Self>()) }

    #[inline]
    pub unsafe fn end(&self) -> usize { self.address(self.size) }

    #[inline]
    pub unsafe fn new(size: usize) -> Self { Self { zone: Ptr::null(), next: Ptr::null(), size } }

    /// Computes the address of the nth byte in this segment.
    #[inline]
    pub unsafe fn address(&self, n: usize) -> usize { (self.p().raw() as usize).wrapping_add(n) }

    /// Zap the contents of the segment (but not the header).
    pub unsafe fn zap_contents(&self) {}

    /// Zaps the header and makes the segment unusable this way.
    pub unsafe fn zap_header(&self) {}
}
