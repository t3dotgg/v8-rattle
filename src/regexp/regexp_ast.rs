// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-ast.cc, src/regexp/regexp-ast.h

use crate::include::v8_maybe::New;
use crate::lib::map;
use crate::lib::algorithm::{max, min};
use crate::lib::map::{MapTree, __map_iterator};
use crate::lib::optional::optional;
use crate::lib::tree::{TreeIteratorTree, TreeNodeTree};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::vector::ConstVector;
use crate::src::common::globals::MAX_INT;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::regexp::regexp_compiler::Compiler;
use crate::src::regexp::regexp_nodes::Node;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{CharacterClassStrings, ZoneVector};
use crate::src::zone::zone_list::ZoneList;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Visitor {
    pub vptr: *const rt::Table,
}

impl Visitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(VISITOR_VTABLE) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn visit_alternative(this: *mut Self, p1: *mut Alternative, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(this as *const *const VisitorVtable)).visit_alternative)(this, p1, data)
    }

    #[inline(always)]
    pub unsafe fn visit_assertion(this: *mut Self, p1: *mut Assertion, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(this as *const *const VisitorVtable)).visit_assertion)(this, p1, data)
    }

    #[inline(always)]
    pub unsafe fn visit_atom(this: *mut Self, p1: *mut Atom, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(this as *const *const VisitorVtable)).visit_atom)(this, p1, data)
    }

    #[inline(always)]
    pub unsafe fn visit_back_reference(
        this: *mut Self,
        p1: *mut BackReference,
        data: *mut rt::c_void,
    ) -> *mut rt::c_void {
        ((**(this as *const *const VisitorVtable)).visit_back_reference)(this, p1, data)
    }

    #[inline(always)]
    pub unsafe fn visit_capture(this: *mut Self, p1: *mut Capture, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(this as *const *const VisitorVtable)).visit_capture)(this, p1, data)
    }

    #[inline(always)]
    pub unsafe fn visit_class_ranges(this: *mut Self, p1: *mut ClassRanges, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(this as *const *const VisitorVtable)).visit_class_ranges)(this, p1, data)
    }

    #[inline(always)]
    pub unsafe fn visit_class_set_expression(
        this: *mut Self,
        p1: *mut ClassSetExpression,
        data: *mut rt::c_void,
    ) -> *mut rt::c_void {
        ((**(this as *const *const VisitorVtable)).visit_class_set_expression)(this, p1, data)
    }

    #[inline(always)]
    pub unsafe fn visit_class_set_operand(
        this: *mut Self,
        p1: *mut ClassSetOperand,
        data: *mut rt::c_void,
    ) -> *mut rt::c_void {
        ((**(this as *const *const VisitorVtable)).visit_class_set_operand)(this, p1, data)
    }

    #[inline(always)]
    pub unsafe fn visit_disjunction(this: *mut Self, p1: *mut Disjunction, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(this as *const *const VisitorVtable)).visit_disjunction)(this, p1, data)
    }

    #[inline(always)]
    pub unsafe fn visit_empty(this: *mut Self, p1: *mut Empty, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(this as *const *const VisitorVtable)).visit_empty)(this, p1, data)
    }

    #[inline(always)]
    pub unsafe fn visit_group(this: *mut Self, p1: *mut Group, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(this as *const *const VisitorVtable)).visit_group)(this, p1, data)
    }

    #[inline(always)]
    pub unsafe fn visit_lookaround(this: *mut Self, p1: *mut Lookaround, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(this as *const *const VisitorVtable)).visit_lookaround)(this, p1, data)
    }

    #[inline(always)]
    pub unsafe fn visit_quantifier(this: *mut Self, p1: *mut Quantifier, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(this as *const *const VisitorVtable)).visit_quantifier)(this, p1, data)
    }

    #[inline(always)]
    pub unsafe fn visit_text(this: *mut Self, p1: *mut Text, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(this as *const *const VisitorVtable)).visit_text)(this, p1, data)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorVtable {
    pub destroy: unsafe fn(*mut Visitor),
    pub delete: unsafe fn(*mut Visitor),
    pub visit_disjunction: unsafe fn(*mut Visitor, *mut Disjunction, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_alternative: unsafe fn(*mut Visitor, *mut Alternative, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_assertion: unsafe fn(*mut Visitor, *mut Assertion, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_class_ranges: unsafe fn(*mut Visitor, *mut ClassRanges, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_class_set_operand: unsafe fn(*mut Visitor, *mut ClassSetOperand, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_class_set_expression:
        unsafe fn(*mut Visitor, *mut ClassSetExpression, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_atom: unsafe fn(*mut Visitor, *mut Atom, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_quantifier: unsafe fn(*mut Visitor, *mut Quantifier, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_capture: unsafe fn(*mut Visitor, *mut Capture, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_group: unsafe fn(*mut Visitor, *mut Group, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_lookaround: unsafe fn(*mut Visitor, *mut Lookaround, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_back_reference: unsafe fn(*mut Visitor, *mut BackReference, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_empty: unsafe fn(*mut Visitor, *mut Empty, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_text: unsafe fn(*mut Visitor, *mut Text, *mut rt::c_void) -> *mut rt::c_void,
}

pub static VISITOR_VTABLE: rt::Const<(rt::VTable<VisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VisitorVtable {
        destroy: Visitor::destroy,
        delete: |p0| unsafe {
            Visitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_disjunction: |p0, p1, p2| rt::pure_virtual(),
        visit_alternative: |p0, p1, p2| rt::pure_virtual(),
        visit_assertion: |p0, p1, p2| rt::pure_virtual(),
        visit_class_ranges: |p0, p1, p2| rt::pure_virtual(),
        visit_class_set_operand: |p0, p1, p2| rt::pure_virtual(),
        visit_class_set_expression: |p0, p1, p2| rt::pure_virtual(),
        visit_atom: |p0, p1, p2| rt::pure_virtual(),
        visit_quantifier: |p0, p1, p2| rt::pure_virtual(),
        visit_capture: |p0, p1, p2| rt::pure_virtual(),
        visit_group: |p0, p1, p2| rt::pure_virtual(),
        visit_lookaround: |p0, p1, p2| rt::pure_virtual(),
        visit_back_reference: |p0, p1, p2| rt::pure_virtual(),
        visit_empty: |p0, p1, p2| rt::pure_virtual(),
        visit_text: |p0, p1, p2| rt::pure_virtual(),
    },
},));

/// A simple closed interval.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Interval {
    pub from: i32,
    pub to: i32,
}

impl Interval {
    /// '- 1' for branchless size().
    #[inline]
    pub unsafe fn new() -> Self { Self { from: Self::NONE, to: Self::NONE - 1 } }

    #[inline]
    pub unsafe fn with_from(from: i32, to: i32) -> Self { Self { from, to } }

    #[inline]
    pub unsafe fn union_(this: *mut Self, that: Self) -> Self {
        if !(*this).is_valid() {
            return *this;
        }
        if !that.is_valid() {
            return that;
        }
        if that.from == Self::NONE {
            return *this;
        }
        if (*this).from == Self::NONE {
            return that;
        }
        Self::with_from((*this).from.min(that.from), (*this).to.max(that.to))
    }

    #[inline]
    pub unsafe fn empty() -> Self { Self::new() }

    #[inline]
    pub unsafe fn invalid() -> Self { Self::with_from(Self::INVALID, Self::INVALID) }

    #[inline]
    pub unsafe fn contains(self, value: i32) -> bool { self.from <= value && value <= self.to }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.from == Self::NONE }

    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.from != Self::INVALID }

    #[inline]
    pub unsafe fn from(self) -> i32 { self.from }

    #[inline]
    pub unsafe fn to(self) -> i32 { self.to }

    #[inline]
    pub unsafe fn size(self) -> i32 { self.to.wrapping_sub(self.from).wrapping_add(1) }

    pub const NONE: i32 = -1;

    pub const INVALID: i32 = -2;
}

rt::forward!(Interval as New: new() -> Self = Self::new);

/// Named standard character sets.
pub type StandardCharacterSet = i8;
pub mod standard_character_set {
    /// Like /\s/.
    pub const WHITESPACE: i8 = b's' as i8;
    /// Like /\S/.
    pub const NOT_WHITESPACE: i8 = b'S' as i8;
    /// Like /\w/.
    pub const WORD: i8 = b'w' as i8;
    /// Like /\W/.
    pub const NOT_WORD: i8 = b'W' as i8;
    /// Like /\d/.
    pub const DIGIT: i8 = b'd' as i8;
    /// Like /\D/.
    pub const NOT_DIGIT: i8 = b'D' as i8;
    /// The inverse of /./.
    pub const LINE_TERMINATOR: i8 = b'n' as i8;
    /// Like /./.
    pub const NOT_LINE_TERMINATOR: i8 = b'.' as i8;
    /// Matches every character, like /./s.
    pub const EVERYTHING: i8 = b'*' as i8;
}

/// Represents code points (with values up to 0x10FFFF) in the range from from
/// to to, both ends are inclusive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharacterRange {
    pub from: u32,
    pub to: u32,
}

impl CharacterRange {
    #[inline]
    pub unsafe fn new() -> Self { Self { from: 0, to: 0 } }

    #[inline]
    pub unsafe fn singleton(value: u32) -> Self { Self::with_from(value, value) }

    #[inline]
    pub unsafe fn range(from: u32, to: u32) -> Self { Self::with_from(from, to) }

    #[inline]
    pub unsafe fn everything() -> Self { Self::with_from(0, Self::MAX_CODE_POINT as u32) }

    #[inline]
    pub unsafe fn list(zone: *mut Zone, range: Self) -> *mut ZoneList<Self> {
        let list = Zone::make::<ZoneList<Self>>(zone, ZoneList::<Self>::new(1, zone));
        ZoneList::<Self>::add(list, &raw const range, zone);
        list
    }

    #[inline]
    pub unsafe fn contains(self, i: u32) -> bool { self.from <= i && i <= self.to }

    #[inline]
    pub unsafe fn from(self) -> u32 { self.from }

    #[inline]
    pub unsafe fn to(self) -> u32 { self.to }

    #[inline]
    pub unsafe fn is_everything(self, max: u32) -> bool { self.from == 0 && self.to >= max }

    #[inline]
    pub unsafe fn with_from(from: u32, to: u32) -> Self { Self { from, to } }

    pub const MAX_CODE_POINT: i32 = 0x10ffff;
}

rt::forward!(CharacterRange as New: new() -> Self = Self::new);

#[inline]
pub unsafe fn eq(lhs: CharacterRange, rhs: CharacterRange) -> bool { lhs.from() == rhs.from() && lhs.to() == rhs.to() }

#[inline]
pub unsafe fn ne(lhs: CharacterRange, rhs: CharacterRange) -> bool { !eq(lhs, rhs) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackLimiter {
    pub budget: i32,
}

impl StackLimiter {
    #[inline]
    pub unsafe fn new(budget: i32) -> Self { Self { budget } }

    #[inline]
    pub unsafe fn sub(ret: *mut Self, this: *mut Self, value: i32) {
        *ret = Self::new((*this).budget.wrapping_sub(value));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tree {
    pub vptr: *const rt::Table,
}

impl Tree {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(TREE_VTABLE) } }

    pub const INFINITY: i32 = MAX_INT;

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(this as *const *const TreeVtable)).accept)(this, visitor, data)
    }

    #[inline(always)]
    pub unsafe fn to_node_impl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        ((**(this as *const *const TreeVtable)).to_node_impl)(this, compiler, on_success)
    }

    #[inline(always)]
    pub unsafe fn dyn_is_text_element(this: *mut Self) -> bool {
        ((**(this as *const *const TreeVtable)).is_text_element)(this)
    }

    #[inline]
    pub unsafe fn is_text_element(this: *mut Self) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_is_certainly_anchored_at_start(this: *mut Self, budget: i32) -> bool {
        ((**(this as *const *const TreeVtable)).is_certainly_anchored_at_start)(this, budget)
    }

    #[inline]
    pub unsafe fn is_certainly_anchored_at_start(this: *mut Self, budget: i32) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_is_certainly_anchored_at_end(this: *mut Self, budget: i32) -> bool {
        ((**(this as *const *const TreeVtable)).is_certainly_anchored_at_end)(this, budget)
    }

    #[inline]
    pub unsafe fn is_certainly_anchored_at_end(this: *mut Self, budget: i32) -> bool { false }

    #[inline(always)]
    pub unsafe fn min_match(this: *mut Self) -> i32 { ((**(this as *const *const TreeVtable)).min_match)(this) }

    #[inline(always)]
    pub unsafe fn max_match(this: *mut Self) -> i32 { ((**(this as *const *const TreeVtable)).max_match)(this) }

    #[inline(always)]
    pub unsafe fn dyn_capture_registers(this: *mut Self, limiter: *mut StackLimiter) -> Interval {
        ((**(this as *const *const TreeVtable)).capture_registers)(this, limiter)
    }

    /// Returns the interval of registers used for captures within this
    /// expression.
    #[inline]
    pub unsafe fn capture_registers(this: *mut Self, limiter: *mut StackLimiter) -> Interval { Interval::empty() }

    #[inline(always)]
    pub unsafe fn dyn_append_to_text(this: *mut Self, text: *mut Text, zone: *mut Zone) {
        ((**(this as *const *const TreeVtable)).append_to_text)(this, text, zone)
    }

    #[inline(always)]
    pub unsafe fn dyn_as_alternative(this: *mut Self) -> *mut Alternative {
        ((**(this as *const *const TreeVtable)).as_alternative)(this)
    }

    #[inline(always)]
    pub unsafe fn dyn_as_assertion(this: *mut Self) -> *mut Assertion {
        ((**(this as *const *const TreeVtable)).as_assertion)(this)
    }

    #[inline(always)]
    pub unsafe fn dyn_as_atom(this: *mut Self) -> *mut Atom { ((**(this as *const *const TreeVtable)).as_atom)(this) }

    #[inline(always)]
    pub unsafe fn dyn_as_class_ranges(this: *mut Self) -> *mut ClassRanges {
        ((**(this as *const *const TreeVtable)).as_class_ranges)(this)
    }

    #[inline(always)]
    pub unsafe fn dyn_as_class_set_expression(this: *mut Self) -> *mut ClassSetExpression {
        ((**(this as *const *const TreeVtable)).as_class_set_expression)(this)
    }

    #[inline(always)]
    pub unsafe fn dyn_as_class_set_operand(this: *mut Self) -> *mut ClassSetOperand {
        ((**(this as *const *const TreeVtable)).as_class_set_operand)(this)
    }

    #[inline(always)]
    pub unsafe fn dyn_as_group(this: *mut Self) -> *mut Group {
        ((**(this as *const *const TreeVtable)).as_group)(this)
    }

    #[inline(always)]
    pub unsafe fn dyn_as_lookaround(this: *mut Self) -> *mut Lookaround {
        ((**(this as *const *const TreeVtable)).as_lookaround)(this)
    }

    #[inline(always)]
    pub unsafe fn dyn_as_text(this: *mut Self) -> *mut Text { ((**(this as *const *const TreeVtable)).as_text)(this) }

    #[inline(always)]
    pub unsafe fn dyn_is_alternative(this: *mut Self) -> bool {
        ((**(this as *const *const TreeVtable)).is_alternative)(this)
    }

    #[inline(always)]
    pub unsafe fn dyn_is_assertion(this: *mut Self) -> bool {
        ((**(this as *const *const TreeVtable)).is_assertion)(this)
    }

    #[inline(always)]
    pub unsafe fn dyn_is_atom(this: *mut Self) -> bool { ((**(this as *const *const TreeVtable)).is_atom)(this) }

    #[inline(always)]
    pub unsafe fn dyn_is_class_ranges(this: *mut Self) -> bool {
        ((**(this as *const *const TreeVtable)).is_class_ranges)(this)
    }

    #[inline(always)]
    pub unsafe fn dyn_is_class_set_operand(this: *mut Self) -> bool {
        ((**(this as *const *const TreeVtable)).is_class_set_operand)(this)
    }

    #[inline(always)]
    pub unsafe fn dyn_is_empty(this: *mut Self) -> bool { ((**(this as *const *const TreeVtable)).is_empty)(this) }

    #[inline(always)]
    pub unsafe fn dyn_is_group(this: *mut Self) -> bool { ((**(this as *const *const TreeVtable)).is_group)(this) }

    #[inline(always)]
    pub unsafe fn dyn_is_lookaround(this: *mut Self) -> bool {
        ((**(this as *const *const TreeVtable)).is_lookaround)(this)
    }

    #[inline(always)]
    pub unsafe fn dyn_is_text(this: *mut Self) -> bool { ((**(this as *const *const TreeVtable)).is_text)(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeVtable {
    pub destroy: unsafe fn(*mut Tree),
    pub delete: unsafe fn(*mut Tree),
    pub accept: unsafe fn(*mut Tree, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub to_node_impl: unsafe fn(*mut Tree, *mut Compiler, *mut Node) -> *mut Node,
    pub is_text_element: unsafe fn(*mut Tree) -> bool,
    pub is_certainly_anchored_at_start: unsafe fn(*mut Tree, i32) -> bool,
    pub is_certainly_anchored_at_end: unsafe fn(*mut Tree, i32) -> bool,
    pub min_match: unsafe fn(*mut Tree) -> i32,
    pub max_match: unsafe fn(*mut Tree) -> i32,
    pub capture_registers: unsafe fn(*mut Tree, *mut StackLimiter) -> Interval,
    pub append_to_text: unsafe fn(*mut Tree, *mut Text, *mut Zone),
    pub as_disjunction: unsafe fn(*mut Tree) -> *mut Disjunction,
    pub is_disjunction: unsafe fn(*mut Tree) -> bool,
    pub as_alternative: unsafe fn(*mut Tree) -> *mut Alternative,
    pub is_alternative: unsafe fn(*mut Tree) -> bool,
    pub as_assertion: unsafe fn(*mut Tree) -> *mut Assertion,
    pub is_assertion: unsafe fn(*mut Tree) -> bool,
    pub as_class_ranges: unsafe fn(*mut Tree) -> *mut ClassRanges,
    pub is_class_ranges: unsafe fn(*mut Tree) -> bool,
    pub as_class_set_operand: unsafe fn(*mut Tree) -> *mut ClassSetOperand,
    pub is_class_set_operand: unsafe fn(*mut Tree) -> bool,
    pub as_class_set_expression: unsafe fn(*mut Tree) -> *mut ClassSetExpression,
    pub is_class_set_expression: unsafe fn(*mut Tree) -> bool,
    pub as_atom: unsafe fn(*mut Tree) -> *mut Atom,
    pub is_atom: unsafe fn(*mut Tree) -> bool,
    pub as_quantifier: unsafe fn(*mut Tree) -> *mut Quantifier,
    pub is_quantifier: unsafe fn(*mut Tree) -> bool,
    pub as_capture: unsafe fn(*mut Tree) -> *mut Capture,
    pub is_capture: unsafe fn(*mut Tree) -> bool,
    pub as_group: unsafe fn(*mut Tree) -> *mut Group,
    pub is_group: unsafe fn(*mut Tree) -> bool,
    pub as_lookaround: unsafe fn(*mut Tree) -> *mut Lookaround,
    pub is_lookaround: unsafe fn(*mut Tree) -> bool,
    pub as_back_reference: unsafe fn(*mut Tree) -> *mut BackReference,
    pub is_back_reference: unsafe fn(*mut Tree) -> bool,
    pub as_empty: unsafe fn(*mut Tree) -> *mut Empty,
    pub is_empty: unsafe fn(*mut Tree) -> bool,
    pub as_text: unsafe fn(*mut Tree) -> *mut Text,
    pub is_text: unsafe fn(*mut Tree) -> bool,
}

pub static TREE_VTABLE: rt::Const<(rt::VTable<TreeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TreeVtable {
        destroy: Tree::destroy,
        delete: |p0| unsafe {
            Tree::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Tree>());
        },
        accept: |p0, p1, p2| rt::pure_virtual(),
        to_node_impl: |p0, p1, p2| rt::pure_virtual(),
        is_text_element: Tree::is_text_element,
        is_certainly_anchored_at_start: Tree::is_certainly_anchored_at_start,
        is_certainly_anchored_at_end: Tree::is_certainly_anchored_at_end,
        min_match: |p0| rt::pure_virtual(),
        max_match: |p0| rt::pure_virtual(),
        capture_registers: Tree::capture_registers,
        append_to_text: Tree::append_to_text,
        as_disjunction: Tree::as_disjunction,
        is_disjunction: Tree::is_disjunction,
        as_alternative: Tree::as_alternative,
        is_alternative: Tree::is_alternative,
        as_assertion: Tree::as_assertion,
        is_assertion: Tree::is_assertion,
        as_class_ranges: Tree::as_class_ranges,
        is_class_ranges: Tree::is_class_ranges,
        as_class_set_operand: Tree::as_class_set_operand,
        is_class_set_operand: Tree::is_class_set_operand,
        as_class_set_expression: Tree::as_class_set_expression,
        is_class_set_expression: Tree::is_class_set_expression,
        as_atom: Tree::as_atom,
        is_atom: Tree::is_atom,
        as_quantifier: Tree::as_quantifier,
        is_quantifier: Tree::is_quantifier,
        as_capture: Tree::as_capture,
        is_capture: Tree::is_capture,
        as_group: Tree::as_group,
        is_group: Tree::is_group,
        as_lookaround: Tree::as_lookaround,
        is_lookaround: Tree::is_lookaround,
        as_back_reference: Tree::as_back_reference,
        is_back_reference: Tree::is_back_reference,
        as_empty: Tree::as_empty,
        is_empty: Tree::is_empty,
        as_text: Tree::as_text,
        is_text: Tree::is_text,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Disjunction {
    pub base: Tree,
    pub alternatives: *mut ZoneList<*mut Tree>,
    pub min_match: i32,
    pub max_match: i32,
}

impl Disjunction {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Tree::destroy(this as *mut Tree); }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { (*this).min_match }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { (*this).max_match }

    #[inline]
    pub unsafe fn alternatives(this: *const Self) -> *mut ZoneList<*mut Tree> { (*this).alternatives }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisjunctionVtable {
    pub destroy: unsafe fn(*mut Disjunction),
    pub delete: unsafe fn(*mut Disjunction),
    pub accept: unsafe fn(*mut Disjunction, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub to_node_impl: unsafe fn(*mut Disjunction, *mut Compiler, *mut Node) -> *mut Node,
    pub is_text_element: unsafe fn(*mut Disjunction) -> bool,
    pub is_certainly_anchored_at_start: unsafe fn(*mut Disjunction, i32) -> bool,
    pub is_certainly_anchored_at_end: unsafe fn(*mut Disjunction, i32) -> bool,
    pub min_match: unsafe fn(*mut Disjunction) -> i32,
    pub max_match: unsafe fn(*mut Disjunction) -> i32,
    pub capture_registers: unsafe fn(*mut Disjunction, *mut StackLimiter) -> Interval,
    pub append_to_text: unsafe fn(*mut Disjunction, *mut Text, *mut Zone),
    pub as_disjunction: unsafe fn(*mut Disjunction) -> *mut Disjunction,
    pub is_disjunction: unsafe fn(*mut Disjunction) -> bool,
    pub as_alternative: unsafe fn(*mut Disjunction) -> *mut Alternative,
    pub is_alternative: unsafe fn(*mut Disjunction) -> bool,
    pub as_assertion: unsafe fn(*mut Disjunction) -> *mut Assertion,
    pub is_assertion: unsafe fn(*mut Disjunction) -> bool,
    pub as_class_ranges: unsafe fn(*mut Disjunction) -> *mut ClassRanges,
    pub is_class_ranges: unsafe fn(*mut Disjunction) -> bool,
    pub as_class_set_operand: unsafe fn(*mut Disjunction) -> *mut ClassSetOperand,
    pub is_class_set_operand: unsafe fn(*mut Disjunction) -> bool,
    pub as_class_set_expression: unsafe fn(*mut Disjunction) -> *mut ClassSetExpression,
    pub is_class_set_expression: unsafe fn(*mut Disjunction) -> bool,
    pub as_atom: unsafe fn(*mut Disjunction) -> *mut Atom,
    pub is_atom: unsafe fn(*mut Disjunction) -> bool,
    pub as_quantifier: unsafe fn(*mut Disjunction) -> *mut Quantifier,
    pub is_quantifier: unsafe fn(*mut Disjunction) -> bool,
    pub as_capture: unsafe fn(*mut Disjunction) -> *mut Capture,
    pub is_capture: unsafe fn(*mut Disjunction) -> bool,
    pub as_group: unsafe fn(*mut Disjunction) -> *mut Group,
    pub is_group: unsafe fn(*mut Disjunction) -> bool,
    pub as_lookaround: unsafe fn(*mut Disjunction) -> *mut Lookaround,
    pub is_lookaround: unsafe fn(*mut Disjunction) -> bool,
    pub as_back_reference: unsafe fn(*mut Disjunction) -> *mut BackReference,
    pub is_back_reference: unsafe fn(*mut Disjunction) -> bool,
    pub as_empty: unsafe fn(*mut Disjunction) -> *mut Empty,
    pub is_empty: unsafe fn(*mut Disjunction) -> bool,
    pub as_text: unsafe fn(*mut Disjunction) -> *mut Text,
    pub is_text: unsafe fn(*mut Disjunction) -> bool,
}

pub static DISJUNCTION_VTABLE: rt::Const<(rt::VTable<DisjunctionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DisjunctionVtable {
        destroy: Disjunction::destroy,
        delete: |p0| unsafe {
            Disjunction::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Disjunction>());
        },
        accept: Disjunction::accept,
        to_node_impl: Disjunction::to_node_impl,
        is_text_element: |p0| unsafe { Tree::is_text_element(p0 as *mut Tree) },
        is_certainly_anchored_at_start: Disjunction::is_certainly_anchored_at_start,
        is_certainly_anchored_at_end: Disjunction::is_certainly_anchored_at_end,
        min_match: Disjunction::min_match,
        max_match: Disjunction::max_match,
        capture_registers: Disjunction::capture_registers,
        append_to_text: |p0, p1, p2| unsafe { Tree::append_to_text(p0 as *mut Tree, p1, p2) },
        as_disjunction: Disjunction::as_disjunction,
        is_disjunction: Disjunction::is_disjunction,
        as_alternative: |p0| unsafe { Tree::as_alternative(p0 as *mut Tree) },
        is_alternative: |p0| unsafe { Tree::is_alternative(p0 as *mut Tree) },
        as_assertion: |p0| unsafe { Tree::as_assertion(p0 as *mut Tree) },
        is_assertion: |p0| unsafe { Tree::is_assertion(p0 as *mut Tree) },
        as_class_ranges: |p0| unsafe { Tree::as_class_ranges(p0 as *mut Tree) },
        is_class_ranges: |p0| unsafe { Tree::is_class_ranges(p0 as *mut Tree) },
        as_class_set_operand: |p0| unsafe { Tree::as_class_set_operand(p0 as *mut Tree) },
        is_class_set_operand: |p0| unsafe { Tree::is_class_set_operand(p0 as *mut Tree) },
        as_class_set_expression: |p0| unsafe { Tree::as_class_set_expression(p0 as *mut Tree) },
        is_class_set_expression: |p0| unsafe { Tree::is_class_set_expression(p0 as *mut Tree) },
        as_atom: |p0| unsafe { Tree::as_atom(p0 as *mut Tree) },
        is_atom: |p0| unsafe { Tree::is_atom(p0 as *mut Tree) },
        as_quantifier: |p0| unsafe { Tree::as_quantifier(p0 as *mut Tree) },
        is_quantifier: |p0| unsafe { Tree::is_quantifier(p0 as *mut Tree) },
        as_capture: |p0| unsafe { Tree::as_capture(p0 as *mut Tree) },
        is_capture: |p0| unsafe { Tree::is_capture(p0 as *mut Tree) },
        as_group: |p0| unsafe { Tree::as_group(p0 as *mut Tree) },
        is_group: |p0| unsafe { Tree::is_group(p0 as *mut Tree) },
        as_lookaround: |p0| unsafe { Tree::as_lookaround(p0 as *mut Tree) },
        is_lookaround: |p0| unsafe { Tree::is_lookaround(p0 as *mut Tree) },
        as_back_reference: |p0| unsafe { Tree::as_back_reference(p0 as *mut Tree) },
        is_back_reference: |p0| unsafe { Tree::is_back_reference(p0 as *mut Tree) },
        as_empty: |p0| unsafe { Tree::as_empty(p0 as *mut Tree) },
        is_empty: |p0| unsafe { Tree::is_empty(p0 as *mut Tree) },
        as_text: |p0| unsafe { Tree::as_text(p0 as *mut Tree) },
        is_text: |p0| unsafe { Tree::is_text(p0 as *mut Tree) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Alternative {
    pub base: Tree,
    pub nodes: *mut ZoneList<*mut Tree>,
    pub min_match: i32,
    pub max_match: i32,
}

impl Alternative {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Tree::destroy(this as *mut Tree); }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { (*this).min_match }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { (*this).max_match }

    #[inline]
    pub unsafe fn nodes(this: *const Self) -> *mut ZoneList<*mut Tree> { (*this).nodes }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlternativeVtable {
    pub destroy: unsafe fn(*mut Alternative),
    pub delete: unsafe fn(*mut Alternative),
    pub accept: unsafe fn(*mut Alternative, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub to_node_impl: unsafe fn(*mut Alternative, *mut Compiler, *mut Node) -> *mut Node,
    pub is_text_element: unsafe fn(*mut Alternative) -> bool,
    pub is_certainly_anchored_at_start: unsafe fn(*mut Alternative, i32) -> bool,
    pub is_certainly_anchored_at_end: unsafe fn(*mut Alternative, i32) -> bool,
    pub min_match: unsafe fn(*mut Alternative) -> i32,
    pub max_match: unsafe fn(*mut Alternative) -> i32,
    pub capture_registers: unsafe fn(*mut Alternative, *mut StackLimiter) -> Interval,
    pub append_to_text: unsafe fn(*mut Alternative, *mut Text, *mut Zone),
    pub as_disjunction: unsafe fn(*mut Alternative) -> *mut Disjunction,
    pub is_disjunction: unsafe fn(*mut Alternative) -> bool,
    pub as_alternative: unsafe fn(*mut Alternative) -> *mut Alternative,
    pub is_alternative: unsafe fn(*mut Alternative) -> bool,
    pub as_assertion: unsafe fn(*mut Alternative) -> *mut Assertion,
    pub is_assertion: unsafe fn(*mut Alternative) -> bool,
    pub as_class_ranges: unsafe fn(*mut Alternative) -> *mut ClassRanges,
    pub is_class_ranges: unsafe fn(*mut Alternative) -> bool,
    pub as_class_set_operand: unsafe fn(*mut Alternative) -> *mut ClassSetOperand,
    pub is_class_set_operand: unsafe fn(*mut Alternative) -> bool,
    pub as_class_set_expression: unsafe fn(*mut Alternative) -> *mut ClassSetExpression,
    pub is_class_set_expression: unsafe fn(*mut Alternative) -> bool,
    pub as_atom: unsafe fn(*mut Alternative) -> *mut Atom,
    pub is_atom: unsafe fn(*mut Alternative) -> bool,
    pub as_quantifier: unsafe fn(*mut Alternative) -> *mut Quantifier,
    pub is_quantifier: unsafe fn(*mut Alternative) -> bool,
    pub as_capture: unsafe fn(*mut Alternative) -> *mut Capture,
    pub is_capture: unsafe fn(*mut Alternative) -> bool,
    pub as_group: unsafe fn(*mut Alternative) -> *mut Group,
    pub is_group: unsafe fn(*mut Alternative) -> bool,
    pub as_lookaround: unsafe fn(*mut Alternative) -> *mut Lookaround,
    pub is_lookaround: unsafe fn(*mut Alternative) -> bool,
    pub as_back_reference: unsafe fn(*mut Alternative) -> *mut BackReference,
    pub is_back_reference: unsafe fn(*mut Alternative) -> bool,
    pub as_empty: unsafe fn(*mut Alternative) -> *mut Empty,
    pub is_empty: unsafe fn(*mut Alternative) -> bool,
    pub as_text: unsafe fn(*mut Alternative) -> *mut Text,
    pub is_text: unsafe fn(*mut Alternative) -> bool,
}

pub static ALTERNATIVE_VTABLE: rt::Const<(rt::VTable<AlternativeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AlternativeVtable {
        destroy: Alternative::destroy,
        delete: |p0| unsafe {
            Alternative::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Alternative>());
        },
        accept: Alternative::accept,
        to_node_impl: Alternative::to_node_impl,
        is_text_element: |p0| unsafe { Tree::is_text_element(p0 as *mut Tree) },
        is_certainly_anchored_at_start: Alternative::is_certainly_anchored_at_start,
        is_certainly_anchored_at_end: Alternative::is_certainly_anchored_at_end,
        min_match: Alternative::min_match,
        max_match: Alternative::max_match,
        capture_registers: Alternative::capture_registers,
        append_to_text: |p0, p1, p2| unsafe { Tree::append_to_text(p0 as *mut Tree, p1, p2) },
        as_disjunction: |p0| unsafe { Tree::as_disjunction(p0 as *mut Tree) },
        is_disjunction: |p0| unsafe { Tree::is_disjunction(p0 as *mut Tree) },
        as_alternative: Alternative::as_alternative,
        is_alternative: Alternative::is_alternative,
        as_assertion: |p0| unsafe { Tree::as_assertion(p0 as *mut Tree) },
        is_assertion: |p0| unsafe { Tree::is_assertion(p0 as *mut Tree) },
        as_class_ranges: |p0| unsafe { Tree::as_class_ranges(p0 as *mut Tree) },
        is_class_ranges: |p0| unsafe { Tree::is_class_ranges(p0 as *mut Tree) },
        as_class_set_operand: |p0| unsafe { Tree::as_class_set_operand(p0 as *mut Tree) },
        is_class_set_operand: |p0| unsafe { Tree::is_class_set_operand(p0 as *mut Tree) },
        as_class_set_expression: |p0| unsafe { Tree::as_class_set_expression(p0 as *mut Tree) },
        is_class_set_expression: |p0| unsafe { Tree::is_class_set_expression(p0 as *mut Tree) },
        as_atom: |p0| unsafe { Tree::as_atom(p0 as *mut Tree) },
        is_atom: |p0| unsafe { Tree::is_atom(p0 as *mut Tree) },
        as_quantifier: |p0| unsafe { Tree::as_quantifier(p0 as *mut Tree) },
        is_quantifier: |p0| unsafe { Tree::is_quantifier(p0 as *mut Tree) },
        as_capture: |p0| unsafe { Tree::as_capture(p0 as *mut Tree) },
        is_capture: |p0| unsafe { Tree::is_capture(p0 as *mut Tree) },
        as_group: |p0| unsafe { Tree::as_group(p0 as *mut Tree) },
        is_group: |p0| unsafe { Tree::is_group(p0 as *mut Tree) },
        as_lookaround: |p0| unsafe { Tree::as_lookaround(p0 as *mut Tree) },
        is_lookaround: |p0| unsafe { Tree::is_lookaround(p0 as *mut Tree) },
        as_back_reference: |p0| unsafe { Tree::as_back_reference(p0 as *mut Tree) },
        is_back_reference: |p0| unsafe { Tree::is_back_reference(p0 as *mut Tree) },
        as_empty: |p0| unsafe { Tree::as_empty(p0 as *mut Tree) },
        is_empty: |p0| unsafe { Tree::is_empty(p0 as *mut Tree) },
        as_text: |p0| unsafe { Tree::as_text(p0 as *mut Tree) },
        is_text: |p0| unsafe { Tree::is_text(p0 as *mut Tree) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Assertion {
    pub base: Tree,
    pub assertion_type: AssertionType,
}

impl Assertion {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Tree::destroy(this as *mut Tree); }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AssertionType {
    START_OF_LINE = 0,
    START_OF_INPUT = 1,
    END_OF_LINE = 2,
    END_OF_INPUT = 3,
    END_OF_BUFFER = 4,
    BOUNDARY = 5,
    NON_BOUNDARY = 6,
}

impl AssertionType {
    pub const LAST_ASSERTION_TYPE: Self = Self::NON_BOUNDARY;
}

impl Assertion {
    #[inline]
    pub unsafe fn new(type_: AssertionType) -> Self {
        let mut this = Self { base: Tree::new(), assertion_type: type_ };
        this.base.vptr = rt::table!(ASSERTION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { 0 }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { 0 }

    #[inline]
    pub unsafe fn assertion_type(this: *const Self) -> AssertionType { (*this).assertion_type }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertionVtable {
    pub destroy: unsafe fn(*mut Assertion),
    pub delete: unsafe fn(*mut Assertion),
    pub accept: unsafe fn(*mut Assertion, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub to_node_impl: unsafe fn(*mut Assertion, *mut Compiler, *mut Node) -> *mut Node,
    pub is_text_element: unsafe fn(*mut Assertion) -> bool,
    pub is_certainly_anchored_at_start: unsafe fn(*mut Assertion, i32) -> bool,
    pub is_certainly_anchored_at_end: unsafe fn(*mut Assertion, i32) -> bool,
    pub min_match: unsafe fn(*mut Assertion) -> i32,
    pub max_match: unsafe fn(*mut Assertion) -> i32,
    pub capture_registers: unsafe fn(*mut Assertion, *mut StackLimiter) -> Interval,
    pub append_to_text: unsafe fn(*mut Assertion, *mut Text, *mut Zone),
    pub as_disjunction: unsafe fn(*mut Assertion) -> *mut Disjunction,
    pub is_disjunction: unsafe fn(*mut Assertion) -> bool,
    pub as_alternative: unsafe fn(*mut Assertion) -> *mut Alternative,
    pub is_alternative: unsafe fn(*mut Assertion) -> bool,
    pub as_assertion: unsafe fn(*mut Assertion) -> *mut Assertion,
    pub is_assertion: unsafe fn(*mut Assertion) -> bool,
    pub as_class_ranges: unsafe fn(*mut Assertion) -> *mut ClassRanges,
    pub is_class_ranges: unsafe fn(*mut Assertion) -> bool,
    pub as_class_set_operand: unsafe fn(*mut Assertion) -> *mut ClassSetOperand,
    pub is_class_set_operand: unsafe fn(*mut Assertion) -> bool,
    pub as_class_set_expression: unsafe fn(*mut Assertion) -> *mut ClassSetExpression,
    pub is_class_set_expression: unsafe fn(*mut Assertion) -> bool,
    pub as_atom: unsafe fn(*mut Assertion) -> *mut Atom,
    pub is_atom: unsafe fn(*mut Assertion) -> bool,
    pub as_quantifier: unsafe fn(*mut Assertion) -> *mut Quantifier,
    pub is_quantifier: unsafe fn(*mut Assertion) -> bool,
    pub as_capture: unsafe fn(*mut Assertion) -> *mut Capture,
    pub is_capture: unsafe fn(*mut Assertion) -> bool,
    pub as_group: unsafe fn(*mut Assertion) -> *mut Group,
    pub is_group: unsafe fn(*mut Assertion) -> bool,
    pub as_lookaround: unsafe fn(*mut Assertion) -> *mut Lookaround,
    pub is_lookaround: unsafe fn(*mut Assertion) -> bool,
    pub as_back_reference: unsafe fn(*mut Assertion) -> *mut BackReference,
    pub is_back_reference: unsafe fn(*mut Assertion) -> bool,
    pub as_empty: unsafe fn(*mut Assertion) -> *mut Empty,
    pub is_empty: unsafe fn(*mut Assertion) -> bool,
    pub as_text: unsafe fn(*mut Assertion) -> *mut Text,
    pub is_text: unsafe fn(*mut Assertion) -> bool,
}

pub static ASSERTION_VTABLE: rt::Const<(rt::VTable<AssertionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssertionVtable {
        destroy: Assertion::destroy,
        delete: |p0| unsafe {
            Assertion::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Assertion>());
        },
        accept: Assertion::accept,
        to_node_impl: Assertion::to_node_impl,
        is_text_element: |p0| unsafe { Tree::is_text_element(p0 as *mut Tree) },
        is_certainly_anchored_at_start: Assertion::is_certainly_anchored_at_start,
        is_certainly_anchored_at_end: Assertion::is_certainly_anchored_at_end,
        min_match: Assertion::min_match,
        max_match: Assertion::max_match,
        capture_registers: |p0, p1| unsafe { Tree::capture_registers(p0 as *mut Tree, p1) },
        append_to_text: |p0, p1, p2| unsafe { Tree::append_to_text(p0 as *mut Tree, p1, p2) },
        as_disjunction: |p0| unsafe { Tree::as_disjunction(p0 as *mut Tree) },
        is_disjunction: |p0| unsafe { Tree::is_disjunction(p0 as *mut Tree) },
        as_alternative: |p0| unsafe { Tree::as_alternative(p0 as *mut Tree) },
        is_alternative: |p0| unsafe { Tree::is_alternative(p0 as *mut Tree) },
        as_assertion: Assertion::as_assertion,
        is_assertion: Assertion::is_assertion,
        as_class_ranges: |p0| unsafe { Tree::as_class_ranges(p0 as *mut Tree) },
        is_class_ranges: |p0| unsafe { Tree::is_class_ranges(p0 as *mut Tree) },
        as_class_set_operand: |p0| unsafe { Tree::as_class_set_operand(p0 as *mut Tree) },
        is_class_set_operand: |p0| unsafe { Tree::is_class_set_operand(p0 as *mut Tree) },
        as_class_set_expression: |p0| unsafe { Tree::as_class_set_expression(p0 as *mut Tree) },
        is_class_set_expression: |p0| unsafe { Tree::is_class_set_expression(p0 as *mut Tree) },
        as_atom: |p0| unsafe { Tree::as_atom(p0 as *mut Tree) },
        is_atom: |p0| unsafe { Tree::is_atom(p0 as *mut Tree) },
        as_quantifier: |p0| unsafe { Tree::as_quantifier(p0 as *mut Tree) },
        is_quantifier: |p0| unsafe { Tree::is_quantifier(p0 as *mut Tree) },
        as_capture: |p0| unsafe { Tree::as_capture(p0 as *mut Tree) },
        is_capture: |p0| unsafe { Tree::is_capture(p0 as *mut Tree) },
        as_group: |p0| unsafe { Tree::as_group(p0 as *mut Tree) },
        is_group: |p0| unsafe { Tree::is_group(p0 as *mut Tree) },
        as_lookaround: |p0| unsafe { Tree::as_lookaround(p0 as *mut Tree) },
        is_lookaround: |p0| unsafe { Tree::is_lookaround(p0 as *mut Tree) },
        as_back_reference: |p0| unsafe { Tree::as_back_reference(p0 as *mut Tree) },
        is_back_reference: |p0| unsafe { Tree::is_back_reference(p0 as *mut Tree) },
        as_empty: |p0| unsafe { Tree::as_empty(p0 as *mut Tree) },
        is_empty: |p0| unsafe { Tree::is_empty(p0 as *mut Tree) },
        as_text: |p0| unsafe { Tree::as_text(p0 as *mut Tree) },
        is_text: |p0| unsafe { Tree::is_text(p0 as *mut Tree) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharacterSet {
    pub ranges: *mut ZoneList<CharacterRange>,
    pub standard_set_type: optional<i8>,
}

impl CharacterSet {
    #[inline]
    pub unsafe fn new(standard_set_type: StandardCharacterSet) -> Self {
        Self {
            ranges: std::ptr::null_mut::<ZoneList<CharacterRange>>(),
            standard_set_type: optional::<i8>::from_v_ref(standard_set_type),
        }
    }

    #[inline]
    pub unsafe fn from_character_range(ranges: *mut ZoneList<CharacterRange>) -> Self {
        Self { ranges, standard_set_type: optional::<i8>::new_2() }
    }

    #[inline]
    pub unsafe fn standard_set_type(this: *const Self) -> StandardCharacterSet {
        *optional::<i8>::value(&raw const (*this).standard_set_type)
    }

    #[inline]
    pub unsafe fn set_standard_set_type(this: *mut Self, standard_set_type: StandardCharacterSet) {
        (*this).standard_set_type = optional::<i8>::from_v_ref(standard_set_type);
    }

    #[inline]
    pub unsafe fn is_standard(self) -> bool { self.standard_set_type.base.base.base.base.base.has_value() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassRanges {
    pub base: Tree,
    pub set: CharacterSet,
    pub class_ranges_flags: Flags<u32, u32, u32>,
}

impl ClassRanges {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Tree::destroy(this as *mut Tree); }
}

/// NEGATED: The character class is negated and should match everything but
///     the specified ranges.
/// CONTAINS_SPLIT_SURROGATE: The character class contains part of a split
///     surrogate and should not be unicode-desugared (crbug.com/641091).
/// NO_CASE_FOLDING_NEEDED: If case folding is required (/i), it was already
///     performed on individual ranges and should not be applied again.
pub type ClassRangesFlag = u32;
impl ClassRanges {
    pub const NEGATED: ClassRangesFlag = 1 << 0;
    pub const CONTAINS_SPLIT_SURROGATE: ClassRangesFlag = 1 << 1;
    pub const NO_CASE_FOLDING_NEEDED: ClassRangesFlag = 1 << 2;
    pub const IS_CERTAINLY_ONE_CODE_POINT: ClassRangesFlag = 1 << 3;
    pub const IS_CERTAINLY_TWO_CODE_POINTS: ClassRangesFlag = 1 << 4;

    #[inline]
    pub unsafe fn new(standard_set_type: StandardCharacterSet) -> Self {
        let mut this = Self {
            base: Tree::new(),
            set: CharacterSet::new(standard_set_type),
            class_ranges_flags: Flags::<u32, u32, u32>::new(),
        };
        this.base.vptr = rt::table!(CLASS_RANGES_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_text_element(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 {
        if Self::is_certainly_two_code_points(this) {
            return 2;
        }
        1
    }

    /// The character class may match two code units for unicode regexps.
    /// TODO(yangguo): we should split this class for usage in TextElement, and
    ///                make max_match() dependent on the character class content.
    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 {
        if Self::is_certainly_one_code_point(this) {
            return 1;
        }
        2
    }

    /// Returns a value representing the standard character set if is_standard()
    /// returns true.
    #[inline]
    pub unsafe fn standard_type(this: *const Self) -> StandardCharacterSet {
        CharacterSet::standard_set_type(&raw const (*this).set)
    }

    #[inline]
    pub unsafe fn ranges(this: *mut Self, zone: *mut Zone) -> *mut ZoneList<CharacterRange> {
        CharacterSet::ranges(&raw mut (*this).set, zone)
    }

    #[inline]
    pub unsafe fn is_negated(this: *const Self) -> bool {
        bitand_4::<ClassRangesFlag, u32>((*this).class_ranges_flags, Self::NEGATED).to_u32() != 0
    }

    #[inline]
    pub unsafe fn contains_split_surrogate(this: *const Self) -> bool {
        bitand_4::<ClassRangesFlag, u32>((*this).class_ranges_flags, Self::CONTAINS_SPLIT_SURROGATE).to_u32() != 0
    }

    #[inline]
    pub unsafe fn no_case_folding_needed(this: *const Self) -> bool {
        bitand_4::<ClassRangesFlag, u32>((*this).class_ranges_flags, Self::NO_CASE_FOLDING_NEEDED).to_u32() != 0
    }

    #[inline]
    pub unsafe fn is_certainly_one_code_point(this: *const Self) -> bool {
        bitand_4::<ClassRangesFlag, u32>((*this).class_ranges_flags, Self::IS_CERTAINLY_ONE_CODE_POINT).to_u32() != 0
    }

    #[inline]
    pub unsafe fn is_certainly_two_code_points(this: *const Self) -> bool {
        bitand_4::<ClassRangesFlag, u32>((*this).class_ranges_flags, Self::IS_CERTAINLY_TWO_CODE_POINTS).to_u32() != 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassRangesVtable {
    pub destroy: unsafe fn(*mut ClassRanges),
    pub delete: unsafe fn(*mut ClassRanges),
    pub accept: unsafe fn(*mut ClassRanges, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub to_node_impl: unsafe fn(*mut ClassRanges, *mut Compiler, *mut Node) -> *mut Node,
    pub is_text_element: unsafe fn(*mut ClassRanges) -> bool,
    pub is_certainly_anchored_at_start: unsafe fn(*mut ClassRanges, i32) -> bool,
    pub is_certainly_anchored_at_end: unsafe fn(*mut ClassRanges, i32) -> bool,
    pub min_match: unsafe fn(*mut ClassRanges) -> i32,
    pub max_match: unsafe fn(*mut ClassRanges) -> i32,
    pub capture_registers: unsafe fn(*mut ClassRanges, *mut StackLimiter) -> Interval,
    pub append_to_text: unsafe fn(*mut ClassRanges, *mut Text, *mut Zone),
    pub as_disjunction: unsafe fn(*mut ClassRanges) -> *mut Disjunction,
    pub is_disjunction: unsafe fn(*mut ClassRanges) -> bool,
    pub as_alternative: unsafe fn(*mut ClassRanges) -> *mut Alternative,
    pub is_alternative: unsafe fn(*mut ClassRanges) -> bool,
    pub as_assertion: unsafe fn(*mut ClassRanges) -> *mut Assertion,
    pub is_assertion: unsafe fn(*mut ClassRanges) -> bool,
    pub as_class_ranges: unsafe fn(*mut ClassRanges) -> *mut ClassRanges,
    pub is_class_ranges: unsafe fn(*mut ClassRanges) -> bool,
    pub as_class_set_operand: unsafe fn(*mut ClassRanges) -> *mut ClassSetOperand,
    pub is_class_set_operand: unsafe fn(*mut ClassRanges) -> bool,
    pub as_class_set_expression: unsafe fn(*mut ClassRanges) -> *mut ClassSetExpression,
    pub is_class_set_expression: unsafe fn(*mut ClassRanges) -> bool,
    pub as_atom: unsafe fn(*mut ClassRanges) -> *mut Atom,
    pub is_atom: unsafe fn(*mut ClassRanges) -> bool,
    pub as_quantifier: unsafe fn(*mut ClassRanges) -> *mut Quantifier,
    pub is_quantifier: unsafe fn(*mut ClassRanges) -> bool,
    pub as_capture: unsafe fn(*mut ClassRanges) -> *mut Capture,
    pub is_capture: unsafe fn(*mut ClassRanges) -> bool,
    pub as_group: unsafe fn(*mut ClassRanges) -> *mut Group,
    pub is_group: unsafe fn(*mut ClassRanges) -> bool,
    pub as_lookaround: unsafe fn(*mut ClassRanges) -> *mut Lookaround,
    pub is_lookaround: unsafe fn(*mut ClassRanges) -> bool,
    pub as_back_reference: unsafe fn(*mut ClassRanges) -> *mut BackReference,
    pub is_back_reference: unsafe fn(*mut ClassRanges) -> bool,
    pub as_empty: unsafe fn(*mut ClassRanges) -> *mut Empty,
    pub is_empty: unsafe fn(*mut ClassRanges) -> bool,
    pub as_text: unsafe fn(*mut ClassRanges) -> *mut Text,
    pub is_text: unsafe fn(*mut ClassRanges) -> bool,
}

pub static CLASS_RANGES_VTABLE: rt::Const<(rt::VTable<ClassRangesVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ClassRangesVtable {
        destroy: ClassRanges::destroy,
        delete: |p0| unsafe {
            ClassRanges::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ClassRanges>());
        },
        accept: ClassRanges::accept,
        to_node_impl: ClassRanges::to_node_impl,
        is_text_element: ClassRanges::is_text_element,
        is_certainly_anchored_at_start: |p0, p1| unsafe { Tree::is_certainly_anchored_at_start(p0 as *mut Tree, p1) },
        is_certainly_anchored_at_end: |p0, p1| unsafe { Tree::is_certainly_anchored_at_end(p0 as *mut Tree, p1) },
        min_match: ClassRanges::min_match,
        max_match: ClassRanges::max_match,
        capture_registers: |p0, p1| unsafe { Tree::capture_registers(p0 as *mut Tree, p1) },
        append_to_text: ClassRanges::append_to_text,
        as_disjunction: |p0| unsafe { Tree::as_disjunction(p0 as *mut Tree) },
        is_disjunction: |p0| unsafe { Tree::is_disjunction(p0 as *mut Tree) },
        as_alternative: |p0| unsafe { Tree::as_alternative(p0 as *mut Tree) },
        is_alternative: |p0| unsafe { Tree::is_alternative(p0 as *mut Tree) },
        as_assertion: |p0| unsafe { Tree::as_assertion(p0 as *mut Tree) },
        is_assertion: |p0| unsafe { Tree::is_assertion(p0 as *mut Tree) },
        as_class_ranges: ClassRanges::as_class_ranges,
        is_class_ranges: ClassRanges::is_class_ranges,
        as_class_set_operand: |p0| unsafe { Tree::as_class_set_operand(p0 as *mut Tree) },
        is_class_set_operand: |p0| unsafe { Tree::is_class_set_operand(p0 as *mut Tree) },
        as_class_set_expression: |p0| unsafe { Tree::as_class_set_expression(p0 as *mut Tree) },
        is_class_set_expression: |p0| unsafe { Tree::is_class_set_expression(p0 as *mut Tree) },
        as_atom: |p0| unsafe { Tree::as_atom(p0 as *mut Tree) },
        is_atom: |p0| unsafe { Tree::is_atom(p0 as *mut Tree) },
        as_quantifier: |p0| unsafe { Tree::as_quantifier(p0 as *mut Tree) },
        is_quantifier: |p0| unsafe { Tree::is_quantifier(p0 as *mut Tree) },
        as_capture: |p0| unsafe { Tree::as_capture(p0 as *mut Tree) },
        is_capture: |p0| unsafe { Tree::is_capture(p0 as *mut Tree) },
        as_group: |p0| unsafe { Tree::as_group(p0 as *mut Tree) },
        is_group: |p0| unsafe { Tree::is_group(p0 as *mut Tree) },
        as_lookaround: |p0| unsafe { Tree::as_lookaround(p0 as *mut Tree) },
        is_lookaround: |p0| unsafe { Tree::is_lookaround(p0 as *mut Tree) },
        as_back_reference: |p0| unsafe { Tree::as_back_reference(p0 as *mut Tree) },
        is_back_reference: |p0| unsafe { Tree::is_back_reference(p0 as *mut Tree) },
        as_empty: |p0| unsafe { Tree::as_empty(p0 as *mut Tree) },
        is_empty: |p0| unsafe { Tree::is_empty(p0 as *mut Tree) },
        as_text: |p0| unsafe { Tree::as_text(p0 as *mut Tree) },
        is_text: |p0| unsafe { Tree::is_text(p0 as *mut Tree) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharacterClassStringLess {
    pub _empty: u8,
}

impl CharacterClassStringLess {
    #[inline]
    pub unsafe fn call(self, lhs: ConstVector<u32>, rhs: ConstVector<u32>) -> bool {
        // Longer strings first so we generate matches for the largest string
        // possible.
        if lhs.length() != rhs.length() {
            return lhs.length() > rhs.length();
        }
        for i in 0..lhs.length() {
            if *lhs.index(i as usize) != *rhs.index(i as usize) {
                return *lhs.index(i as usize) < *rhs.index(i as usize);
            }
        }
        false
    }
}

/// TODO(pthier): If we are sure we don't want to use icu::UnicodeSets
/// (performance evaluation pending), this class can be merged with ClassRanges.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassSetOperand {
    pub base: Tree,
    pub ranges: *mut ZoneList<CharacterRange>,
    pub strings: *mut CharacterClassStrings,
    pub min_match: i32,
    pub max_match: i32,
}

impl ClassSetOperand {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Tree::destroy(this as *mut Tree); }

    #[inline]
    pub unsafe fn is_text_element(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { (*this).min_match }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { (*this).max_match }

    #[inline]
    pub unsafe fn has_strings(this: *const Self) -> bool {
        !(*this).strings.is_null() && !MapTree::empty((*this).strings as *const MapTree)
    }

    #[inline]
    pub unsafe fn ranges(this: *mut Self) -> *mut ZoneList<CharacterRange> { (*this).ranges }

    #[inline]
    pub unsafe fn strings(this: *mut Self) -> *mut CharacterClassStrings { (*this).strings }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassSetOperandVtable {
    pub destroy: unsafe fn(*mut ClassSetOperand),
    pub delete: unsafe fn(*mut ClassSetOperand),
    pub accept: unsafe fn(*mut ClassSetOperand, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub to_node_impl: unsafe fn(*mut ClassSetOperand, *mut Compiler, *mut Node) -> *mut Node,
    pub is_text_element: unsafe fn(*mut ClassSetOperand) -> bool,
    pub is_certainly_anchored_at_start: unsafe fn(*mut ClassSetOperand, i32) -> bool,
    pub is_certainly_anchored_at_end: unsafe fn(*mut ClassSetOperand, i32) -> bool,
    pub min_match: unsafe fn(*mut ClassSetOperand) -> i32,
    pub max_match: unsafe fn(*mut ClassSetOperand) -> i32,
    pub capture_registers: unsafe fn(*mut ClassSetOperand, *mut StackLimiter) -> Interval,
    pub append_to_text: unsafe fn(*mut ClassSetOperand, *mut Text, *mut Zone),
    pub as_disjunction: unsafe fn(*mut ClassSetOperand) -> *mut Disjunction,
    pub is_disjunction: unsafe fn(*mut ClassSetOperand) -> bool,
    pub as_alternative: unsafe fn(*mut ClassSetOperand) -> *mut Alternative,
    pub is_alternative: unsafe fn(*mut ClassSetOperand) -> bool,
    pub as_assertion: unsafe fn(*mut ClassSetOperand) -> *mut Assertion,
    pub is_assertion: unsafe fn(*mut ClassSetOperand) -> bool,
    pub as_class_ranges: unsafe fn(*mut ClassSetOperand) -> *mut ClassRanges,
    pub is_class_ranges: unsafe fn(*mut ClassSetOperand) -> bool,
    pub as_class_set_operand: unsafe fn(*mut ClassSetOperand) -> *mut ClassSetOperand,
    pub is_class_set_operand: unsafe fn(*mut ClassSetOperand) -> bool,
    pub as_class_set_expression: unsafe fn(*mut ClassSetOperand) -> *mut ClassSetExpression,
    pub is_class_set_expression: unsafe fn(*mut ClassSetOperand) -> bool,
    pub as_atom: unsafe fn(*mut ClassSetOperand) -> *mut Atom,
    pub is_atom: unsafe fn(*mut ClassSetOperand) -> bool,
    pub as_quantifier: unsafe fn(*mut ClassSetOperand) -> *mut Quantifier,
    pub is_quantifier: unsafe fn(*mut ClassSetOperand) -> bool,
    pub as_capture: unsafe fn(*mut ClassSetOperand) -> *mut Capture,
    pub is_capture: unsafe fn(*mut ClassSetOperand) -> bool,
    pub as_group: unsafe fn(*mut ClassSetOperand) -> *mut Group,
    pub is_group: unsafe fn(*mut ClassSetOperand) -> bool,
    pub as_lookaround: unsafe fn(*mut ClassSetOperand) -> *mut Lookaround,
    pub is_lookaround: unsafe fn(*mut ClassSetOperand) -> bool,
    pub as_back_reference: unsafe fn(*mut ClassSetOperand) -> *mut BackReference,
    pub is_back_reference: unsafe fn(*mut ClassSetOperand) -> bool,
    pub as_empty: unsafe fn(*mut ClassSetOperand) -> *mut Empty,
    pub is_empty: unsafe fn(*mut ClassSetOperand) -> bool,
    pub as_text: unsafe fn(*mut ClassSetOperand) -> *mut Text,
    pub is_text: unsafe fn(*mut ClassSetOperand) -> bool,
}

pub static CLASS_SET_OPERAND_VTABLE: rt::Const<(rt::VTable<ClassSetOperandVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ClassSetOperandVtable {
        destroy: ClassSetOperand::destroy,
        delete: |p0| unsafe {
            ClassSetOperand::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ClassSetOperand>());
        },
        accept: ClassSetOperand::accept,
        to_node_impl: ClassSetOperand::to_node_impl,
        is_text_element: ClassSetOperand::is_text_element,
        is_certainly_anchored_at_start: |p0, p1| unsafe { Tree::is_certainly_anchored_at_start(p0 as *mut Tree, p1) },
        is_certainly_anchored_at_end: |p0, p1| unsafe { Tree::is_certainly_anchored_at_end(p0 as *mut Tree, p1) },
        min_match: ClassSetOperand::min_match,
        max_match: ClassSetOperand::max_match,
        capture_registers: |p0, p1| unsafe { Tree::capture_registers(p0 as *mut Tree, p1) },
        append_to_text: |p0, p1, p2| unsafe { Tree::append_to_text(p0 as *mut Tree, p1, p2) },
        as_disjunction: |p0| unsafe { Tree::as_disjunction(p0 as *mut Tree) },
        is_disjunction: |p0| unsafe { Tree::is_disjunction(p0 as *mut Tree) },
        as_alternative: |p0| unsafe { Tree::as_alternative(p0 as *mut Tree) },
        is_alternative: |p0| unsafe { Tree::is_alternative(p0 as *mut Tree) },
        as_assertion: |p0| unsafe { Tree::as_assertion(p0 as *mut Tree) },
        is_assertion: |p0| unsafe { Tree::is_assertion(p0 as *mut Tree) },
        as_class_ranges: |p0| unsafe { Tree::as_class_ranges(p0 as *mut Tree) },
        is_class_ranges: |p0| unsafe { Tree::is_class_ranges(p0 as *mut Tree) },
        as_class_set_operand: ClassSetOperand::as_class_set_operand,
        is_class_set_operand: ClassSetOperand::is_class_set_operand,
        as_class_set_expression: |p0| unsafe { Tree::as_class_set_expression(p0 as *mut Tree) },
        is_class_set_expression: |p0| unsafe { Tree::is_class_set_expression(p0 as *mut Tree) },
        as_atom: |p0| unsafe { Tree::as_atom(p0 as *mut Tree) },
        is_atom: |p0| unsafe { Tree::is_atom(p0 as *mut Tree) },
        as_quantifier: |p0| unsafe { Tree::as_quantifier(p0 as *mut Tree) },
        is_quantifier: |p0| unsafe { Tree::is_quantifier(p0 as *mut Tree) },
        as_capture: |p0| unsafe { Tree::as_capture(p0 as *mut Tree) },
        is_capture: |p0| unsafe { Tree::is_capture(p0 as *mut Tree) },
        as_group: |p0| unsafe { Tree::as_group(p0 as *mut Tree) },
        is_group: |p0| unsafe { Tree::is_group(p0 as *mut Tree) },
        as_lookaround: |p0| unsafe { Tree::as_lookaround(p0 as *mut Tree) },
        is_lookaround: |p0| unsafe { Tree::is_lookaround(p0 as *mut Tree) },
        as_back_reference: |p0| unsafe { Tree::as_back_reference(p0 as *mut Tree) },
        is_back_reference: |p0| unsafe { Tree::is_back_reference(p0 as *mut Tree) },
        as_empty: |p0| unsafe { Tree::as_empty(p0 as *mut Tree) },
        is_empty: |p0| unsafe { Tree::is_empty(p0 as *mut Tree) },
        as_text: |p0| unsafe { Tree::as_text(p0 as *mut Tree) },
        is_text: |p0| unsafe { Tree::is_text(p0 as *mut Tree) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassSetExpression {
    pub base: Tree,
    pub operation: OperationType,
    pub is_negated: bool,
    pub may_contain_strings: bool,
    pub operands: *mut ZoneList<*mut Tree>,
    pub max_match: i32,
}

impl ClassSetExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Tree::destroy(this as *mut Tree); }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OperationType {
    Union,
    Intersection,
    Subtraction,
}

impl ClassSetExpression {
    #[inline]
    pub unsafe fn is_text_element(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { 0 }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { (*this).max_match }

    #[inline]
    pub unsafe fn operation(this: *const Self) -> OperationType { (*this).operation }

    #[inline]
    pub unsafe fn is_negated(this: *const Self) -> bool { (*this).is_negated }

    #[inline]
    pub unsafe fn operands(this: *mut Self) -> *mut ZoneList<*mut Tree> { (*this).operands }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassSetExpressionVtable {
    pub destroy: unsafe fn(*mut ClassSetExpression),
    pub delete: unsafe fn(*mut ClassSetExpression),
    pub accept: unsafe fn(*mut ClassSetExpression, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub to_node_impl: unsafe fn(*mut ClassSetExpression, *mut Compiler, *mut Node) -> *mut Node,
    pub is_text_element: unsafe fn(*mut ClassSetExpression) -> bool,
    pub is_certainly_anchored_at_start: unsafe fn(*mut ClassSetExpression, i32) -> bool,
    pub is_certainly_anchored_at_end: unsafe fn(*mut ClassSetExpression, i32) -> bool,
    pub min_match: unsafe fn(*mut ClassSetExpression) -> i32,
    pub max_match: unsafe fn(*mut ClassSetExpression) -> i32,
    pub capture_registers: unsafe fn(*mut ClassSetExpression, *mut StackLimiter) -> Interval,
    pub append_to_text: unsafe fn(*mut ClassSetExpression, *mut Text, *mut Zone),
    pub as_disjunction: unsafe fn(*mut ClassSetExpression) -> *mut Disjunction,
    pub is_disjunction: unsafe fn(*mut ClassSetExpression) -> bool,
    pub as_alternative: unsafe fn(*mut ClassSetExpression) -> *mut Alternative,
    pub is_alternative: unsafe fn(*mut ClassSetExpression) -> bool,
    pub as_assertion: unsafe fn(*mut ClassSetExpression) -> *mut Assertion,
    pub is_assertion: unsafe fn(*mut ClassSetExpression) -> bool,
    pub as_class_ranges: unsafe fn(*mut ClassSetExpression) -> *mut ClassRanges,
    pub is_class_ranges: unsafe fn(*mut ClassSetExpression) -> bool,
    pub as_class_set_operand: unsafe fn(*mut ClassSetExpression) -> *mut ClassSetOperand,
    pub is_class_set_operand: unsafe fn(*mut ClassSetExpression) -> bool,
    pub as_class_set_expression: unsafe fn(*mut ClassSetExpression) -> *mut ClassSetExpression,
    pub is_class_set_expression: unsafe fn(*mut ClassSetExpression) -> bool,
    pub as_atom: unsafe fn(*mut ClassSetExpression) -> *mut Atom,
    pub is_atom: unsafe fn(*mut ClassSetExpression) -> bool,
    pub as_quantifier: unsafe fn(*mut ClassSetExpression) -> *mut Quantifier,
    pub is_quantifier: unsafe fn(*mut ClassSetExpression) -> bool,
    pub as_capture: unsafe fn(*mut ClassSetExpression) -> *mut Capture,
    pub is_capture: unsafe fn(*mut ClassSetExpression) -> bool,
    pub as_group: unsafe fn(*mut ClassSetExpression) -> *mut Group,
    pub is_group: unsafe fn(*mut ClassSetExpression) -> bool,
    pub as_lookaround: unsafe fn(*mut ClassSetExpression) -> *mut Lookaround,
    pub is_lookaround: unsafe fn(*mut ClassSetExpression) -> bool,
    pub as_back_reference: unsafe fn(*mut ClassSetExpression) -> *mut BackReference,
    pub is_back_reference: unsafe fn(*mut ClassSetExpression) -> bool,
    pub as_empty: unsafe fn(*mut ClassSetExpression) -> *mut Empty,
    pub is_empty: unsafe fn(*mut ClassSetExpression) -> bool,
    pub as_text: unsafe fn(*mut ClassSetExpression) -> *mut Text,
    pub is_text: unsafe fn(*mut ClassSetExpression) -> bool,
}

pub static CLASS_SET_EXPRESSION_VTABLE: rt::Const<(rt::VTable<ClassSetExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ClassSetExpressionVtable {
            destroy: ClassSetExpression::destroy,
            delete: |p0| unsafe {
                ClassSetExpression::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ClassSetExpression>());
            },
            accept: ClassSetExpression::accept,
            to_node_impl: ClassSetExpression::to_node_impl,
            is_text_element: ClassSetExpression::is_text_element,
            is_certainly_anchored_at_start: |p0, p1| unsafe {
                Tree::is_certainly_anchored_at_start(p0 as *mut Tree, p1)
            },
            is_certainly_anchored_at_end: |p0, p1| unsafe { Tree::is_certainly_anchored_at_end(p0 as *mut Tree, p1) },
            min_match: ClassSetExpression::min_match,
            max_match: ClassSetExpression::max_match,
            capture_registers: |p0, p1| unsafe { Tree::capture_registers(p0 as *mut Tree, p1) },
            append_to_text: |p0, p1, p2| unsafe { Tree::append_to_text(p0 as *mut Tree, p1, p2) },
            as_disjunction: |p0| unsafe { Tree::as_disjunction(p0 as *mut Tree) },
            is_disjunction: |p0| unsafe { Tree::is_disjunction(p0 as *mut Tree) },
            as_alternative: |p0| unsafe { Tree::as_alternative(p0 as *mut Tree) },
            is_alternative: |p0| unsafe { Tree::is_alternative(p0 as *mut Tree) },
            as_assertion: |p0| unsafe { Tree::as_assertion(p0 as *mut Tree) },
            is_assertion: |p0| unsafe { Tree::is_assertion(p0 as *mut Tree) },
            as_class_ranges: |p0| unsafe { Tree::as_class_ranges(p0 as *mut Tree) },
            is_class_ranges: |p0| unsafe { Tree::is_class_ranges(p0 as *mut Tree) },
            as_class_set_operand: |p0| unsafe { Tree::as_class_set_operand(p0 as *mut Tree) },
            is_class_set_operand: |p0| unsafe { Tree::is_class_set_operand(p0 as *mut Tree) },
            as_class_set_expression: ClassSetExpression::as_class_set_expression,
            is_class_set_expression: ClassSetExpression::is_class_set_expression,
            as_atom: |p0| unsafe { Tree::as_atom(p0 as *mut Tree) },
            is_atom: |p0| unsafe { Tree::is_atom(p0 as *mut Tree) },
            as_quantifier: |p0| unsafe { Tree::as_quantifier(p0 as *mut Tree) },
            is_quantifier: |p0| unsafe { Tree::is_quantifier(p0 as *mut Tree) },
            as_capture: |p0| unsafe { Tree::as_capture(p0 as *mut Tree) },
            is_capture: |p0| unsafe { Tree::is_capture(p0 as *mut Tree) },
            as_group: |p0| unsafe { Tree::as_group(p0 as *mut Tree) },
            is_group: |p0| unsafe { Tree::is_group(p0 as *mut Tree) },
            as_lookaround: |p0| unsafe { Tree::as_lookaround(p0 as *mut Tree) },
            is_lookaround: |p0| unsafe { Tree::is_lookaround(p0 as *mut Tree) },
            as_back_reference: |p0| unsafe { Tree::as_back_reference(p0 as *mut Tree) },
            is_back_reference: |p0| unsafe { Tree::is_back_reference(p0 as *mut Tree) },
            as_empty: |p0| unsafe { Tree::as_empty(p0 as *mut Tree) },
            is_empty: |p0| unsafe { Tree::is_empty(p0 as *mut Tree) },
            as_text: |p0| unsafe { Tree::as_text(p0 as *mut Tree) },
            is_text: |p0| unsafe { Tree::is_text(p0 as *mut Tree) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Atom {
    pub base: Tree,
    pub data: ConstVector<u16>,
}

impl Atom {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Tree::destroy(this as *mut Tree); }

    #[inline]
    pub unsafe fn new(data: ConstVector<u16>) -> Self {
        let mut this = Self { base: Tree::new(), data };
        this.base.vptr = rt::table!(ATOM_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_text_element(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { (*this).data.length() }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { (*this).data.length() }

    #[inline]
    pub unsafe fn data(this: *const Self) -> ConstVector<u16> { (*this).data }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).data.length() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomVtable {
    pub destroy: unsafe fn(*mut Atom),
    pub delete: unsafe fn(*mut Atom),
    pub accept: unsafe fn(*mut Atom, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub to_node_impl: unsafe fn(*mut Atom, *mut Compiler, *mut Node) -> *mut Node,
    pub is_text_element: unsafe fn(*mut Atom) -> bool,
    pub is_certainly_anchored_at_start: unsafe fn(*mut Atom, i32) -> bool,
    pub is_certainly_anchored_at_end: unsafe fn(*mut Atom, i32) -> bool,
    pub min_match: unsafe fn(*mut Atom) -> i32,
    pub max_match: unsafe fn(*mut Atom) -> i32,
    pub capture_registers: unsafe fn(*mut Atom, *mut StackLimiter) -> Interval,
    pub append_to_text: unsafe fn(*mut Atom, *mut Text, *mut Zone),
    pub as_disjunction: unsafe fn(*mut Atom) -> *mut Disjunction,
    pub is_disjunction: unsafe fn(*mut Atom) -> bool,
    pub as_alternative: unsafe fn(*mut Atom) -> *mut Alternative,
    pub is_alternative: unsafe fn(*mut Atom) -> bool,
    pub as_assertion: unsafe fn(*mut Atom) -> *mut Assertion,
    pub is_assertion: unsafe fn(*mut Atom) -> bool,
    pub as_class_ranges: unsafe fn(*mut Atom) -> *mut ClassRanges,
    pub is_class_ranges: unsafe fn(*mut Atom) -> bool,
    pub as_class_set_operand: unsafe fn(*mut Atom) -> *mut ClassSetOperand,
    pub is_class_set_operand: unsafe fn(*mut Atom) -> bool,
    pub as_class_set_expression: unsafe fn(*mut Atom) -> *mut ClassSetExpression,
    pub is_class_set_expression: unsafe fn(*mut Atom) -> bool,
    pub as_atom: unsafe fn(*mut Atom) -> *mut Atom,
    pub is_atom: unsafe fn(*mut Atom) -> bool,
    pub as_quantifier: unsafe fn(*mut Atom) -> *mut Quantifier,
    pub is_quantifier: unsafe fn(*mut Atom) -> bool,
    pub as_capture: unsafe fn(*mut Atom) -> *mut Capture,
    pub is_capture: unsafe fn(*mut Atom) -> bool,
    pub as_group: unsafe fn(*mut Atom) -> *mut Group,
    pub is_group: unsafe fn(*mut Atom) -> bool,
    pub as_lookaround: unsafe fn(*mut Atom) -> *mut Lookaround,
    pub is_lookaround: unsafe fn(*mut Atom) -> bool,
    pub as_back_reference: unsafe fn(*mut Atom) -> *mut BackReference,
    pub is_back_reference: unsafe fn(*mut Atom) -> bool,
    pub as_empty: unsafe fn(*mut Atom) -> *mut Empty,
    pub is_empty: unsafe fn(*mut Atom) -> bool,
    pub as_text: unsafe fn(*mut Atom) -> *mut Text,
    pub is_text: unsafe fn(*mut Atom) -> bool,
}

pub static ATOM_VTABLE: rt::Const<(rt::VTable<AtomVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomVtable {
        destroy: Atom::destroy,
        delete: |p0| unsafe {
            Atom::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Atom>());
        },
        accept: Atom::accept,
        to_node_impl: Atom::to_node_impl,
        is_text_element: Atom::is_text_element,
        is_certainly_anchored_at_start: |p0, p1| unsafe { Tree::is_certainly_anchored_at_start(p0 as *mut Tree, p1) },
        is_certainly_anchored_at_end: |p0, p1| unsafe { Tree::is_certainly_anchored_at_end(p0 as *mut Tree, p1) },
        min_match: Atom::min_match,
        max_match: Atom::max_match,
        capture_registers: |p0, p1| unsafe { Tree::capture_registers(p0 as *mut Tree, p1) },
        append_to_text: Atom::append_to_text,
        as_disjunction: |p0| unsafe { Tree::as_disjunction(p0 as *mut Tree) },
        is_disjunction: |p0| unsafe { Tree::is_disjunction(p0 as *mut Tree) },
        as_alternative: |p0| unsafe { Tree::as_alternative(p0 as *mut Tree) },
        is_alternative: |p0| unsafe { Tree::is_alternative(p0 as *mut Tree) },
        as_assertion: |p0| unsafe { Tree::as_assertion(p0 as *mut Tree) },
        is_assertion: |p0| unsafe { Tree::is_assertion(p0 as *mut Tree) },
        as_class_ranges: |p0| unsafe { Tree::as_class_ranges(p0 as *mut Tree) },
        is_class_ranges: |p0| unsafe { Tree::is_class_ranges(p0 as *mut Tree) },
        as_class_set_operand: |p0| unsafe { Tree::as_class_set_operand(p0 as *mut Tree) },
        is_class_set_operand: |p0| unsafe { Tree::is_class_set_operand(p0 as *mut Tree) },
        as_class_set_expression: |p0| unsafe { Tree::as_class_set_expression(p0 as *mut Tree) },
        is_class_set_expression: |p0| unsafe { Tree::is_class_set_expression(p0 as *mut Tree) },
        as_atom: Atom::as_atom,
        is_atom: Atom::is_atom,
        as_quantifier: |p0| unsafe { Tree::as_quantifier(p0 as *mut Tree) },
        is_quantifier: |p0| unsafe { Tree::is_quantifier(p0 as *mut Tree) },
        as_capture: |p0| unsafe { Tree::as_capture(p0 as *mut Tree) },
        is_capture: |p0| unsafe { Tree::is_capture(p0 as *mut Tree) },
        as_group: |p0| unsafe { Tree::as_group(p0 as *mut Tree) },
        is_group: |p0| unsafe { Tree::is_group(p0 as *mut Tree) },
        as_lookaround: |p0| unsafe { Tree::as_lookaround(p0 as *mut Tree) },
        is_lookaround: |p0| unsafe { Tree::is_lookaround(p0 as *mut Tree) },
        as_back_reference: |p0| unsafe { Tree::as_back_reference(p0 as *mut Tree) },
        is_back_reference: |p0| unsafe { Tree::is_back_reference(p0 as *mut Tree) },
        as_empty: |p0| unsafe { Tree::as_empty(p0 as *mut Tree) },
        is_empty: |p0| unsafe { Tree::is_empty(p0 as *mut Tree) },
        as_text: |p0| unsafe { Tree::as_text(p0 as *mut Tree) },
        is_text: |p0| unsafe { Tree::is_text(p0 as *mut Tree) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextElement {
    pub cp_offset: i32,
    pub text_type: TextType,
    pub tree: *mut Tree,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TextType {
    ATOM,
    CLASS_RANGES,
}

impl TextElement {
    #[inline]
    pub unsafe fn cp_offset(self) -> i32 { self.cp_offset }

    #[inline]
    pub unsafe fn set_cp_offset(this: *mut Self, cp_offset: i32) { (*this).cp_offset = cp_offset; }

    #[inline]
    pub unsafe fn text_type(self) -> TextType { self.text_type }

    #[inline]
    pub unsafe fn tree(self) -> *mut Tree { self.tree }

    #[inline]
    pub unsafe fn atom(self) -> *mut Atom { self.tree() as *mut Atom }

    #[inline]
    pub unsafe fn class_ranges(self) -> *mut ClassRanges { self.tree() as *mut ClassRanges }

    #[inline]
    pub unsafe fn new(text_type: TextType, tree: *mut Tree) -> Self { Self { cp_offset: -1, text_type, tree } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Text {
    pub base: Tree,
    pub elements: ZoneList<TextElement>,
    pub length: i32,
}

impl Text {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Tree::destroy(this as *mut Tree); }

    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        let mut this = Self { base: Tree::new(), elements: ZoneList::<TextElement>::new(2, zone), length: 0 };
        this.base.vptr = rt::table!(TEXT_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_text_element(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { (*this).length }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { (*this).length }

    #[inline]
    pub unsafe fn add_element(this: *mut Self, elm: TextElement, zone: *mut Zone) {
        ZoneList::<TextElement>::add(&raw mut (*this).elements, &raw const elm, zone);
        let v = TextElement::length(&raw const elm);
        (*this).length = (*this).length.wrapping_add(v);
    }

    #[inline]
    pub unsafe fn elements(this: *mut Self) -> *mut ZoneList<TextElement> { &raw mut (*this).elements }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextVtable {
    pub destroy: unsafe fn(*mut Text),
    pub delete: unsafe fn(*mut Text),
    pub accept: unsafe fn(*mut Text, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub to_node_impl: unsafe fn(*mut Text, *mut Compiler, *mut Node) -> *mut Node,
    pub is_text_element: unsafe fn(*mut Text) -> bool,
    pub is_certainly_anchored_at_start: unsafe fn(*mut Text, i32) -> bool,
    pub is_certainly_anchored_at_end: unsafe fn(*mut Text, i32) -> bool,
    pub min_match: unsafe fn(*mut Text) -> i32,
    pub max_match: unsafe fn(*mut Text) -> i32,
    pub capture_registers: unsafe fn(*mut Text, *mut StackLimiter) -> Interval,
    pub append_to_text: unsafe fn(*mut Text, *mut Text, *mut Zone),
    pub as_disjunction: unsafe fn(*mut Text) -> *mut Disjunction,
    pub is_disjunction: unsafe fn(*mut Text) -> bool,
    pub as_alternative: unsafe fn(*mut Text) -> *mut Alternative,
    pub is_alternative: unsafe fn(*mut Text) -> bool,
    pub as_assertion: unsafe fn(*mut Text) -> *mut Assertion,
    pub is_assertion: unsafe fn(*mut Text) -> bool,
    pub as_class_ranges: unsafe fn(*mut Text) -> *mut ClassRanges,
    pub is_class_ranges: unsafe fn(*mut Text) -> bool,
    pub as_class_set_operand: unsafe fn(*mut Text) -> *mut ClassSetOperand,
    pub is_class_set_operand: unsafe fn(*mut Text) -> bool,
    pub as_class_set_expression: unsafe fn(*mut Text) -> *mut ClassSetExpression,
    pub is_class_set_expression: unsafe fn(*mut Text) -> bool,
    pub as_atom: unsafe fn(*mut Text) -> *mut Atom,
    pub is_atom: unsafe fn(*mut Text) -> bool,
    pub as_quantifier: unsafe fn(*mut Text) -> *mut Quantifier,
    pub is_quantifier: unsafe fn(*mut Text) -> bool,
    pub as_capture: unsafe fn(*mut Text) -> *mut Capture,
    pub is_capture: unsafe fn(*mut Text) -> bool,
    pub as_group: unsafe fn(*mut Text) -> *mut Group,
    pub is_group: unsafe fn(*mut Text) -> bool,
    pub as_lookaround: unsafe fn(*mut Text) -> *mut Lookaround,
    pub is_lookaround: unsafe fn(*mut Text) -> bool,
    pub as_back_reference: unsafe fn(*mut Text) -> *mut BackReference,
    pub is_back_reference: unsafe fn(*mut Text) -> bool,
    pub as_empty: unsafe fn(*mut Text) -> *mut Empty,
    pub is_empty: unsafe fn(*mut Text) -> bool,
    pub as_text: unsafe fn(*mut Text) -> *mut Text,
    pub is_text: unsafe fn(*mut Text) -> bool,
}

pub static TEXT_VTABLE: rt::Const<(rt::VTable<TextVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TextVtable {
        destroy: Text::destroy,
        delete: |p0| unsafe {
            Text::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Text>());
        },
        accept: Text::accept,
        to_node_impl: Text::to_node_impl,
        is_text_element: Text::is_text_element,
        is_certainly_anchored_at_start: |p0, p1| unsafe { Tree::is_certainly_anchored_at_start(p0 as *mut Tree, p1) },
        is_certainly_anchored_at_end: |p0, p1| unsafe { Tree::is_certainly_anchored_at_end(p0 as *mut Tree, p1) },
        min_match: Text::min_match,
        max_match: Text::max_match,
        capture_registers: |p0, p1| unsafe { Tree::capture_registers(p0 as *mut Tree, p1) },
        append_to_text: Text::append_to_text,
        as_disjunction: |p0| unsafe { Tree::as_disjunction(p0 as *mut Tree) },
        is_disjunction: |p0| unsafe { Tree::is_disjunction(p0 as *mut Tree) },
        as_alternative: |p0| unsafe { Tree::as_alternative(p0 as *mut Tree) },
        is_alternative: |p0| unsafe { Tree::is_alternative(p0 as *mut Tree) },
        as_assertion: |p0| unsafe { Tree::as_assertion(p0 as *mut Tree) },
        is_assertion: |p0| unsafe { Tree::is_assertion(p0 as *mut Tree) },
        as_class_ranges: |p0| unsafe { Tree::as_class_ranges(p0 as *mut Tree) },
        is_class_ranges: |p0| unsafe { Tree::is_class_ranges(p0 as *mut Tree) },
        as_class_set_operand: |p0| unsafe { Tree::as_class_set_operand(p0 as *mut Tree) },
        is_class_set_operand: |p0| unsafe { Tree::is_class_set_operand(p0 as *mut Tree) },
        as_class_set_expression: |p0| unsafe { Tree::as_class_set_expression(p0 as *mut Tree) },
        is_class_set_expression: |p0| unsafe { Tree::is_class_set_expression(p0 as *mut Tree) },
        as_atom: |p0| unsafe { Tree::as_atom(p0 as *mut Tree) },
        is_atom: |p0| unsafe { Tree::is_atom(p0 as *mut Tree) },
        as_quantifier: |p0| unsafe { Tree::as_quantifier(p0 as *mut Tree) },
        is_quantifier: |p0| unsafe { Tree::is_quantifier(p0 as *mut Tree) },
        as_capture: |p0| unsafe { Tree::as_capture(p0 as *mut Tree) },
        is_capture: |p0| unsafe { Tree::is_capture(p0 as *mut Tree) },
        as_group: |p0| unsafe { Tree::as_group(p0 as *mut Tree) },
        is_group: |p0| unsafe { Tree::is_group(p0 as *mut Tree) },
        as_lookaround: |p0| unsafe { Tree::as_lookaround(p0 as *mut Tree) },
        is_lookaround: |p0| unsafe { Tree::is_lookaround(p0 as *mut Tree) },
        as_back_reference: |p0| unsafe { Tree::as_back_reference(p0 as *mut Tree) },
        is_back_reference: |p0| unsafe { Tree::is_back_reference(p0 as *mut Tree) },
        as_empty: |p0| unsafe { Tree::as_empty(p0 as *mut Tree) },
        is_empty: |p0| unsafe { Tree::is_empty(p0 as *mut Tree) },
        as_text: Text::as_text,
        is_text: Text::is_text,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Quantifier {
    pub base: Tree,
    pub body: *mut Tree,
    pub min: i32,
    pub max: i32,
    pub min_match: i32,
    pub max_match: i32,
    pub quantifier_type: QuantifierType,
    pub index: i32,
}

impl Quantifier {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Tree::destroy(this as *mut Tree); }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum QuantifierType {
    GREEDY,
    NON_GREEDY,
    POSSESSIVE,
}

impl Quantifier {
    #[inline]
    pub unsafe fn new(min: i32, max: i32, type_: QuantifierType, index: i32, body: *mut Tree) -> Self {
        let mut this =
            Self { base: Tree::new(), body, min, max, min_match: 0, max_match: 0, quantifier_type: type_, index };
        this.base.vptr = rt::table!(QUANTIFIER_VTABLE);
        if min > 0 && Tree::min_match(body) > Tree::INFINITY / min {
            this.min_match = Tree::INFINITY;
        } else {
            this.min_match = min.wrapping_mul(Tree::min_match(body));
        }
        if max > 0 && Tree::max_match(body) > Tree::INFINITY / max {
            this.max_match = Tree::INFINITY;
        } else {
            this.max_match = max.wrapping_mul(Tree::max_match(body));
        }
        this
    }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { (*this).min_match }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { (*this).max_match }

    #[inline]
    pub unsafe fn min(this: *const Self) -> i32 { (*this).min }

    #[inline]
    pub unsafe fn max(this: *const Self) -> i32 { (*this).max }

    #[inline]
    pub unsafe fn quantifier_type(this: *const Self) -> QuantifierType { (*this).quantifier_type }

    #[inline]
    pub unsafe fn index(this: *const Self) -> i32 { (*this).index }

    #[inline]
    pub unsafe fn is_greedy(this: *const Self) -> bool { matches!((*this).quantifier_type, QuantifierType::GREEDY) }

    #[inline]
    pub unsafe fn body(this: *const Self) -> *mut Tree { (*this).body }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuantifierVtable {
    pub destroy: unsafe fn(*mut Quantifier),
    pub delete: unsafe fn(*mut Quantifier),
    pub accept: unsafe fn(*mut Quantifier, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub to_node_impl: unsafe fn(*mut Quantifier, *mut Compiler, *mut Node) -> *mut Node,
    pub is_text_element: unsafe fn(*mut Quantifier) -> bool,
    pub is_certainly_anchored_at_start: unsafe fn(*mut Quantifier, i32) -> bool,
    pub is_certainly_anchored_at_end: unsafe fn(*mut Quantifier, i32) -> bool,
    pub min_match: unsafe fn(*mut Quantifier) -> i32,
    pub max_match: unsafe fn(*mut Quantifier) -> i32,
    pub capture_registers: unsafe fn(*mut Quantifier, *mut StackLimiter) -> Interval,
    pub append_to_text: unsafe fn(*mut Quantifier, *mut Text, *mut Zone),
    pub as_disjunction: unsafe fn(*mut Quantifier) -> *mut Disjunction,
    pub is_disjunction: unsafe fn(*mut Quantifier) -> bool,
    pub as_alternative: unsafe fn(*mut Quantifier) -> *mut Alternative,
    pub is_alternative: unsafe fn(*mut Quantifier) -> bool,
    pub as_assertion: unsafe fn(*mut Quantifier) -> *mut Assertion,
    pub is_assertion: unsafe fn(*mut Quantifier) -> bool,
    pub as_class_ranges: unsafe fn(*mut Quantifier) -> *mut ClassRanges,
    pub is_class_ranges: unsafe fn(*mut Quantifier) -> bool,
    pub as_class_set_operand: unsafe fn(*mut Quantifier) -> *mut ClassSetOperand,
    pub is_class_set_operand: unsafe fn(*mut Quantifier) -> bool,
    pub as_class_set_expression: unsafe fn(*mut Quantifier) -> *mut ClassSetExpression,
    pub is_class_set_expression: unsafe fn(*mut Quantifier) -> bool,
    pub as_atom: unsafe fn(*mut Quantifier) -> *mut Atom,
    pub is_atom: unsafe fn(*mut Quantifier) -> bool,
    pub as_quantifier: unsafe fn(*mut Quantifier) -> *mut Quantifier,
    pub is_quantifier: unsafe fn(*mut Quantifier) -> bool,
    pub as_capture: unsafe fn(*mut Quantifier) -> *mut Capture,
    pub is_capture: unsafe fn(*mut Quantifier) -> bool,
    pub as_group: unsafe fn(*mut Quantifier) -> *mut Group,
    pub is_group: unsafe fn(*mut Quantifier) -> bool,
    pub as_lookaround: unsafe fn(*mut Quantifier) -> *mut Lookaround,
    pub is_lookaround: unsafe fn(*mut Quantifier) -> bool,
    pub as_back_reference: unsafe fn(*mut Quantifier) -> *mut BackReference,
    pub is_back_reference: unsafe fn(*mut Quantifier) -> bool,
    pub as_empty: unsafe fn(*mut Quantifier) -> *mut Empty,
    pub is_empty: unsafe fn(*mut Quantifier) -> bool,
    pub as_text: unsafe fn(*mut Quantifier) -> *mut Text,
    pub is_text: unsafe fn(*mut Quantifier) -> bool,
}

pub static QUANTIFIER_VTABLE: rt::Const<(rt::VTable<QuantifierVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: QuantifierVtable {
        destroy: Quantifier::destroy,
        delete: |p0| unsafe {
            Quantifier::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Quantifier>());
        },
        accept: Quantifier::accept,
        to_node_impl: Quantifier::to_node_impl,
        is_text_element: |p0| unsafe { Tree::is_text_element(p0 as *mut Tree) },
        is_certainly_anchored_at_start: |p0, p1| unsafe { Tree::is_certainly_anchored_at_start(p0 as *mut Tree, p1) },
        is_certainly_anchored_at_end: |p0, p1| unsafe { Tree::is_certainly_anchored_at_end(p0 as *mut Tree, p1) },
        min_match: Quantifier::min_match,
        max_match: Quantifier::max_match,
        capture_registers: Quantifier::capture_registers,
        append_to_text: |p0, p1, p2| unsafe { Tree::append_to_text(p0 as *mut Tree, p1, p2) },
        as_disjunction: |p0| unsafe { Tree::as_disjunction(p0 as *mut Tree) },
        is_disjunction: |p0| unsafe { Tree::is_disjunction(p0 as *mut Tree) },
        as_alternative: |p0| unsafe { Tree::as_alternative(p0 as *mut Tree) },
        is_alternative: |p0| unsafe { Tree::is_alternative(p0 as *mut Tree) },
        as_assertion: |p0| unsafe { Tree::as_assertion(p0 as *mut Tree) },
        is_assertion: |p0| unsafe { Tree::is_assertion(p0 as *mut Tree) },
        as_class_ranges: |p0| unsafe { Tree::as_class_ranges(p0 as *mut Tree) },
        is_class_ranges: |p0| unsafe { Tree::is_class_ranges(p0 as *mut Tree) },
        as_class_set_operand: |p0| unsafe { Tree::as_class_set_operand(p0 as *mut Tree) },
        is_class_set_operand: |p0| unsafe { Tree::is_class_set_operand(p0 as *mut Tree) },
        as_class_set_expression: |p0| unsafe { Tree::as_class_set_expression(p0 as *mut Tree) },
        is_class_set_expression: |p0| unsafe { Tree::is_class_set_expression(p0 as *mut Tree) },
        as_atom: |p0| unsafe { Tree::as_atom(p0 as *mut Tree) },
        is_atom: |p0| unsafe { Tree::is_atom(p0 as *mut Tree) },
        as_quantifier: Quantifier::as_quantifier,
        is_quantifier: Quantifier::is_quantifier,
        as_capture: |p0| unsafe { Tree::as_capture(p0 as *mut Tree) },
        is_capture: |p0| unsafe { Tree::is_capture(p0 as *mut Tree) },
        as_group: |p0| unsafe { Tree::as_group(p0 as *mut Tree) },
        is_group: |p0| unsafe { Tree::is_group(p0 as *mut Tree) },
        as_lookaround: |p0| unsafe { Tree::as_lookaround(p0 as *mut Tree) },
        is_lookaround: |p0| unsafe { Tree::is_lookaround(p0 as *mut Tree) },
        as_back_reference: |p0| unsafe { Tree::as_back_reference(p0 as *mut Tree) },
        is_back_reference: |p0| unsafe { Tree::is_back_reference(p0 as *mut Tree) },
        as_empty: |p0| unsafe { Tree::as_empty(p0 as *mut Tree) },
        is_empty: |p0| unsafe { Tree::is_empty(p0 as *mut Tree) },
        as_text: |p0| unsafe { Tree::as_text(p0 as *mut Tree) },
        is_text: |p0| unsafe { Tree::is_text(p0 as *mut Tree) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Capture {
    pub base: Tree,
    pub body: *mut Tree,
    pub index: i32,
    pub min_match: i32,
    pub max_match: i32,
    pub name: *const ZoneVector<u16>,
    /// Set during backreference lowering; queried after lowering is complete.
    pub is_backreferenced: bool,
}

impl Capture {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Tree::destroy(this as *mut Tree); }

    #[inline]
    pub unsafe fn new(index: i32) -> Self {
        let mut this = Self {
            base: Tree::new(),
            body: std::ptr::null_mut::<Tree>(),
            index,
            min_match: 0,
            max_match: 0,
            name: std::ptr::null::<ZoneVector<u16>>(),
            is_backreferenced: false,
        };
        this.base.vptr = rt::table!(CAPTURE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { (*this).min_match }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { (*this).max_match }

    #[inline]
    pub unsafe fn body(this: *mut Self) -> *mut Tree { (*this).body }

    #[inline]
    pub unsafe fn set_body(this: *mut Self, body: *mut Tree) {
        (*this).body = body;
        (*this).min_match = Tree::min_match(body);
        (*this).max_match = Tree::max_match(body);
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> i32 { (*this).index }

    #[inline]
    pub unsafe fn is_backreferenced(this: *const Self) -> bool { (*this).is_backreferenced }

    #[inline]
    pub unsafe fn set_is_backreferenced(this: *mut Self) { (*this).is_backreferenced = true; }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const ZoneVector<u16> { (*this).name }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, name: *const ZoneVector<u16>) { (*this).name = name; }

    #[inline]
    pub unsafe fn start_register(index: i32) -> i32 { index.wrapping_mul(2) }

    #[inline]
    pub unsafe fn end_register(index: i32) -> i32 { index.wrapping_mul(2).wrapping_add(1) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaptureVtable {
    pub destroy: unsafe fn(*mut Capture),
    pub delete: unsafe fn(*mut Capture),
    pub accept: unsafe fn(*mut Capture, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub to_node_impl: unsafe fn(*mut Capture, *mut Compiler, *mut Node) -> *mut Node,
    pub is_text_element: unsafe fn(*mut Capture) -> bool,
    pub is_certainly_anchored_at_start: unsafe fn(*mut Capture, i32) -> bool,
    pub is_certainly_anchored_at_end: unsafe fn(*mut Capture, i32) -> bool,
    pub min_match: unsafe fn(*mut Capture) -> i32,
    pub max_match: unsafe fn(*mut Capture) -> i32,
    pub capture_registers: unsafe fn(*mut Capture, *mut StackLimiter) -> Interval,
    pub append_to_text: unsafe fn(*mut Capture, *mut Text, *mut Zone),
    pub as_disjunction: unsafe fn(*mut Capture) -> *mut Disjunction,
    pub is_disjunction: unsafe fn(*mut Capture) -> bool,
    pub as_alternative: unsafe fn(*mut Capture) -> *mut Alternative,
    pub is_alternative: unsafe fn(*mut Capture) -> bool,
    pub as_assertion: unsafe fn(*mut Capture) -> *mut Assertion,
    pub is_assertion: unsafe fn(*mut Capture) -> bool,
    pub as_class_ranges: unsafe fn(*mut Capture) -> *mut ClassRanges,
    pub is_class_ranges: unsafe fn(*mut Capture) -> bool,
    pub as_class_set_operand: unsafe fn(*mut Capture) -> *mut ClassSetOperand,
    pub is_class_set_operand: unsafe fn(*mut Capture) -> bool,
    pub as_class_set_expression: unsafe fn(*mut Capture) -> *mut ClassSetExpression,
    pub is_class_set_expression: unsafe fn(*mut Capture) -> bool,
    pub as_atom: unsafe fn(*mut Capture) -> *mut Atom,
    pub is_atom: unsafe fn(*mut Capture) -> bool,
    pub as_quantifier: unsafe fn(*mut Capture) -> *mut Quantifier,
    pub is_quantifier: unsafe fn(*mut Capture) -> bool,
    pub as_capture: unsafe fn(*mut Capture) -> *mut Capture,
    pub is_capture: unsafe fn(*mut Capture) -> bool,
    pub as_group: unsafe fn(*mut Capture) -> *mut Group,
    pub is_group: unsafe fn(*mut Capture) -> bool,
    pub as_lookaround: unsafe fn(*mut Capture) -> *mut Lookaround,
    pub is_lookaround: unsafe fn(*mut Capture) -> bool,
    pub as_back_reference: unsafe fn(*mut Capture) -> *mut BackReference,
    pub is_back_reference: unsafe fn(*mut Capture) -> bool,
    pub as_empty: unsafe fn(*mut Capture) -> *mut Empty,
    pub is_empty: unsafe fn(*mut Capture) -> bool,
    pub as_text: unsafe fn(*mut Capture) -> *mut Text,
    pub is_text: unsafe fn(*mut Capture) -> bool,
}

pub static CAPTURE_VTABLE: rt::Const<(rt::VTable<CaptureVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CaptureVtable {
        destroy: Capture::destroy,
        delete: |p0| unsafe {
            Capture::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Capture>());
        },
        accept: Capture::accept,
        to_node_impl: Capture::to_node_impl,
        is_text_element: |p0| unsafe { Tree::is_text_element(p0 as *mut Tree) },
        is_certainly_anchored_at_start: Capture::is_certainly_anchored_at_start,
        is_certainly_anchored_at_end: Capture::is_certainly_anchored_at_end,
        min_match: Capture::min_match,
        max_match: Capture::max_match,
        capture_registers: Capture::capture_registers,
        append_to_text: |p0, p1, p2| unsafe { Tree::append_to_text(p0 as *mut Tree, p1, p2) },
        as_disjunction: |p0| unsafe { Tree::as_disjunction(p0 as *mut Tree) },
        is_disjunction: |p0| unsafe { Tree::is_disjunction(p0 as *mut Tree) },
        as_alternative: |p0| unsafe { Tree::as_alternative(p0 as *mut Tree) },
        is_alternative: |p0| unsafe { Tree::is_alternative(p0 as *mut Tree) },
        as_assertion: |p0| unsafe { Tree::as_assertion(p0 as *mut Tree) },
        is_assertion: |p0| unsafe { Tree::is_assertion(p0 as *mut Tree) },
        as_class_ranges: |p0| unsafe { Tree::as_class_ranges(p0 as *mut Tree) },
        is_class_ranges: |p0| unsafe { Tree::is_class_ranges(p0 as *mut Tree) },
        as_class_set_operand: |p0| unsafe { Tree::as_class_set_operand(p0 as *mut Tree) },
        is_class_set_operand: |p0| unsafe { Tree::is_class_set_operand(p0 as *mut Tree) },
        as_class_set_expression: |p0| unsafe { Tree::as_class_set_expression(p0 as *mut Tree) },
        is_class_set_expression: |p0| unsafe { Tree::is_class_set_expression(p0 as *mut Tree) },
        as_atom: |p0| unsafe { Tree::as_atom(p0 as *mut Tree) },
        is_atom: |p0| unsafe { Tree::is_atom(p0 as *mut Tree) },
        as_quantifier: |p0| unsafe { Tree::as_quantifier(p0 as *mut Tree) },
        is_quantifier: |p0| unsafe { Tree::is_quantifier(p0 as *mut Tree) },
        as_capture: Capture::as_capture,
        is_capture: Capture::is_capture,
        as_group: |p0| unsafe { Tree::as_group(p0 as *mut Tree) },
        is_group: |p0| unsafe { Tree::is_group(p0 as *mut Tree) },
        as_lookaround: |p0| unsafe { Tree::as_lookaround(p0 as *mut Tree) },
        is_lookaround: |p0| unsafe { Tree::is_lookaround(p0 as *mut Tree) },
        as_back_reference: |p0| unsafe { Tree::as_back_reference(p0 as *mut Tree) },
        is_back_reference: |p0| unsafe { Tree::is_back_reference(p0 as *mut Tree) },
        as_empty: |p0| unsafe { Tree::as_empty(p0 as *mut Tree) },
        is_empty: |p0| unsafe { Tree::is_empty(p0 as *mut Tree) },
        as_text: |p0| unsafe { Tree::as_text(p0 as *mut Tree) },
        is_text: |p0| unsafe { Tree::is_text(p0 as *mut Tree) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Group {
    pub base: Tree,
    pub body: *mut Tree,
    pub flags: Flags<i32, i32, i32>,
    pub min_match: i32,
    pub max_match: i32,
}

impl Group {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Tree::destroy(this as *mut Tree); }

    #[inline]
    pub unsafe fn new(body: *mut Tree, flags: Flags<i32, i32, i32>) -> Self {
        let mut this =
            Self { base: Tree::new(), body, flags, min_match: Tree::min_match(body), max_match: Tree::max_match(body) };
        this.base.vptr = rt::table!(GROUP_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_certainly_anchored_at_start(this: *mut Self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        Tree::dyn_is_certainly_anchored_at_start((*this).body, budget - 1)
    }

    #[inline]
    pub unsafe fn is_certainly_anchored_at_end(this: *mut Self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        Tree::dyn_is_certainly_anchored_at_end((*this).body, budget - 1)
    }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { (*this).min_match }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { (*this).max_match }

    #[inline]
    pub unsafe fn body(this: *const Self) -> *mut Tree { (*this).body }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags<i32, i32, i32> { (*this).flags }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GroupVtable {
    pub destroy: unsafe fn(*mut Group),
    pub delete: unsafe fn(*mut Group),
    pub accept: unsafe fn(*mut Group, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub to_node_impl: unsafe fn(*mut Group, *mut Compiler, *mut Node) -> *mut Node,
    pub is_text_element: unsafe fn(*mut Group) -> bool,
    pub is_certainly_anchored_at_start: unsafe fn(*mut Group, i32) -> bool,
    pub is_certainly_anchored_at_end: unsafe fn(*mut Group, i32) -> bool,
    pub min_match: unsafe fn(*mut Group) -> i32,
    pub max_match: unsafe fn(*mut Group) -> i32,
    pub capture_registers: unsafe fn(*mut Group, *mut StackLimiter) -> Interval,
    pub append_to_text: unsafe fn(*mut Group, *mut Text, *mut Zone),
    pub as_disjunction: unsafe fn(*mut Group) -> *mut Disjunction,
    pub is_disjunction: unsafe fn(*mut Group) -> bool,
    pub as_alternative: unsafe fn(*mut Group) -> *mut Alternative,
    pub is_alternative: unsafe fn(*mut Group) -> bool,
    pub as_assertion: unsafe fn(*mut Group) -> *mut Assertion,
    pub is_assertion: unsafe fn(*mut Group) -> bool,
    pub as_class_ranges: unsafe fn(*mut Group) -> *mut ClassRanges,
    pub is_class_ranges: unsafe fn(*mut Group) -> bool,
    pub as_class_set_operand: unsafe fn(*mut Group) -> *mut ClassSetOperand,
    pub is_class_set_operand: unsafe fn(*mut Group) -> bool,
    pub as_class_set_expression: unsafe fn(*mut Group) -> *mut ClassSetExpression,
    pub is_class_set_expression: unsafe fn(*mut Group) -> bool,
    pub as_atom: unsafe fn(*mut Group) -> *mut Atom,
    pub is_atom: unsafe fn(*mut Group) -> bool,
    pub as_quantifier: unsafe fn(*mut Group) -> *mut Quantifier,
    pub is_quantifier: unsafe fn(*mut Group) -> bool,
    pub as_capture: unsafe fn(*mut Group) -> *mut Capture,
    pub is_capture: unsafe fn(*mut Group) -> bool,
    pub as_group: unsafe fn(*mut Group) -> *mut Group,
    pub is_group: unsafe fn(*mut Group) -> bool,
    pub as_lookaround: unsafe fn(*mut Group) -> *mut Lookaround,
    pub is_lookaround: unsafe fn(*mut Group) -> bool,
    pub as_back_reference: unsafe fn(*mut Group) -> *mut BackReference,
    pub is_back_reference: unsafe fn(*mut Group) -> bool,
    pub as_empty: unsafe fn(*mut Group) -> *mut Empty,
    pub is_empty: unsafe fn(*mut Group) -> bool,
    pub as_text: unsafe fn(*mut Group) -> *mut Text,
    pub is_text: unsafe fn(*mut Group) -> bool,
}

pub static GROUP_VTABLE: rt::Const<(rt::VTable<GroupVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GroupVtable {
        destroy: Group::destroy,
        delete: |p0| unsafe {
            Group::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Group>());
        },
        accept: Group::accept,
        to_node_impl: Group::to_node_impl,
        is_text_element: |p0| unsafe { Tree::is_text_element(p0 as *mut Tree) },
        is_certainly_anchored_at_start: Group::is_certainly_anchored_at_start,
        is_certainly_anchored_at_end: Group::is_certainly_anchored_at_end,
        min_match: Group::min_match,
        max_match: Group::max_match,
        capture_registers: Group::capture_registers,
        append_to_text: |p0, p1, p2| unsafe { Tree::append_to_text(p0 as *mut Tree, p1, p2) },
        as_disjunction: |p0| unsafe { Tree::as_disjunction(p0 as *mut Tree) },
        is_disjunction: |p0| unsafe { Tree::is_disjunction(p0 as *mut Tree) },
        as_alternative: |p0| unsafe { Tree::as_alternative(p0 as *mut Tree) },
        is_alternative: |p0| unsafe { Tree::is_alternative(p0 as *mut Tree) },
        as_assertion: |p0| unsafe { Tree::as_assertion(p0 as *mut Tree) },
        is_assertion: |p0| unsafe { Tree::is_assertion(p0 as *mut Tree) },
        as_class_ranges: |p0| unsafe { Tree::as_class_ranges(p0 as *mut Tree) },
        is_class_ranges: |p0| unsafe { Tree::is_class_ranges(p0 as *mut Tree) },
        as_class_set_operand: |p0| unsafe { Tree::as_class_set_operand(p0 as *mut Tree) },
        is_class_set_operand: |p0| unsafe { Tree::is_class_set_operand(p0 as *mut Tree) },
        as_class_set_expression: |p0| unsafe { Tree::as_class_set_expression(p0 as *mut Tree) },
        is_class_set_expression: |p0| unsafe { Tree::is_class_set_expression(p0 as *mut Tree) },
        as_atom: |p0| unsafe { Tree::as_atom(p0 as *mut Tree) },
        is_atom: |p0| unsafe { Tree::is_atom(p0 as *mut Tree) },
        as_quantifier: |p0| unsafe { Tree::as_quantifier(p0 as *mut Tree) },
        is_quantifier: |p0| unsafe { Tree::is_quantifier(p0 as *mut Tree) },
        as_capture: |p0| unsafe { Tree::as_capture(p0 as *mut Tree) },
        is_capture: |p0| unsafe { Tree::is_capture(p0 as *mut Tree) },
        as_group: Group::as_group,
        is_group: Group::is_group,
        as_lookaround: |p0| unsafe { Tree::as_lookaround(p0 as *mut Tree) },
        is_lookaround: |p0| unsafe { Tree::is_lookaround(p0 as *mut Tree) },
        as_back_reference: |p0| unsafe { Tree::as_back_reference(p0 as *mut Tree) },
        is_back_reference: |p0| unsafe { Tree::is_back_reference(p0 as *mut Tree) },
        as_empty: |p0| unsafe { Tree::as_empty(p0 as *mut Tree) },
        is_empty: |p0| unsafe { Tree::is_empty(p0 as *mut Tree) },
        as_text: |p0| unsafe { Tree::as_text(p0 as *mut Tree) },
        is_text: |p0| unsafe { Tree::is_text(p0 as *mut Tree) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lookaround {
    pub base: Tree,
    pub body: *mut Tree,
    pub is_positive: bool,
    pub capture_count: i32,
    pub capture_from: i32,
    pub type_: LookaroundType,
    pub index: i32,
}

impl Lookaround {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Tree::destroy(this as *mut Tree); }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LookaroundType {
    LOOKAHEAD,
    LOOKBEHIND,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LookaroundBuilder {
    pub is_positive: bool,
    pub on_match_success: *mut Node,
    pub on_success: *mut Node,
    pub stack_pointer_register: i32,
    pub position_register: i32,
}

impl LookaroundBuilder {
    #[inline]
    pub unsafe fn on_match_success(this: *const Self) -> *mut Node { (*this).on_match_success }
}

impl LookaroundType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::LOOKBEHIND as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Lookaround {
    #[inline]
    pub unsafe fn new(
        body: *mut Tree,
        is_positive: bool,
        capture_count: i32,
        capture_from: i32,
        type_: LookaroundType,
        index: i32,
    ) -> Self {
        let mut this = Self { base: Tree::new(), body, is_positive, capture_count, capture_from, type_, index };
        this.base.vptr = rt::table!(LOOKAROUND_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { 0 }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { 0 }

    #[inline]
    pub unsafe fn body(this: *const Self) -> *mut Tree { (*this).body }

    #[inline]
    pub unsafe fn is_positive(this: *const Self) -> bool { (*this).is_positive }

    #[inline]
    pub unsafe fn capture_count(this: *const Self) -> i32 { (*this).capture_count }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> LookaroundType { (*this).type_ }

    #[inline]
    pub unsafe fn index(this: *const Self) -> i32 { (*this).index }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LookaroundVtable {
    pub destroy: unsafe fn(*mut Lookaround),
    pub delete: unsafe fn(*mut Lookaround),
    pub accept: unsafe fn(*mut Lookaround, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub to_node_impl: unsafe fn(*mut Lookaround, *mut Compiler, *mut Node) -> *mut Node,
    pub is_text_element: unsafe fn(*mut Lookaround) -> bool,
    pub is_certainly_anchored_at_start: unsafe fn(*mut Lookaround, i32) -> bool,
    pub is_certainly_anchored_at_end: unsafe fn(*mut Lookaround, i32) -> bool,
    pub min_match: unsafe fn(*mut Lookaround) -> i32,
    pub max_match: unsafe fn(*mut Lookaround) -> i32,
    pub capture_registers: unsafe fn(*mut Lookaround, *mut StackLimiter) -> Interval,
    pub append_to_text: unsafe fn(*mut Lookaround, *mut Text, *mut Zone),
    pub as_disjunction: unsafe fn(*mut Lookaround) -> *mut Disjunction,
    pub is_disjunction: unsafe fn(*mut Lookaround) -> bool,
    pub as_alternative: unsafe fn(*mut Lookaround) -> *mut Alternative,
    pub is_alternative: unsafe fn(*mut Lookaround) -> bool,
    pub as_assertion: unsafe fn(*mut Lookaround) -> *mut Assertion,
    pub is_assertion: unsafe fn(*mut Lookaround) -> bool,
    pub as_class_ranges: unsafe fn(*mut Lookaround) -> *mut ClassRanges,
    pub is_class_ranges: unsafe fn(*mut Lookaround) -> bool,
    pub as_class_set_operand: unsafe fn(*mut Lookaround) -> *mut ClassSetOperand,
    pub is_class_set_operand: unsafe fn(*mut Lookaround) -> bool,
    pub as_class_set_expression: unsafe fn(*mut Lookaround) -> *mut ClassSetExpression,
    pub is_class_set_expression: unsafe fn(*mut Lookaround) -> bool,
    pub as_atom: unsafe fn(*mut Lookaround) -> *mut Atom,
    pub is_atom: unsafe fn(*mut Lookaround) -> bool,
    pub as_quantifier: unsafe fn(*mut Lookaround) -> *mut Quantifier,
    pub is_quantifier: unsafe fn(*mut Lookaround) -> bool,
    pub as_capture: unsafe fn(*mut Lookaround) -> *mut Capture,
    pub is_capture: unsafe fn(*mut Lookaround) -> bool,
    pub as_group: unsafe fn(*mut Lookaround) -> *mut Group,
    pub is_group: unsafe fn(*mut Lookaround) -> bool,
    pub as_lookaround: unsafe fn(*mut Lookaround) -> *mut Lookaround,
    pub is_lookaround: unsafe fn(*mut Lookaround) -> bool,
    pub as_back_reference: unsafe fn(*mut Lookaround) -> *mut BackReference,
    pub is_back_reference: unsafe fn(*mut Lookaround) -> bool,
    pub as_empty: unsafe fn(*mut Lookaround) -> *mut Empty,
    pub is_empty: unsafe fn(*mut Lookaround) -> bool,
    pub as_text: unsafe fn(*mut Lookaround) -> *mut Text,
    pub is_text: unsafe fn(*mut Lookaround) -> bool,
}

pub static LOOKAROUND_VTABLE: rt::Const<(rt::VTable<LookaroundVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LookaroundVtable {
        destroy: Lookaround::destroy,
        delete: |p0| unsafe {
            Lookaround::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Lookaround>());
        },
        accept: Lookaround::accept,
        to_node_impl: Lookaround::to_node_impl,
        is_text_element: |p0| unsafe { Tree::is_text_element(p0 as *mut Tree) },
        is_certainly_anchored_at_start: Lookaround::is_certainly_anchored_at_start,
        is_certainly_anchored_at_end: |p0, p1| unsafe { Tree::is_certainly_anchored_at_end(p0 as *mut Tree, p1) },
        min_match: Lookaround::min_match,
        max_match: Lookaround::max_match,
        capture_registers: Lookaround::capture_registers,
        append_to_text: |p0, p1, p2| unsafe { Tree::append_to_text(p0 as *mut Tree, p1, p2) },
        as_disjunction: |p0| unsafe { Tree::as_disjunction(p0 as *mut Tree) },
        is_disjunction: |p0| unsafe { Tree::is_disjunction(p0 as *mut Tree) },
        as_alternative: |p0| unsafe { Tree::as_alternative(p0 as *mut Tree) },
        is_alternative: |p0| unsafe { Tree::is_alternative(p0 as *mut Tree) },
        as_assertion: |p0| unsafe { Tree::as_assertion(p0 as *mut Tree) },
        is_assertion: |p0| unsafe { Tree::is_assertion(p0 as *mut Tree) },
        as_class_ranges: |p0| unsafe { Tree::as_class_ranges(p0 as *mut Tree) },
        is_class_ranges: |p0| unsafe { Tree::is_class_ranges(p0 as *mut Tree) },
        as_class_set_operand: |p0| unsafe { Tree::as_class_set_operand(p0 as *mut Tree) },
        is_class_set_operand: |p0| unsafe { Tree::is_class_set_operand(p0 as *mut Tree) },
        as_class_set_expression: |p0| unsafe { Tree::as_class_set_expression(p0 as *mut Tree) },
        is_class_set_expression: |p0| unsafe { Tree::is_class_set_expression(p0 as *mut Tree) },
        as_atom: |p0| unsafe { Tree::as_atom(p0 as *mut Tree) },
        is_atom: |p0| unsafe { Tree::is_atom(p0 as *mut Tree) },
        as_quantifier: |p0| unsafe { Tree::as_quantifier(p0 as *mut Tree) },
        is_quantifier: |p0| unsafe { Tree::is_quantifier(p0 as *mut Tree) },
        as_capture: |p0| unsafe { Tree::as_capture(p0 as *mut Tree) },
        is_capture: |p0| unsafe { Tree::is_capture(p0 as *mut Tree) },
        as_group: |p0| unsafe { Tree::as_group(p0 as *mut Tree) },
        is_group: |p0| unsafe { Tree::is_group(p0 as *mut Tree) },
        as_lookaround: Lookaround::as_lookaround,
        is_lookaround: Lookaround::is_lookaround,
        as_back_reference: |p0| unsafe { Tree::as_back_reference(p0 as *mut Tree) },
        is_back_reference: |p0| unsafe { Tree::is_back_reference(p0 as *mut Tree) },
        as_empty: |p0| unsafe { Tree::as_empty(p0 as *mut Tree) },
        is_empty: |p0| unsafe { Tree::is_empty(p0 as *mut Tree) },
        as_text: |p0| unsafe { Tree::as_text(p0 as *mut Tree) },
        is_text: |p0| unsafe { Tree::is_text(p0 as *mut Tree) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackReference {
    pub base: Tree,
    pub captures: ZoneList<*mut Capture>,
    pub name: *const ZoneVector<u16>,
}

impl BackReference {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Tree::destroy(this as *mut Tree); }

    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        let mut this = Self {
            base: Tree::new(),
            captures: ZoneList::<*mut Capture>::new(1, zone),
            name: std::ptr::null::<ZoneVector<u16>>(),
        };
        this.base.vptr = rt::table!(BACK_REFERENCE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn with_capture(capture: *mut Capture, zone: *mut Zone) -> Self {
        let mut this = Self {
            base: Tree::new(),
            captures: ZoneList::<*mut Capture>::new(1, zone),
            name: std::ptr::null::<ZoneVector<u16>>(),
        };
        this.base.vptr = rt::table!(BACK_REFERENCE_VTABLE);
        ZoneList::<*mut Capture>::add_2(&raw mut this.captures, capture, zone);
        this
    }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { 0 }

    /// The back reference may be recursive, e.g. /(\2)(\1)/. To avoid infinite
    /// recursion, we give up. Ignorance is bliss.
    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { Tree::INFINITY }

    #[inline]
    pub unsafe fn captures(this: *const Self) -> *const ZoneList<*mut Capture> { &raw const (*this).captures }

    #[inline]
    pub unsafe fn add_capture(this: *mut Self, capture: *mut Capture, zone: *mut Zone) {
        ZoneList::<*mut Capture>::add_2(&raw mut (*this).captures, capture, zone);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const ZoneVector<u16> { (*this).name }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, name: *const ZoneVector<u16>) { (*this).name = name; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackReferenceVtable {
    pub destroy: unsafe fn(*mut BackReference),
    pub delete: unsafe fn(*mut BackReference),
    pub accept: unsafe fn(*mut BackReference, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub to_node_impl: unsafe fn(*mut BackReference, *mut Compiler, *mut Node) -> *mut Node,
    pub is_text_element: unsafe fn(*mut BackReference) -> bool,
    pub is_certainly_anchored_at_start: unsafe fn(*mut BackReference, i32) -> bool,
    pub is_certainly_anchored_at_end: unsafe fn(*mut BackReference, i32) -> bool,
    pub min_match: unsafe fn(*mut BackReference) -> i32,
    pub max_match: unsafe fn(*mut BackReference) -> i32,
    pub capture_registers: unsafe fn(*mut BackReference, *mut StackLimiter) -> Interval,
    pub append_to_text: unsafe fn(*mut BackReference, *mut Text, *mut Zone),
    pub as_disjunction: unsafe fn(*mut BackReference) -> *mut Disjunction,
    pub is_disjunction: unsafe fn(*mut BackReference) -> bool,
    pub as_alternative: unsafe fn(*mut BackReference) -> *mut Alternative,
    pub is_alternative: unsafe fn(*mut BackReference) -> bool,
    pub as_assertion: unsafe fn(*mut BackReference) -> *mut Assertion,
    pub is_assertion: unsafe fn(*mut BackReference) -> bool,
    pub as_class_ranges: unsafe fn(*mut BackReference) -> *mut ClassRanges,
    pub is_class_ranges: unsafe fn(*mut BackReference) -> bool,
    pub as_class_set_operand: unsafe fn(*mut BackReference) -> *mut ClassSetOperand,
    pub is_class_set_operand: unsafe fn(*mut BackReference) -> bool,
    pub as_class_set_expression: unsafe fn(*mut BackReference) -> *mut ClassSetExpression,
    pub is_class_set_expression: unsafe fn(*mut BackReference) -> bool,
    pub as_atom: unsafe fn(*mut BackReference) -> *mut Atom,
    pub is_atom: unsafe fn(*mut BackReference) -> bool,
    pub as_quantifier: unsafe fn(*mut BackReference) -> *mut Quantifier,
    pub is_quantifier: unsafe fn(*mut BackReference) -> bool,
    pub as_capture: unsafe fn(*mut BackReference) -> *mut Capture,
    pub is_capture: unsafe fn(*mut BackReference) -> bool,
    pub as_group: unsafe fn(*mut BackReference) -> *mut Group,
    pub is_group: unsafe fn(*mut BackReference) -> bool,
    pub as_lookaround: unsafe fn(*mut BackReference) -> *mut Lookaround,
    pub is_lookaround: unsafe fn(*mut BackReference) -> bool,
    pub as_back_reference: unsafe fn(*mut BackReference) -> *mut BackReference,
    pub is_back_reference: unsafe fn(*mut BackReference) -> bool,
    pub as_empty: unsafe fn(*mut BackReference) -> *mut Empty,
    pub is_empty: unsafe fn(*mut BackReference) -> bool,
    pub as_text: unsafe fn(*mut BackReference) -> *mut Text,
    pub is_text: unsafe fn(*mut BackReference) -> bool,
}

pub static BACK_REFERENCE_VTABLE: rt::Const<(rt::VTable<BackReferenceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackReferenceVtable {
        destroy: BackReference::destroy,
        delete: |p0| unsafe {
            BackReference::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<BackReference>());
        },
        accept: BackReference::accept,
        to_node_impl: BackReference::to_node_impl,
        is_text_element: |p0| unsafe { Tree::is_text_element(p0 as *mut Tree) },
        is_certainly_anchored_at_start: |p0, p1| unsafe { Tree::is_certainly_anchored_at_start(p0 as *mut Tree, p1) },
        is_certainly_anchored_at_end: |p0, p1| unsafe { Tree::is_certainly_anchored_at_end(p0 as *mut Tree, p1) },
        min_match: BackReference::min_match,
        max_match: BackReference::max_match,
        capture_registers: |p0, p1| unsafe { Tree::capture_registers(p0 as *mut Tree, p1) },
        append_to_text: |p0, p1, p2| unsafe { Tree::append_to_text(p0 as *mut Tree, p1, p2) },
        as_disjunction: |p0| unsafe { Tree::as_disjunction(p0 as *mut Tree) },
        is_disjunction: |p0| unsafe { Tree::is_disjunction(p0 as *mut Tree) },
        as_alternative: |p0| unsafe { Tree::as_alternative(p0 as *mut Tree) },
        is_alternative: |p0| unsafe { Tree::is_alternative(p0 as *mut Tree) },
        as_assertion: |p0| unsafe { Tree::as_assertion(p0 as *mut Tree) },
        is_assertion: |p0| unsafe { Tree::is_assertion(p0 as *mut Tree) },
        as_class_ranges: |p0| unsafe { Tree::as_class_ranges(p0 as *mut Tree) },
        is_class_ranges: |p0| unsafe { Tree::is_class_ranges(p0 as *mut Tree) },
        as_class_set_operand: |p0| unsafe { Tree::as_class_set_operand(p0 as *mut Tree) },
        is_class_set_operand: |p0| unsafe { Tree::is_class_set_operand(p0 as *mut Tree) },
        as_class_set_expression: |p0| unsafe { Tree::as_class_set_expression(p0 as *mut Tree) },
        is_class_set_expression: |p0| unsafe { Tree::is_class_set_expression(p0 as *mut Tree) },
        as_atom: |p0| unsafe { Tree::as_atom(p0 as *mut Tree) },
        is_atom: |p0| unsafe { Tree::is_atom(p0 as *mut Tree) },
        as_quantifier: |p0| unsafe { Tree::as_quantifier(p0 as *mut Tree) },
        is_quantifier: |p0| unsafe { Tree::is_quantifier(p0 as *mut Tree) },
        as_capture: |p0| unsafe { Tree::as_capture(p0 as *mut Tree) },
        is_capture: |p0| unsafe { Tree::is_capture(p0 as *mut Tree) },
        as_group: |p0| unsafe { Tree::as_group(p0 as *mut Tree) },
        is_group: |p0| unsafe { Tree::is_group(p0 as *mut Tree) },
        as_lookaround: |p0| unsafe { Tree::as_lookaround(p0 as *mut Tree) },
        is_lookaround: |p0| unsafe { Tree::is_lookaround(p0 as *mut Tree) },
        as_back_reference: BackReference::as_back_reference,
        is_back_reference: BackReference::is_back_reference,
        as_empty: |p0| unsafe { Tree::as_empty(p0 as *mut Tree) },
        is_empty: |p0| unsafe { Tree::is_empty(p0 as *mut Tree) },
        as_text: |p0| unsafe { Tree::as_text(p0 as *mut Tree) },
        is_text: |p0| unsafe { Tree::is_text(p0 as *mut Tree) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Empty {
    pub base: Tree,
}

impl Empty {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Tree::new() };
        this.base.vptr = rt::table!(EMPTY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Tree::destroy(this as *mut Tree); }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { 0 }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyVtable {
    pub destroy: unsafe fn(*mut Empty),
    pub delete: unsafe fn(*mut Empty),
    pub accept: unsafe fn(*mut Empty, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub to_node_impl: unsafe fn(*mut Empty, *mut Compiler, *mut Node) -> *mut Node,
    pub is_text_element: unsafe fn(*mut Empty) -> bool,
    pub is_certainly_anchored_at_start: unsafe fn(*mut Empty, i32) -> bool,
    pub is_certainly_anchored_at_end: unsafe fn(*mut Empty, i32) -> bool,
    pub min_match: unsafe fn(*mut Empty) -> i32,
    pub max_match: unsafe fn(*mut Empty) -> i32,
    pub capture_registers: unsafe fn(*mut Empty, *mut StackLimiter) -> Interval,
    pub append_to_text: unsafe fn(*mut Empty, *mut Text, *mut Zone),
    pub as_disjunction: unsafe fn(*mut Empty) -> *mut Disjunction,
    pub is_disjunction: unsafe fn(*mut Empty) -> bool,
    pub as_alternative: unsafe fn(*mut Empty) -> *mut Alternative,
    pub is_alternative: unsafe fn(*mut Empty) -> bool,
    pub as_assertion: unsafe fn(*mut Empty) -> *mut Assertion,
    pub is_assertion: unsafe fn(*mut Empty) -> bool,
    pub as_class_ranges: unsafe fn(*mut Empty) -> *mut ClassRanges,
    pub is_class_ranges: unsafe fn(*mut Empty) -> bool,
    pub as_class_set_operand: unsafe fn(*mut Empty) -> *mut ClassSetOperand,
    pub is_class_set_operand: unsafe fn(*mut Empty) -> bool,
    pub as_class_set_expression: unsafe fn(*mut Empty) -> *mut ClassSetExpression,
    pub is_class_set_expression: unsafe fn(*mut Empty) -> bool,
    pub as_atom: unsafe fn(*mut Empty) -> *mut Atom,
    pub is_atom: unsafe fn(*mut Empty) -> bool,
    pub as_quantifier: unsafe fn(*mut Empty) -> *mut Quantifier,
    pub is_quantifier: unsafe fn(*mut Empty) -> bool,
    pub as_capture: unsafe fn(*mut Empty) -> *mut Capture,
    pub is_capture: unsafe fn(*mut Empty) -> bool,
    pub as_group: unsafe fn(*mut Empty) -> *mut Group,
    pub is_group: unsafe fn(*mut Empty) -> bool,
    pub as_lookaround: unsafe fn(*mut Empty) -> *mut Lookaround,
    pub is_lookaround: unsafe fn(*mut Empty) -> bool,
    pub as_back_reference: unsafe fn(*mut Empty) -> *mut BackReference,
    pub is_back_reference: unsafe fn(*mut Empty) -> bool,
    pub as_empty: unsafe fn(*mut Empty) -> *mut Empty,
    pub is_empty: unsafe fn(*mut Empty) -> bool,
    pub as_text: unsafe fn(*mut Empty) -> *mut Text,
    pub is_text: unsafe fn(*mut Empty) -> bool,
}

pub static EMPTY_VTABLE: rt::Const<(rt::VTable<EmptyVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EmptyVtable {
        destroy: Empty::destroy,
        delete: |p0| unsafe {
            Empty::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Empty>());
        },
        accept: Empty::accept,
        to_node_impl: Empty::to_node_impl,
        is_text_element: |p0| unsafe { Tree::is_text_element(p0 as *mut Tree) },
        is_certainly_anchored_at_start: |p0, p1| unsafe { Tree::is_certainly_anchored_at_start(p0 as *mut Tree, p1) },
        is_certainly_anchored_at_end: |p0, p1| unsafe { Tree::is_certainly_anchored_at_end(p0 as *mut Tree, p1) },
        min_match: Empty::min_match,
        max_match: Empty::max_match,
        capture_registers: |p0, p1| unsafe { Tree::capture_registers(p0 as *mut Tree, p1) },
        append_to_text: |p0, p1, p2| unsafe { Tree::append_to_text(p0 as *mut Tree, p1, p2) },
        as_disjunction: |p0| unsafe { Tree::as_disjunction(p0 as *mut Tree) },
        is_disjunction: |p0| unsafe { Tree::is_disjunction(p0 as *mut Tree) },
        as_alternative: |p0| unsafe { Tree::as_alternative(p0 as *mut Tree) },
        is_alternative: |p0| unsafe { Tree::is_alternative(p0 as *mut Tree) },
        as_assertion: |p0| unsafe { Tree::as_assertion(p0 as *mut Tree) },
        is_assertion: |p0| unsafe { Tree::is_assertion(p0 as *mut Tree) },
        as_class_ranges: |p0| unsafe { Tree::as_class_ranges(p0 as *mut Tree) },
        is_class_ranges: |p0| unsafe { Tree::is_class_ranges(p0 as *mut Tree) },
        as_class_set_operand: |p0| unsafe { Tree::as_class_set_operand(p0 as *mut Tree) },
        is_class_set_operand: |p0| unsafe { Tree::is_class_set_operand(p0 as *mut Tree) },
        as_class_set_expression: |p0| unsafe { Tree::as_class_set_expression(p0 as *mut Tree) },
        is_class_set_expression: |p0| unsafe { Tree::is_class_set_expression(p0 as *mut Tree) },
        as_atom: |p0| unsafe { Tree::as_atom(p0 as *mut Tree) },
        is_atom: |p0| unsafe { Tree::is_atom(p0 as *mut Tree) },
        as_quantifier: |p0| unsafe { Tree::as_quantifier(p0 as *mut Tree) },
        is_quantifier: |p0| unsafe { Tree::is_quantifier(p0 as *mut Tree) },
        as_capture: |p0| unsafe { Tree::as_capture(p0 as *mut Tree) },
        is_capture: |p0| unsafe { Tree::is_capture(p0 as *mut Tree) },
        as_group: |p0| unsafe { Tree::as_group(p0 as *mut Tree) },
        is_group: |p0| unsafe { Tree::is_group(p0 as *mut Tree) },
        as_lookaround: |p0| unsafe { Tree::as_lookaround(p0 as *mut Tree) },
        is_lookaround: |p0| unsafe { Tree::is_lookaround(p0 as *mut Tree) },
        as_back_reference: |p0| unsafe { Tree::as_back_reference(p0 as *mut Tree) },
        is_back_reference: |p0| unsafe { Tree::is_back_reference(p0 as *mut Tree) },
        as_empty: Empty::as_empty,
        is_empty: Empty::is_empty,
        as_text: |p0| unsafe { Tree::as_text(p0 as *mut Tree) },
        is_text: |p0| unsafe { Tree::is_text(p0 as *mut Tree) },
    },
},));

impl Alternative {
    pub unsafe fn accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        Visitor::visit_alternative(visitor, this, data)
    }
}

impl Assertion {
    pub unsafe fn accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        Visitor::visit_assertion(visitor, this, data)
    }
}

impl Atom {
    pub unsafe fn accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        Visitor::visit_atom(visitor, this, data)
    }
}

impl BackReference {
    pub unsafe fn accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        Visitor::visit_back_reference(visitor, this, data)
    }
}

impl Capture {
    pub unsafe fn accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        Visitor::visit_capture(visitor, this, data)
    }
}

impl ClassRanges {
    pub unsafe fn accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        Visitor::visit_class_ranges(visitor, this, data)
    }
}

impl ClassSetExpression {
    pub unsafe fn accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        Visitor::visit_class_set_expression(visitor, this, data)
    }
}

impl ClassSetOperand {
    pub unsafe fn accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        Visitor::visit_class_set_operand(visitor, this, data)
    }
}

impl Disjunction {
    pub unsafe fn accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        Visitor::visit_disjunction(visitor, this, data)
    }
}

impl Empty {
    pub unsafe fn accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        Visitor::visit_empty(visitor, this, data)
    }
}

impl Group {
    pub unsafe fn accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        Visitor::visit_group(visitor, this, data)
    }
}

impl Lookaround {
    pub unsafe fn accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        Visitor::visit_lookaround(visitor, this, data)
    }
}

impl Quantifier {
    pub unsafe fn accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        Visitor::visit_quantifier(visitor, this, data)
    }
}

impl Text {
    pub unsafe fn accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        Visitor::visit_text(visitor, this, data)
    }
}

impl Tree {
    pub unsafe fn as_alternative(this: *mut Self) -> *mut Alternative { std::ptr::null_mut::<Alternative>() }

    pub unsafe fn as_assertion(this: *mut Self) -> *mut Assertion { std::ptr::null_mut::<Assertion>() }

    pub unsafe fn as_atom(this: *mut Self) -> *mut Atom { std::ptr::null_mut::<Atom>() }

    pub unsafe fn as_back_reference(this: *mut Self) -> *mut BackReference { std::ptr::null_mut::<BackReference>() }

    pub unsafe fn as_capture(this: *mut Self) -> *mut Capture { std::ptr::null_mut::<Capture>() }

    pub unsafe fn as_class_ranges(this: *mut Self) -> *mut ClassRanges { std::ptr::null_mut::<ClassRanges>() }

    pub unsafe fn as_class_set_expression(this: *mut Self) -> *mut ClassSetExpression {
        std::ptr::null_mut::<ClassSetExpression>()
    }

    pub unsafe fn as_class_set_operand(this: *mut Self) -> *mut ClassSetOperand {
        std::ptr::null_mut::<ClassSetOperand>()
    }

    pub unsafe fn as_disjunction(this: *mut Self) -> *mut Disjunction { std::ptr::null_mut::<Disjunction>() }

    pub unsafe fn as_empty(this: *mut Self) -> *mut Empty { std::ptr::null_mut::<Empty>() }

    pub unsafe fn as_group(this: *mut Self) -> *mut Group { std::ptr::null_mut::<Group>() }

    pub unsafe fn as_lookaround(this: *mut Self) -> *mut Lookaround { std::ptr::null_mut::<Lookaround>() }

    pub unsafe fn as_quantifier(this: *mut Self) -> *mut Quantifier { std::ptr::null_mut::<Quantifier>() }

    pub unsafe fn as_text(this: *mut Self) -> *mut Text { std::ptr::null_mut::<Text>() }

    pub unsafe fn is_alternative(this: *mut Self) -> bool { false }

    pub unsafe fn is_assertion(this: *mut Self) -> bool { false }

    pub unsafe fn is_atom(this: *mut Self) -> bool { false }

    pub unsafe fn is_back_reference(this: *mut Self) -> bool { false }

    pub unsafe fn is_capture(this: *mut Self) -> bool { false }

    pub unsafe fn is_class_ranges(this: *mut Self) -> bool { false }

    pub unsafe fn is_class_set_expression(this: *mut Self) -> bool { false }

    pub unsafe fn is_class_set_operand(this: *mut Self) -> bool { false }

    pub unsafe fn is_disjunction(this: *mut Self) -> bool { false }

    pub unsafe fn is_empty(this: *mut Self) -> bool { false }

    pub unsafe fn is_group(this: *mut Self) -> bool { false }

    pub unsafe fn is_lookaround(this: *mut Self) -> bool { false }

    pub unsafe fn is_quantifier(this: *mut Self) -> bool { false }

    pub unsafe fn is_text(this: *mut Self) -> bool { false }
}

impl Alternative {
    pub unsafe fn as_alternative(this: *mut Self) -> *mut Self { this }

    pub unsafe fn is_alternative(this: *mut Self) -> bool { true }
}

impl Assertion {
    pub unsafe fn as_assertion(this: *mut Self) -> *mut Self { this }

    pub unsafe fn is_assertion(this: *mut Self) -> bool { true }
}

impl Atom {
    pub unsafe fn as_atom(this: *mut Self) -> *mut Self { this }

    pub unsafe fn is_atom(this: *mut Self) -> bool { true }
}

impl BackReference {
    pub unsafe fn as_back_reference(this: *mut Self) -> *mut Self { this }

    pub unsafe fn is_back_reference(this: *mut Self) -> bool { true }
}

impl Capture {
    pub unsafe fn as_capture(this: *mut Self) -> *mut Self { this }

    pub unsafe fn is_capture(this: *mut Self) -> bool { true }
}

impl ClassRanges {
    pub unsafe fn as_class_ranges(this: *mut Self) -> *mut Self { this }

    pub unsafe fn is_class_ranges(this: *mut Self) -> bool { true }
}

impl ClassSetExpression {
    pub unsafe fn as_class_set_expression(this: *mut Self) -> *mut Self { this }

    pub unsafe fn is_class_set_expression(this: *mut Self) -> bool { true }
}

impl ClassSetOperand {
    pub unsafe fn as_class_set_operand(this: *mut Self) -> *mut Self { this }

    pub unsafe fn is_class_set_operand(this: *mut Self) -> bool { true }
}

impl Disjunction {
    pub unsafe fn as_disjunction(this: *mut Self) -> *mut Self { this }

    pub unsafe fn is_disjunction(this: *mut Self) -> bool { true }
}

impl Empty {
    pub unsafe fn as_empty(this: *mut Self) -> *mut Self { this }

    pub unsafe fn is_empty(this: *mut Self) -> bool { true }
}

impl Group {
    pub unsafe fn as_group(this: *mut Self) -> *mut Self { this }

    pub unsafe fn is_group(this: *mut Self) -> bool { true }
}

impl Lookaround {
    pub unsafe fn as_lookaround(this: *mut Self) -> *mut Self { this }

    pub unsafe fn is_lookaround(this: *mut Self) -> bool { true }
}

impl Quantifier {
    pub unsafe fn as_quantifier(this: *mut Self) -> *mut Self { this }

    pub unsafe fn is_quantifier(this: *mut Self) -> bool { true }
}

impl Text {
    pub unsafe fn as_text(this: *mut Self) -> *mut Self { this }

    pub unsafe fn is_text(this: *mut Self) -> bool { true }
}

impl StackLimiter {
    pub unsafe fn is_overflowed(this: *mut Self) -> bool {
        if (*this).budget > 0 {
            return false;
        }
        // This can be a little slow so we don't do it until the soft budget has been
        // exhausted.
        StackLimitCheck::new(Isolate::Current()).has_overflowed()
    }
}

impl Group {
    pub unsafe fn capture_registers(this: *mut Self, limiter: *mut StackLimiter) -> Interval {
        if StackLimiter::is_overflowed(limiter) {
            return Interval::invalid();
        }
        {
            let mut t = rt::room!(StackLimiter);
            Tree::dyn_capture_registers((*this).body, {
                StackLimiter::sub(&raw mut t, limiter, 1);
                &raw mut t
            })
        }
    }
}

pub unsafe fn list_capture_registers(limiter: *mut StackLimiter, children: *mut ZoneList<*mut Tree>) -> Interval {
    if StackLimiter::is_overflowed(limiter) {
        return Interval::invalid();
    }
    let mut result = Interval::empty();
    let mut i: i32 = 0;
    while i < ZoneList::<*mut Tree>::length(children) {
        {
            let mut t = rt::room!(StackLimiter);
            result = Interval::union_(
                &raw mut result,
                Tree::dyn_capture_registers(*ZoneList::<*mut Tree>::at(children, i), {
                    StackLimiter::sub(&raw mut t, limiter, 1);
                    &raw mut t
                }),
            );
        }
        i += 1;
    }
    result
}

impl Alternative {
    pub unsafe fn capture_registers(this: *mut Self, limiter: *mut StackLimiter) -> Interval {
        let mut t = rt::room!(StackLimiter);
        StackLimiter::sub(&raw mut t, limiter, 1);
        list_capture_registers(&raw mut t, Self::nodes(this))
    }
}

impl Disjunction {
    pub unsafe fn capture_registers(this: *mut Self, limiter: *mut StackLimiter) -> Interval {
        let mut t = rt::room!(StackLimiter);
        StackLimiter::sub(&raw mut t, limiter, 1);
        list_capture_registers(&raw mut t, Self::alternatives(this))
    }
}

impl Lookaround {
    pub unsafe fn capture_registers(this: *mut Self, limiter: *mut StackLimiter) -> Interval {
        if StackLimiter::is_overflowed(limiter) {
            return Interval::invalid();
        }
        {
            let mut t = rt::room!(StackLimiter);
            Tree::dyn_capture_registers(Self::body(this), {
                StackLimiter::sub(&raw mut t, limiter, 1);
                &raw mut t
            })
        }
    }
}

impl Capture {
    pub unsafe fn capture_registers(this: *mut Self, limiter: *mut StackLimiter) -> Interval {
        if StackLimiter::is_overflowed(limiter) {
            return Interval::invalid();
        }
        let mut self_ =
            Interval::with_from(Self::start_register(Self::index(this)), Self::end_register(Self::index(this)));
        {
            let mut t = rt::room!(StackLimiter);
            Interval::union_(
                &raw mut self_,
                Tree::dyn_capture_registers(Self::body(this), {
                    StackLimiter::sub(&raw mut t, limiter, 1);
                    &raw mut t
                }),
            )
        }
    }
}

impl Quantifier {
    pub unsafe fn capture_registers(this: *mut Self, limiter: *mut StackLimiter) -> Interval {
        if StackLimiter::is_overflowed(limiter) {
            return Interval::invalid();
        }
        {
            let mut t = rt::room!(StackLimiter);
            Tree::dyn_capture_registers(Self::body(this), {
                StackLimiter::sub(&raw mut t, limiter, 1);
                &raw mut t
            })
        }
    }
}

impl Assertion {
    pub unsafe fn is_certainly_anchored_at_start(this: *mut Self, budget: i32) -> bool {
        matches!(Self::assertion_type(this), AssertionType::START_OF_INPUT)
    }

    pub unsafe fn is_certainly_anchored_at_end(this: *mut Self, budget: i32) -> bool {
        matches!(Self::assertion_type(this), AssertionType::END_OF_INPUT)
    }
}

impl Alternative {
    pub unsafe fn is_certainly_anchored_at_start(this: *mut Self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        let nodes = Self::nodes(this);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Tree>::length(nodes) {
            let node = *ZoneList::<*mut Tree>::at(nodes, i);
            if Tree::dyn_is_certainly_anchored_at_start(node, budget - 1) {
                return true;
            }
            if Tree::max_match(node) > 0 {
                return false;
            }
            i += 1;
        }
        false
    }

    pub unsafe fn is_certainly_anchored_at_end(this: *mut Self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        let nodes = Self::nodes(this);
        let mut i = ZoneList::<*mut Tree>::length(nodes).wrapping_sub(1);
        while i >= 0 {
            let node = *ZoneList::<*mut Tree>::at(nodes, i);
            if Tree::dyn_is_certainly_anchored_at_end(node, budget - 1) {
                return true;
            }
            if Tree::max_match(node) > 0 {
                return false;
            }
            i -= 1;
        }
        false
    }
}

impl Disjunction {
    pub unsafe fn is_certainly_anchored_at_start(this: *mut Self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        let alternatives = Self::alternatives(this);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Tree>::length(alternatives) {
            if !Tree::dyn_is_certainly_anchored_at_start(*ZoneList::<*mut Tree>::at(alternatives, i), budget - 1) {
                return false;
            }
            i += 1;
        }
        true
    }

    pub unsafe fn is_certainly_anchored_at_end(this: *mut Self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        let alternatives = Self::alternatives(this);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Tree>::length(alternatives) {
            if !Tree::dyn_is_certainly_anchored_at_end(*ZoneList::<*mut Tree>::at(alternatives, i), budget - 1) {
                return false;
            }
            i += 1;
        }
        true
    }
}

impl Lookaround {
    pub unsafe fn is_certainly_anchored_at_start(this: *mut Self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        Self::is_positive(this)
            && matches!(Self::type_(this), LookaroundType::LOOKAHEAD)
            && Tree::dyn_is_certainly_anchored_at_start(Self::body(this), budget - 1)
    }
}

impl Capture {
    pub unsafe fn is_certainly_anchored_at_start(this: *mut Self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        Tree::dyn_is_certainly_anchored_at_start(Self::body(this), budget - 1)
    }

    pub unsafe fn is_certainly_anchored_at_end(this: *mut Self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        Tree::dyn_is_certainly_anchored_at_end(Self::body(this), budget - 1)
    }
}

impl Disjunction {
    pub unsafe fn construct(this: *mut Self, alternatives: *mut ZoneList<*mut Tree>) {
        *(this as *mut Tree) = Tree::new();
        (*this).base.vptr = rt::table!(DISJUNCTION_VTABLE);
        (*this).alternatives = alternatives;
        let first_alternative = *ZoneList::<*mut Tree>::at(alternatives, 0);
        (*this).min_match = Tree::min_match(first_alternative);
        (*this).max_match = Tree::max_match(first_alternative);
        let mut i: i32 = 1;
        while i < ZoneList::<*mut Tree>::length(alternatives) {
            let alternative = *ZoneList::<*mut Tree>::at(alternatives, i);
            (*this).min_match = *min::<i32>(&raw const (*this).min_match, &Tree::min_match(alternative));
            (*this).max_match = *max::<i32>(&raw const (*this).max_match, &Tree::max_match(alternative));
            i += 1;
        }
    }
}

pub unsafe fn increase_by(previous: i32, increase: i32) -> i32 {
    if Tree::INFINITY.wrapping_sub(previous) < increase { Tree::INFINITY } else { previous.wrapping_add(increase) }
}

impl Alternative {
    pub unsafe fn construct(this: *mut Self, nodes: *mut ZoneList<*mut Tree>) {
        *(this as *mut Tree) = Tree::new();
        (*this).base.vptr = rt::table!(ALTERNATIVE_VTABLE);
        (*this).nodes = nodes;
        (*this).min_match = 0;
        (*this).max_match = 0;
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Tree>::length(nodes) {
            let node = *ZoneList::<*mut Tree>::at(nodes, i);
            let node_min_match = Tree::min_match(node);
            (*this).min_match = increase_by((*this).min_match, node_min_match);
            let node_max_match = Tree::max_match(node);
            (*this).max_match = increase_by((*this).max_match, node_max_match);
            i += 1;
        }
    }
}

impl ClassSetOperand {
    pub unsafe fn construct(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut CharacterClassStrings,
    ) {
        *(this as *mut Tree) = Tree::new();
        (*this).base.vptr = rt::table!(CLASS_SET_OPERAND_VTABLE);
        (*this).ranges = ranges;
        (*this).strings = strings;
        (*this).min_match = 0;
        (*this).max_match = 0;
        if !ZoneList::<CharacterRange>::is_empty(ranges) {
            (*this).min_match = 1;
            (*this).max_match = 2;
        }
        if Self::has_strings(this) {
            let mut begin = MapTree::begin_mut(strings as *mut MapTree);
            let end = MapTree::end_mut(strings as *mut MapTree);
            while map::ne::<ConstVector<u32>, *mut Tree, TreeNodeTree>(begin, end) {
                let string = *__map_iterator::<TreeIteratorTree>::deref(&raw const begin);
                (*this).min_match = *min::<i32>(&raw const (*this).min_match, &Tree::min_match(string.second));
                (*this).max_match = *max::<i32>(&raw const (*this).max_match, &Tree::max_match(string.second));
                __map_iterator::<TreeIteratorTree>::inc(&raw mut begin);
            }
        }
    }
}

impl ClassSetExpression {
    pub unsafe fn construct(
        this: *mut Self,
        op: OperationType,
        is_negated: bool,
        may_contain_strings: bool,
        operands: *mut ZoneList<*mut Tree>,
    ) {
        *(this as *mut Tree) = Tree::new();
        (*this).base.vptr = rt::table!(CLASS_SET_EXPRESSION_VTABLE);
        (*this).operation = op;
        (*this).is_negated = is_negated;
        (*this).may_contain_strings = may_contain_strings;
        (*this).operands = operands;
        if is_negated {
            // We don't know anything about max matches for negated classes.
            // As there are no strings involved, assume that we can match a unicode
            // character (2 code points).
            (*this).max_match = 2;
        } else {
            (*this).max_match = 0;
            for operand in
                rt::values(ZoneList::<*mut Tree>::begin_mut(operands), ZoneList::<*mut Tree>::end_mut(operands))
            {
                (*this).max_match = *max::<i32>(&raw const (*this).max_match, &Tree::max_match(operand));
            }
        }
    }

    /// Create an empty class set expression (matches everything if |is_negated|,
    /// nothing otherwise).
    pub unsafe fn empty(zone: *mut Zone, is_negated: bool) -> *mut Self {
        let ranges = Zone::make::<ZoneList<CharacterRange>>(zone, ZoneList::<CharacterRange>::new(0, zone));
        let op = Zone::make_class_set_operand(zone, ranges, std::ptr::null_mut::<CharacterClassStrings>());
        let operands = Zone::make::<ZoneList<*mut Tree>>(zone, ZoneList::<*mut Tree>::new(1, zone));
        ZoneList::<*mut Tree>::add_2(operands, op as *mut Tree, zone);
        Zone::make_class_set_expression(zone, OperationType::Union, is_negated, false, operands)
    }
}

impl Text {
    pub unsafe fn starts_with_atom(this: *const Self) -> bool {
        if ZoneList::<TextElement>::length(&raw const (*this).elements) == 0 {
            return false;
        }
        matches!((*ZoneList::<TextElement>::at(&raw const (*this).elements, 0)).text_type(), TextType::ATOM)
    }

    pub unsafe fn first_atom(this: *const Self) -> *mut Atom {
        (*ZoneList::<TextElement>::at(&raw const (*this).elements, 0)).atom()
    }
}

impl ClassRanges {
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        ranges: *mut ZoneList<CharacterRange>,
        class_ranges_flags: Flags<u32, u32, u32>,
    ) {
        *(this as *mut Tree) = Tree::new();
        (*this).base.vptr = rt::table!(CLASS_RANGES_VTABLE);
        (*this).set = CharacterSet::from_character_range(ranges);
        (*this).class_ranges_flags = class_ranges_flags;
        // Convert the empty set of ranges to the negated everything() range.
        if ZoneList::<CharacterRange>::is_empty(ranges) {
            ZoneList::<CharacterRange>::add(ranges, &CharacterRange::everything(), zone);
            Flags::<u32, u32, u32>::bitxor_assign_2(&raw mut (*this).class_ranges_flags, Self::NEGATED);
        }
        if !Self::is_negated(this) && !Self::is_certainly_two_code_points(this) && Self::no_case_folding_needed(this) {
            // Perhaps we can detect that it is always two code points.
            let mut found_basic_plane = false;
            for i in 0..ZoneList::<CharacterRange>::length(ranges) {
                if (*ZoneList::<CharacterRange>::at(ranges, i)).from() < 0x10000 {
                    found_basic_plane = true;
                    break;
                }
            }
            if !found_basic_plane {
                Flags::<u32, u32, u32>::bitor_assign(
                    &raw mut (*this).class_ranges_flags,
                    Self::IS_CERTAINLY_TWO_CODE_POINTS,
                );
            }
        }
    }
}
