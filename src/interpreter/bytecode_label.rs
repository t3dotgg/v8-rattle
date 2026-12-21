// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-label.cc, src/interpreter/bytecode-label.h

use crate::include::v8_maybe::New;
use crate::lib::list::ne;
use crate::src::interpreter::bytecode_array_builder::BytecodeArrayBuilder;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneLinkedList;
use rt::{Place as _, Ptr, Text as _};

/// A label representing a loop header in a bytecode array. It is bound before
/// the jump is seen, so its position is always known by the time the jump is
/// reached.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeLoopHeader {
    /// The bytecode offset of the loop header.
    pub offset: usize,
}

impl BytecodeLoopHeader {
    #[inline]
    pub unsafe fn new() -> Self { Self { offset: Self::INVALID_OFFSET } }

    #[inline]
    // DCHECK_NE(offset, INVALID_OFFSET);
    pub unsafe fn offset(self) -> usize { self.offset }

    pub const INVALID_OFFSET: usize = usize::MAX;

    #[inline]
    pub unsafe fn bind_to(&self, offset: usize) {
        rt::dcheck!(offset != Self::INVALID_OFFSET);
        rt::dcheck!(self.offset == Self::INVALID_OFFSET);
        self.m().offset = offset;
    }
}

/// A label representing a forward branch target in a bytecode array. When a
/// label is bound, it represents a known position in the bytecode array. A label
/// can only have at most one referrer jump.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeLabel {
    /// Set when the label is bound (i.e. the start of the target basic block).
    pub bound: bool,
    /// Set when the jump referrer is set (i.e. the location of the jump).
    pub jump_offset: usize,
}

impl BytecodeLabel {
    #[inline]
    pub unsafe fn new() -> Self { Self { bound: false, jump_offset: Self::INVALID_OFFSET } }

    #[inline]
    // DCHECK_NE(jump_offset, INVALID_OFFSET);
    pub unsafe fn jump_offset(self) -> usize { self.jump_offset }

    #[inline]
    pub unsafe fn has_referrer_jump(self) -> bool { self.jump_offset != Self::INVALID_OFFSET }

    pub const INVALID_OFFSET: usize = usize::MAX;

    #[inline]
    pub unsafe fn bind(&self) {
        rt::dcheck!(!self.bound);
        self.m().bound = true;
    }

    #[inline]
    pub unsafe fn set_referrer(&self, offset: usize) {
        rt::dcheck!(!self.bound);
        rt::dcheck!(offset != Self::INVALID_OFFSET);
        rt::dcheck!(self.jump_offset == Self::INVALID_OFFSET);
        self.m().jump_offset = offset;
    }
}

rt::forward!(BytecodeLabel as New: new() -> Self = Self::new);

/// Class representing a branch target of multiple jumps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeLabels {
    pub labels: ZoneLinkedList<BytecodeLabel>,
    pub is_bound: bool,
}

impl BytecodeLabels {
    #[inline]
    pub unsafe fn destroy(&self) { self.labels.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.labels.construct(zone);
        self.m().is_bound = false;
    }

    #[inline]
    // DCHECK_IMPLIES(is_bound, std::all_of(labels.begin(), labels.end(), [](const BytecodeLabel& l) { return
    //     !l.has_referrer_jump() || l.is_bound(); }));
    pub unsafe fn is_bound(&self) -> bool { self.is_bound }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.labels.empty() }
}

impl rt::Destroy for BytecodeLabels {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeLabels) { BytecodeLabels::destroy(&*this) }
}

impl BytecodeLabels {
    pub unsafe fn make(&self) -> Ptr<BytecodeLabel> {
        rt::dcheck!(!self.is_bound());
        self.labels.emplace_back::<BytecodeLabel, BytecodeLabel>(Ptr::to(&mut BytecodeLabel::new()));
        self.labels.back()
    }

    pub unsafe fn bind(&self, builder: Ptr<BytecodeArrayBuilder>) {
        rt::dcheck!(!self.is_bound);
        self.m().is_bound = true;
        let begin = self.labels.begin();
        let end = self.labels.end();
        while ne(begin, end) {
            let label = begin.deref();
            builder.bind(label);
            begin.inc();
        }
    }
}
