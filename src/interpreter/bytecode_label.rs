// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-label.cc, src/interpreter/bytecode-label.h

use crate::include::v8_maybe::New;
use crate::lib::list::{ListBytecodeLabel, __list_iterator, ne};
use crate::src::interpreter::bytecode_array_builder::BytecodeArrayBuilder;
use crate::src::zone::zone::{ConstructWithZone, Zone};
use crate::src::zone::zone_containers::ZoneLinkedList;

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
    pub unsafe fn bind_to(this: *mut Self, offset: usize) {
        rt::dcheck!(offset != Self::INVALID_OFFSET);
        rt::dcheck!((*this).offset == Self::INVALID_OFFSET);
        (*this).offset = offset;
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
    pub unsafe fn bind(this: *mut Self) {
        rt::dcheck!(!(*this).bound);
        (*this).bound = true;
    }

    #[inline]
    pub unsafe fn set_referrer(this: *mut Self, offset: usize) {
        rt::dcheck!(!(*this).bound);
        rt::dcheck!(offset != Self::INVALID_OFFSET);
        rt::dcheck!((*this).jump_offset == Self::INVALID_OFFSET);
        (*this).jump_offset = offset;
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
    pub unsafe fn destroy(this: *mut Self) { ZoneLinkedList::destroy(&raw mut (*this).labels); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        ZoneLinkedList::construct(&raw mut (*this).labels, zone);
        (*this).is_bound = false;
    }

    #[inline]
    // DCHECK_IMPLIES(is_bound, std::all_of(labels.begin(), labels.end(), [](const BytecodeLabel& l) { return
    //     !l.has_referrer_jump() || l.is_bound(); }));
    pub unsafe fn is_bound(this: *const Self) -> bool { (*this).is_bound }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { ListBytecodeLabel::empty(&raw const (*this).labels.base) }
}

impl rt::Destroy for BytecodeLabels {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeLabels) { BytecodeLabels::destroy(this) }
}

rt::forward!(BytecodeLabels as ConstructWithZone: construct(this: *mut Self, zone: *mut Zone) = Self::construct);

impl BytecodeLabels {
    pub unsafe fn make(this: *mut Self) -> *mut BytecodeLabel {
        rt::dcheck!(!Self::is_bound(this));
        ListBytecodeLabel::emplace_back::<BytecodeLabel, _>(&raw mut (*this).labels.base, &mut BytecodeLabel::new());
        ListBytecodeLabel::back(&raw mut (*this).labels.base)
    }

    pub unsafe fn bind(this: *mut Self, builder: *mut BytecodeArrayBuilder) {
        rt::dcheck!(!(*this).is_bound);
        (*this).is_bound = true;
        let mut begin = ListBytecodeLabel::begin(&raw mut (*this).labels.base);
        let end = ListBytecodeLabel::end(&raw mut (*this).labels.base);
        while ne(begin, end) {
            let label = begin.deref();
            BytecodeArrayBuilder::bind(builder, label);
            __list_iterator::inc(&raw mut begin);
        }
    }
}
