// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-label.cc, src/interpreter/bytecode-label.h

use crate::src::copies::lib::list::{
    __list_iterator_BytecodeLabel_void_ptr, list_BytecodeLabel_bafd, op_ne___list_iterator_BytecodeLabel_void_ptr_ref,
};
use crate::src::interpreter::bytecode_array_builder::BytecodeArrayBuilder;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneLinkedList_BytecodeLabel;

impl BytecodeLabels {
    pub unsafe fn New(this: *mut Self) -> *mut BytecodeLabel {
        list_BytecodeLabel_bafd::emplace_back_BytecodeLabel(&raw mut (*this).labels_.base, &mut BytecodeLabel::new());
        list_BytecodeLabel_bafd::back(&raw mut (*this).labels_.base)
    }

    pub unsafe fn Bind(this: *mut Self, builder: *mut BytecodeArrayBuilder) {
        (*this).is_bound_ = true;
        let mut begin_1 = list_BytecodeLabel_bafd::begin(&raw mut (*this).labels_.base);
        let end_1 = list_BytecodeLabel_bafd::end(&raw mut (*this).labels_.base);
        while op_ne___list_iterator_BytecodeLabel_void_ptr_ref(begin_1, end_1) {
            let label: *mut BytecodeLabel = begin_1.op_deref();
            BytecodeArrayBuilder::Bind(builder, label);
            __list_iterator_BytecodeLabel_void_ptr::op_inc(&raw mut begin_1);
        }
    }
}

// A label representing a loop header in a bytecode array. It is bound before
// the jump is seen, so its position is always known by the time the jump is
// reached.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeLoopHeader {
    // The bytecode offset of the loop header.
    pub offset_: usize,
}

impl BytecodeLoopHeader {
    #[inline]
    pub unsafe fn new() -> Self { Self { offset_: Self::kInvalidOffset } }

    #[inline]
    pub unsafe fn offset(self) -> usize { self.offset_ }

    pub const kInvalidOffset: usize = usize::MAX;

    #[inline]
    pub unsafe fn bind_to(this: *mut Self, offset: usize) { (*this).offset_ = offset; }
}

// A label representing a forward branch target in a bytecode array. When a
// label is bound, it represents a known position in the bytecode array. A label
// can only have at most one referrer jump.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeLabel {
    // Set when the label is bound (i.e. the start of the target basic block).
    pub bound_: bool,
    // Set when the jump referrer is set (i.e. the location of the jump).
    pub jump_offset_: usize,
}

impl BytecodeLabel {
    #[inline]
    pub unsafe fn new() -> Self { Self { bound_: false, jump_offset_: Self::kInvalidOffset } }

    #[inline]
    pub unsafe fn jump_offset(self) -> usize { self.jump_offset_ }

    #[inline]
    pub unsafe fn has_referrer_jump(self) -> bool { self.jump_offset_ != Self::kInvalidOffset }

    pub const kInvalidOffset: usize = usize::MAX;

    #[inline]
    pub unsafe fn bind(this: *mut Self) { (*this).bound_ = true; }

    #[inline]
    pub unsafe fn set_referrer(this: *mut Self, offset: usize) { (*this).jump_offset_ = offset; }
}

// Class representing a branch target of multiple jumps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeLabels {
    pub labels_: ZoneLinkedList_BytecodeLabel,
    pub is_bound_: bool,
}

impl rt::Destroy for BytecodeLabels {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeLabels) { BytecodeLabels::dtor(this) }
}

impl BytecodeLabels {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneLinkedList_BytecodeLabel::dtor(&raw mut (*this).labels_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ZoneLinkedList_BytecodeLabel::ctor(&raw mut (*this).labels_, zone);
        (*this).is_bound_ = false;
    }

    #[inline]
    pub unsafe fn is_bound(this: *const Self) -> bool { (*this).is_bound_ }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { list_BytecodeLabel_bafd::empty(&raw const (*this).labels_.base) }
}
