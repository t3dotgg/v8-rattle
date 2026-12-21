// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-ast.cc, src/regexp/regexp-ast.h

use std::ptr;
use crate::include::v8_maybe::New;
use crate::lib::map;
use crate::lib::algorithm::{max, min};
use crate::lib::map::MapTree;
use crate::lib::optional::optional_2;
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::vector::Vector;
use crate::src::common::globals::MAX_INT;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::regexp::regexp_compiler::Compiler;
use crate::src::regexp::regexp_nodes::Node;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{CharacterClassStrings, ZoneVector};
use crate::src::zone::zone_list::ZoneList;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Visitor {
    pub vptr: Ptr<rt::Table>,
}

impl Visitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(VISITOR_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn visit_alternative(&self, p1: Ptr<Alternative>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<VisitorVtable>>()).visit_alternative)(self.p().raw(), p1.raw(), data.raw()))
    }

    #[inline(always)]
    pub unsafe fn visit_assertion(&self, p1: Ptr<Assertion>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<VisitorVtable>>()).visit_assertion)(self.p().raw(), p1.raw(), data.raw()))
    }

    #[inline(always)]
    pub unsafe fn visit_atom(&self, p1: Ptr<Atom>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<VisitorVtable>>()).visit_atom)(self.p().raw(), p1.raw(), data.raw()))
    }

    #[inline(always)]
    pub unsafe fn visit_back_reference(&self, p1: Ptr<BackReference>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<VisitorVtable>>()).visit_back_reference)(self.p().raw(), p1.raw(), data.raw()))
    }

    #[inline(always)]
    pub unsafe fn visit_capture(&self, p1: Ptr<Capture>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<VisitorVtable>>()).visit_capture)(self.p().raw(), p1.raw(), data.raw()))
    }

    #[inline(always)]
    pub unsafe fn visit_class_ranges(&self, p1: Ptr<ClassRanges>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<VisitorVtable>>()).visit_class_ranges)(self.p().raw(), p1.raw(), data.raw()))
    }

    #[inline(always)]
    pub unsafe fn visit_class_set_expression(
        &self,
        p1: Ptr<ClassSetExpression>,
        data: Ptr<rt::c_void>,
    ) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<VisitorVtable>>()).visit_class_set_expression)(
            self.p().raw(),
            p1.raw(),
            data.raw(),
        ))
    }

    #[inline(always)]
    pub unsafe fn visit_class_set_operand(&self, p1: Ptr<ClassSetOperand>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<VisitorVtable>>()).visit_class_set_operand)(
            self.p().raw(),
            p1.raw(),
            data.raw(),
        ))
    }

    #[inline(always)]
    pub unsafe fn visit_disjunction(&self, p1: Ptr<Disjunction>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<VisitorVtable>>()).visit_disjunction)(self.p().raw(), p1.raw(), data.raw()))
    }

    #[inline(always)]
    pub unsafe fn visit_empty(&self, p1: Ptr<Empty>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<VisitorVtable>>()).visit_empty)(self.p().raw(), p1.raw(), data.raw()))
    }

    #[inline(always)]
    pub unsafe fn visit_group(&self, p1: Ptr<Group>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<VisitorVtable>>()).visit_group)(self.p().raw(), p1.raw(), data.raw()))
    }

    #[inline(always)]
    pub unsafe fn visit_lookaround(&self, p1: Ptr<Lookaround>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<VisitorVtable>>()).visit_lookaround)(self.p().raw(), p1.raw(), data.raw()))
    }

    #[inline(always)]
    pub unsafe fn visit_quantifier(&self, p1: Ptr<Quantifier>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<VisitorVtable>>()).visit_quantifier)(self.p().raw(), p1.raw(), data.raw()))
    }

    #[inline(always)]
    pub unsafe fn visit_text(&self, p1: Ptr<Text>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<VisitorVtable>>()).visit_text)(self.p().raw(), p1.raw(), data.raw()))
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
    type_info: ptr::null(),
    slots: VisitorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub unsafe fn union_(&self, that: Self) -> Self {
        if !self.is_valid() {
            return *self;
        }
        if !that.is_valid() {
            return that;
        }
        if that.from == Self::NONE {
            return *self;
        }
        if self.from == Self::NONE {
            return that;
        }
        Self::with_from(self.from.min(that.from), self.to.max(that.to))
    }

    #[inline]
    pub unsafe fn empty() -> Self { Self::new() }

    #[inline]
    pub unsafe fn invalid() -> Self { Self::with_from(Self::INVALID, Self::INVALID) }

    #[inline]
    // DCHECK(is_valid());
    pub unsafe fn contains(self, value: i32) -> bool { self.from <= value && value <= self.to }

    #[inline]
    // DCHECK(is_valid());
    pub unsafe fn is_empty(self) -> bool { self.from == Self::NONE }

    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.from != Self::INVALID }

    #[inline]
    // DCHECK(is_valid());
    pub unsafe fn from(self) -> i32 { self.from }

    #[inline]
    // DCHECK(is_valid());
    pub unsafe fn to(self) -> i32 { self.to }

    #[inline]
    // DCHECK(is_valid());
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
    // DCHECK(0 <= from && to <= MAX_CODE_POINT);
    // DCHECK(static_cast<uint32_t>(from) <= static_cast<uint32_t>(to));
    pub unsafe fn range(from: u32, to: u32) -> Self { Self::with_from(from, to) }

    #[inline]
    pub unsafe fn everything() -> Self { Self::with_from(0, Self::MAX_CODE_POINT as u32) }

    #[inline]
    pub unsafe fn list(zone: Ptr<Zone>, range: Self) -> Ptr<ZoneList<Self>> {
        let list = zone.make(ZoneList::<Self>::new(1, zone));
        (*list).add(range.p(), zone);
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
    pub unsafe fn sub(&self, ret: Ptr<Self>, value: i32) { *ret.m() = Self::new(self.budget.wrapping_sub(value)); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tree {
    pub vptr: Ptr<rt::Table>,
}

impl Tree {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(TREE_VTABLE)) } }

    pub const INFINITY: i32 = MAX_INT;

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn accept(&self, visitor: Ptr<Visitor>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<TreeVtable>>()).accept)(self.p().raw(), visitor.raw(), data.raw()))
    }

    #[inline(always)]
    pub unsafe fn to_node_impl(&self, compiler: Ptr<Compiler>, on_success: Ptr<Node>) -> Ptr<Node> {
        Ptr::new(((*self.p().cast::<Ptr<TreeVtable>>()).to_node_impl)(self.p().raw(), compiler.raw(), on_success.raw()))
    }

    #[inline(always)]
    pub unsafe fn dyn_is_text_element(&self) -> bool {
        ((*self.p().cast::<Ptr<TreeVtable>>()).is_text_element)(self.p().raw())
    }

    #[inline]
    pub unsafe fn is_text_element(&self) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_is_certainly_anchored_at_start(&self, budget: i32) -> bool {
        ((*self.p().cast::<Ptr<TreeVtable>>()).is_certainly_anchored_at_start)(self.p().raw(), budget)
    }

    #[inline]
    pub unsafe fn is_certainly_anchored_at_start(&self, budget: i32) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_is_certainly_anchored_at_end(&self, budget: i32) -> bool {
        ((*self.p().cast::<Ptr<TreeVtable>>()).is_certainly_anchored_at_end)(self.p().raw(), budget)
    }

    #[inline]
    pub unsafe fn is_certainly_anchored_at_end(&self, budget: i32) -> bool { false }

    #[inline(always)]
    pub unsafe fn min_match(&self) -> i32 { ((*self.p().cast::<Ptr<TreeVtable>>()).min_match)(self.p().raw()) }

    #[inline(always)]
    pub unsafe fn max_match(&self) -> i32 { ((*self.p().cast::<Ptr<TreeVtable>>()).max_match)(self.p().raw()) }

    #[inline(always)]
    pub unsafe fn dyn_capture_registers(&self, limiter: Ptr<StackLimiter>) -> Interval {
        ((*self.p().cast::<Ptr<TreeVtable>>()).capture_registers)(self.p().raw(), limiter.raw())
    }

    /// Returns the interval of registers used for captures within this
    /// expression.
    #[inline]
    pub unsafe fn capture_registers(&self, limiter: Ptr<StackLimiter>) -> Interval { Interval::empty() }

    #[inline(always)]
    pub unsafe fn dyn_append_to_text(&self, text: Ptr<Text>, zone: Ptr<Zone>) {
        ((*self.p().cast::<Ptr<TreeVtable>>()).append_to_text)(self.p().raw(), text.raw(), zone.raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_as_alternative(&self) -> Ptr<Alternative> {
        Ptr::new(((*self.p().cast::<Ptr<TreeVtable>>()).as_alternative)(self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn dyn_as_assertion(&self) -> Ptr<Assertion> {
        Ptr::new(((*self.p().cast::<Ptr<TreeVtable>>()).as_assertion)(self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn dyn_as_atom(&self) -> Ptr<Atom> {
        Ptr::new(((*self.p().cast::<Ptr<TreeVtable>>()).as_atom)(self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn dyn_as_class_ranges(&self) -> Ptr<ClassRanges> {
        Ptr::new(((*self.p().cast::<Ptr<TreeVtable>>()).as_class_ranges)(self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn dyn_as_class_set_expression(&self) -> Ptr<ClassSetExpression> {
        Ptr::new(((*self.p().cast::<Ptr<TreeVtable>>()).as_class_set_expression)(self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn dyn_as_class_set_operand(&self) -> Ptr<ClassSetOperand> {
        Ptr::new(((*self.p().cast::<Ptr<TreeVtable>>()).as_class_set_operand)(self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn dyn_as_group(&self) -> Ptr<Group> {
        Ptr::new(((*self.p().cast::<Ptr<TreeVtable>>()).as_group)(self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn dyn_as_lookaround(&self) -> Ptr<Lookaround> {
        Ptr::new(((*self.p().cast::<Ptr<TreeVtable>>()).as_lookaround)(self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn dyn_as_text(&self) -> Ptr<Text> {
        Ptr::new(((*self.p().cast::<Ptr<TreeVtable>>()).as_text)(self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn dyn_is_alternative(&self) -> bool {
        ((*self.p().cast::<Ptr<TreeVtable>>()).is_alternative)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_is_assertion(&self) -> bool {
        ((*self.p().cast::<Ptr<TreeVtable>>()).is_assertion)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_is_atom(&self) -> bool { ((*self.p().cast::<Ptr<TreeVtable>>()).is_atom)(self.p().raw()) }

    #[inline(always)]
    pub unsafe fn dyn_is_class_ranges(&self) -> bool {
        ((*self.p().cast::<Ptr<TreeVtable>>()).is_class_ranges)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_is_class_set_operand(&self) -> bool {
        ((*self.p().cast::<Ptr<TreeVtable>>()).is_class_set_operand)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_is_empty(&self) -> bool { ((*self.p().cast::<Ptr<TreeVtable>>()).is_empty)(self.p().raw()) }

    #[inline(always)]
    pub unsafe fn dyn_is_group(&self) -> bool { ((*self.p().cast::<Ptr<TreeVtable>>()).is_group)(self.p().raw()) }

    #[inline(always)]
    pub unsafe fn dyn_is_lookaround(&self) -> bool {
        ((*self.p().cast::<Ptr<TreeVtable>>()).is_lookaround)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_is_text(&self) -> bool { ((*self.p().cast::<Ptr<TreeVtable>>()).is_text)(self.p().raw()) }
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
    type_info: ptr::null(),
    slots: TreeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Tree>());
        },
        accept: |p0, p1, p2| rt::pure_virtual(),
        to_node_impl: |p0, p1, p2| rt::pure_virtual(),
        is_text_element: |p0| unsafe { (*p0).is_text_element() },
        is_certainly_anchored_at_start: |p0, p1| unsafe { (*p0).is_certainly_anchored_at_start(p1) },
        is_certainly_anchored_at_end: |p0, p1| unsafe { (*p0).is_certainly_anchored_at_end(p1) },
        min_match: |p0| rt::pure_virtual(),
        max_match: |p0| rt::pure_virtual(),
        capture_registers: |p0, p1| unsafe { (*p0).capture_registers(Ptr::new(p1)) },
        append_to_text: |p0, p1, p2| unsafe { (*p0).append_to_text(Ptr::new(p1), Ptr::new(p2)) },
        as_disjunction: |p0| unsafe {
            let p_ = (*p0).as_disjunction();
            p_.raw()
        },
        is_disjunction: |p0| unsafe { (*p0).is_disjunction() },
        as_alternative: |p0| unsafe {
            let p_ = (*p0).as_alternative();
            p_.raw()
        },
        is_alternative: |p0| unsafe { (*p0).is_alternative() },
        as_assertion: |p0| unsafe {
            let p_ = (*p0).as_assertion();
            p_.raw()
        },
        is_assertion: |p0| unsafe { (*p0).is_assertion() },
        as_class_ranges: |p0| unsafe {
            let p_ = (*p0).as_class_ranges();
            p_.raw()
        },
        is_class_ranges: |p0| unsafe { (*p0).is_class_ranges() },
        as_class_set_operand: |p0| unsafe {
            let p_ = (*p0).as_class_set_operand();
            p_.raw()
        },
        is_class_set_operand: |p0| unsafe { (*p0).is_class_set_operand() },
        as_class_set_expression: |p0| unsafe {
            let p_ = (*p0).as_class_set_expression();
            p_.raw()
        },
        is_class_set_expression: |p0| unsafe { (*p0).is_class_set_expression() },
        as_atom: |p0| unsafe {
            let p_ = (*p0).as_atom();
            p_.raw()
        },
        is_atom: |p0| unsafe { (*p0).is_atom() },
        as_quantifier: |p0| unsafe {
            let p_ = (*p0).as_quantifier();
            p_.raw()
        },
        is_quantifier: |p0| unsafe { (*p0).is_quantifier() },
        as_capture: |p0| unsafe {
            let p_ = (*p0).as_capture();
            p_.raw()
        },
        is_capture: |p0| unsafe { (*p0).is_capture() },
        as_group: |p0| unsafe {
            let p_ = (*p0).as_group();
            p_.raw()
        },
        is_group: |p0| unsafe { (*p0).is_group() },
        as_lookaround: |p0| unsafe {
            let p_ = (*p0).as_lookaround();
            p_.raw()
        },
        is_lookaround: |p0| unsafe { (*p0).is_lookaround() },
        as_back_reference: |p0| unsafe {
            let p_ = (*p0).as_back_reference();
            p_.raw()
        },
        is_back_reference: |p0| unsafe { (*p0).is_back_reference() },
        as_empty: |p0| unsafe {
            let p_ = (*p0).as_empty();
            p_.raw()
        },
        is_empty: |p0| unsafe { (*p0).is_empty() },
        as_text: |p0| unsafe {
            let p_ = (*p0).as_text();
            p_.raw()
        },
        is_text: |p0| unsafe { (*p0).is_text() },
    },
},));

rt::derives!(Tree as ZoneObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Disjunction {
    pub base: Tree,
    pub alternatives: Ptr<ZoneList<Ptr<Tree>>>,
    pub min_match: i32,
    pub max_match: i32,
}

rt::derives!(Disjunction, base: Tree);

impl Disjunction {
    #[inline]
    pub unsafe fn destroy(&self) { Tree::destroy(self); }

    #[inline]
    pub unsafe fn min_match(&self) -> i32 { self.min_match }

    #[inline]
    pub unsafe fn max_match(&self) -> i32 { self.max_match }

    #[inline]
    pub unsafe fn alternatives(&self) -> Ptr<ZoneList<Ptr<Tree>>> { self.alternatives }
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
    type_info: ptr::null(),
    slots: DisjunctionVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Disjunction>());
        },
        accept: |p0, p1, p2| unsafe { (*p0).accept(Ptr::new(p1), Ptr::new(p2)).raw() },
        to_node_impl: |p0, p1, p2| unsafe {
            let p_ = (*p0).to_node_impl(Ptr::new(p1), Ptr::new(p2));
            p_.raw()
        },
        is_text_element: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text_element() },
        is_certainly_anchored_at_start: |p0, p1| unsafe { (*p0).is_certainly_anchored_at_start(p1) },
        is_certainly_anchored_at_end: |p0, p1| unsafe { (*p0).is_certainly_anchored_at_end(p1) },
        min_match: |p0| unsafe { (*p0).min_match() },
        max_match: |p0| unsafe { (*p0).max_match() },
        capture_registers: |p0, p1| unsafe { (*p0).capture_registers(Ptr::new(p1)) },
        append_to_text: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Tree).append_to_text(Ptr::new(p1), Ptr::new(p2)) },
        as_disjunction: |p0| unsafe {
            let p_ = (*p0).as_disjunction();
            p_.raw()
        },
        is_disjunction: |p0| unsafe { (*p0).is_disjunction() },
        as_alternative: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_alternative();
            p_.raw()
        },
        is_alternative: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_alternative() },
        as_assertion: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_assertion();
            p_.raw()
        },
        is_assertion: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_assertion() },
        as_class_ranges: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_ranges();
            p_.raw()
        },
        is_class_ranges: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_ranges() },
        as_class_set_operand: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_operand();
            p_.raw()
        },
        is_class_set_operand: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_operand() },
        as_class_set_expression: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_expression();
            p_.raw()
        },
        is_class_set_expression: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_expression() },
        as_atom: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_atom();
            p_.raw()
        },
        is_atom: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_atom() },
        as_quantifier: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_quantifier();
            p_.raw()
        },
        is_quantifier: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_quantifier() },
        as_capture: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_capture();
            p_.raw()
        },
        is_capture: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_capture() },
        as_group: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_group();
            p_.raw()
        },
        is_group: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_group() },
        as_lookaround: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_lookaround();
            p_.raw()
        },
        is_lookaround: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_lookaround() },
        as_back_reference: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_back_reference();
            p_.raw()
        },
        is_back_reference: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_back_reference() },
        as_empty: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_empty();
            p_.raw()
        },
        is_empty: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_empty() },
        as_text: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_text();
            p_.raw()
        },
        is_text: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Alternative {
    pub base: Tree,
    pub nodes: Ptr<ZoneList<Ptr<Tree>>>,
    pub min_match: i32,
    pub max_match: i32,
}

rt::derives!(Alternative, base: Tree);

impl Alternative {
    #[inline]
    pub unsafe fn destroy(&self) { Tree::destroy(self); }

    #[inline]
    pub unsafe fn min_match(&self) -> i32 { self.min_match }

    #[inline]
    pub unsafe fn max_match(&self) -> i32 { self.max_match }

    #[inline]
    pub unsafe fn nodes(&self) -> Ptr<ZoneList<Ptr<Tree>>> { self.nodes }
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
    type_info: ptr::null(),
    slots: AlternativeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Alternative>());
        },
        accept: |p0, p1, p2| unsafe { (*p0).accept(Ptr::new(p1), Ptr::new(p2)).raw() },
        to_node_impl: |p0, p1, p2| unsafe {
            let p_ = (*p0).to_node_impl(Ptr::new(p1), Ptr::new(p2));
            p_.raw()
        },
        is_text_element: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text_element() },
        is_certainly_anchored_at_start: |p0, p1| unsafe { (*p0).is_certainly_anchored_at_start(p1) },
        is_certainly_anchored_at_end: |p0, p1| unsafe { (*p0).is_certainly_anchored_at_end(p1) },
        min_match: |p0| unsafe { (*p0).min_match() },
        max_match: |p0| unsafe { (*p0).max_match() },
        capture_registers: |p0, p1| unsafe { (*p0).capture_registers(Ptr::new(p1)) },
        append_to_text: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Tree).append_to_text(Ptr::new(p1), Ptr::new(p2)) },
        as_disjunction: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_disjunction();
            p_.raw()
        },
        is_disjunction: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_disjunction() },
        as_alternative: |p0| unsafe {
            let p_ = (*p0).as_alternative();
            p_.raw()
        },
        is_alternative: |p0| unsafe { (*p0).is_alternative() },
        as_assertion: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_assertion();
            p_.raw()
        },
        is_assertion: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_assertion() },
        as_class_ranges: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_ranges();
            p_.raw()
        },
        is_class_ranges: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_ranges() },
        as_class_set_operand: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_operand();
            p_.raw()
        },
        is_class_set_operand: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_operand() },
        as_class_set_expression: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_expression();
            p_.raw()
        },
        is_class_set_expression: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_expression() },
        as_atom: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_atom();
            p_.raw()
        },
        is_atom: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_atom() },
        as_quantifier: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_quantifier();
            p_.raw()
        },
        is_quantifier: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_quantifier() },
        as_capture: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_capture();
            p_.raw()
        },
        is_capture: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_capture() },
        as_group: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_group();
            p_.raw()
        },
        is_group: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_group() },
        as_lookaround: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_lookaround();
            p_.raw()
        },
        is_lookaround: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_lookaround() },
        as_back_reference: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_back_reference();
            p_.raw()
        },
        is_back_reference: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_back_reference() },
        as_empty: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_empty();
            p_.raw()
        },
        is_empty: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_empty() },
        as_text: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_text();
            p_.raw()
        },
        is_text: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Assertion {
    pub base: Tree,
    pub assertion_type: AssertionType,
}

rt::derives!(Assertion, base: Tree);

impl Assertion {
    #[inline]
    pub unsafe fn destroy(&self) { Tree::destroy(self); }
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
        this.vptr = Ptr::new(rt::table!(ASSERTION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn min_match(&self) -> i32 { 0 }

    #[inline]
    pub unsafe fn max_match(&self) -> i32 { 0 }

    #[inline]
    pub unsafe fn assertion_type(&self) -> AssertionType { self.assertion_type }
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
    type_info: ptr::null(),
    slots: AssertionVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Assertion>());
        },
        accept: |p0, p1, p2| unsafe { (*p0).accept(Ptr::new(p1), Ptr::new(p2)).raw() },
        to_node_impl: |p0, p1, p2| unsafe {
            let p_ = (*p0).to_node_impl(Ptr::new(p1), Ptr::new(p2));
            p_.raw()
        },
        is_text_element: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text_element() },
        is_certainly_anchored_at_start: |p0, p1| unsafe { (*p0).is_certainly_anchored_at_start(p1) },
        is_certainly_anchored_at_end: |p0, p1| unsafe { (*p0).is_certainly_anchored_at_end(p1) },
        min_match: |p0| unsafe { (*p0).min_match() },
        max_match: |p0| unsafe { (*p0).max_match() },
        capture_registers: |p0, p1| unsafe { Ptr::new(p0 as *mut Tree).capture_registers(Ptr::new(p1)) },
        append_to_text: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Tree).append_to_text(Ptr::new(p1), Ptr::new(p2)) },
        as_disjunction: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_disjunction();
            p_.raw()
        },
        is_disjunction: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_disjunction() },
        as_alternative: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_alternative();
            p_.raw()
        },
        is_alternative: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_alternative() },
        as_assertion: |p0| unsafe {
            let p_ = (*p0).as_assertion();
            p_.raw()
        },
        is_assertion: |p0| unsafe { (*p0).is_assertion() },
        as_class_ranges: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_ranges();
            p_.raw()
        },
        is_class_ranges: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_ranges() },
        as_class_set_operand: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_operand();
            p_.raw()
        },
        is_class_set_operand: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_operand() },
        as_class_set_expression: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_expression();
            p_.raw()
        },
        is_class_set_expression: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_expression() },
        as_atom: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_atom();
            p_.raw()
        },
        is_atom: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_atom() },
        as_quantifier: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_quantifier();
            p_.raw()
        },
        is_quantifier: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_quantifier() },
        as_capture: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_capture();
            p_.raw()
        },
        is_capture: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_capture() },
        as_group: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_group();
            p_.raw()
        },
        is_group: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_group() },
        as_lookaround: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_lookaround();
            p_.raw()
        },
        is_lookaround: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_lookaround() },
        as_back_reference: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_back_reference();
            p_.raw()
        },
        is_back_reference: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_back_reference() },
        as_empty: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_empty();
            p_.raw()
        },
        is_empty: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_empty() },
        as_text: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_text();
            p_.raw()
        },
        is_text: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharacterSet {
    pub ranges: Ptr<ZoneList<CharacterRange>>,
    pub standard_set_type: optional_2<i8>,
}

impl CharacterSet {
    #[inline]
    pub unsafe fn new(standard_set_type: StandardCharacterSet) -> Self {
        Self { ranges: Ptr::null(), standard_set_type: optional_2::from_value_2(standard_set_type) }
    }

    #[inline]
    pub unsafe fn from_character_range(ranges: Ptr<ZoneList<CharacterRange>>) -> Self {
        Self { ranges, standard_set_type: optional_2::new() }
    }

    #[inline]
    pub unsafe fn standard_set_type(&self) -> StandardCharacterSet { *self.standard_set_type.value() }

    #[inline]
    pub unsafe fn set_standard_set_type(&self, standard_set_type: StandardCharacterSet) {
        self.m().standard_set_type = optional_2::from_value_2(standard_set_type);
    }

    #[inline]
    pub unsafe fn is_standard(self) -> bool { self.standard_set_type.has_value() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassRanges {
    pub base: Tree,
    pub set: CharacterSet,
    pub class_ranges_flags: Flags<u32, u32, u32>,
}

rt::derives!(ClassRanges, base: Tree);

impl ClassRanges {
    #[inline]
    pub unsafe fn destroy(&self) { Tree::destroy(self); }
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
        this.vptr = Ptr::new(rt::table!(CLASS_RANGES_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_text_element(&self) -> bool { true }

    #[inline]
    pub unsafe fn min_match(&self) -> i32 {
        if self.is_certainly_two_code_points() {
            return 2;
        }
        1
    }

    /// The character class may match two code units for unicode regexps.
    /// TODO(yangguo): we should split this class for usage in TextElement, and
    ///                make max_match() dependent on the character class content.
    #[inline]
    pub unsafe fn max_match(&self) -> i32 {
        if self.is_certainly_one_code_point() {
            return 1;
        }
        2
    }

    /// Returns a value representing the standard character set if is_standard()
    /// returns true.
    #[inline]
    pub unsafe fn standard_type(&self) -> StandardCharacterSet { self.set.standard_set_type() }

    #[inline]
    pub unsafe fn ranges(&self, zone: Ptr<Zone>) -> Ptr<ZoneList<CharacterRange>> { self.set.ranges(zone) }

    #[inline]
    pub unsafe fn is_negated(&self) -> bool { bitand_4(self.class_ranges_flags, Self::NEGATED).to_mask_type() != 0 }

    #[inline]
    pub unsafe fn contains_split_surrogate(&self) -> bool {
        bitand_4(self.class_ranges_flags, Self::CONTAINS_SPLIT_SURROGATE).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn no_case_folding_needed(&self) -> bool {
        bitand_4(self.class_ranges_flags, Self::NO_CASE_FOLDING_NEEDED).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn is_certainly_one_code_point(&self) -> bool {
        bitand_4(self.class_ranges_flags, Self::IS_CERTAINLY_ONE_CODE_POINT).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn is_certainly_two_code_points(&self) -> bool {
        bitand_4(self.class_ranges_flags, Self::IS_CERTAINLY_TWO_CODE_POINTS).to_mask_type() != 0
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
    type_info: ptr::null(),
    slots: ClassRangesVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ClassRanges>());
        },
        accept: |p0, p1, p2| unsafe { (*p0).accept(Ptr::new(p1), Ptr::new(p2)).raw() },
        to_node_impl: |p0, p1, p2| unsafe {
            let p_ = (*p0).to_node_impl(Ptr::new(p1), Ptr::new(p2));
            p_.raw()
        },
        is_text_element: |p0| unsafe { (*p0).is_text_element() },
        is_certainly_anchored_at_start: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Tree).is_certainly_anchored_at_start(p1)
        },
        is_certainly_anchored_at_end: |p0, p1| unsafe { Ptr::new(p0 as *mut Tree).is_certainly_anchored_at_end(p1) },
        min_match: |p0| unsafe { (*p0).min_match() },
        max_match: |p0| unsafe { (*p0).max_match() },
        capture_registers: |p0, p1| unsafe { Ptr::new(p0 as *mut Tree).capture_registers(Ptr::new(p1)) },
        append_to_text: |p0, p1, p2| unsafe { (*p0).append_to_text(Ptr::new(p1), Ptr::new(p2)) },
        as_disjunction: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_disjunction();
            p_.raw()
        },
        is_disjunction: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_disjunction() },
        as_alternative: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_alternative();
            p_.raw()
        },
        is_alternative: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_alternative() },
        as_assertion: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_assertion();
            p_.raw()
        },
        is_assertion: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_assertion() },
        as_class_ranges: |p0| unsafe {
            let p_ = (*p0).as_class_ranges();
            p_.raw()
        },
        is_class_ranges: |p0| unsafe { (*p0).is_class_ranges() },
        as_class_set_operand: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_operand();
            p_.raw()
        },
        is_class_set_operand: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_operand() },
        as_class_set_expression: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_expression();
            p_.raw()
        },
        is_class_set_expression: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_expression() },
        as_atom: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_atom();
            p_.raw()
        },
        is_atom: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_atom() },
        as_quantifier: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_quantifier();
            p_.raw()
        },
        is_quantifier: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_quantifier() },
        as_capture: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_capture();
            p_.raw()
        },
        is_capture: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_capture() },
        as_group: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_group();
            p_.raw()
        },
        is_group: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_group() },
        as_lookaround: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_lookaround();
            p_.raw()
        },
        is_lookaround: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_lookaround() },
        as_back_reference: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_back_reference();
            p_.raw()
        },
        is_back_reference: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_back_reference() },
        as_empty: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_empty();
            p_.raw()
        },
        is_empty: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_empty() },
        as_text: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_text();
            p_.raw()
        },
        is_text: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharacterClassStringLess {
    pub _empty: u8,
}

impl CharacterClassStringLess {
    #[inline]
    pub unsafe fn call(self, lhs: Vector<u32>, rhs: Vector<u32>) -> bool {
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
    pub ranges: Ptr<ZoneList<CharacterRange>>,
    pub strings: Ptr<CharacterClassStrings>,
    pub min_match: i32,
    pub max_match: i32,
}

rt::derives!(ClassSetOperand, base: Tree);

impl ClassSetOperand {
    #[inline]
    pub unsafe fn destroy(&self) { Tree::destroy(self); }

    #[inline]
    pub unsafe fn is_text_element(&self) -> bool { true }

    #[inline]
    pub unsafe fn min_match(&self) -> i32 { self.min_match }

    #[inline]
    pub unsafe fn max_match(&self) -> i32 { self.max_match }

    #[inline]
    pub unsafe fn has_strings(&self) -> bool { !self.strings.is_null() && !MapTree::empty(&*self.strings) }

    #[inline]
    pub unsafe fn ranges(&self) -> Ptr<ZoneList<CharacterRange>> { self.ranges }

    #[inline]
    // DCHECK_NOT_NULL(strings);
    pub unsafe fn strings(&self) -> Ptr<CharacterClassStrings> { self.strings }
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
    type_info: ptr::null(),
    slots: ClassSetOperandVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ClassSetOperand>());
        },
        accept: |p0, p1, p2| unsafe { (*p0).accept(Ptr::new(p1), Ptr::new(p2)).raw() },
        to_node_impl: |p0, p1, p2| unsafe {
            let p_ = (*p0).to_node_impl(Ptr::new(p1), Ptr::new(p2));
            p_.raw()
        },
        is_text_element: |p0| unsafe { (*p0).is_text_element() },
        is_certainly_anchored_at_start: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Tree).is_certainly_anchored_at_start(p1)
        },
        is_certainly_anchored_at_end: |p0, p1| unsafe { Ptr::new(p0 as *mut Tree).is_certainly_anchored_at_end(p1) },
        min_match: |p0| unsafe { (*p0).min_match() },
        max_match: |p0| unsafe { (*p0).max_match() },
        capture_registers: |p0, p1| unsafe { Ptr::new(p0 as *mut Tree).capture_registers(Ptr::new(p1)) },
        append_to_text: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Tree).append_to_text(Ptr::new(p1), Ptr::new(p2)) },
        as_disjunction: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_disjunction();
            p_.raw()
        },
        is_disjunction: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_disjunction() },
        as_alternative: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_alternative();
            p_.raw()
        },
        is_alternative: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_alternative() },
        as_assertion: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_assertion();
            p_.raw()
        },
        is_assertion: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_assertion() },
        as_class_ranges: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_ranges();
            p_.raw()
        },
        is_class_ranges: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_ranges() },
        as_class_set_operand: |p0| unsafe {
            let p_ = (*p0).as_class_set_operand();
            p_.raw()
        },
        is_class_set_operand: |p0| unsafe { (*p0).is_class_set_operand() },
        as_class_set_expression: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_expression();
            p_.raw()
        },
        is_class_set_expression: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_expression() },
        as_atom: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_atom();
            p_.raw()
        },
        is_atom: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_atom() },
        as_quantifier: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_quantifier();
            p_.raw()
        },
        is_quantifier: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_quantifier() },
        as_capture: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_capture();
            p_.raw()
        },
        is_capture: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_capture() },
        as_group: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_group();
            p_.raw()
        },
        is_group: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_group() },
        as_lookaround: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_lookaround();
            p_.raw()
        },
        is_lookaround: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_lookaround() },
        as_back_reference: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_back_reference();
            p_.raw()
        },
        is_back_reference: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_back_reference() },
        as_empty: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_empty();
            p_.raw()
        },
        is_empty: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_empty() },
        as_text: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_text();
            p_.raw()
        },
        is_text: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassSetExpression {
    pub base: Tree,
    pub operation: OperationType,
    pub is_negated: bool,
    pub may_contain_strings: bool,
    pub operands: Ptr<ZoneList<Ptr<Tree>>>,
    pub max_match: i32,
}

rt::derives!(ClassSetExpression, base: Tree);

impl ClassSetExpression {
    #[inline]
    pub unsafe fn destroy(&self) { Tree::destroy(self); }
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
    pub unsafe fn is_text_element(&self) -> bool { true }

    #[inline]
    pub unsafe fn min_match(&self) -> i32 { 0 }

    #[inline]
    pub unsafe fn max_match(&self) -> i32 { self.max_match }

    #[inline]
    pub unsafe fn operation(&self) -> OperationType { self.operation }

    #[inline]
    pub unsafe fn is_negated(&self) -> bool { self.is_negated }

    #[inline]
    pub unsafe fn operands(&self) -> Ptr<ZoneList<Ptr<Tree>>> { self.operands }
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
        type_info: ptr::null(),
        slots: ClassSetExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ClassSetExpression>());
            },
            accept: |p0, p1, p2| unsafe { (*p0).accept(Ptr::new(p1), Ptr::new(p2)).raw() },
            to_node_impl: |p0, p1, p2| unsafe {
                let p_ = (*p0).to_node_impl(Ptr::new(p1), Ptr::new(p2));
                p_.raw()
            },
            is_text_element: |p0| unsafe { (*p0).is_text_element() },
            is_certainly_anchored_at_start: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Tree).is_certainly_anchored_at_start(p1)
            },
            is_certainly_anchored_at_end: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Tree).is_certainly_anchored_at_end(p1)
            },
            min_match: |p0| unsafe { (*p0).min_match() },
            max_match: |p0| unsafe { (*p0).max_match() },
            capture_registers: |p0, p1| unsafe { Ptr::new(p0 as *mut Tree).capture_registers(Ptr::new(p1)) },
            append_to_text: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Tree).append_to_text(Ptr::new(p1), Ptr::new(p2))
            },
            as_disjunction: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Tree).as_disjunction();
                p_.raw()
            },
            is_disjunction: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_disjunction() },
            as_alternative: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Tree).as_alternative();
                p_.raw()
            },
            is_alternative: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_alternative() },
            as_assertion: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Tree).as_assertion();
                p_.raw()
            },
            is_assertion: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_assertion() },
            as_class_ranges: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Tree).as_class_ranges();
                p_.raw()
            },
            is_class_ranges: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_ranges() },
            as_class_set_operand: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Tree).as_class_set_operand();
                p_.raw()
            },
            is_class_set_operand: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_operand() },
            as_class_set_expression: |p0| unsafe {
                let p_ = (*p0).as_class_set_expression();
                p_.raw()
            },
            is_class_set_expression: |p0| unsafe { (*p0).is_class_set_expression() },
            as_atom: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Tree).as_atom();
                p_.raw()
            },
            is_atom: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_atom() },
            as_quantifier: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Tree).as_quantifier();
                p_.raw()
            },
            is_quantifier: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_quantifier() },
            as_capture: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Tree).as_capture();
                p_.raw()
            },
            is_capture: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_capture() },
            as_group: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Tree).as_group();
                p_.raw()
            },
            is_group: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_group() },
            as_lookaround: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Tree).as_lookaround();
                p_.raw()
            },
            is_lookaround: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_lookaround() },
            as_back_reference: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Tree).as_back_reference();
                p_.raw()
            },
            is_back_reference: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_back_reference() },
            as_empty: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Tree).as_empty();
                p_.raw()
            },
            is_empty: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_empty() },
            as_text: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Tree).as_text();
                p_.raw()
            },
            is_text: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Atom {
    pub base: Tree,
    pub data: Vector<u16>,
}

rt::derives!(Atom, base: Tree);

impl Atom {
    #[inline]
    pub unsafe fn destroy(&self) { Tree::destroy(self); }

    #[inline]
    pub unsafe fn new(data: Vector<u16>) -> Self {
        let mut this = Self { base: Tree::new(), data };
        this.vptr = Ptr::new(rt::table!(ATOM_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_text_element(&self) -> bool { true }

    #[inline]
    pub unsafe fn min_match(&self) -> i32 { self.data.length() }

    #[inline]
    pub unsafe fn max_match(&self) -> i32 { self.data.length() }

    #[inline]
    pub unsafe fn data(&self) -> Vector<u16> { self.data }

    #[inline]
    pub unsafe fn length(&self) -> i32 { self.data.length() }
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
    type_info: ptr::null(),
    slots: AtomVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Atom>());
        },
        accept: |p0, p1, p2| unsafe { (*p0).accept(Ptr::new(p1), Ptr::new(p2)).raw() },
        to_node_impl: |p0, p1, p2| unsafe {
            let p_ = (*p0).to_node_impl(Ptr::new(p1), Ptr::new(p2));
            p_.raw()
        },
        is_text_element: |p0| unsafe { (*p0).is_text_element() },
        is_certainly_anchored_at_start: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Tree).is_certainly_anchored_at_start(p1)
        },
        is_certainly_anchored_at_end: |p0, p1| unsafe { Ptr::new(p0 as *mut Tree).is_certainly_anchored_at_end(p1) },
        min_match: |p0| unsafe { (*p0).min_match() },
        max_match: |p0| unsafe { (*p0).max_match() },
        capture_registers: |p0, p1| unsafe { Ptr::new(p0 as *mut Tree).capture_registers(Ptr::new(p1)) },
        append_to_text: |p0, p1, p2| unsafe { (*p0).append_to_text(Ptr::new(p1), Ptr::new(p2)) },
        as_disjunction: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_disjunction();
            p_.raw()
        },
        is_disjunction: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_disjunction() },
        as_alternative: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_alternative();
            p_.raw()
        },
        is_alternative: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_alternative() },
        as_assertion: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_assertion();
            p_.raw()
        },
        is_assertion: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_assertion() },
        as_class_ranges: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_ranges();
            p_.raw()
        },
        is_class_ranges: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_ranges() },
        as_class_set_operand: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_operand();
            p_.raw()
        },
        is_class_set_operand: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_operand() },
        as_class_set_expression: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_expression();
            p_.raw()
        },
        is_class_set_expression: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_expression() },
        as_atom: |p0| unsafe {
            let p_ = (*p0).as_atom();
            p_.raw()
        },
        is_atom: |p0| unsafe { (*p0).is_atom() },
        as_quantifier: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_quantifier();
            p_.raw()
        },
        is_quantifier: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_quantifier() },
        as_capture: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_capture();
            p_.raw()
        },
        is_capture: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_capture() },
        as_group: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_group();
            p_.raw()
        },
        is_group: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_group() },
        as_lookaround: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_lookaround();
            p_.raw()
        },
        is_lookaround: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_lookaround() },
        as_back_reference: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_back_reference();
            p_.raw()
        },
        is_back_reference: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_back_reference() },
        as_empty: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_empty();
            p_.raw()
        },
        is_empty: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_empty() },
        as_text: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_text();
            p_.raw()
        },
        is_text: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextElement {
    pub cp_offset: i32,
    pub text_type: TextType,
    pub tree: Ptr<Tree>,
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
    pub unsafe fn set_cp_offset(&self, cp_offset: i32) { self.m().cp_offset = cp_offset; }

    #[inline]
    pub unsafe fn text_type(self) -> TextType { self.text_type }

    #[inline]
    pub unsafe fn tree(self) -> Ptr<Tree> { self.tree }

    #[inline]
    // DCHECK(text_type() == ATOM);
    pub unsafe fn atom(self) -> Ptr<Atom> { self.tree().cast() }

    #[inline]
    // DCHECK(text_type() == CLASS_RANGES);
    pub unsafe fn class_ranges(self) -> Ptr<ClassRanges> { self.tree().cast() }

    #[inline]
    pub unsafe fn new(text_type: TextType, tree: Ptr<Tree>) -> Self { Self { cp_offset: -1, text_type, tree } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Text {
    pub base: Tree,
    pub elements: ZoneList<TextElement>,
    pub length: i32,
}

rt::derives!(Text, base: Tree);

impl Text {
    #[inline]
    pub unsafe fn destroy(&self) { Tree::destroy(self); }

    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self {
        let mut this = Self { base: Tree::new(), elements: ZoneList::new(2, zone), length: 0 };
        this.vptr = Ptr::new(rt::table!(TEXT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_text_element(&self) -> bool { true }

    #[inline]
    pub unsafe fn min_match(&self) -> i32 { self.length }

    #[inline]
    pub unsafe fn max_match(&self) -> i32 { self.length }

    #[inline]
    pub unsafe fn add_element(&self, elm: TextElement, zone: Ptr<Zone>) {
        self.elements.add(elm.p(), zone);
        let v = elm.length();
        self.m().length = self.length.wrapping_add(v);
    }

    #[inline]
    pub unsafe fn elements(&self) -> Ptr<ZoneList<TextElement>> { self.elements.p() }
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
    type_info: ptr::null(),
    slots: TextVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Text>());
        },
        accept: |p0, p1, p2| unsafe { (*p0).accept(Ptr::new(p1), Ptr::new(p2)).raw() },
        to_node_impl: |p0, p1, p2| unsafe {
            let p_ = (*p0).to_node_impl(Ptr::new(p1), Ptr::new(p2));
            p_.raw()
        },
        is_text_element: |p0| unsafe { (*p0).is_text_element() },
        is_certainly_anchored_at_start: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Tree).is_certainly_anchored_at_start(p1)
        },
        is_certainly_anchored_at_end: |p0, p1| unsafe { Ptr::new(p0 as *mut Tree).is_certainly_anchored_at_end(p1) },
        min_match: |p0| unsafe { (*p0).min_match() },
        max_match: |p0| unsafe { (*p0).max_match() },
        capture_registers: |p0, p1| unsafe { Ptr::new(p0 as *mut Tree).capture_registers(Ptr::new(p1)) },
        append_to_text: |p0, p1, p2| unsafe { (*p0).append_to_text(Ptr::new(p1), Ptr::new(p2)) },
        as_disjunction: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_disjunction();
            p_.raw()
        },
        is_disjunction: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_disjunction() },
        as_alternative: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_alternative();
            p_.raw()
        },
        is_alternative: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_alternative() },
        as_assertion: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_assertion();
            p_.raw()
        },
        is_assertion: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_assertion() },
        as_class_ranges: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_ranges();
            p_.raw()
        },
        is_class_ranges: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_ranges() },
        as_class_set_operand: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_operand();
            p_.raw()
        },
        is_class_set_operand: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_operand() },
        as_class_set_expression: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_expression();
            p_.raw()
        },
        is_class_set_expression: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_expression() },
        as_atom: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_atom();
            p_.raw()
        },
        is_atom: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_atom() },
        as_quantifier: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_quantifier();
            p_.raw()
        },
        is_quantifier: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_quantifier() },
        as_capture: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_capture();
            p_.raw()
        },
        is_capture: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_capture() },
        as_group: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_group();
            p_.raw()
        },
        is_group: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_group() },
        as_lookaround: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_lookaround();
            p_.raw()
        },
        is_lookaround: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_lookaround() },
        as_back_reference: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_back_reference();
            p_.raw()
        },
        is_back_reference: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_back_reference() },
        as_empty: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_empty();
            p_.raw()
        },
        is_empty: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_empty() },
        as_text: |p0| unsafe {
            let p_ = (*p0).as_text();
            p_.raw()
        },
        is_text: |p0| unsafe { (*p0).is_text() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Quantifier {
    pub base: Tree,
    pub body: Ptr<Tree>,
    pub min: i32,
    pub max: i32,
    pub min_match: i32,
    pub max_match: i32,
    pub quantifier_type: QuantifierType,
    pub index: i32,
}

rt::derives!(Quantifier, base: Tree);

impl Quantifier {
    #[inline]
    pub unsafe fn destroy(&self) { Tree::destroy(self); }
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
    pub unsafe fn new(min: i32, max: i32, type_: QuantifierType, index: i32, body: Ptr<Tree>) -> Self {
        let mut this =
            Self { base: Tree::new(), body, min, max, min_match: 0, max_match: 0, quantifier_type: type_, index };
        this.vptr = Ptr::new(rt::table!(QUANTIFIER_VTABLE));
        if min > 0 && body.min_match() > Tree::INFINITY / min {
            this.min_match = Tree::INFINITY;
        } else {
            this.min_match = min.wrapping_mul(body.min_match());
        }
        if max > 0 && body.max_match() > Tree::INFINITY / max {
            this.max_match = Tree::INFINITY;
        } else {
            this.max_match = max.wrapping_mul(body.max_match());
        }
        this
    }

    #[inline]
    pub unsafe fn min_match(&self) -> i32 { self.min_match }

    #[inline]
    pub unsafe fn max_match(&self) -> i32 { self.max_match }

    #[inline]
    pub unsafe fn min(&self) -> i32 { self.min }

    #[inline]
    pub unsafe fn max(&self) -> i32 { self.max }

    #[inline]
    pub unsafe fn quantifier_type(&self) -> QuantifierType { self.quantifier_type }

    #[inline]
    pub unsafe fn index(&self) -> i32 { self.index }

    #[inline]
    pub unsafe fn is_greedy(&self) -> bool { matches!(self.quantifier_type, QuantifierType::GREEDY) }

    #[inline]
    pub unsafe fn body(&self) -> Ptr<Tree> { self.body }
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
    type_info: ptr::null(),
    slots: QuantifierVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Quantifier>());
        },
        accept: |p0, p1, p2| unsafe { (*p0).accept(Ptr::new(p1), Ptr::new(p2)).raw() },
        to_node_impl: |p0, p1, p2| unsafe {
            let p_ = (*p0).to_node_impl(Ptr::new(p1), Ptr::new(p2));
            p_.raw()
        },
        is_text_element: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text_element() },
        is_certainly_anchored_at_start: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Tree).is_certainly_anchored_at_start(p1)
        },
        is_certainly_anchored_at_end: |p0, p1| unsafe { Ptr::new(p0 as *mut Tree).is_certainly_anchored_at_end(p1) },
        min_match: |p0| unsafe { (*p0).min_match() },
        max_match: |p0| unsafe { (*p0).max_match() },
        capture_registers: |p0, p1| unsafe { (*p0).capture_registers(Ptr::new(p1)) },
        append_to_text: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Tree).append_to_text(Ptr::new(p1), Ptr::new(p2)) },
        as_disjunction: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_disjunction();
            p_.raw()
        },
        is_disjunction: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_disjunction() },
        as_alternative: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_alternative();
            p_.raw()
        },
        is_alternative: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_alternative() },
        as_assertion: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_assertion();
            p_.raw()
        },
        is_assertion: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_assertion() },
        as_class_ranges: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_ranges();
            p_.raw()
        },
        is_class_ranges: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_ranges() },
        as_class_set_operand: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_operand();
            p_.raw()
        },
        is_class_set_operand: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_operand() },
        as_class_set_expression: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_expression();
            p_.raw()
        },
        is_class_set_expression: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_expression() },
        as_atom: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_atom();
            p_.raw()
        },
        is_atom: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_atom() },
        as_quantifier: |p0| unsafe {
            let p_ = (*p0).as_quantifier();
            p_.raw()
        },
        is_quantifier: |p0| unsafe { (*p0).is_quantifier() },
        as_capture: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_capture();
            p_.raw()
        },
        is_capture: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_capture() },
        as_group: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_group();
            p_.raw()
        },
        is_group: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_group() },
        as_lookaround: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_lookaround();
            p_.raw()
        },
        is_lookaround: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_lookaround() },
        as_back_reference: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_back_reference();
            p_.raw()
        },
        is_back_reference: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_back_reference() },
        as_empty: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_empty();
            p_.raw()
        },
        is_empty: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_empty() },
        as_text: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_text();
            p_.raw()
        },
        is_text: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Capture {
    pub base: Tree,
    pub body: Ptr<Tree>,
    pub index: i32,
    pub min_match: i32,
    pub max_match: i32,
    pub name: Ptr<ZoneVector<u16>>,
    /// Set during backreference lowering; queried after lowering is complete.
    pub is_backreferenced: bool,
}

rt::derives!(Capture, base: Tree);

impl Capture {
    #[inline]
    pub unsafe fn destroy(&self) { Tree::destroy(self); }

    #[inline]
    pub unsafe fn new(index: i32) -> Self {
        let mut this = Self {
            base: Tree::new(),
            body: Ptr::null(),
            index,
            min_match: 0,
            max_match: 0,
            name: Ptr::null(),
            is_backreferenced: false,
        };
        this.vptr = Ptr::new(rt::table!(CAPTURE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn min_match(&self) -> i32 { self.min_match }

    #[inline]
    pub unsafe fn max_match(&self) -> i32 { self.max_match }

    #[inline]
    pub unsafe fn body(&self) -> Ptr<Tree> { self.body }

    #[inline]
    pub unsafe fn set_body(&self, body: Ptr<Tree>) {
        self.m().body = body;
        self.m().min_match = body.min_match();
        self.m().max_match = body.max_match();
    }

    #[inline]
    pub unsafe fn index(&self) -> i32 { self.index }

    #[inline]
    pub unsafe fn is_backreferenced(&self) -> bool { self.is_backreferenced }

    #[inline]
    pub unsafe fn set_is_backreferenced(&self) { self.m().is_backreferenced = true; }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<ZoneVector<u16>> { self.name }

    #[inline]
    pub unsafe fn set_name(&self, name: Ptr<ZoneVector<u16>>) { self.m().name = name; }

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
    type_info: ptr::null(),
    slots: CaptureVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Capture>());
        },
        accept: |p0, p1, p2| unsafe { (*p0).accept(Ptr::new(p1), Ptr::new(p2)).raw() },
        to_node_impl: |p0, p1, p2| unsafe {
            let p_ = (*p0).to_node_impl(Ptr::new(p1), Ptr::new(p2));
            p_.raw()
        },
        is_text_element: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text_element() },
        is_certainly_anchored_at_start: |p0, p1| unsafe { (*p0).is_certainly_anchored_at_start(p1) },
        is_certainly_anchored_at_end: |p0, p1| unsafe { (*p0).is_certainly_anchored_at_end(p1) },
        min_match: |p0| unsafe { (*p0).min_match() },
        max_match: |p0| unsafe { (*p0).max_match() },
        capture_registers: |p0, p1| unsafe { (*p0).capture_registers(Ptr::new(p1)) },
        append_to_text: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Tree).append_to_text(Ptr::new(p1), Ptr::new(p2)) },
        as_disjunction: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_disjunction();
            p_.raw()
        },
        is_disjunction: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_disjunction() },
        as_alternative: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_alternative();
            p_.raw()
        },
        is_alternative: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_alternative() },
        as_assertion: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_assertion();
            p_.raw()
        },
        is_assertion: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_assertion() },
        as_class_ranges: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_ranges();
            p_.raw()
        },
        is_class_ranges: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_ranges() },
        as_class_set_operand: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_operand();
            p_.raw()
        },
        is_class_set_operand: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_operand() },
        as_class_set_expression: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_expression();
            p_.raw()
        },
        is_class_set_expression: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_expression() },
        as_atom: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_atom();
            p_.raw()
        },
        is_atom: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_atom() },
        as_quantifier: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_quantifier();
            p_.raw()
        },
        is_quantifier: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_quantifier() },
        as_capture: |p0| unsafe {
            let p_ = (*p0).as_capture();
            p_.raw()
        },
        is_capture: |p0| unsafe { (*p0).is_capture() },
        as_group: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_group();
            p_.raw()
        },
        is_group: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_group() },
        as_lookaround: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_lookaround();
            p_.raw()
        },
        is_lookaround: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_lookaround() },
        as_back_reference: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_back_reference();
            p_.raw()
        },
        is_back_reference: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_back_reference() },
        as_empty: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_empty();
            p_.raw()
        },
        is_empty: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_empty() },
        as_text: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_text();
            p_.raw()
        },
        is_text: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Group {
    pub base: Tree,
    pub body: Ptr<Tree>,
    pub flags: Flags<i32, i32, i32>,
    pub min_match: i32,
    pub max_match: i32,
}

rt::derives!(Group, base: Tree);

impl Group {
    #[inline]
    pub unsafe fn destroy(&self) { Tree::destroy(self); }

    #[inline]
    pub unsafe fn new(body: Ptr<Tree>, flags: Flags<i32, i32, i32>) -> Self {
        let mut this =
            Self { base: Tree::new(), body, flags, min_match: body.min_match(), max_match: body.max_match() };
        this.vptr = Ptr::new(rt::table!(GROUP_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_certainly_anchored_at_start(&self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        self.body.dyn_is_certainly_anchored_at_start(budget - 1)
    }

    #[inline]
    pub unsafe fn is_certainly_anchored_at_end(&self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        self.body.dyn_is_certainly_anchored_at_end(budget - 1)
    }

    #[inline]
    pub unsafe fn min_match(&self) -> i32 { self.min_match }

    #[inline]
    pub unsafe fn max_match(&self) -> i32 { self.max_match }

    #[inline]
    pub unsafe fn body(&self) -> Ptr<Tree> { self.body }

    #[inline]
    pub unsafe fn flags(&self) -> Flags<i32, i32, i32> { self.flags }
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
    type_info: ptr::null(),
    slots: GroupVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Group>());
        },
        accept: |p0, p1, p2| unsafe { (*p0).accept(Ptr::new(p1), Ptr::new(p2)).raw() },
        to_node_impl: |p0, p1, p2| unsafe {
            let p_ = (*p0).to_node_impl(Ptr::new(p1), Ptr::new(p2));
            p_.raw()
        },
        is_text_element: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text_element() },
        is_certainly_anchored_at_start: |p0, p1| unsafe { (*p0).is_certainly_anchored_at_start(p1) },
        is_certainly_anchored_at_end: |p0, p1| unsafe { (*p0).is_certainly_anchored_at_end(p1) },
        min_match: |p0| unsafe { (*p0).min_match() },
        max_match: |p0| unsafe { (*p0).max_match() },
        capture_registers: |p0, p1| unsafe { (*p0).capture_registers(Ptr::new(p1)) },
        append_to_text: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Tree).append_to_text(Ptr::new(p1), Ptr::new(p2)) },
        as_disjunction: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_disjunction();
            p_.raw()
        },
        is_disjunction: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_disjunction() },
        as_alternative: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_alternative();
            p_.raw()
        },
        is_alternative: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_alternative() },
        as_assertion: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_assertion();
            p_.raw()
        },
        is_assertion: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_assertion() },
        as_class_ranges: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_ranges();
            p_.raw()
        },
        is_class_ranges: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_ranges() },
        as_class_set_operand: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_operand();
            p_.raw()
        },
        is_class_set_operand: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_operand() },
        as_class_set_expression: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_expression();
            p_.raw()
        },
        is_class_set_expression: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_expression() },
        as_atom: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_atom();
            p_.raw()
        },
        is_atom: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_atom() },
        as_quantifier: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_quantifier();
            p_.raw()
        },
        is_quantifier: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_quantifier() },
        as_capture: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_capture();
            p_.raw()
        },
        is_capture: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_capture() },
        as_group: |p0| unsafe {
            let p_ = (*p0).as_group();
            p_.raw()
        },
        is_group: |p0| unsafe { (*p0).is_group() },
        as_lookaround: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_lookaround();
            p_.raw()
        },
        is_lookaround: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_lookaround() },
        as_back_reference: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_back_reference();
            p_.raw()
        },
        is_back_reference: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_back_reference() },
        as_empty: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_empty();
            p_.raw()
        },
        is_empty: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_empty() },
        as_text: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_text();
            p_.raw()
        },
        is_text: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lookaround {
    pub base: Tree,
    pub body: Ptr<Tree>,
    pub is_positive: bool,
    pub capture_count: i32,
    pub capture_from: i32,
    pub type_: LookaroundType,
    pub index: i32,
}

rt::derives!(Lookaround, base: Tree);

impl Lookaround {
    #[inline]
    pub unsafe fn destroy(&self) { Tree::destroy(self); }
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
    pub on_match_success: Ptr<Node>,
    pub on_success: Ptr<Node>,
    pub stack_pointer_register: i32,
    pub position_register: i32,
}

impl LookaroundBuilder {
    #[inline]
    pub unsafe fn on_match_success(&self) -> Ptr<Node> { self.on_match_success }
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
        body: Ptr<Tree>,
        is_positive: bool,
        capture_count: i32,
        capture_from: i32,
        type_: LookaroundType,
        index: i32,
    ) -> Self {
        let mut this = Self { base: Tree::new(), body, is_positive, capture_count, capture_from, type_, index };
        this.vptr = Ptr::new(rt::table!(LOOKAROUND_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn min_match(&self) -> i32 { 0 }

    #[inline]
    pub unsafe fn max_match(&self) -> i32 { 0 }

    #[inline]
    pub unsafe fn body(&self) -> Ptr<Tree> { self.body }

    #[inline]
    pub unsafe fn is_positive(&self) -> bool { self.is_positive }

    #[inline]
    pub unsafe fn capture_count(&self) -> i32 { self.capture_count }

    #[inline]
    pub unsafe fn type_(&self) -> LookaroundType { self.type_ }

    #[inline]
    pub unsafe fn index(&self) -> i32 { self.index }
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
    type_info: ptr::null(),
    slots: LookaroundVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Lookaround>());
        },
        accept: |p0, p1, p2| unsafe { (*p0).accept(Ptr::new(p1), Ptr::new(p2)).raw() },
        to_node_impl: |p0, p1, p2| unsafe {
            let p_ = (*p0).to_node_impl(Ptr::new(p1), Ptr::new(p2));
            p_.raw()
        },
        is_text_element: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text_element() },
        is_certainly_anchored_at_start: |p0, p1| unsafe { (*p0).is_certainly_anchored_at_start(p1) },
        is_certainly_anchored_at_end: |p0, p1| unsafe { Ptr::new(p0 as *mut Tree).is_certainly_anchored_at_end(p1) },
        min_match: |p0| unsafe { (*p0).min_match() },
        max_match: |p0| unsafe { (*p0).max_match() },
        capture_registers: |p0, p1| unsafe { (*p0).capture_registers(Ptr::new(p1)) },
        append_to_text: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Tree).append_to_text(Ptr::new(p1), Ptr::new(p2)) },
        as_disjunction: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_disjunction();
            p_.raw()
        },
        is_disjunction: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_disjunction() },
        as_alternative: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_alternative();
            p_.raw()
        },
        is_alternative: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_alternative() },
        as_assertion: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_assertion();
            p_.raw()
        },
        is_assertion: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_assertion() },
        as_class_ranges: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_ranges();
            p_.raw()
        },
        is_class_ranges: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_ranges() },
        as_class_set_operand: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_operand();
            p_.raw()
        },
        is_class_set_operand: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_operand() },
        as_class_set_expression: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_expression();
            p_.raw()
        },
        is_class_set_expression: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_expression() },
        as_atom: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_atom();
            p_.raw()
        },
        is_atom: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_atom() },
        as_quantifier: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_quantifier();
            p_.raw()
        },
        is_quantifier: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_quantifier() },
        as_capture: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_capture();
            p_.raw()
        },
        is_capture: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_capture() },
        as_group: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_group();
            p_.raw()
        },
        is_group: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_group() },
        as_lookaround: |p0| unsafe {
            let p_ = (*p0).as_lookaround();
            p_.raw()
        },
        is_lookaround: |p0| unsafe { (*p0).is_lookaround() },
        as_back_reference: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_back_reference();
            p_.raw()
        },
        is_back_reference: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_back_reference() },
        as_empty: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_empty();
            p_.raw()
        },
        is_empty: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_empty() },
        as_text: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_text();
            p_.raw()
        },
        is_text: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackReference {
    pub base: Tree,
    pub captures: ZoneList<Ptr<Capture>>,
    pub name: Ptr<ZoneVector<u16>>,
}

rt::derives!(BackReference, base: Tree);

impl BackReference {
    #[inline]
    pub unsafe fn destroy(&self) { Tree::destroy(self); }

    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self {
        let mut this = Self { base: Tree::new(), captures: ZoneList::new(1, zone), name: Ptr::null() };
        this.vptr = Ptr::new(rt::table!(BACK_REFERENCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn with_capture(capture: Ptr<Capture>, zone: Ptr<Zone>) -> Self {
        let mut this = Self { base: Tree::new(), captures: ZoneList::new(1, zone), name: Ptr::null() };
        this.vptr = Ptr::new(rt::table!(BACK_REFERENCE_VTABLE));
        this.captures.add_2(capture, zone);
        this
    }

    #[inline]
    pub unsafe fn min_match(&self) -> i32 { 0 }

    /// The back reference may be recursive, e.g. /(\2)(\1)/. To avoid infinite
    /// recursion, we give up. Ignorance is bliss.
    #[inline]
    pub unsafe fn max_match(&self) -> i32 { Tree::INFINITY }

    #[inline]
    pub unsafe fn captures(&self) -> Ptr<ZoneList<Ptr<Capture>>> { self.captures.p() }

    #[inline]
    pub unsafe fn add_capture(&self, capture: Ptr<Capture>, zone: Ptr<Zone>) { self.captures.add_2(capture, zone); }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<ZoneVector<u16>> { self.name }

    #[inline]
    pub unsafe fn set_name(&self, name: Ptr<ZoneVector<u16>>) { self.m().name = name; }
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
    type_info: ptr::null(),
    slots: BackReferenceVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<BackReference>());
        },
        accept: |p0, p1, p2| unsafe { (*p0).accept(Ptr::new(p1), Ptr::new(p2)).raw() },
        to_node_impl: |p0, p1, p2| unsafe {
            let p_ = (*p0).to_node_impl(Ptr::new(p1), Ptr::new(p2));
            p_.raw()
        },
        is_text_element: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text_element() },
        is_certainly_anchored_at_start: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Tree).is_certainly_anchored_at_start(p1)
        },
        is_certainly_anchored_at_end: |p0, p1| unsafe { Ptr::new(p0 as *mut Tree).is_certainly_anchored_at_end(p1) },
        min_match: |p0| unsafe { (*p0).min_match() },
        max_match: |p0| unsafe { (*p0).max_match() },
        capture_registers: |p0, p1| unsafe { Ptr::new(p0 as *mut Tree).capture_registers(Ptr::new(p1)) },
        append_to_text: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Tree).append_to_text(Ptr::new(p1), Ptr::new(p2)) },
        as_disjunction: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_disjunction();
            p_.raw()
        },
        is_disjunction: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_disjunction() },
        as_alternative: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_alternative();
            p_.raw()
        },
        is_alternative: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_alternative() },
        as_assertion: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_assertion();
            p_.raw()
        },
        is_assertion: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_assertion() },
        as_class_ranges: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_ranges();
            p_.raw()
        },
        is_class_ranges: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_ranges() },
        as_class_set_operand: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_operand();
            p_.raw()
        },
        is_class_set_operand: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_operand() },
        as_class_set_expression: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_expression();
            p_.raw()
        },
        is_class_set_expression: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_expression() },
        as_atom: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_atom();
            p_.raw()
        },
        is_atom: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_atom() },
        as_quantifier: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_quantifier();
            p_.raw()
        },
        is_quantifier: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_quantifier() },
        as_capture: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_capture();
            p_.raw()
        },
        is_capture: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_capture() },
        as_group: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_group();
            p_.raw()
        },
        is_group: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_group() },
        as_lookaround: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_lookaround();
            p_.raw()
        },
        is_lookaround: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_lookaround() },
        as_back_reference: |p0| unsafe {
            let p_ = (*p0).as_back_reference();
            p_.raw()
        },
        is_back_reference: |p0| unsafe { (*p0).is_back_reference() },
        as_empty: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_empty();
            p_.raw()
        },
        is_empty: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_empty() },
        as_text: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_text();
            p_.raw()
        },
        is_text: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Empty {
    pub base: Tree,
}

rt::derives!(Empty, base: Tree);

impl Empty {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Tree::new() };
        this.vptr = Ptr::new(rt::table!(EMPTY_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { Tree::destroy(self); }

    #[inline]
    pub unsafe fn min_match(&self) -> i32 { 0 }

    #[inline]
    pub unsafe fn max_match(&self) -> i32 { 0 }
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
    type_info: ptr::null(),
    slots: EmptyVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Empty>());
        },
        accept: |p0, p1, p2| unsafe { (*p0).accept(Ptr::new(p1), Ptr::new(p2)).raw() },
        to_node_impl: |p0, p1, p2| unsafe {
            let p_ = (*p0).to_node_impl(Ptr::new(p1), Ptr::new(p2));
            p_.raw()
        },
        is_text_element: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text_element() },
        is_certainly_anchored_at_start: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Tree).is_certainly_anchored_at_start(p1)
        },
        is_certainly_anchored_at_end: |p0, p1| unsafe { Ptr::new(p0 as *mut Tree).is_certainly_anchored_at_end(p1) },
        min_match: |p0| unsafe { (*p0).min_match() },
        max_match: |p0| unsafe { (*p0).max_match() },
        capture_registers: |p0, p1| unsafe { Ptr::new(p0 as *mut Tree).capture_registers(Ptr::new(p1)) },
        append_to_text: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Tree).append_to_text(Ptr::new(p1), Ptr::new(p2)) },
        as_disjunction: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_disjunction();
            p_.raw()
        },
        is_disjunction: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_disjunction() },
        as_alternative: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_alternative();
            p_.raw()
        },
        is_alternative: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_alternative() },
        as_assertion: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_assertion();
            p_.raw()
        },
        is_assertion: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_assertion() },
        as_class_ranges: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_ranges();
            p_.raw()
        },
        is_class_ranges: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_ranges() },
        as_class_set_operand: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_operand();
            p_.raw()
        },
        is_class_set_operand: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_operand() },
        as_class_set_expression: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_class_set_expression();
            p_.raw()
        },
        is_class_set_expression: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_class_set_expression() },
        as_atom: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_atom();
            p_.raw()
        },
        is_atom: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_atom() },
        as_quantifier: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_quantifier();
            p_.raw()
        },
        is_quantifier: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_quantifier() },
        as_capture: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_capture();
            p_.raw()
        },
        is_capture: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_capture() },
        as_group: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_group();
            p_.raw()
        },
        is_group: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_group() },
        as_lookaround: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_lookaround();
            p_.raw()
        },
        is_lookaround: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_lookaround() },
        as_back_reference: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_back_reference();
            p_.raw()
        },
        is_back_reference: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_back_reference() },
        as_empty: |p0| unsafe {
            let p_ = (*p0).as_empty();
            p_.raw()
        },
        is_empty: |p0| unsafe { (*p0).is_empty() },
        as_text: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Tree).as_text();
            p_.raw()
        },
        is_text: |p0| unsafe { Ptr::new(p0 as *mut Tree).is_text() },
    },
},));

impl Alternative {
    pub unsafe fn accept(&self, visitor: Ptr<Visitor>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        visitor.visit_alternative(self.p(), data)
    }
}

impl Assertion {
    pub unsafe fn accept(&self, visitor: Ptr<Visitor>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        visitor.visit_assertion(self.p(), data)
    }
}

impl Atom {
    pub unsafe fn accept(&self, visitor: Ptr<Visitor>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        visitor.visit_atom(self.p(), data)
    }
}

impl BackReference {
    pub unsafe fn accept(&self, visitor: Ptr<Visitor>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        visitor.visit_back_reference(self.p(), data)
    }
}

impl Capture {
    pub unsafe fn accept(&self, visitor: Ptr<Visitor>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        visitor.visit_capture(self.p(), data)
    }
}

impl ClassRanges {
    pub unsafe fn accept(&self, visitor: Ptr<Visitor>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        visitor.visit_class_ranges(self.p(), data)
    }
}

impl ClassSetExpression {
    pub unsafe fn accept(&self, visitor: Ptr<Visitor>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        visitor.visit_class_set_expression(self.p(), data)
    }
}

impl ClassSetOperand {
    pub unsafe fn accept(&self, visitor: Ptr<Visitor>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        visitor.visit_class_set_operand(self.p(), data)
    }
}

impl Disjunction {
    pub unsafe fn accept(&self, visitor: Ptr<Visitor>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        visitor.visit_disjunction(self.p(), data)
    }
}

impl Empty {
    pub unsafe fn accept(&self, visitor: Ptr<Visitor>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        visitor.visit_empty(self.p(), data)
    }
}

impl Group {
    pub unsafe fn accept(&self, visitor: Ptr<Visitor>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        visitor.visit_group(self.p(), data)
    }
}

impl Lookaround {
    pub unsafe fn accept(&self, visitor: Ptr<Visitor>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        visitor.visit_lookaround(self.p(), data)
    }
}

impl Quantifier {
    pub unsafe fn accept(&self, visitor: Ptr<Visitor>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        visitor.visit_quantifier(self.p(), data)
    }
}

impl Text {
    pub unsafe fn accept(&self, visitor: Ptr<Visitor>, data: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        visitor.visit_text(self.p(), data)
    }
}

impl Tree {
    pub unsafe fn as_alternative(&self) -> Ptr<Alternative> { Ptr::null() }

    pub unsafe fn as_assertion(&self) -> Ptr<Assertion> { Ptr::null() }

    pub unsafe fn as_atom(&self) -> Ptr<Atom> { Ptr::null() }

    pub unsafe fn as_back_reference(&self) -> Ptr<BackReference> { Ptr::null() }

    pub unsafe fn as_capture(&self) -> Ptr<Capture> { Ptr::null() }

    pub unsafe fn as_class_ranges(&self) -> Ptr<ClassRanges> { Ptr::null() }

    pub unsafe fn as_class_set_expression(&self) -> Ptr<ClassSetExpression> { Ptr::null() }

    pub unsafe fn as_class_set_operand(&self) -> Ptr<ClassSetOperand> { Ptr::null() }

    pub unsafe fn as_disjunction(&self) -> Ptr<Disjunction> { Ptr::null() }

    pub unsafe fn as_empty(&self) -> Ptr<Empty> { Ptr::null() }

    pub unsafe fn as_group(&self) -> Ptr<Group> { Ptr::null() }

    pub unsafe fn as_lookaround(&self) -> Ptr<Lookaround> { Ptr::null() }

    pub unsafe fn as_quantifier(&self) -> Ptr<Quantifier> { Ptr::null() }

    pub unsafe fn as_text(&self) -> Ptr<Text> { Ptr::null() }

    pub unsafe fn is_alternative(&self) -> bool { false }

    pub unsafe fn is_assertion(&self) -> bool { false }

    pub unsafe fn is_atom(&self) -> bool { false }

    pub unsafe fn is_back_reference(&self) -> bool { false }

    pub unsafe fn is_capture(&self) -> bool { false }

    pub unsafe fn is_class_ranges(&self) -> bool { false }

    pub unsafe fn is_class_set_expression(&self) -> bool { false }

    pub unsafe fn is_class_set_operand(&self) -> bool { false }

    pub unsafe fn is_disjunction(&self) -> bool { false }

    pub unsafe fn is_empty(&self) -> bool { false }

    pub unsafe fn is_group(&self) -> bool { false }

    pub unsafe fn is_lookaround(&self) -> bool { false }

    pub unsafe fn is_quantifier(&self) -> bool { false }

    pub unsafe fn is_text(&self) -> bool { false }
}

impl Alternative {
    pub unsafe fn as_alternative(&self) -> Ptr<Self> { self.p() }

    pub unsafe fn is_alternative(&self) -> bool { true }
}

impl Assertion {
    pub unsafe fn as_assertion(&self) -> Ptr<Self> { self.p() }

    pub unsafe fn is_assertion(&self) -> bool { true }
}

impl Atom {
    pub unsafe fn as_atom(&self) -> Ptr<Self> { self.p() }

    pub unsafe fn is_atom(&self) -> bool { true }
}

impl BackReference {
    pub unsafe fn as_back_reference(&self) -> Ptr<Self> { self.p() }

    pub unsafe fn is_back_reference(&self) -> bool { true }
}

impl Capture {
    pub unsafe fn as_capture(&self) -> Ptr<Self> { self.p() }

    pub unsafe fn is_capture(&self) -> bool { true }
}

impl ClassRanges {
    pub unsafe fn as_class_ranges(&self) -> Ptr<Self> { self.p() }

    pub unsafe fn is_class_ranges(&self) -> bool { true }
}

impl ClassSetExpression {
    pub unsafe fn as_class_set_expression(&self) -> Ptr<Self> { self.p() }

    pub unsafe fn is_class_set_expression(&self) -> bool { true }
}

impl ClassSetOperand {
    pub unsafe fn as_class_set_operand(&self) -> Ptr<Self> { self.p() }

    pub unsafe fn is_class_set_operand(&self) -> bool { true }
}

impl Disjunction {
    pub unsafe fn as_disjunction(&self) -> Ptr<Self> { self.p() }

    pub unsafe fn is_disjunction(&self) -> bool { true }
}

impl Empty {
    pub unsafe fn as_empty(&self) -> Ptr<Self> { self.p() }

    pub unsafe fn is_empty(&self) -> bool { true }
}

impl Group {
    pub unsafe fn as_group(&self) -> Ptr<Self> { self.p() }

    pub unsafe fn is_group(&self) -> bool { true }
}

impl Lookaround {
    pub unsafe fn as_lookaround(&self) -> Ptr<Self> { self.p() }

    pub unsafe fn is_lookaround(&self) -> bool { true }
}

impl Quantifier {
    pub unsafe fn as_quantifier(&self) -> Ptr<Self> { self.p() }

    pub unsafe fn is_quantifier(&self) -> bool { true }
}

impl Text {
    pub unsafe fn as_text(&self) -> Ptr<Self> { self.p() }

    pub unsafe fn is_text(&self) -> bool { true }
}

impl StackLimiter {
    pub unsafe fn is_overflowed(&self) -> bool {
        if self.budget > 0 {
            return false;
        }
        // This can be a little slow so we don't do it until the soft budget has been
        // exhausted.
        StackLimitCheck::new(Isolate::Current()).has_overflowed()
    }
}

impl Group {
    pub unsafe fn capture_registers(&self, limiter: Ptr<StackLimiter>) -> Interval {
        if limiter.is_overflowed() {
            return Interval::invalid();
        }
        let mut t = rt::room!(StackLimiter);
        self.body.dyn_capture_registers({
            (*limiter).sub(t.p(), 1);
            t.p()
        })
    }
}

pub unsafe fn list_capture_registers(limiter: Ptr<StackLimiter>, children: Ptr<ZoneList<Ptr<Tree>>>) -> Interval {
    if limiter.is_overflowed() {
        return Interval::invalid();
    }
    let mut result = Interval::empty();
    let mut i: i32 = 0;
    while i < children.length() {
        {
            let mut t = rt::room!(StackLimiter);
            result = result.union_((*children.at(i)).dyn_capture_registers({
                (*limiter).sub(t.p(), 1);
                t.p()
            }));
        }
        i += 1;
    }
    result
}

impl Alternative {
    pub unsafe fn capture_registers(&self, limiter: Ptr<StackLimiter>) -> Interval {
        rt::local!(StackLimiter, mut t = (*limiter).sub(1));
        list_capture_registers(t.p(), self.nodes())
    }
}

impl Disjunction {
    pub unsafe fn capture_registers(&self, limiter: Ptr<StackLimiter>) -> Interval {
        rt::local!(StackLimiter, mut t = (*limiter).sub(1));
        list_capture_registers(t.p(), self.alternatives())
    }
}

impl Lookaround {
    pub unsafe fn capture_registers(&self, limiter: Ptr<StackLimiter>) -> Interval {
        if limiter.is_overflowed() {
            return Interval::invalid();
        }
        let mut t = rt::room!(StackLimiter);
        self.body().dyn_capture_registers({
            (*limiter).sub(t.p(), 1);
            t.p()
        })
    }
}

impl Capture {
    pub unsafe fn capture_registers(&self, limiter: Ptr<StackLimiter>) -> Interval {
        if limiter.is_overflowed() {
            return Interval::invalid();
        }
        let self_ = Interval::with_from(Self::start_register(self.index()), Self::end_register(self.index()));
        let mut t = rt::room!(StackLimiter);
        self_.union_(self.body().dyn_capture_registers({
            (*limiter).sub(t.p(), 1);
            t.p()
        }))
    }
}

impl Quantifier {
    pub unsafe fn capture_registers(&self, limiter: Ptr<StackLimiter>) -> Interval {
        if limiter.is_overflowed() {
            return Interval::invalid();
        }
        let mut t = rt::room!(StackLimiter);
        self.body().dyn_capture_registers({
            (*limiter).sub(t.p(), 1);
            t.p()
        })
    }
}

impl Assertion {
    pub unsafe fn is_certainly_anchored_at_start(&self, budget: i32) -> bool {
        matches!(self.assertion_type(), AssertionType::START_OF_INPUT)
    }

    pub unsafe fn is_certainly_anchored_at_end(&self, budget: i32) -> bool {
        matches!(self.assertion_type(), AssertionType::END_OF_INPUT)
    }
}

impl Alternative {
    pub unsafe fn is_certainly_anchored_at_start(&self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        let nodes = self.nodes();
        let mut i: i32 = 0;
        while i < nodes.length() {
            let node = *nodes.at(i);
            if node.dyn_is_certainly_anchored_at_start(budget - 1) {
                return true;
            }
            if node.max_match() > 0 {
                return false;
            }
            i += 1;
        }
        false
    }

    pub unsafe fn is_certainly_anchored_at_end(&self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        let nodes = self.nodes();
        let mut i = nodes.length().wrapping_sub(1);
        while i >= 0 {
            let node = *nodes.at(i);
            if node.dyn_is_certainly_anchored_at_end(budget - 1) {
                return true;
            }
            if node.max_match() > 0 {
                return false;
            }
            i -= 1;
        }
        false
    }
}

impl Disjunction {
    pub unsafe fn is_certainly_anchored_at_start(&self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        let alternatives = self.alternatives();
        let mut i: i32 = 0;
        while i < alternatives.length() {
            if !(*alternatives.at(i)).dyn_is_certainly_anchored_at_start(budget - 1) {
                return false;
            }
            i += 1;
        }
        true
    }

    pub unsafe fn is_certainly_anchored_at_end(&self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        let alternatives = self.alternatives();
        let mut i: i32 = 0;
        while i < alternatives.length() {
            if !(*alternatives.at(i)).dyn_is_certainly_anchored_at_end(budget - 1) {
                return false;
            }
            i += 1;
        }
        true
    }
}

impl Lookaround {
    pub unsafe fn is_certainly_anchored_at_start(&self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        self.is_positive()
            && matches!(self.type_(), LookaroundType::LOOKAHEAD)
            && self.body().dyn_is_certainly_anchored_at_start(budget - 1)
    }
}

impl Capture {
    pub unsafe fn is_certainly_anchored_at_start(&self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        self.body().dyn_is_certainly_anchored_at_start(budget - 1)
    }

    pub unsafe fn is_certainly_anchored_at_end(&self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        self.body().dyn_is_certainly_anchored_at_end(budget - 1)
    }
}

impl Disjunction {
    pub unsafe fn construct(&self, alternatives: Ptr<ZoneList<Ptr<Tree>>>) {
        *self.p().cast::<Tree>().m() = Tree::new();
        self.m().vptr = Ptr::new(rt::table!(DISJUNCTION_VTABLE));
        self.m().alternatives = alternatives;
        // DCHECK_LT(1, alternatives->length());
        let first_alternative = *alternatives.at(0);
        self.m().min_match = first_alternative.min_match();
        self.m().max_match = first_alternative.max_match();
        let mut i: i32 = 1;
        while i < alternatives.length() {
            let alternative = *alternatives.at(i);
            self.m().min_match = *min(self.min_match.p(), Ptr::to(&mut alternative.min_match()));
            self.m().max_match = *max(self.max_match.p(), Ptr::to(&mut alternative.max_match()));
            i += 1;
        }
    }
}

pub unsafe fn increase_by(previous: i32, increase: i32) -> i32 {
    if Tree::INFINITY.wrapping_sub(previous) < increase { Tree::INFINITY } else { previous.wrapping_add(increase) }
}

impl Alternative {
    pub unsafe fn construct(&self, nodes: Ptr<ZoneList<Ptr<Tree>>>) {
        *self.p().cast::<Tree>().m() = Tree::new();
        self.m().vptr = Ptr::new(rt::table!(ALTERNATIVE_VTABLE));
        self.m().nodes = nodes;
        // DCHECK_LT(1, nodes->length());
        self.m().min_match = 0;
        self.m().max_match = 0;
        let mut i: i32 = 0;
        while i < nodes.length() {
            let node = *nodes.at(i);
            let node_min_match = node.min_match();
            self.m().min_match = increase_by(self.min_match, node_min_match);
            let node_max_match = node.max_match();
            self.m().max_match = increase_by(self.max_match, node_max_match);
            i += 1;
        }
    }
}

impl ClassSetOperand {
    pub unsafe fn construct(&self, ranges: Ptr<ZoneList<CharacterRange>>, strings: Ptr<CharacterClassStrings>) {
        *self.p().cast::<Tree>().m() = Tree::new();
        self.m().vptr = Ptr::new(rt::table!(CLASS_SET_OPERAND_VTABLE));
        self.m().ranges = ranges;
        self.m().strings = strings;
        rt::dcheck!(!ranges.is_null());
        self.m().min_match = 0;
        self.m().max_match = 0;
        if !ranges.is_empty() {
            self.m().min_match = 1;
            self.m().max_match = 2;
        }
        if self.has_strings() {
            let begin = MapTree::begin_mut(&*strings);
            let end = MapTree::end_mut(&*strings);
            while map::ne(begin, end) {
                let string = *begin.deref();
                self.m().min_match = *min(self.min_match.p(), Ptr::to(&mut string.second.min_match()));
                self.m().max_match = *max(self.max_match.p(), Ptr::to(&mut string.second.max_match()));
                begin.inc();
            }
        }
    }
}

impl ClassSetExpression {
    pub unsafe fn construct(
        &self,
        op: OperationType,
        is_negated: bool,
        may_contain_strings: bool,
        operands: Ptr<ZoneList<Ptr<Tree>>>,
    ) {
        *self.p().cast::<Tree>().m() = Tree::new();
        self.m().vptr = Ptr::new(rt::table!(CLASS_SET_EXPRESSION_VTABLE));
        self.m().operation = op;
        self.m().is_negated = is_negated;
        self.m().may_contain_strings = may_contain_strings;
        self.m().operands = operands;
        rt::dcheck!(!operands.is_null());
        if is_negated {
            rt::dcheck!(!self.may_contain_strings);
            // We don't know anything about max matches for negated classes.
            // As there are no strings involved, assume that we can match a unicode
            // character (2 code points).
            self.m().max_match = 2;
        } else {
            self.m().max_match = 0;
            for operand in rt::values(operands.begin_mut(), operands.end_mut()) {
                self.m().max_match = *max(self.max_match.p(), Ptr::to(&mut operand.max_match()));
            }
        }
    }

    /// Create an empty class set expression (matches everything if |is_negated|,
    /// nothing otherwise).
    pub unsafe fn empty(zone: Ptr<Zone>, is_negated: bool) -> Ptr<Self> {
        let ranges = zone.make(ZoneList::<CharacterRange>::new(0, zone));
        let op = zone.make_class_set_operand(ranges, Ptr::null());
        let operands = zone.make(ZoneList::<Ptr<Tree>>::new(1, zone));
        (*operands).add_2(op.cast(), zone);
        zone.make_class_set_expression(OperationType::Union, is_negated, false, operands)
    }
}

impl Text {
    pub unsafe fn starts_with_atom(&self) -> bool {
        if self.elements.length() == 0 {
            return false;
        }
        matches!(self.elements.at(0).text_type(), TextType::ATOM)
    }

    pub unsafe fn first_atom(&self) -> Ptr<Atom> { self.elements.at(0).atom() }
}

impl ClassRanges {
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        ranges: Ptr<ZoneList<CharacterRange>>,
        class_ranges_flags: Flags<u32, u32, u32>,
    ) {
        *self.p().cast::<Tree>().m() = Tree::new();
        self.m().vptr = Ptr::new(rt::table!(CLASS_RANGES_VTABLE));
        self.m().set = CharacterSet::from_character_range(ranges);
        self.m().class_ranges_flags = class_ranges_flags;
        // Convert the empty set of ranges to the negated everything() range.
        if ranges.is_empty() {
            (*ranges).add(Ptr::to(&mut CharacterRange::everything()), zone);
            self.class_ranges_flags.bitxor_assign_2(Self::NEGATED);
        }
        if !self.is_negated() && !self.is_certainly_two_code_points() && self.no_case_folding_needed() {
            // Perhaps we can detect that it is always two code points.
            let mut found_basic_plane = false;
            for i in 0..ranges.length() {
                if ranges.at(i).from() < 0x10000 {
                    found_basic_plane = true;
                    break;
                }
            }
            if !found_basic_plane {
                self.class_ranges_flags.bitor_assign(Self::IS_CERTAINLY_TWO_CODE_POINTS);
            }
        }
    }
}
