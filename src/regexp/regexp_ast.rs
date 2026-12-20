// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-ast.cc, src/regexp/regexp-ast.h

use crate::lib::__algorithm::max::max_i32;
use crate::lib::__algorithm::min::min_i32;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_iterator_8fad};
use crate::lib::__utility::pair::pair_const_Vector_const_u32_Tree_ptr;
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_Vector_const_u32_40d0};
use crate::opaque::__value_type_Vector_const_u32_Tree_ptr;
use crate::src::base::flags::{Flags, base_op_and_T_T_26ac5};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::common::globals::kMaxInt;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::regexp::regexp_compiler::Compiler;
use crate::src::regexp::regexp_nodes::Node;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{CharacterClassStrings, ZoneVector};
use crate::src::zone::zone_list::ZoneList;

impl Alternative {
    pub unsafe fn Accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(visitor as *const *const Visitor_vtable)).VisitAlternative)(visitor, this, data)
    }
}

impl Assertion {
    pub unsafe fn Accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(visitor as *const *const Visitor_vtable)).VisitAssertion)(visitor, this, data)
    }
}

impl Atom {
    pub unsafe fn Accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(visitor as *const *const Visitor_vtable)).VisitAtom)(visitor, this, data)
    }
}

impl BackReference {
    pub unsafe fn Accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(visitor as *const *const Visitor_vtable)).VisitBackReference)(visitor, this, data)
    }
}

impl Capture {
    pub unsafe fn Accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(visitor as *const *const Visitor_vtable)).VisitCapture)(visitor, this, data)
    }
}

impl ClassRanges {
    pub unsafe fn Accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(visitor as *const *const Visitor_vtable)).VisitClassRanges)(visitor, this, data)
    }
}

impl ClassSetExpression {
    pub unsafe fn Accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(visitor as *const *const Visitor_vtable)).VisitClassSetExpression)(visitor, this, data)
    }
}

impl ClassSetOperand {
    pub unsafe fn Accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(visitor as *const *const Visitor_vtable)).VisitClassSetOperand)(visitor, this, data)
    }
}

impl Disjunction {
    pub unsafe fn Accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(visitor as *const *const Visitor_vtable)).VisitDisjunction)(visitor, this, data)
    }
}

impl Empty {
    pub unsafe fn Accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(visitor as *const *const Visitor_vtable)).VisitEmpty)(visitor, this, data)
    }
}

impl Group {
    pub unsafe fn Accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(visitor as *const *const Visitor_vtable)).VisitGroup)(visitor, this, data)
    }
}

impl Lookaround {
    pub unsafe fn Accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(visitor as *const *const Visitor_vtable)).VisitLookaround)(visitor, this, data)
    }
}

impl Quantifier {
    pub unsafe fn Accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(visitor as *const *const Visitor_vtable)).VisitQuantifier)(visitor, this, data)
    }
}

impl Text {
    pub unsafe fn Accept(this: *mut Self, visitor: *mut Visitor, data: *mut rt::c_void) -> *mut rt::c_void {
        ((**(visitor as *const *const Visitor_vtable)).VisitText)(visitor, this, data)
    }
}

impl Tree {
    pub unsafe fn AsAlternative(this: *mut Self) -> *mut Alternative { std::ptr::null_mut::<Alternative>() }

    pub unsafe fn AsAssertion(this: *mut Self) -> *mut Assertion { std::ptr::null_mut::<Assertion>() }

    pub unsafe fn AsAtom(this: *mut Self) -> *mut Atom { std::ptr::null_mut::<Atom>() }

    pub unsafe fn AsBackReference(this: *mut Self) -> *mut BackReference { std::ptr::null_mut::<BackReference>() }

    pub unsafe fn AsCapture(this: *mut Self) -> *mut Capture { std::ptr::null_mut::<Capture>() }

    pub unsafe fn AsClassRanges(this: *mut Self) -> *mut ClassRanges { std::ptr::null_mut::<ClassRanges>() }

    pub unsafe fn AsClassSetExpression(this: *mut Self) -> *mut ClassSetExpression {
        std::ptr::null_mut::<ClassSetExpression>()
    }

    pub unsafe fn AsClassSetOperand(this: *mut Self) -> *mut ClassSetOperand { std::ptr::null_mut::<ClassSetOperand>() }

    pub unsafe fn AsDisjunction(this: *mut Self) -> *mut Disjunction { std::ptr::null_mut::<Disjunction>() }

    pub unsafe fn AsEmpty(this: *mut Self) -> *mut Empty { std::ptr::null_mut::<Empty>() }

    pub unsafe fn AsGroup(this: *mut Self) -> *mut Group { std::ptr::null_mut::<Group>() }

    pub unsafe fn AsLookaround(this: *mut Self) -> *mut Lookaround { std::ptr::null_mut::<Lookaround>() }

    pub unsafe fn AsQuantifier(this: *mut Self) -> *mut Quantifier { std::ptr::null_mut::<Quantifier>() }

    pub unsafe fn AsText(this: *mut Self) -> *mut Text { std::ptr::null_mut::<Text>() }

    pub unsafe fn IsAlternative(this: *mut Self) -> bool { false }

    pub unsafe fn IsAssertion(this: *mut Self) -> bool { false }

    pub unsafe fn IsAtom(this: *mut Self) -> bool { false }

    pub unsafe fn IsBackReference(this: *mut Self) -> bool { false }

    pub unsafe fn IsCapture(this: *mut Self) -> bool { false }

    pub unsafe fn IsClassRanges(this: *mut Self) -> bool { false }

    pub unsafe fn IsClassSetExpression(this: *mut Self) -> bool { false }

    pub unsafe fn IsClassSetOperand(this: *mut Self) -> bool { false }

    pub unsafe fn IsDisjunction(this: *mut Self) -> bool { false }

    pub unsafe fn IsEmpty(this: *mut Self) -> bool { false }

    pub unsafe fn IsGroup(this: *mut Self) -> bool { false }

    pub unsafe fn IsLookaround(this: *mut Self) -> bool { false }

    pub unsafe fn IsQuantifier(this: *mut Self) -> bool { false }

    pub unsafe fn IsText(this: *mut Self) -> bool { false }
}

impl Alternative {
    pub unsafe fn AsAlternative(this: *mut Self) -> *mut Self { this }

    pub unsafe fn IsAlternative(this: *mut Self) -> bool { true }
}

impl Assertion {
    pub unsafe fn AsAssertion(this: *mut Self) -> *mut Self { this }

    pub unsafe fn IsAssertion(this: *mut Self) -> bool { true }
}

impl Atom {
    pub unsafe fn AsAtom(this: *mut Self) -> *mut Self { this }

    pub unsafe fn IsAtom(this: *mut Self) -> bool { true }
}

impl BackReference {
    pub unsafe fn AsBackReference(this: *mut Self) -> *mut Self { this }

    pub unsafe fn IsBackReference(this: *mut Self) -> bool { true }
}

impl Capture {
    pub unsafe fn AsCapture(this: *mut Self) -> *mut Self { this }

    pub unsafe fn IsCapture(this: *mut Self) -> bool { true }
}

impl ClassRanges {
    pub unsafe fn AsClassRanges(this: *mut Self) -> *mut Self { this }

    pub unsafe fn IsClassRanges(this: *mut Self) -> bool { true }
}

impl ClassSetExpression {
    pub unsafe fn AsClassSetExpression(this: *mut Self) -> *mut Self { this }

    pub unsafe fn IsClassSetExpression(this: *mut Self) -> bool { true }
}

impl ClassSetOperand {
    pub unsafe fn AsClassSetOperand(this: *mut Self) -> *mut Self { this }

    pub unsafe fn IsClassSetOperand(this: *mut Self) -> bool { true }
}

impl Disjunction {
    pub unsafe fn AsDisjunction(this: *mut Self) -> *mut Self { this }

    pub unsafe fn IsDisjunction(this: *mut Self) -> bool { true }
}

impl Empty {
    pub unsafe fn AsEmpty(this: *mut Self) -> *mut Self { this }

    pub unsafe fn IsEmpty(this: *mut Self) -> bool { true }
}

impl Group {
    pub unsafe fn AsGroup(this: *mut Self) -> *mut Self { this }

    pub unsafe fn IsGroup(this: *mut Self) -> bool { true }
}

impl Lookaround {
    pub unsafe fn AsLookaround(this: *mut Self) -> *mut Self { this }

    pub unsafe fn IsLookaround(this: *mut Self) -> bool { true }
}

impl Quantifier {
    pub unsafe fn AsQuantifier(this: *mut Self) -> *mut Self { this }

    pub unsafe fn IsQuantifier(this: *mut Self) -> bool { true }
}

impl Text {
    pub unsafe fn AsText(this: *mut Self) -> *mut Self { this }

    pub unsafe fn IsText(this: *mut Self) -> bool { true }
}

impl StackLimiter {
    pub unsafe fn IsOverflowed(this: *mut Self) -> bool {
        if (*this).budget_ > 0 {
            return false;
        }
        // This can be a little slow so we don't do it until the soft budget has been
        // exhausted.
        StackLimitCheck::new(Isolate::Current()).HasOverflowed()
    }
}

impl Group {
    pub unsafe fn CaptureRegisters(this: *mut Self, limiter: *mut StackLimiter) -> Interval {
        if StackLimiter::IsOverflowed(limiter) {
            return Interval::Invalid();
        }
        {
            let mut t_1 = rt::room!(StackLimiter);
            ((**((*this).body_ as *const *const Tree_vtable)).CaptureRegisters)((*this).body_, {
                StackLimiter::op_sub(&raw mut t_1, limiter, 1);
                &raw mut t_1
            })
        }
    }
}

pub unsafe fn ListCaptureRegisters(limiter: *mut StackLimiter, children: *mut ZoneList<*mut Tree>) -> Interval {
    if StackLimiter::IsOverflowed(limiter) {
        return Interval::Invalid();
    }
    let mut result = Interval::Empty();
    let mut i: i32 = 0;
    while i < ZoneList::<*mut Tree>::length(children) {
        {
            let mut t_2 = rt::room!(StackLimiter);
            let this_1 = *ZoneList::<*mut Tree>::at(children, i);
            result = Interval::Union(
                &raw mut result,
                ((**(this_1 as *const *const Tree_vtable)).CaptureRegisters)(this_1, {
                    StackLimiter::op_sub(&raw mut t_2, limiter, 1);
                    &raw mut t_2
                }),
            );
        }
        i = i.wrapping_add(1);
    }
    result
}

impl Alternative {
    pub unsafe fn CaptureRegisters(this: *mut Self, limiter: *mut StackLimiter) -> Interval {
        let mut t_1 = rt::room!(StackLimiter);
        StackLimiter::op_sub(&raw mut t_1, limiter, 1);
        ListCaptureRegisters(&raw mut t_1, Self::nodes(this))
    }
}

impl Disjunction {
    pub unsafe fn CaptureRegisters(this: *mut Self, limiter: *mut StackLimiter) -> Interval {
        let mut t_1 = rt::room!(StackLimiter);
        StackLimiter::op_sub(&raw mut t_1, limiter, 1);
        ListCaptureRegisters(&raw mut t_1, Self::alternatives(this))
    }
}

impl Lookaround {
    pub unsafe fn CaptureRegisters(this: *mut Self, limiter: *mut StackLimiter) -> Interval {
        if StackLimiter::IsOverflowed(limiter) {
            return Interval::Invalid();
        }
        {
            let mut t_2 = rt::room!(StackLimiter);
            let this_1 = Self::body(this);
            ((**(this_1 as *const *const Tree_vtable)).CaptureRegisters)(this_1, {
                StackLimiter::op_sub(&raw mut t_2, limiter, 1);
                &raw mut t_2
            })
        }
    }
}

impl Capture {
    pub unsafe fn CaptureRegisters(this: *mut Self, limiter: *mut StackLimiter) -> Interval {
        if StackLimiter::IsOverflowed(limiter) {
            return Interval::Invalid();
        }
        let mut self_ = Interval::new_i32(Self::StartRegister(Self::index(this)), Self::EndRegister(Self::index(this)));
        {
            let mut t_2 = rt::room!(StackLimiter);
            let this_1 = Self::body(this);
            Interval::Union(
                &raw mut self_,
                ((**(this_1 as *const *const Tree_vtable)).CaptureRegisters)(this_1, {
                    StackLimiter::op_sub(&raw mut t_2, limiter, 1);
                    &raw mut t_2
                }),
            )
        }
    }
}

impl Quantifier {
    pub unsafe fn CaptureRegisters(this: *mut Self, limiter: *mut StackLimiter) -> Interval {
        if StackLimiter::IsOverflowed(limiter) {
            return Interval::Invalid();
        }
        {
            let mut t_2 = rt::room!(StackLimiter);
            let this_1 = Self::body(this);
            ((**(this_1 as *const *const Tree_vtable)).CaptureRegisters)(this_1, {
                StackLimiter::op_sub(&raw mut t_2, limiter, 1);
                &raw mut t_2
            })
        }
    }
}

impl Assertion {
    pub unsafe fn IsCertainlyAnchoredAtStart(this: *mut Self, budget: i32) -> bool {
        Self::assertion_type(this) == assertion_type::START_OF_INPUT
    }

    pub unsafe fn IsCertainlyAnchoredAtEnd(this: *mut Self, budget: i32) -> bool {
        Self::assertion_type(this) == assertion_type::END_OF_INPUT
    }
}

impl Alternative {
    pub unsafe fn IsCertainlyAnchoredAtStart(this: *mut Self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        let nodes = Self::nodes(this);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Tree>::length(nodes) {
            let node = *ZoneList::<*mut Tree>::at(nodes, i);
            if ((**(node as *const *const Tree_vtable)).IsCertainlyAnchoredAtStart)(node, budget.wrapping_sub(1)) {
                return true;
            }
            if ((**(node as *const *const Tree_vtable)).max_match)(node) > 0 {
                return false;
            }
            i = i.wrapping_add(1);
        }
        false
    }

    pub unsafe fn IsCertainlyAnchoredAtEnd(this: *mut Self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        let nodes = Self::nodes(this);
        let mut i = ZoneList::<*mut Tree>::length(nodes).wrapping_sub(1);
        while i >= 0 {
            let node = *ZoneList::<*mut Tree>::at(nodes, i);
            if ((**(node as *const *const Tree_vtable)).IsCertainlyAnchoredAtEnd)(node, budget.wrapping_sub(1)) {
                return true;
            }
            if ((**(node as *const *const Tree_vtable)).max_match)(node) > 0 {
                return false;
            }
            i = i.wrapping_sub(1);
        }
        false
    }
}

impl Disjunction {
    pub unsafe fn IsCertainlyAnchoredAtStart(this: *mut Self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        let alternatives = Self::alternatives(this);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Tree>::length(alternatives) {
            let this_1 = *ZoneList::<*mut Tree>::at(alternatives, i);
            if !((**(this_1 as *const *const Tree_vtable)).IsCertainlyAnchoredAtStart)(this_1, budget.wrapping_sub(1)) {
                return false;
            }
            i = i.wrapping_add(1);
        }
        true
    }

    pub unsafe fn IsCertainlyAnchoredAtEnd(this: *mut Self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        let alternatives = Self::alternatives(this);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Tree>::length(alternatives) {
            let this_1 = *ZoneList::<*mut Tree>::at(alternatives, i);
            if !((**(this_1 as *const *const Tree_vtable)).IsCertainlyAnchoredAtEnd)(this_1, budget.wrapping_sub(1)) {
                return false;
            }
            i = i.wrapping_add(1);
        }
        true
    }
}

impl Lookaround {
    pub unsafe fn IsCertainlyAnchoredAtStart(this: *mut Self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        Self::is_positive(this) && Self::type_(this) == Self::LOOKAHEAD && {
            let this_1 = Self::body(this);
            ((**(this_1 as *const *const Tree_vtable)).IsCertainlyAnchoredAtStart)(this_1, budget.wrapping_sub(1))
        }
    }
}

impl Capture {
    pub unsafe fn IsCertainlyAnchoredAtStart(this: *mut Self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        let this_1 = Self::body(this);
        ((**(this_1 as *const *const Tree_vtable)).IsCertainlyAnchoredAtStart)(this_1, budget.wrapping_sub(1))
    }

    pub unsafe fn IsCertainlyAnchoredAtEnd(this: *mut Self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        let this_1 = Self::body(this);
        ((**(this_1 as *const *const Tree_vtable)).IsCertainlyAnchoredAtEnd)(this_1, budget.wrapping_sub(1))
    }
}

impl Disjunction {
    pub unsafe fn ctor(this: *mut Self, alternatives: *mut ZoneList<*mut Tree>) {
        *(this as *mut Tree) = Tree::new();
        (*this).base.vptr = &raw const Disjunction_VTABLE.0.0.slots as *const rt::Table;
        (*this).alternatives_ = alternatives;
        let first_alternative = *ZoneList::<*mut Tree>::at(alternatives, 0);
        (*this).min_match_ = ((**(first_alternative as *const *const Tree_vtable)).min_match)(first_alternative);
        (*this).max_match_ = ((**(first_alternative as *const *const Tree_vtable)).max_match)(first_alternative);
        let mut i: i32 = 1;
        while i < ZoneList::<*mut Tree>::length(alternatives) {
            let alternative = *ZoneList::<*mut Tree>::at(alternatives, i);
            (*this).min_match_ = *min_i32(
                &raw const (*this).min_match_,
                &((**(alternative as *const *const Tree_vtable)).min_match)(alternative),
            );
            (*this).max_match_ = *max_i32(
                &raw const (*this).max_match_,
                &((**(alternative as *const *const Tree_vtable)).max_match)(alternative),
            );
            i = i.wrapping_add(1);
        }
    }
}

pub unsafe fn IncreaseBy(previous: i32, increase: i32) -> i32 {
    if Tree::kInfinity.wrapping_sub(previous) < increase { Tree::kInfinity } else { previous.wrapping_add(increase) }
}

impl Alternative {
    pub unsafe fn ctor(this: *mut Self, nodes: *mut ZoneList<*mut Tree>) {
        *(this as *mut Tree) = Tree::new();
        (*this).base.vptr = &raw const Alternative_VTABLE.0.0.slots as *const rt::Table;
        (*this).nodes_ = nodes;
        (*this).min_match_ = 0;
        (*this).max_match_ = 0;
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Tree>::length(nodes) {
            let node = *ZoneList::<*mut Tree>::at(nodes, i);
            let node_min_match: i32 = ((**(node as *const *const Tree_vtable)).min_match)(node);
            (*this).min_match_ = IncreaseBy((*this).min_match_, node_min_match);
            let node_max_match: i32 = ((**(node as *const *const Tree_vtable)).max_match)(node);
            (*this).max_match_ = IncreaseBy((*this).max_match_, node_max_match);
            i = i.wrapping_add(1);
        }
    }
}

impl ClassSetOperand {
    pub unsafe fn ctor(this: *mut Self, ranges: *mut ZoneList<CharacterRange>, strings: *mut CharacterClassStrings) {
        *(this as *mut Tree) = Tree::new();
        (*this).base.vptr = &raw const ClassSetOperand_VTABLE.0.0.slots as *const rt::Table;
        (*this).ranges_ = ranges;
        (*this).strings_ = strings;
        (*this).min_match_ = 0;
        (*this).max_match_ = 0;
        if !ZoneList::<CharacterRange>::is_empty(ranges) {
            (*this).min_match_ = 1;
            (*this).max_match_ = 2;
        }
        if Self::has_strings(this) {
            let mut begin_1 = map_Vector_const_u32_40d0::begin(strings as *mut map_Vector_const_u32_40d0);
            let end_1 = map_Vector_const_u32_40d0::end(strings as *mut map_Vector_const_u32_40d0);
            while __Cr_op_ne_T_T_c0603::<
                base_Vector_d161b<u32>,
                *mut Tree,
                __Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>,
            >(begin_1, end_1)
            {
                let string = *__map_iterator::<__tree_iterator_8fad>::__Cr_op_deref_const_c8ca7(&raw const begin_1);
                (*this).min_match_ = *min_i32(
                    &raw const (*this).min_match_,
                    &((**(string.second as *const *const Tree_vtable)).min_match)(string.second),
                );
                (*this).max_match_ = *max_i32(
                    &raw const (*this).max_match_,
                    &((**(string.second as *const *const Tree_vtable)).max_match)(string.second),
                );
                __map_iterator::<__tree_iterator_8fad>::op_inc(&raw mut begin_1);
            }
        }
    }
}

impl ClassSetExpression {
    pub unsafe fn ctor(
        this: *mut Self,
        op: ClassSetExpression_OperationType,
        is_negated: bool,
        may_contain_strings: bool,
        operands: *mut ZoneList<*mut Tree>,
    ) {
        *(this as *mut Tree) = Tree::new();
        (*this).base.vptr = &raw const ClassSetExpression_VTABLE.0.0.slots as *const rt::Table;
        (*this).operation_ = op;
        (*this).is_negated_ = is_negated;
        (*this).may_contain_strings_ = may_contain_strings;
        (*this).operands_ = operands;
        if is_negated {
            // We don't know anything about max matches for negated classes.
            // As there are no strings involved, assume that we can match a unicode
            // character (2 code points).
            (*this).max_match_ = 2;
        } else {
            (*this).max_match_ = 0;
            for operand in rt::values(ZoneList::<*mut Tree>::begin(operands), ZoneList::<*mut Tree>::end(operands)) {
                (*this).max_match_ = *max_i32(
                    &raw const (*this).max_match_,
                    &((**(operand as *const *const Tree_vtable)).max_match)(operand),
                );
            }
        }
    }

    /// Create an empty class set expression (matches everything if |is_negated|,
    /// nothing otherwise).
    pub unsafe fn Empty(zone: *mut Zone, is_negated: bool) -> *mut Self {
        let ranges = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(
            zone,
            ZoneList::<CharacterRange>::new_i32(0, zone),
        );
        let op = Zone::New_ClassSetOperand(zone, ranges, std::ptr::null_mut::<CharacterClassStrings>());
        let operands =
            Zone::internal_New_T_102_41a51::<ZoneList<*mut Tree>>(zone, ZoneList::<*mut Tree>::new_i32(1, zone));
        ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_6ae47(operands, op as *mut Tree, zone);
        Zone::New_ClassSetExpression(zone, class_set_expression_operation_type::kUnion, is_negated, false, operands)
    }
}

impl Text {
    pub unsafe fn StartsWithAtom(this: *const Self) -> bool {
        if ZoneList::<TextElement>::length(&raw const (*this).elements_) == 0 {
            return false;
        }
        (*ZoneList::<TextElement>::at(&raw const (*this).elements_, 0)).text_type() == TextElement::ATOM
    }

    pub unsafe fn FirstAtom(this: *const Self) -> *mut Atom {
        (*ZoneList::<TextElement>::at(&raw const (*this).elements_, 0)).atom()
    }
}

impl ClassRanges {
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        ranges: *mut ZoneList<CharacterRange>,
        class_ranges_flags: Flags<u32, u32>,
    ) {
        *(this as *mut Tree) = Tree::new();
        (*this).base.vptr = &raw const ClassRanges_VTABLE.0.0.slots as *const rt::Table;
        (*this).set_ = CharacterSet::new_ZoneList_CharacterRange_ptr(ranges);
        (*this).class_ranges_flags_ = class_ranges_flags;
        // Convert the empty set of ranges to the negated Everything() range.
        if ZoneList::<CharacterRange>::is_empty(ranges) {
            ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(ranges, &CharacterRange::Everything(), zone);
            Flags::<u32, u32>::base_op_xor_assign_T_8c923(&raw mut (*this).class_ranges_flags_, Self::NEGATED);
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
                Flags::<u32, u32>::base_op_or_assign_T_1775b(
                    &raw mut (*this).class_ranges_flags_,
                    Self::IS_CERTAINLY_TWO_CODE_POINTS,
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Visitor_vtable {
    pub destroy: unsafe fn(*mut Visitor),
    pub delete: unsafe fn(*mut Visitor),
    pub VisitDisjunction: unsafe fn(*mut Visitor, *mut Disjunction, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitAlternative: unsafe fn(*mut Visitor, *mut Alternative, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitAssertion: unsafe fn(*mut Visitor, *mut Assertion, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitClassRanges: unsafe fn(*mut Visitor, *mut ClassRanges, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitClassSetOperand: unsafe fn(*mut Visitor, *mut ClassSetOperand, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitClassSetExpression: unsafe fn(*mut Visitor, *mut ClassSetExpression, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitAtom: unsafe fn(*mut Visitor, *mut Atom, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitQuantifier: unsafe fn(*mut Visitor, *mut Quantifier, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitCapture: unsafe fn(*mut Visitor, *mut Capture, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitGroup: unsafe fn(*mut Visitor, *mut Group, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitLookaround: unsafe fn(*mut Visitor, *mut Lookaround, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitBackReference: unsafe fn(*mut Visitor, *mut BackReference, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitEmpty: unsafe fn(*mut Visitor, *mut Empty, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitText: unsafe fn(*mut Visitor, *mut Text, *mut rt::c_void) -> *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Visitor {
    pub vptr: *const rt::Table,
}

pub static Visitor_VTABLE: rt::Const<(rt::VTable<Visitor_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Visitor_vtable {
        destroy: Visitor::dtor,
        delete: |p0| unsafe {
            Visitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitDisjunction: |p0, p1, p2| rt::pure_virtual(),
        VisitAlternative: |p0, p1, p2| rt::pure_virtual(),
        VisitAssertion: |p0, p1, p2| rt::pure_virtual(),
        VisitClassRanges: |p0, p1, p2| rt::pure_virtual(),
        VisitClassSetOperand: |p0, p1, p2| rt::pure_virtual(),
        VisitClassSetExpression: |p0, p1, p2| rt::pure_virtual(),
        VisitAtom: |p0, p1, p2| rt::pure_virtual(),
        VisitQuantifier: |p0, p1, p2| rt::pure_virtual(),
        VisitCapture: |p0, p1, p2| rt::pure_virtual(),
        VisitGroup: |p0, p1, p2| rt::pure_virtual(),
        VisitLookaround: |p0, p1, p2| rt::pure_virtual(),
        VisitBackReference: |p0, p1, p2| rt::pure_virtual(),
        VisitEmpty: |p0, p1, p2| rt::pure_virtual(),
        VisitText: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl Visitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const Visitor_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// A simple closed interval.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Interval {
    pub from_: i32,
    pub to_: i32,
}

impl Interval {
    /// '- 1' for branchless size().
    #[inline]
    pub unsafe fn new() -> Self { Self { from_: Self::kNone, to_: Self::kNone - 1 } }

    #[inline]
    pub unsafe fn new_i32(from: i32, to: i32) -> Self { Self { from_: from, to_: to } }

    #[inline]
    pub unsafe fn Union(this: *mut Self, that: Self) -> Self {
        if !(*this).is_valid() {
            return *this;
        }
        if !that.is_valid() {
            return that;
        }
        if that.from_ == Self::kNone {
            return *this;
        }
        if (*this).from_ == Self::kNone {
            return that;
        }
        Self::new_i32((*this).from_.min(that.from_), (*this).to_.max(that.to_))
    }

    #[inline]
    pub unsafe fn Empty() -> Self { Self::new() }

    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_i32(Self::kInvalid, Self::kInvalid) }

    #[inline]
    pub unsafe fn Contains(self, value: i32) -> bool { self.from_ <= value && value <= self.to_ }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.from_ == Self::kNone }

    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.from_ != Self::kInvalid }

    #[inline]
    pub unsafe fn from(self) -> i32 { self.from_ }

    #[inline]
    pub unsafe fn to(self) -> i32 { self.to_ }

    #[inline]
    pub unsafe fn size(self) -> i32 { self.to_.wrapping_sub(self.from_).wrapping_add(1) }

    pub const kNone: i32 = -1;

    pub const kInvalid: i32 = -2;
}

/// Named standard character sets.
pub type StandardCharacterSet = i8;
pub mod standard_character_set {
    /// Like /\s/.
    pub const kWhitespace: i8 = b's' as i8;
    /// Like /\S/.
    pub const kNotWhitespace: i8 = b'S' as i8;
    /// Like /\w/.
    pub const kWord: i8 = b'w' as i8;
    /// Like /\W/.
    pub const kNotWord: i8 = b'W' as i8;
    /// Like /\d/.
    pub const kDigit: i8 = b'd' as i8;
    /// Like /\D/.
    pub const kNotDigit: i8 = b'D' as i8;
    /// The inverse of /./.
    pub const kLineTerminator: i8 = b'n' as i8;
    /// Like /./.
    pub const kNotLineTerminator: i8 = b'.' as i8;
    /// Matches every character, like /./s.
    pub const kEverything: i8 = b'*' as i8;
}

/// Represents code points (with values up to 0x10FFFF) in the range from from_
/// to to_, both ends are inclusive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharacterRange {
    pub from_: u32,
    pub to_: u32,
}

impl CharacterRange {
    #[inline]
    pub unsafe fn new() -> Self { Self { from_: 0, to_: 0 } }

    #[inline]
    pub unsafe fn Singleton(value: u32) -> Self { Self::new_u32(value, value) }

    #[inline]
    pub unsafe fn Range(from: u32, to: u32) -> Self { Self::new_u32(from, to) }

    #[inline]
    pub unsafe fn Everything() -> Self { Self::new_u32(0, Self::kMaxCodePoint as u32) }

    #[inline]
    pub unsafe fn List(zone: *mut Zone, range: Self) -> *mut ZoneList<Self> {
        let list = Zone::internal_New_T_102_41a51::<ZoneList<Self>>(zone, ZoneList::<Self>::new_i32(1, zone));
        ZoneList::<Self>::internal_Add_T_Zone_ptr_a1ac3(list, &raw const range, zone);
        list
    }

    #[inline]
    pub unsafe fn Contains(self, i: u32) -> bool { self.from_ <= i && i <= self.to_ }

    #[inline]
    pub unsafe fn from(self) -> u32 { self.from_ }

    #[inline]
    pub unsafe fn to(self) -> u32 { self.to_ }

    #[inline]
    pub unsafe fn IsEverything(self, max: u32) -> bool { self.from_ == 0 && self.to_ >= max }

    #[inline]
    pub unsafe fn new_u32(from: u32, to: u32) -> Self { Self { from_: from, to_: to } }

    pub const kMaxCodePoint: i32 = 0x10ffff;
}

#[inline]
pub unsafe fn op_eq(lhs: CharacterRange, rhs: CharacterRange) -> bool {
    lhs.from() == rhs.from() && lhs.to() == rhs.to()
}

#[inline]
pub unsafe fn op_ne(lhs: CharacterRange, rhs: CharacterRange) -> bool { !op_eq(lhs, rhs) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackLimiter {
    pub budget_: i32,
}

impl StackLimiter {
    #[inline]
    pub unsafe fn new(budget: i32) -> Self { Self { budget_: budget } }

    #[inline]
    pub unsafe fn op_sub(ret: *mut Self, this: *mut Self, value: i32) {
        *ret = Self::new((*this).budget_.wrapping_sub(value));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tree_vtable {
    pub destroy: unsafe fn(*mut Tree),
    pub delete: unsafe fn(*mut Tree),
    pub Accept: unsafe fn(*mut Tree, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub ToNodeImpl: unsafe fn(*mut Tree, *mut Compiler, *mut Node) -> *mut Node,
    pub IsTextElement: unsafe fn(*mut Tree) -> bool,
    pub IsCertainlyAnchoredAtStart: unsafe fn(*mut Tree, i32) -> bool,
    pub IsCertainlyAnchoredAtEnd: unsafe fn(*mut Tree, i32) -> bool,
    pub min_match: unsafe fn(*mut Tree) -> i32,
    pub max_match: unsafe fn(*mut Tree) -> i32,
    pub CaptureRegisters: unsafe fn(*mut Tree, *mut StackLimiter) -> Interval,
    pub AppendToText: unsafe fn(*mut Tree, *mut Text, *mut Zone),
    pub AsDisjunction: unsafe fn(*mut Tree) -> *mut Disjunction,
    pub IsDisjunction: unsafe fn(*mut Tree) -> bool,
    pub AsAlternative: unsafe fn(*mut Tree) -> *mut Alternative,
    pub IsAlternative: unsafe fn(*mut Tree) -> bool,
    pub AsAssertion: unsafe fn(*mut Tree) -> *mut Assertion,
    pub IsAssertion: unsafe fn(*mut Tree) -> bool,
    pub AsClassRanges: unsafe fn(*mut Tree) -> *mut ClassRanges,
    pub IsClassRanges: unsafe fn(*mut Tree) -> bool,
    pub AsClassSetOperand: unsafe fn(*mut Tree) -> *mut ClassSetOperand,
    pub IsClassSetOperand: unsafe fn(*mut Tree) -> bool,
    pub AsClassSetExpression: unsafe fn(*mut Tree) -> *mut ClassSetExpression,
    pub IsClassSetExpression: unsafe fn(*mut Tree) -> bool,
    pub AsAtom: unsafe fn(*mut Tree) -> *mut Atom,
    pub IsAtom: unsafe fn(*mut Tree) -> bool,
    pub AsQuantifier: unsafe fn(*mut Tree) -> *mut Quantifier,
    pub IsQuantifier: unsafe fn(*mut Tree) -> bool,
    pub AsCapture: unsafe fn(*mut Tree) -> *mut Capture,
    pub IsCapture: unsafe fn(*mut Tree) -> bool,
    pub AsGroup: unsafe fn(*mut Tree) -> *mut Group,
    pub IsGroup: unsafe fn(*mut Tree) -> bool,
    pub AsLookaround: unsafe fn(*mut Tree) -> *mut Lookaround,
    pub IsLookaround: unsafe fn(*mut Tree) -> bool,
    pub AsBackReference: unsafe fn(*mut Tree) -> *mut BackReference,
    pub IsBackReference: unsafe fn(*mut Tree) -> bool,
    pub AsEmpty: unsafe fn(*mut Tree) -> *mut Empty,
    pub IsEmpty: unsafe fn(*mut Tree) -> bool,
    pub AsText: unsafe fn(*mut Tree) -> *mut Text,
    pub IsText: unsafe fn(*mut Tree) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tree {
    pub vptr: *const rt::Table,
}

pub static Tree_VTABLE: rt::Const<(rt::VTable<Tree_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Tree_vtable {
        destroy: Tree::dtor,
        delete: |p0| unsafe {
            Tree::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Tree>());
        },
        Accept: |p0, p1, p2| rt::pure_virtual(),
        ToNodeImpl: |p0, p1, p2| rt::pure_virtual(),
        IsTextElement: Tree::IsTextElement,
        IsCertainlyAnchoredAtStart: Tree::IsCertainlyAnchoredAtStart,
        IsCertainlyAnchoredAtEnd: Tree::IsCertainlyAnchoredAtEnd,
        min_match: |p0| rt::pure_virtual(),
        max_match: |p0| rt::pure_virtual(),
        CaptureRegisters: Tree::CaptureRegisters,
        AppendToText: Tree::AppendToText,
        AsDisjunction: Tree::AsDisjunction,
        IsDisjunction: Tree::IsDisjunction,
        AsAlternative: Tree::AsAlternative,
        IsAlternative: Tree::IsAlternative,
        AsAssertion: Tree::AsAssertion,
        IsAssertion: Tree::IsAssertion,
        AsClassRanges: Tree::AsClassRanges,
        IsClassRanges: Tree::IsClassRanges,
        AsClassSetOperand: Tree::AsClassSetOperand,
        IsClassSetOperand: Tree::IsClassSetOperand,
        AsClassSetExpression: Tree::AsClassSetExpression,
        IsClassSetExpression: Tree::IsClassSetExpression,
        AsAtom: Tree::AsAtom,
        IsAtom: Tree::IsAtom,
        AsQuantifier: Tree::AsQuantifier,
        IsQuantifier: Tree::IsQuantifier,
        AsCapture: Tree::AsCapture,
        IsCapture: Tree::IsCapture,
        AsGroup: Tree::AsGroup,
        IsGroup: Tree::IsGroup,
        AsLookaround: Tree::AsLookaround,
        IsLookaround: Tree::IsLookaround,
        AsBackReference: Tree::AsBackReference,
        IsBackReference: Tree::IsBackReference,
        AsEmpty: Tree::AsEmpty,
        IsEmpty: Tree::IsEmpty,
        AsText: Tree::AsText,
        IsText: Tree::IsText,
    },
},));

impl Tree {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const Tree_VTABLE.0.0.slots as *const rt::Table } }

    pub const kInfinity: i32 = kMaxInt;

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn IsTextElement(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn IsCertainlyAnchoredAtStart(this: *mut Self, budget: i32) -> bool { false }

    #[inline]
    pub unsafe fn IsCertainlyAnchoredAtEnd(this: *mut Self, budget: i32) -> bool { false }

    /// Returns the interval of registers used for captures within this
    /// expression.
    #[inline]
    pub unsafe fn CaptureRegisters(this: *mut Self, limiter: *mut StackLimiter) -> Interval { Interval::Empty() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Disjunction {
    pub base: Tree,
    pub alternatives_: *mut ZoneList<*mut Tree>,
    pub min_match_: i32,
    pub max_match_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Disjunction_vtable {
    pub destroy: unsafe fn(*mut Disjunction),
    pub delete: unsafe fn(*mut Disjunction),
    pub Accept: unsafe fn(*mut Disjunction, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub ToNodeImpl: unsafe fn(*mut Disjunction, *mut Compiler, *mut Node) -> *mut Node,
    pub IsTextElement: unsafe fn(*mut Disjunction) -> bool,
    pub IsCertainlyAnchoredAtStart: unsafe fn(*mut Disjunction, i32) -> bool,
    pub IsCertainlyAnchoredAtEnd: unsafe fn(*mut Disjunction, i32) -> bool,
    pub min_match: unsafe fn(*mut Disjunction) -> i32,
    pub max_match: unsafe fn(*mut Disjunction) -> i32,
    pub CaptureRegisters: unsafe fn(*mut Disjunction, *mut StackLimiter) -> Interval,
    pub AppendToText: unsafe fn(*mut Disjunction, *mut Text, *mut Zone),
    pub AsDisjunction: unsafe fn(*mut Disjunction) -> *mut Disjunction,
    pub IsDisjunction: unsafe fn(*mut Disjunction) -> bool,
    pub AsAlternative: unsafe fn(*mut Disjunction) -> *mut Alternative,
    pub IsAlternative: unsafe fn(*mut Disjunction) -> bool,
    pub AsAssertion: unsafe fn(*mut Disjunction) -> *mut Assertion,
    pub IsAssertion: unsafe fn(*mut Disjunction) -> bool,
    pub AsClassRanges: unsafe fn(*mut Disjunction) -> *mut ClassRanges,
    pub IsClassRanges: unsafe fn(*mut Disjunction) -> bool,
    pub AsClassSetOperand: unsafe fn(*mut Disjunction) -> *mut ClassSetOperand,
    pub IsClassSetOperand: unsafe fn(*mut Disjunction) -> bool,
    pub AsClassSetExpression: unsafe fn(*mut Disjunction) -> *mut ClassSetExpression,
    pub IsClassSetExpression: unsafe fn(*mut Disjunction) -> bool,
    pub AsAtom: unsafe fn(*mut Disjunction) -> *mut Atom,
    pub IsAtom: unsafe fn(*mut Disjunction) -> bool,
    pub AsQuantifier: unsafe fn(*mut Disjunction) -> *mut Quantifier,
    pub IsQuantifier: unsafe fn(*mut Disjunction) -> bool,
    pub AsCapture: unsafe fn(*mut Disjunction) -> *mut Capture,
    pub IsCapture: unsafe fn(*mut Disjunction) -> bool,
    pub AsGroup: unsafe fn(*mut Disjunction) -> *mut Group,
    pub IsGroup: unsafe fn(*mut Disjunction) -> bool,
    pub AsLookaround: unsafe fn(*mut Disjunction) -> *mut Lookaround,
    pub IsLookaround: unsafe fn(*mut Disjunction) -> bool,
    pub AsBackReference: unsafe fn(*mut Disjunction) -> *mut BackReference,
    pub IsBackReference: unsafe fn(*mut Disjunction) -> bool,
    pub AsEmpty: unsafe fn(*mut Disjunction) -> *mut Empty,
    pub IsEmpty: unsafe fn(*mut Disjunction) -> bool,
    pub AsText: unsafe fn(*mut Disjunction) -> *mut Text,
    pub IsText: unsafe fn(*mut Disjunction) -> bool,
}

pub static Disjunction_VTABLE: rt::Const<(rt::VTable<Disjunction_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Disjunction_vtable {
        destroy: Disjunction::dtor,
        delete: |p0| unsafe {
            Disjunction::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Disjunction>());
        },
        Accept: Disjunction::Accept,
        ToNodeImpl: Disjunction::ToNodeImpl,
        IsTextElement: |p0| unsafe { Tree::IsTextElement(p0 as *mut Tree) },
        IsCertainlyAnchoredAtStart: Disjunction::IsCertainlyAnchoredAtStart,
        IsCertainlyAnchoredAtEnd: Disjunction::IsCertainlyAnchoredAtEnd,
        min_match: Disjunction::min_match,
        max_match: Disjunction::max_match,
        CaptureRegisters: Disjunction::CaptureRegisters,
        AppendToText: |p0, p1, p2| unsafe { Tree::AppendToText(p0 as *mut Tree, p1, p2) },
        AsDisjunction: Disjunction::AsDisjunction,
        IsDisjunction: Disjunction::IsDisjunction,
        AsAlternative: |p0| unsafe { Tree::AsAlternative(p0 as *mut Tree) },
        IsAlternative: |p0| unsafe { Tree::IsAlternative(p0 as *mut Tree) },
        AsAssertion: |p0| unsafe { Tree::AsAssertion(p0 as *mut Tree) },
        IsAssertion: |p0| unsafe { Tree::IsAssertion(p0 as *mut Tree) },
        AsClassRanges: |p0| unsafe { Tree::AsClassRanges(p0 as *mut Tree) },
        IsClassRanges: |p0| unsafe { Tree::IsClassRanges(p0 as *mut Tree) },
        AsClassSetOperand: |p0| unsafe { Tree::AsClassSetOperand(p0 as *mut Tree) },
        IsClassSetOperand: |p0| unsafe { Tree::IsClassSetOperand(p0 as *mut Tree) },
        AsClassSetExpression: |p0| unsafe { Tree::AsClassSetExpression(p0 as *mut Tree) },
        IsClassSetExpression: |p0| unsafe { Tree::IsClassSetExpression(p0 as *mut Tree) },
        AsAtom: |p0| unsafe { Tree::AsAtom(p0 as *mut Tree) },
        IsAtom: |p0| unsafe { Tree::IsAtom(p0 as *mut Tree) },
        AsQuantifier: |p0| unsafe { Tree::AsQuantifier(p0 as *mut Tree) },
        IsQuantifier: |p0| unsafe { Tree::IsQuantifier(p0 as *mut Tree) },
        AsCapture: |p0| unsafe { Tree::AsCapture(p0 as *mut Tree) },
        IsCapture: |p0| unsafe { Tree::IsCapture(p0 as *mut Tree) },
        AsGroup: |p0| unsafe { Tree::AsGroup(p0 as *mut Tree) },
        IsGroup: |p0| unsafe { Tree::IsGroup(p0 as *mut Tree) },
        AsLookaround: |p0| unsafe { Tree::AsLookaround(p0 as *mut Tree) },
        IsLookaround: |p0| unsafe { Tree::IsLookaround(p0 as *mut Tree) },
        AsBackReference: |p0| unsafe { Tree::AsBackReference(p0 as *mut Tree) },
        IsBackReference: |p0| unsafe { Tree::IsBackReference(p0 as *mut Tree) },
        AsEmpty: |p0| unsafe { Tree::AsEmpty(p0 as *mut Tree) },
        IsEmpty: |p0| unsafe { Tree::IsEmpty(p0 as *mut Tree) },
        AsText: |p0| unsafe { Tree::AsText(p0 as *mut Tree) },
        IsText: |p0| unsafe { Tree::IsText(p0 as *mut Tree) },
    },
},));

impl Disjunction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Tree::dtor(this as *mut Tree); }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { (*this).min_match_ }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { (*this).max_match_ }

    #[inline]
    pub unsafe fn alternatives(this: *const Self) -> *mut ZoneList<*mut Tree> { (*this).alternatives_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Alternative {
    pub base: Tree,
    pub nodes_: *mut ZoneList<*mut Tree>,
    pub min_match_: i32,
    pub max_match_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Alternative_vtable {
    pub destroy: unsafe fn(*mut Alternative),
    pub delete: unsafe fn(*mut Alternative),
    pub Accept: unsafe fn(*mut Alternative, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub ToNodeImpl: unsafe fn(*mut Alternative, *mut Compiler, *mut Node) -> *mut Node,
    pub IsTextElement: unsafe fn(*mut Alternative) -> bool,
    pub IsCertainlyAnchoredAtStart: unsafe fn(*mut Alternative, i32) -> bool,
    pub IsCertainlyAnchoredAtEnd: unsafe fn(*mut Alternative, i32) -> bool,
    pub min_match: unsafe fn(*mut Alternative) -> i32,
    pub max_match: unsafe fn(*mut Alternative) -> i32,
    pub CaptureRegisters: unsafe fn(*mut Alternative, *mut StackLimiter) -> Interval,
    pub AppendToText: unsafe fn(*mut Alternative, *mut Text, *mut Zone),
    pub AsDisjunction: unsafe fn(*mut Alternative) -> *mut Disjunction,
    pub IsDisjunction: unsafe fn(*mut Alternative) -> bool,
    pub AsAlternative: unsafe fn(*mut Alternative) -> *mut Alternative,
    pub IsAlternative: unsafe fn(*mut Alternative) -> bool,
    pub AsAssertion: unsafe fn(*mut Alternative) -> *mut Assertion,
    pub IsAssertion: unsafe fn(*mut Alternative) -> bool,
    pub AsClassRanges: unsafe fn(*mut Alternative) -> *mut ClassRanges,
    pub IsClassRanges: unsafe fn(*mut Alternative) -> bool,
    pub AsClassSetOperand: unsafe fn(*mut Alternative) -> *mut ClassSetOperand,
    pub IsClassSetOperand: unsafe fn(*mut Alternative) -> bool,
    pub AsClassSetExpression: unsafe fn(*mut Alternative) -> *mut ClassSetExpression,
    pub IsClassSetExpression: unsafe fn(*mut Alternative) -> bool,
    pub AsAtom: unsafe fn(*mut Alternative) -> *mut Atom,
    pub IsAtom: unsafe fn(*mut Alternative) -> bool,
    pub AsQuantifier: unsafe fn(*mut Alternative) -> *mut Quantifier,
    pub IsQuantifier: unsafe fn(*mut Alternative) -> bool,
    pub AsCapture: unsafe fn(*mut Alternative) -> *mut Capture,
    pub IsCapture: unsafe fn(*mut Alternative) -> bool,
    pub AsGroup: unsafe fn(*mut Alternative) -> *mut Group,
    pub IsGroup: unsafe fn(*mut Alternative) -> bool,
    pub AsLookaround: unsafe fn(*mut Alternative) -> *mut Lookaround,
    pub IsLookaround: unsafe fn(*mut Alternative) -> bool,
    pub AsBackReference: unsafe fn(*mut Alternative) -> *mut BackReference,
    pub IsBackReference: unsafe fn(*mut Alternative) -> bool,
    pub AsEmpty: unsafe fn(*mut Alternative) -> *mut Empty,
    pub IsEmpty: unsafe fn(*mut Alternative) -> bool,
    pub AsText: unsafe fn(*mut Alternative) -> *mut Text,
    pub IsText: unsafe fn(*mut Alternative) -> bool,
}

pub static Alternative_VTABLE: rt::Const<(rt::VTable<Alternative_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Alternative_vtable {
        destroy: Alternative::dtor,
        delete: |p0| unsafe {
            Alternative::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Alternative>());
        },
        Accept: Alternative::Accept,
        ToNodeImpl: Alternative::ToNodeImpl,
        IsTextElement: |p0| unsafe { Tree::IsTextElement(p0 as *mut Tree) },
        IsCertainlyAnchoredAtStart: Alternative::IsCertainlyAnchoredAtStart,
        IsCertainlyAnchoredAtEnd: Alternative::IsCertainlyAnchoredAtEnd,
        min_match: Alternative::min_match,
        max_match: Alternative::max_match,
        CaptureRegisters: Alternative::CaptureRegisters,
        AppendToText: |p0, p1, p2| unsafe { Tree::AppendToText(p0 as *mut Tree, p1, p2) },
        AsDisjunction: |p0| unsafe { Tree::AsDisjunction(p0 as *mut Tree) },
        IsDisjunction: |p0| unsafe { Tree::IsDisjunction(p0 as *mut Tree) },
        AsAlternative: Alternative::AsAlternative,
        IsAlternative: Alternative::IsAlternative,
        AsAssertion: |p0| unsafe { Tree::AsAssertion(p0 as *mut Tree) },
        IsAssertion: |p0| unsafe { Tree::IsAssertion(p0 as *mut Tree) },
        AsClassRanges: |p0| unsafe { Tree::AsClassRanges(p0 as *mut Tree) },
        IsClassRanges: |p0| unsafe { Tree::IsClassRanges(p0 as *mut Tree) },
        AsClassSetOperand: |p0| unsafe { Tree::AsClassSetOperand(p0 as *mut Tree) },
        IsClassSetOperand: |p0| unsafe { Tree::IsClassSetOperand(p0 as *mut Tree) },
        AsClassSetExpression: |p0| unsafe { Tree::AsClassSetExpression(p0 as *mut Tree) },
        IsClassSetExpression: |p0| unsafe { Tree::IsClassSetExpression(p0 as *mut Tree) },
        AsAtom: |p0| unsafe { Tree::AsAtom(p0 as *mut Tree) },
        IsAtom: |p0| unsafe { Tree::IsAtom(p0 as *mut Tree) },
        AsQuantifier: |p0| unsafe { Tree::AsQuantifier(p0 as *mut Tree) },
        IsQuantifier: |p0| unsafe { Tree::IsQuantifier(p0 as *mut Tree) },
        AsCapture: |p0| unsafe { Tree::AsCapture(p0 as *mut Tree) },
        IsCapture: |p0| unsafe { Tree::IsCapture(p0 as *mut Tree) },
        AsGroup: |p0| unsafe { Tree::AsGroup(p0 as *mut Tree) },
        IsGroup: |p0| unsafe { Tree::IsGroup(p0 as *mut Tree) },
        AsLookaround: |p0| unsafe { Tree::AsLookaround(p0 as *mut Tree) },
        IsLookaround: |p0| unsafe { Tree::IsLookaround(p0 as *mut Tree) },
        AsBackReference: |p0| unsafe { Tree::AsBackReference(p0 as *mut Tree) },
        IsBackReference: |p0| unsafe { Tree::IsBackReference(p0 as *mut Tree) },
        AsEmpty: |p0| unsafe { Tree::AsEmpty(p0 as *mut Tree) },
        IsEmpty: |p0| unsafe { Tree::IsEmpty(p0 as *mut Tree) },
        AsText: |p0| unsafe { Tree::AsText(p0 as *mut Tree) },
        IsText: |p0| unsafe { Tree::IsText(p0 as *mut Tree) },
    },
},));

impl Alternative {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Tree::dtor(this as *mut Tree); }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { (*this).min_match_ }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { (*this).max_match_ }

    #[inline]
    pub unsafe fn nodes(this: *const Self) -> *mut ZoneList<*mut Tree> { (*this).nodes_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Assertion {
    pub base: Tree,
    pub assertion_type_: Assertion_Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Assertion_vtable {
    pub destroy: unsafe fn(*mut Assertion),
    pub delete: unsafe fn(*mut Assertion),
    pub Accept: unsafe fn(*mut Assertion, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub ToNodeImpl: unsafe fn(*mut Assertion, *mut Compiler, *mut Node) -> *mut Node,
    pub IsTextElement: unsafe fn(*mut Assertion) -> bool,
    pub IsCertainlyAnchoredAtStart: unsafe fn(*mut Assertion, i32) -> bool,
    pub IsCertainlyAnchoredAtEnd: unsafe fn(*mut Assertion, i32) -> bool,
    pub min_match: unsafe fn(*mut Assertion) -> i32,
    pub max_match: unsafe fn(*mut Assertion) -> i32,
    pub CaptureRegisters: unsafe fn(*mut Assertion, *mut StackLimiter) -> Interval,
    pub AppendToText: unsafe fn(*mut Assertion, *mut Text, *mut Zone),
    pub AsDisjunction: unsafe fn(*mut Assertion) -> *mut Disjunction,
    pub IsDisjunction: unsafe fn(*mut Assertion) -> bool,
    pub AsAlternative: unsafe fn(*mut Assertion) -> *mut Alternative,
    pub IsAlternative: unsafe fn(*mut Assertion) -> bool,
    pub AsAssertion: unsafe fn(*mut Assertion) -> *mut Assertion,
    pub IsAssertion: unsafe fn(*mut Assertion) -> bool,
    pub AsClassRanges: unsafe fn(*mut Assertion) -> *mut ClassRanges,
    pub IsClassRanges: unsafe fn(*mut Assertion) -> bool,
    pub AsClassSetOperand: unsafe fn(*mut Assertion) -> *mut ClassSetOperand,
    pub IsClassSetOperand: unsafe fn(*mut Assertion) -> bool,
    pub AsClassSetExpression: unsafe fn(*mut Assertion) -> *mut ClassSetExpression,
    pub IsClassSetExpression: unsafe fn(*mut Assertion) -> bool,
    pub AsAtom: unsafe fn(*mut Assertion) -> *mut Atom,
    pub IsAtom: unsafe fn(*mut Assertion) -> bool,
    pub AsQuantifier: unsafe fn(*mut Assertion) -> *mut Quantifier,
    pub IsQuantifier: unsafe fn(*mut Assertion) -> bool,
    pub AsCapture: unsafe fn(*mut Assertion) -> *mut Capture,
    pub IsCapture: unsafe fn(*mut Assertion) -> bool,
    pub AsGroup: unsafe fn(*mut Assertion) -> *mut Group,
    pub IsGroup: unsafe fn(*mut Assertion) -> bool,
    pub AsLookaround: unsafe fn(*mut Assertion) -> *mut Lookaround,
    pub IsLookaround: unsafe fn(*mut Assertion) -> bool,
    pub AsBackReference: unsafe fn(*mut Assertion) -> *mut BackReference,
    pub IsBackReference: unsafe fn(*mut Assertion) -> bool,
    pub AsEmpty: unsafe fn(*mut Assertion) -> *mut Empty,
    pub IsEmpty: unsafe fn(*mut Assertion) -> bool,
    pub AsText: unsafe fn(*mut Assertion) -> *mut Text,
    pub IsText: unsafe fn(*mut Assertion) -> bool,
}

pub static Assertion_VTABLE: rt::Const<(rt::VTable<Assertion_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Assertion_vtable {
        destroy: Assertion::dtor,
        delete: |p0| unsafe {
            Assertion::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Assertion>());
        },
        Accept: Assertion::Accept,
        ToNodeImpl: Assertion::ToNodeImpl,
        IsTextElement: |p0| unsafe { Tree::IsTextElement(p0 as *mut Tree) },
        IsCertainlyAnchoredAtStart: Assertion::IsCertainlyAnchoredAtStart,
        IsCertainlyAnchoredAtEnd: Assertion::IsCertainlyAnchoredAtEnd,
        min_match: Assertion::min_match,
        max_match: Assertion::max_match,
        CaptureRegisters: |p0, p1| unsafe { Tree::CaptureRegisters(p0 as *mut Tree, p1) },
        AppendToText: |p0, p1, p2| unsafe { Tree::AppendToText(p0 as *mut Tree, p1, p2) },
        AsDisjunction: |p0| unsafe { Tree::AsDisjunction(p0 as *mut Tree) },
        IsDisjunction: |p0| unsafe { Tree::IsDisjunction(p0 as *mut Tree) },
        AsAlternative: |p0| unsafe { Tree::AsAlternative(p0 as *mut Tree) },
        IsAlternative: |p0| unsafe { Tree::IsAlternative(p0 as *mut Tree) },
        AsAssertion: Assertion::AsAssertion,
        IsAssertion: Assertion::IsAssertion,
        AsClassRanges: |p0| unsafe { Tree::AsClassRanges(p0 as *mut Tree) },
        IsClassRanges: |p0| unsafe { Tree::IsClassRanges(p0 as *mut Tree) },
        AsClassSetOperand: |p0| unsafe { Tree::AsClassSetOperand(p0 as *mut Tree) },
        IsClassSetOperand: |p0| unsafe { Tree::IsClassSetOperand(p0 as *mut Tree) },
        AsClassSetExpression: |p0| unsafe { Tree::AsClassSetExpression(p0 as *mut Tree) },
        IsClassSetExpression: |p0| unsafe { Tree::IsClassSetExpression(p0 as *mut Tree) },
        AsAtom: |p0| unsafe { Tree::AsAtom(p0 as *mut Tree) },
        IsAtom: |p0| unsafe { Tree::IsAtom(p0 as *mut Tree) },
        AsQuantifier: |p0| unsafe { Tree::AsQuantifier(p0 as *mut Tree) },
        IsQuantifier: |p0| unsafe { Tree::IsQuantifier(p0 as *mut Tree) },
        AsCapture: |p0| unsafe { Tree::AsCapture(p0 as *mut Tree) },
        IsCapture: |p0| unsafe { Tree::IsCapture(p0 as *mut Tree) },
        AsGroup: |p0| unsafe { Tree::AsGroup(p0 as *mut Tree) },
        IsGroup: |p0| unsafe { Tree::IsGroup(p0 as *mut Tree) },
        AsLookaround: |p0| unsafe { Tree::AsLookaround(p0 as *mut Tree) },
        IsLookaround: |p0| unsafe { Tree::IsLookaround(p0 as *mut Tree) },
        AsBackReference: |p0| unsafe { Tree::AsBackReference(p0 as *mut Tree) },
        IsBackReference: |p0| unsafe { Tree::IsBackReference(p0 as *mut Tree) },
        AsEmpty: |p0| unsafe { Tree::AsEmpty(p0 as *mut Tree) },
        IsEmpty: |p0| unsafe { Tree::IsEmpty(p0 as *mut Tree) },
        AsText: |p0| unsafe { Tree::AsText(p0 as *mut Tree) },
        IsText: |p0| unsafe { Tree::IsText(p0 as *mut Tree) },
    },
},));

impl Assertion {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Tree::dtor(this as *mut Tree); }
}

pub type Assertion_Type = i32;
pub mod assertion_type {
    pub const START_OF_LINE: i32 = 0;
    pub const START_OF_INPUT: i32 = 1;
    pub const END_OF_LINE: i32 = 2;
    pub const END_OF_INPUT: i32 = 3;
    pub const END_OF_BUFFER: i32 = 4;
    pub const BOUNDARY: i32 = 5;
    pub const NON_BOUNDARY: i32 = 6;
    pub const LAST_ASSERTION_TYPE: i32 = NON_BOUNDARY;
}

impl Assertion {
    #[inline]
    pub unsafe fn new(type_: Assertion_Type) -> Self {
        let mut this = Self { base: Tree::new(), assertion_type_: type_ };
        this.base.vptr = &raw const Assertion_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { 0 }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { 0 }

    #[inline]
    pub unsafe fn assertion_type(this: *const Self) -> Assertion_Type { (*this).assertion_type_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharacterSet {
    pub ranges_: *mut ZoneList<CharacterRange>,
    pub standard_set_type_: __Cr_optional_15d95<i8>,
}

impl CharacterSet {
    #[inline]
    pub unsafe fn new(standard_set_type: StandardCharacterSet) -> Self {
        Self {
            ranges_: std::ptr::null_mut::<ZoneList<CharacterRange>>(),
            standard_set_type_: __Cr_optional_15d95::<i8>::__Cr_new_T_389_124fd(standard_set_type),
        }
    }

    #[inline]
    pub unsafe fn new_ZoneList_CharacterRange_ptr(ranges: *mut ZoneList<CharacterRange>) -> Self {
        Self { ranges_: ranges, standard_set_type_: __Cr_optional_15d95::<i8>::__Cr_new_4e537() }
    }

    #[inline]
    pub unsafe fn standard_set_type(this: *const Self) -> StandardCharacterSet {
        *__Cr_optional_15d95::<i8>::__Cr_value_const_f94f7(&raw const (*this).standard_set_type_)
    }

    #[inline]
    pub unsafe fn set_standard_set_type(this: *mut Self, standard_set_type: StandardCharacterSet) {
        (*this).standard_set_type_ = __Cr_optional_15d95::<i8>::__Cr_new_T_389_124fd(standard_set_type);
    }

    #[inline]
    pub unsafe fn is_standard(self) -> bool {
        self.standard_set_type_.base.base.base.base.base.__Cr_has_value_const_bef97()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassRanges {
    pub base: Tree,
    pub set_: CharacterSet,
    pub class_ranges_flags_: Flags<u32, u32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassRanges_vtable {
    pub destroy: unsafe fn(*mut ClassRanges),
    pub delete: unsafe fn(*mut ClassRanges),
    pub Accept: unsafe fn(*mut ClassRanges, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub ToNodeImpl: unsafe fn(*mut ClassRanges, *mut Compiler, *mut Node) -> *mut Node,
    pub IsTextElement: unsafe fn(*mut ClassRanges) -> bool,
    pub IsCertainlyAnchoredAtStart: unsafe fn(*mut ClassRanges, i32) -> bool,
    pub IsCertainlyAnchoredAtEnd: unsafe fn(*mut ClassRanges, i32) -> bool,
    pub min_match: unsafe fn(*mut ClassRanges) -> i32,
    pub max_match: unsafe fn(*mut ClassRanges) -> i32,
    pub CaptureRegisters: unsafe fn(*mut ClassRanges, *mut StackLimiter) -> Interval,
    pub AppendToText: unsafe fn(*mut ClassRanges, *mut Text, *mut Zone),
    pub AsDisjunction: unsafe fn(*mut ClassRanges) -> *mut Disjunction,
    pub IsDisjunction: unsafe fn(*mut ClassRanges) -> bool,
    pub AsAlternative: unsafe fn(*mut ClassRanges) -> *mut Alternative,
    pub IsAlternative: unsafe fn(*mut ClassRanges) -> bool,
    pub AsAssertion: unsafe fn(*mut ClassRanges) -> *mut Assertion,
    pub IsAssertion: unsafe fn(*mut ClassRanges) -> bool,
    pub AsClassRanges: unsafe fn(*mut ClassRanges) -> *mut ClassRanges,
    pub IsClassRanges: unsafe fn(*mut ClassRanges) -> bool,
    pub AsClassSetOperand: unsafe fn(*mut ClassRanges) -> *mut ClassSetOperand,
    pub IsClassSetOperand: unsafe fn(*mut ClassRanges) -> bool,
    pub AsClassSetExpression: unsafe fn(*mut ClassRanges) -> *mut ClassSetExpression,
    pub IsClassSetExpression: unsafe fn(*mut ClassRanges) -> bool,
    pub AsAtom: unsafe fn(*mut ClassRanges) -> *mut Atom,
    pub IsAtom: unsafe fn(*mut ClassRanges) -> bool,
    pub AsQuantifier: unsafe fn(*mut ClassRanges) -> *mut Quantifier,
    pub IsQuantifier: unsafe fn(*mut ClassRanges) -> bool,
    pub AsCapture: unsafe fn(*mut ClassRanges) -> *mut Capture,
    pub IsCapture: unsafe fn(*mut ClassRanges) -> bool,
    pub AsGroup: unsafe fn(*mut ClassRanges) -> *mut Group,
    pub IsGroup: unsafe fn(*mut ClassRanges) -> bool,
    pub AsLookaround: unsafe fn(*mut ClassRanges) -> *mut Lookaround,
    pub IsLookaround: unsafe fn(*mut ClassRanges) -> bool,
    pub AsBackReference: unsafe fn(*mut ClassRanges) -> *mut BackReference,
    pub IsBackReference: unsafe fn(*mut ClassRanges) -> bool,
    pub AsEmpty: unsafe fn(*mut ClassRanges) -> *mut Empty,
    pub IsEmpty: unsafe fn(*mut ClassRanges) -> bool,
    pub AsText: unsafe fn(*mut ClassRanges) -> *mut Text,
    pub IsText: unsafe fn(*mut ClassRanges) -> bool,
}

pub static ClassRanges_VTABLE: rt::Const<(rt::VTable<ClassRanges_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ClassRanges_vtable {
        destroy: ClassRanges::dtor,
        delete: |p0| unsafe {
            ClassRanges::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<ClassRanges>());
        },
        Accept: ClassRanges::Accept,
        ToNodeImpl: ClassRanges::ToNodeImpl,
        IsTextElement: ClassRanges::IsTextElement,
        IsCertainlyAnchoredAtStart: |p0, p1| unsafe { Tree::IsCertainlyAnchoredAtStart(p0 as *mut Tree, p1) },
        IsCertainlyAnchoredAtEnd: |p0, p1| unsafe { Tree::IsCertainlyAnchoredAtEnd(p0 as *mut Tree, p1) },
        min_match: ClassRanges::min_match,
        max_match: ClassRanges::max_match,
        CaptureRegisters: |p0, p1| unsafe { Tree::CaptureRegisters(p0 as *mut Tree, p1) },
        AppendToText: ClassRanges::AppendToText,
        AsDisjunction: |p0| unsafe { Tree::AsDisjunction(p0 as *mut Tree) },
        IsDisjunction: |p0| unsafe { Tree::IsDisjunction(p0 as *mut Tree) },
        AsAlternative: |p0| unsafe { Tree::AsAlternative(p0 as *mut Tree) },
        IsAlternative: |p0| unsafe { Tree::IsAlternative(p0 as *mut Tree) },
        AsAssertion: |p0| unsafe { Tree::AsAssertion(p0 as *mut Tree) },
        IsAssertion: |p0| unsafe { Tree::IsAssertion(p0 as *mut Tree) },
        AsClassRanges: ClassRanges::AsClassRanges,
        IsClassRanges: ClassRanges::IsClassRanges,
        AsClassSetOperand: |p0| unsafe { Tree::AsClassSetOperand(p0 as *mut Tree) },
        IsClassSetOperand: |p0| unsafe { Tree::IsClassSetOperand(p0 as *mut Tree) },
        AsClassSetExpression: |p0| unsafe { Tree::AsClassSetExpression(p0 as *mut Tree) },
        IsClassSetExpression: |p0| unsafe { Tree::IsClassSetExpression(p0 as *mut Tree) },
        AsAtom: |p0| unsafe { Tree::AsAtom(p0 as *mut Tree) },
        IsAtom: |p0| unsafe { Tree::IsAtom(p0 as *mut Tree) },
        AsQuantifier: |p0| unsafe { Tree::AsQuantifier(p0 as *mut Tree) },
        IsQuantifier: |p0| unsafe { Tree::IsQuantifier(p0 as *mut Tree) },
        AsCapture: |p0| unsafe { Tree::AsCapture(p0 as *mut Tree) },
        IsCapture: |p0| unsafe { Tree::IsCapture(p0 as *mut Tree) },
        AsGroup: |p0| unsafe { Tree::AsGroup(p0 as *mut Tree) },
        IsGroup: |p0| unsafe { Tree::IsGroup(p0 as *mut Tree) },
        AsLookaround: |p0| unsafe { Tree::AsLookaround(p0 as *mut Tree) },
        IsLookaround: |p0| unsafe { Tree::IsLookaround(p0 as *mut Tree) },
        AsBackReference: |p0| unsafe { Tree::AsBackReference(p0 as *mut Tree) },
        IsBackReference: |p0| unsafe { Tree::IsBackReference(p0 as *mut Tree) },
        AsEmpty: |p0| unsafe { Tree::AsEmpty(p0 as *mut Tree) },
        IsEmpty: |p0| unsafe { Tree::IsEmpty(p0 as *mut Tree) },
        AsText: |p0| unsafe { Tree::AsText(p0 as *mut Tree) },
        IsText: |p0| unsafe { Tree::IsText(p0 as *mut Tree) },
    },
},));

impl ClassRanges {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Tree::dtor(this as *mut Tree); }
}

/// NEGATED: The character class is negated and should match everything but
///     the specified ranges.
/// CONTAINS_SPLIT_SURROGATE: The character class contains part of a split
///     surrogate and should not be unicode-desugared (crbug.com/641091).
/// NO_CASE_FOLDING_NEEDED: If case folding is required (/i), it was already
///     performed on individual ranges and should not be applied again.
pub type ClassRanges_Flag = u32;
impl ClassRanges {
    pub const NEGATED: ClassRanges_Flag = 1 << 0;
    pub const CONTAINS_SPLIT_SURROGATE: ClassRanges_Flag = 1 << 1;
    pub const NO_CASE_FOLDING_NEEDED: ClassRanges_Flag = 1 << 2;
    pub const IS_CERTAINLY_ONE_CODE_POINT: ClassRanges_Flag = 1 << 3;
    pub const IS_CERTAINLY_TWO_CODE_POINTS: ClassRanges_Flag = 1 << 4;

    #[inline]
    pub unsafe fn new(standard_set_type: StandardCharacterSet) -> Self {
        let mut this = Self {
            base: Tree::new(),
            set_: CharacterSet::new(standard_set_type),
            class_ranges_flags_: Flags::<u32, u32>::base_new_fa6b1(),
        };
        this.base.vptr = &raw const ClassRanges_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsTextElement(this: *mut Self) -> bool { true }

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
        CharacterSet::standard_set_type(&raw const (*this).set_)
    }

    #[inline]
    pub unsafe fn ranges(this: *mut Self, zone: *mut Zone) -> *mut ZoneList<CharacterRange> {
        CharacterSet::ranges(&raw mut (*this).set_, zone)
    }

    #[inline]
    pub unsafe fn is_negated(this: *const Self) -> bool {
        base_op_and_T_T_26ac5((*this).class_ranges_flags_, Self::NEGATED).to_u32() != 0
    }

    #[inline]
    pub unsafe fn contains_split_surrogate(this: *const Self) -> bool {
        base_op_and_T_T_26ac5((*this).class_ranges_flags_, Self::CONTAINS_SPLIT_SURROGATE).to_u32() != 0
    }

    #[inline]
    pub unsafe fn no_case_folding_needed(this: *const Self) -> bool {
        base_op_and_T_T_26ac5((*this).class_ranges_flags_, Self::NO_CASE_FOLDING_NEEDED).to_u32() != 0
    }

    #[inline]
    pub unsafe fn is_certainly_one_code_point(this: *const Self) -> bool {
        base_op_and_T_T_26ac5((*this).class_ranges_flags_, Self::IS_CERTAINLY_ONE_CODE_POINT).to_u32() != 0
    }

    #[inline]
    pub unsafe fn is_certainly_two_code_points(this: *const Self) -> bool {
        base_op_and_T_T_26ac5((*this).class_ranges_flags_, Self::IS_CERTAINLY_TWO_CODE_POINTS).to_u32() != 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharacterClassStringLess {
    pub _empty: u8,
}

impl CharacterClassStringLess {
    #[inline]
    pub unsafe fn call(self, lhs: base_Vector_d161b<u32>, rhs: base_Vector_d161b<u32>) -> bool {
        // Longer strings first so we generate matches for the largest string
        // possible.
        if lhs.length() != rhs.length() {
            return lhs.length() > rhs.length();
        }
        for i in 0..lhs.length() {
            if *lhs.op_index(i as usize) != *rhs.op_index(i as usize) {
                return *lhs.op_index(i as usize) < *rhs.op_index(i as usize);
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
    pub ranges_: *mut ZoneList<CharacterRange>,
    pub strings_: *mut CharacterClassStrings,
    pub min_match_: i32,
    pub max_match_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassSetOperand_vtable {
    pub destroy: unsafe fn(*mut ClassSetOperand),
    pub delete: unsafe fn(*mut ClassSetOperand),
    pub Accept: unsafe fn(*mut ClassSetOperand, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub ToNodeImpl: unsafe fn(*mut ClassSetOperand, *mut Compiler, *mut Node) -> *mut Node,
    pub IsTextElement: unsafe fn(*mut ClassSetOperand) -> bool,
    pub IsCertainlyAnchoredAtStart: unsafe fn(*mut ClassSetOperand, i32) -> bool,
    pub IsCertainlyAnchoredAtEnd: unsafe fn(*mut ClassSetOperand, i32) -> bool,
    pub min_match: unsafe fn(*mut ClassSetOperand) -> i32,
    pub max_match: unsafe fn(*mut ClassSetOperand) -> i32,
    pub CaptureRegisters: unsafe fn(*mut ClassSetOperand, *mut StackLimiter) -> Interval,
    pub AppendToText: unsafe fn(*mut ClassSetOperand, *mut Text, *mut Zone),
    pub AsDisjunction: unsafe fn(*mut ClassSetOperand) -> *mut Disjunction,
    pub IsDisjunction: unsafe fn(*mut ClassSetOperand) -> bool,
    pub AsAlternative: unsafe fn(*mut ClassSetOperand) -> *mut Alternative,
    pub IsAlternative: unsafe fn(*mut ClassSetOperand) -> bool,
    pub AsAssertion: unsafe fn(*mut ClassSetOperand) -> *mut Assertion,
    pub IsAssertion: unsafe fn(*mut ClassSetOperand) -> bool,
    pub AsClassRanges: unsafe fn(*mut ClassSetOperand) -> *mut ClassRanges,
    pub IsClassRanges: unsafe fn(*mut ClassSetOperand) -> bool,
    pub AsClassSetOperand: unsafe fn(*mut ClassSetOperand) -> *mut ClassSetOperand,
    pub IsClassSetOperand: unsafe fn(*mut ClassSetOperand) -> bool,
    pub AsClassSetExpression: unsafe fn(*mut ClassSetOperand) -> *mut ClassSetExpression,
    pub IsClassSetExpression: unsafe fn(*mut ClassSetOperand) -> bool,
    pub AsAtom: unsafe fn(*mut ClassSetOperand) -> *mut Atom,
    pub IsAtom: unsafe fn(*mut ClassSetOperand) -> bool,
    pub AsQuantifier: unsafe fn(*mut ClassSetOperand) -> *mut Quantifier,
    pub IsQuantifier: unsafe fn(*mut ClassSetOperand) -> bool,
    pub AsCapture: unsafe fn(*mut ClassSetOperand) -> *mut Capture,
    pub IsCapture: unsafe fn(*mut ClassSetOperand) -> bool,
    pub AsGroup: unsafe fn(*mut ClassSetOperand) -> *mut Group,
    pub IsGroup: unsafe fn(*mut ClassSetOperand) -> bool,
    pub AsLookaround: unsafe fn(*mut ClassSetOperand) -> *mut Lookaround,
    pub IsLookaround: unsafe fn(*mut ClassSetOperand) -> bool,
    pub AsBackReference: unsafe fn(*mut ClassSetOperand) -> *mut BackReference,
    pub IsBackReference: unsafe fn(*mut ClassSetOperand) -> bool,
    pub AsEmpty: unsafe fn(*mut ClassSetOperand) -> *mut Empty,
    pub IsEmpty: unsafe fn(*mut ClassSetOperand) -> bool,
    pub AsText: unsafe fn(*mut ClassSetOperand) -> *mut Text,
    pub IsText: unsafe fn(*mut ClassSetOperand) -> bool,
}

pub static ClassSetOperand_VTABLE: rt::Const<(rt::VTable<ClassSetOperand_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ClassSetOperand_vtable {
        destroy: ClassSetOperand::dtor,
        delete: |p0| unsafe {
            ClassSetOperand::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<ClassSetOperand>());
        },
        Accept: ClassSetOperand::Accept,
        ToNodeImpl: ClassSetOperand::ToNodeImpl,
        IsTextElement: ClassSetOperand::IsTextElement,
        IsCertainlyAnchoredAtStart: |p0, p1| unsafe { Tree::IsCertainlyAnchoredAtStart(p0 as *mut Tree, p1) },
        IsCertainlyAnchoredAtEnd: |p0, p1| unsafe { Tree::IsCertainlyAnchoredAtEnd(p0 as *mut Tree, p1) },
        min_match: ClassSetOperand::min_match,
        max_match: ClassSetOperand::max_match,
        CaptureRegisters: |p0, p1| unsafe { Tree::CaptureRegisters(p0 as *mut Tree, p1) },
        AppendToText: |p0, p1, p2| unsafe { Tree::AppendToText(p0 as *mut Tree, p1, p2) },
        AsDisjunction: |p0| unsafe { Tree::AsDisjunction(p0 as *mut Tree) },
        IsDisjunction: |p0| unsafe { Tree::IsDisjunction(p0 as *mut Tree) },
        AsAlternative: |p0| unsafe { Tree::AsAlternative(p0 as *mut Tree) },
        IsAlternative: |p0| unsafe { Tree::IsAlternative(p0 as *mut Tree) },
        AsAssertion: |p0| unsafe { Tree::AsAssertion(p0 as *mut Tree) },
        IsAssertion: |p0| unsafe { Tree::IsAssertion(p0 as *mut Tree) },
        AsClassRanges: |p0| unsafe { Tree::AsClassRanges(p0 as *mut Tree) },
        IsClassRanges: |p0| unsafe { Tree::IsClassRanges(p0 as *mut Tree) },
        AsClassSetOperand: ClassSetOperand::AsClassSetOperand,
        IsClassSetOperand: ClassSetOperand::IsClassSetOperand,
        AsClassSetExpression: |p0| unsafe { Tree::AsClassSetExpression(p0 as *mut Tree) },
        IsClassSetExpression: |p0| unsafe { Tree::IsClassSetExpression(p0 as *mut Tree) },
        AsAtom: |p0| unsafe { Tree::AsAtom(p0 as *mut Tree) },
        IsAtom: |p0| unsafe { Tree::IsAtom(p0 as *mut Tree) },
        AsQuantifier: |p0| unsafe { Tree::AsQuantifier(p0 as *mut Tree) },
        IsQuantifier: |p0| unsafe { Tree::IsQuantifier(p0 as *mut Tree) },
        AsCapture: |p0| unsafe { Tree::AsCapture(p0 as *mut Tree) },
        IsCapture: |p0| unsafe { Tree::IsCapture(p0 as *mut Tree) },
        AsGroup: |p0| unsafe { Tree::AsGroup(p0 as *mut Tree) },
        IsGroup: |p0| unsafe { Tree::IsGroup(p0 as *mut Tree) },
        AsLookaround: |p0| unsafe { Tree::AsLookaround(p0 as *mut Tree) },
        IsLookaround: |p0| unsafe { Tree::IsLookaround(p0 as *mut Tree) },
        AsBackReference: |p0| unsafe { Tree::AsBackReference(p0 as *mut Tree) },
        IsBackReference: |p0| unsafe { Tree::IsBackReference(p0 as *mut Tree) },
        AsEmpty: |p0| unsafe { Tree::AsEmpty(p0 as *mut Tree) },
        IsEmpty: |p0| unsafe { Tree::IsEmpty(p0 as *mut Tree) },
        AsText: |p0| unsafe { Tree::AsText(p0 as *mut Tree) },
        IsText: |p0| unsafe { Tree::IsText(p0 as *mut Tree) },
    },
},));

impl ClassSetOperand {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Tree::dtor(this as *mut Tree); }

    #[inline]
    pub unsafe fn IsTextElement(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { (*this).min_match_ }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { (*this).max_match_ }

    #[inline]
    pub unsafe fn has_strings(this: *const Self) -> bool {
        !(*this).strings_.is_null()
            && !map_Vector_const_u32_40d0::empty((*this).strings_ as *const map_Vector_const_u32_40d0)
    }

    #[inline]
    pub unsafe fn ranges(this: *mut Self) -> *mut ZoneList<CharacterRange> { (*this).ranges_ }

    #[inline]
    pub unsafe fn strings(this: *mut Self) -> *mut CharacterClassStrings { (*this).strings_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassSetExpression {
    pub base: Tree,
    pub operation_: ClassSetExpression_OperationType,
    pub is_negated_: bool,
    pub may_contain_strings_: bool,
    pub operands_: *mut ZoneList<*mut Tree>,
    pub max_match_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassSetExpression_vtable {
    pub destroy: unsafe fn(*mut ClassSetExpression),
    pub delete: unsafe fn(*mut ClassSetExpression),
    pub Accept: unsafe fn(*mut ClassSetExpression, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub ToNodeImpl: unsafe fn(*mut ClassSetExpression, *mut Compiler, *mut Node) -> *mut Node,
    pub IsTextElement: unsafe fn(*mut ClassSetExpression) -> bool,
    pub IsCertainlyAnchoredAtStart: unsafe fn(*mut ClassSetExpression, i32) -> bool,
    pub IsCertainlyAnchoredAtEnd: unsafe fn(*mut ClassSetExpression, i32) -> bool,
    pub min_match: unsafe fn(*mut ClassSetExpression) -> i32,
    pub max_match: unsafe fn(*mut ClassSetExpression) -> i32,
    pub CaptureRegisters: unsafe fn(*mut ClassSetExpression, *mut StackLimiter) -> Interval,
    pub AppendToText: unsafe fn(*mut ClassSetExpression, *mut Text, *mut Zone),
    pub AsDisjunction: unsafe fn(*mut ClassSetExpression) -> *mut Disjunction,
    pub IsDisjunction: unsafe fn(*mut ClassSetExpression) -> bool,
    pub AsAlternative: unsafe fn(*mut ClassSetExpression) -> *mut Alternative,
    pub IsAlternative: unsafe fn(*mut ClassSetExpression) -> bool,
    pub AsAssertion: unsafe fn(*mut ClassSetExpression) -> *mut Assertion,
    pub IsAssertion: unsafe fn(*mut ClassSetExpression) -> bool,
    pub AsClassRanges: unsafe fn(*mut ClassSetExpression) -> *mut ClassRanges,
    pub IsClassRanges: unsafe fn(*mut ClassSetExpression) -> bool,
    pub AsClassSetOperand: unsafe fn(*mut ClassSetExpression) -> *mut ClassSetOperand,
    pub IsClassSetOperand: unsafe fn(*mut ClassSetExpression) -> bool,
    pub AsClassSetExpression: unsafe fn(*mut ClassSetExpression) -> *mut ClassSetExpression,
    pub IsClassSetExpression: unsafe fn(*mut ClassSetExpression) -> bool,
    pub AsAtom: unsafe fn(*mut ClassSetExpression) -> *mut Atom,
    pub IsAtom: unsafe fn(*mut ClassSetExpression) -> bool,
    pub AsQuantifier: unsafe fn(*mut ClassSetExpression) -> *mut Quantifier,
    pub IsQuantifier: unsafe fn(*mut ClassSetExpression) -> bool,
    pub AsCapture: unsafe fn(*mut ClassSetExpression) -> *mut Capture,
    pub IsCapture: unsafe fn(*mut ClassSetExpression) -> bool,
    pub AsGroup: unsafe fn(*mut ClassSetExpression) -> *mut Group,
    pub IsGroup: unsafe fn(*mut ClassSetExpression) -> bool,
    pub AsLookaround: unsafe fn(*mut ClassSetExpression) -> *mut Lookaround,
    pub IsLookaround: unsafe fn(*mut ClassSetExpression) -> bool,
    pub AsBackReference: unsafe fn(*mut ClassSetExpression) -> *mut BackReference,
    pub IsBackReference: unsafe fn(*mut ClassSetExpression) -> bool,
    pub AsEmpty: unsafe fn(*mut ClassSetExpression) -> *mut Empty,
    pub IsEmpty: unsafe fn(*mut ClassSetExpression) -> bool,
    pub AsText: unsafe fn(*mut ClassSetExpression) -> *mut Text,
    pub IsText: unsafe fn(*mut ClassSetExpression) -> bool,
}

pub static ClassSetExpression_VTABLE: rt::Const<(rt::VTable<ClassSetExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ClassSetExpression_vtable {
            destroy: ClassSetExpression::dtor,
            delete: |p0| unsafe {
                ClassSetExpression::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<ClassSetExpression>());
            },
            Accept: ClassSetExpression::Accept,
            ToNodeImpl: ClassSetExpression::ToNodeImpl,
            IsTextElement: ClassSetExpression::IsTextElement,
            IsCertainlyAnchoredAtStart: |p0, p1| unsafe { Tree::IsCertainlyAnchoredAtStart(p0 as *mut Tree, p1) },
            IsCertainlyAnchoredAtEnd: |p0, p1| unsafe { Tree::IsCertainlyAnchoredAtEnd(p0 as *mut Tree, p1) },
            min_match: ClassSetExpression::min_match,
            max_match: ClassSetExpression::max_match,
            CaptureRegisters: |p0, p1| unsafe { Tree::CaptureRegisters(p0 as *mut Tree, p1) },
            AppendToText: |p0, p1, p2| unsafe { Tree::AppendToText(p0 as *mut Tree, p1, p2) },
            AsDisjunction: |p0| unsafe { Tree::AsDisjunction(p0 as *mut Tree) },
            IsDisjunction: |p0| unsafe { Tree::IsDisjunction(p0 as *mut Tree) },
            AsAlternative: |p0| unsafe { Tree::AsAlternative(p0 as *mut Tree) },
            IsAlternative: |p0| unsafe { Tree::IsAlternative(p0 as *mut Tree) },
            AsAssertion: |p0| unsafe { Tree::AsAssertion(p0 as *mut Tree) },
            IsAssertion: |p0| unsafe { Tree::IsAssertion(p0 as *mut Tree) },
            AsClassRanges: |p0| unsafe { Tree::AsClassRanges(p0 as *mut Tree) },
            IsClassRanges: |p0| unsafe { Tree::IsClassRanges(p0 as *mut Tree) },
            AsClassSetOperand: |p0| unsafe { Tree::AsClassSetOperand(p0 as *mut Tree) },
            IsClassSetOperand: |p0| unsafe { Tree::IsClassSetOperand(p0 as *mut Tree) },
            AsClassSetExpression: ClassSetExpression::AsClassSetExpression,
            IsClassSetExpression: ClassSetExpression::IsClassSetExpression,
            AsAtom: |p0| unsafe { Tree::AsAtom(p0 as *mut Tree) },
            IsAtom: |p0| unsafe { Tree::IsAtom(p0 as *mut Tree) },
            AsQuantifier: |p0| unsafe { Tree::AsQuantifier(p0 as *mut Tree) },
            IsQuantifier: |p0| unsafe { Tree::IsQuantifier(p0 as *mut Tree) },
            AsCapture: |p0| unsafe { Tree::AsCapture(p0 as *mut Tree) },
            IsCapture: |p0| unsafe { Tree::IsCapture(p0 as *mut Tree) },
            AsGroup: |p0| unsafe { Tree::AsGroup(p0 as *mut Tree) },
            IsGroup: |p0| unsafe { Tree::IsGroup(p0 as *mut Tree) },
            AsLookaround: |p0| unsafe { Tree::AsLookaround(p0 as *mut Tree) },
            IsLookaround: |p0| unsafe { Tree::IsLookaround(p0 as *mut Tree) },
            AsBackReference: |p0| unsafe { Tree::AsBackReference(p0 as *mut Tree) },
            IsBackReference: |p0| unsafe { Tree::IsBackReference(p0 as *mut Tree) },
            AsEmpty: |p0| unsafe { Tree::AsEmpty(p0 as *mut Tree) },
            IsEmpty: |p0| unsafe { Tree::IsEmpty(p0 as *mut Tree) },
            AsText: |p0| unsafe { Tree::AsText(p0 as *mut Tree) },
            IsText: |p0| unsafe { Tree::IsText(p0 as *mut Tree) },
        },
    },));

impl ClassSetExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Tree::dtor(this as *mut Tree); }
}

pub type ClassSetExpression_OperationType = i32;
pub mod class_set_expression_operation_type {
    pub const kUnion: i32 = 0;
    pub const kIntersection: i32 = 1;
    pub const kSubtraction: i32 = 2;
}

impl ClassSetExpression {
    #[inline]
    pub unsafe fn IsTextElement(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { 0 }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { (*this).max_match_ }

    #[inline]
    pub unsafe fn operation(this: *const Self) -> ClassSetExpression_OperationType { (*this).operation_ }

    #[inline]
    pub unsafe fn is_negated(this: *const Self) -> bool { (*this).is_negated_ }

    #[inline]
    pub unsafe fn operands(this: *mut Self) -> *mut ZoneList<*mut Tree> { (*this).operands_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Atom {
    pub base: Tree,
    pub data_: base_Vector_d161b<u16>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Atom_vtable {
    pub destroy: unsafe fn(*mut Atom),
    pub delete: unsafe fn(*mut Atom),
    pub Accept: unsafe fn(*mut Atom, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub ToNodeImpl: unsafe fn(*mut Atom, *mut Compiler, *mut Node) -> *mut Node,
    pub IsTextElement: unsafe fn(*mut Atom) -> bool,
    pub IsCertainlyAnchoredAtStart: unsafe fn(*mut Atom, i32) -> bool,
    pub IsCertainlyAnchoredAtEnd: unsafe fn(*mut Atom, i32) -> bool,
    pub min_match: unsafe fn(*mut Atom) -> i32,
    pub max_match: unsafe fn(*mut Atom) -> i32,
    pub CaptureRegisters: unsafe fn(*mut Atom, *mut StackLimiter) -> Interval,
    pub AppendToText: unsafe fn(*mut Atom, *mut Text, *mut Zone),
    pub AsDisjunction: unsafe fn(*mut Atom) -> *mut Disjunction,
    pub IsDisjunction: unsafe fn(*mut Atom) -> bool,
    pub AsAlternative: unsafe fn(*mut Atom) -> *mut Alternative,
    pub IsAlternative: unsafe fn(*mut Atom) -> bool,
    pub AsAssertion: unsafe fn(*mut Atom) -> *mut Assertion,
    pub IsAssertion: unsafe fn(*mut Atom) -> bool,
    pub AsClassRanges: unsafe fn(*mut Atom) -> *mut ClassRanges,
    pub IsClassRanges: unsafe fn(*mut Atom) -> bool,
    pub AsClassSetOperand: unsafe fn(*mut Atom) -> *mut ClassSetOperand,
    pub IsClassSetOperand: unsafe fn(*mut Atom) -> bool,
    pub AsClassSetExpression: unsafe fn(*mut Atom) -> *mut ClassSetExpression,
    pub IsClassSetExpression: unsafe fn(*mut Atom) -> bool,
    pub AsAtom: unsafe fn(*mut Atom) -> *mut Atom,
    pub IsAtom: unsafe fn(*mut Atom) -> bool,
    pub AsQuantifier: unsafe fn(*mut Atom) -> *mut Quantifier,
    pub IsQuantifier: unsafe fn(*mut Atom) -> bool,
    pub AsCapture: unsafe fn(*mut Atom) -> *mut Capture,
    pub IsCapture: unsafe fn(*mut Atom) -> bool,
    pub AsGroup: unsafe fn(*mut Atom) -> *mut Group,
    pub IsGroup: unsafe fn(*mut Atom) -> bool,
    pub AsLookaround: unsafe fn(*mut Atom) -> *mut Lookaround,
    pub IsLookaround: unsafe fn(*mut Atom) -> bool,
    pub AsBackReference: unsafe fn(*mut Atom) -> *mut BackReference,
    pub IsBackReference: unsafe fn(*mut Atom) -> bool,
    pub AsEmpty: unsafe fn(*mut Atom) -> *mut Empty,
    pub IsEmpty: unsafe fn(*mut Atom) -> bool,
    pub AsText: unsafe fn(*mut Atom) -> *mut Text,
    pub IsText: unsafe fn(*mut Atom) -> bool,
}

pub static Atom_VTABLE: rt::Const<(rt::VTable<Atom_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Atom_vtable {
        destroy: Atom::dtor,
        delete: |p0| unsafe {
            Atom::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Atom>());
        },
        Accept: Atom::Accept,
        ToNodeImpl: Atom::ToNodeImpl,
        IsTextElement: Atom::IsTextElement,
        IsCertainlyAnchoredAtStart: |p0, p1| unsafe { Tree::IsCertainlyAnchoredAtStart(p0 as *mut Tree, p1) },
        IsCertainlyAnchoredAtEnd: |p0, p1| unsafe { Tree::IsCertainlyAnchoredAtEnd(p0 as *mut Tree, p1) },
        min_match: Atom::min_match,
        max_match: Atom::max_match,
        CaptureRegisters: |p0, p1| unsafe { Tree::CaptureRegisters(p0 as *mut Tree, p1) },
        AppendToText: Atom::AppendToText,
        AsDisjunction: |p0| unsafe { Tree::AsDisjunction(p0 as *mut Tree) },
        IsDisjunction: |p0| unsafe { Tree::IsDisjunction(p0 as *mut Tree) },
        AsAlternative: |p0| unsafe { Tree::AsAlternative(p0 as *mut Tree) },
        IsAlternative: |p0| unsafe { Tree::IsAlternative(p0 as *mut Tree) },
        AsAssertion: |p0| unsafe { Tree::AsAssertion(p0 as *mut Tree) },
        IsAssertion: |p0| unsafe { Tree::IsAssertion(p0 as *mut Tree) },
        AsClassRanges: |p0| unsafe { Tree::AsClassRanges(p0 as *mut Tree) },
        IsClassRanges: |p0| unsafe { Tree::IsClassRanges(p0 as *mut Tree) },
        AsClassSetOperand: |p0| unsafe { Tree::AsClassSetOperand(p0 as *mut Tree) },
        IsClassSetOperand: |p0| unsafe { Tree::IsClassSetOperand(p0 as *mut Tree) },
        AsClassSetExpression: |p0| unsafe { Tree::AsClassSetExpression(p0 as *mut Tree) },
        IsClassSetExpression: |p0| unsafe { Tree::IsClassSetExpression(p0 as *mut Tree) },
        AsAtom: Atom::AsAtom,
        IsAtom: Atom::IsAtom,
        AsQuantifier: |p0| unsafe { Tree::AsQuantifier(p0 as *mut Tree) },
        IsQuantifier: |p0| unsafe { Tree::IsQuantifier(p0 as *mut Tree) },
        AsCapture: |p0| unsafe { Tree::AsCapture(p0 as *mut Tree) },
        IsCapture: |p0| unsafe { Tree::IsCapture(p0 as *mut Tree) },
        AsGroup: |p0| unsafe { Tree::AsGroup(p0 as *mut Tree) },
        IsGroup: |p0| unsafe { Tree::IsGroup(p0 as *mut Tree) },
        AsLookaround: |p0| unsafe { Tree::AsLookaround(p0 as *mut Tree) },
        IsLookaround: |p0| unsafe { Tree::IsLookaround(p0 as *mut Tree) },
        AsBackReference: |p0| unsafe { Tree::AsBackReference(p0 as *mut Tree) },
        IsBackReference: |p0| unsafe { Tree::IsBackReference(p0 as *mut Tree) },
        AsEmpty: |p0| unsafe { Tree::AsEmpty(p0 as *mut Tree) },
        IsEmpty: |p0| unsafe { Tree::IsEmpty(p0 as *mut Tree) },
        AsText: |p0| unsafe { Tree::AsText(p0 as *mut Tree) },
        IsText: |p0| unsafe { Tree::IsText(p0 as *mut Tree) },
    },
},));

impl Atom {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Tree::dtor(this as *mut Tree); }

    #[inline]
    pub unsafe fn new(data: base_Vector_d161b<u16>) -> Self {
        let mut this = Self { base: Tree::new(), data_: data };
        this.base.vptr = &raw const Atom_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsTextElement(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { (*this).data_.length() }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { (*this).data_.length() }

    #[inline]
    pub unsafe fn data(this: *const Self) -> base_Vector_d161b<u16> { (*this).data_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).data_.length() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextElement {
    pub cp_offset_: i32,
    pub text_type_: TextElement_TextType,
    pub tree_: *mut Tree,
}

pub type TextElement_TextType = u32;
impl TextElement {
    pub const ATOM: TextElement_TextType = 0;
    pub const CLASS_RANGES: TextElement_TextType = 1;

    #[inline]
    pub unsafe fn cp_offset(self) -> i32 { self.cp_offset_ }

    #[inline]
    pub unsafe fn set_cp_offset(this: *mut Self, cp_offset: i32) { (*this).cp_offset_ = cp_offset; }

    #[inline]
    pub unsafe fn text_type(self) -> TextElement_TextType { self.text_type_ }

    #[inline]
    pub unsafe fn tree(self) -> *mut Tree { self.tree_ }

    #[inline]
    pub unsafe fn atom(self) -> *mut Atom { self.tree() as *mut Atom }

    #[inline]
    pub unsafe fn class_ranges(self) -> *mut ClassRanges { self.tree() as *mut ClassRanges }

    #[inline]
    pub unsafe fn new(text_type: TextElement_TextType, tree: *mut Tree) -> Self {
        Self { cp_offset_: -1, text_type_: text_type, tree_: tree }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Text {
    pub base: Tree,
    pub elements_: ZoneList<TextElement>,
    pub length_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Text_vtable {
    pub destroy: unsafe fn(*mut Text),
    pub delete: unsafe fn(*mut Text),
    pub Accept: unsafe fn(*mut Text, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub ToNodeImpl: unsafe fn(*mut Text, *mut Compiler, *mut Node) -> *mut Node,
    pub IsTextElement: unsafe fn(*mut Text) -> bool,
    pub IsCertainlyAnchoredAtStart: unsafe fn(*mut Text, i32) -> bool,
    pub IsCertainlyAnchoredAtEnd: unsafe fn(*mut Text, i32) -> bool,
    pub min_match: unsafe fn(*mut Text) -> i32,
    pub max_match: unsafe fn(*mut Text) -> i32,
    pub CaptureRegisters: unsafe fn(*mut Text, *mut StackLimiter) -> Interval,
    pub AppendToText: unsafe fn(*mut Text, *mut Text, *mut Zone),
    pub AsDisjunction: unsafe fn(*mut Text) -> *mut Disjunction,
    pub IsDisjunction: unsafe fn(*mut Text) -> bool,
    pub AsAlternative: unsafe fn(*mut Text) -> *mut Alternative,
    pub IsAlternative: unsafe fn(*mut Text) -> bool,
    pub AsAssertion: unsafe fn(*mut Text) -> *mut Assertion,
    pub IsAssertion: unsafe fn(*mut Text) -> bool,
    pub AsClassRanges: unsafe fn(*mut Text) -> *mut ClassRanges,
    pub IsClassRanges: unsafe fn(*mut Text) -> bool,
    pub AsClassSetOperand: unsafe fn(*mut Text) -> *mut ClassSetOperand,
    pub IsClassSetOperand: unsafe fn(*mut Text) -> bool,
    pub AsClassSetExpression: unsafe fn(*mut Text) -> *mut ClassSetExpression,
    pub IsClassSetExpression: unsafe fn(*mut Text) -> bool,
    pub AsAtom: unsafe fn(*mut Text) -> *mut Atom,
    pub IsAtom: unsafe fn(*mut Text) -> bool,
    pub AsQuantifier: unsafe fn(*mut Text) -> *mut Quantifier,
    pub IsQuantifier: unsafe fn(*mut Text) -> bool,
    pub AsCapture: unsafe fn(*mut Text) -> *mut Capture,
    pub IsCapture: unsafe fn(*mut Text) -> bool,
    pub AsGroup: unsafe fn(*mut Text) -> *mut Group,
    pub IsGroup: unsafe fn(*mut Text) -> bool,
    pub AsLookaround: unsafe fn(*mut Text) -> *mut Lookaround,
    pub IsLookaround: unsafe fn(*mut Text) -> bool,
    pub AsBackReference: unsafe fn(*mut Text) -> *mut BackReference,
    pub IsBackReference: unsafe fn(*mut Text) -> bool,
    pub AsEmpty: unsafe fn(*mut Text) -> *mut Empty,
    pub IsEmpty: unsafe fn(*mut Text) -> bool,
    pub AsText: unsafe fn(*mut Text) -> *mut Text,
    pub IsText: unsafe fn(*mut Text) -> bool,
}

pub static Text_VTABLE: rt::Const<(rt::VTable<Text_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Text_vtable {
        destroy: Text::dtor,
        delete: |p0| unsafe {
            Text::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Text>());
        },
        Accept: Text::Accept,
        ToNodeImpl: Text::ToNodeImpl,
        IsTextElement: Text::IsTextElement,
        IsCertainlyAnchoredAtStart: |p0, p1| unsafe { Tree::IsCertainlyAnchoredAtStart(p0 as *mut Tree, p1) },
        IsCertainlyAnchoredAtEnd: |p0, p1| unsafe { Tree::IsCertainlyAnchoredAtEnd(p0 as *mut Tree, p1) },
        min_match: Text::min_match,
        max_match: Text::max_match,
        CaptureRegisters: |p0, p1| unsafe { Tree::CaptureRegisters(p0 as *mut Tree, p1) },
        AppendToText: Text::AppendToText,
        AsDisjunction: |p0| unsafe { Tree::AsDisjunction(p0 as *mut Tree) },
        IsDisjunction: |p0| unsafe { Tree::IsDisjunction(p0 as *mut Tree) },
        AsAlternative: |p0| unsafe { Tree::AsAlternative(p0 as *mut Tree) },
        IsAlternative: |p0| unsafe { Tree::IsAlternative(p0 as *mut Tree) },
        AsAssertion: |p0| unsafe { Tree::AsAssertion(p0 as *mut Tree) },
        IsAssertion: |p0| unsafe { Tree::IsAssertion(p0 as *mut Tree) },
        AsClassRanges: |p0| unsafe { Tree::AsClassRanges(p0 as *mut Tree) },
        IsClassRanges: |p0| unsafe { Tree::IsClassRanges(p0 as *mut Tree) },
        AsClassSetOperand: |p0| unsafe { Tree::AsClassSetOperand(p0 as *mut Tree) },
        IsClassSetOperand: |p0| unsafe { Tree::IsClassSetOperand(p0 as *mut Tree) },
        AsClassSetExpression: |p0| unsafe { Tree::AsClassSetExpression(p0 as *mut Tree) },
        IsClassSetExpression: |p0| unsafe { Tree::IsClassSetExpression(p0 as *mut Tree) },
        AsAtom: |p0| unsafe { Tree::AsAtom(p0 as *mut Tree) },
        IsAtom: |p0| unsafe { Tree::IsAtom(p0 as *mut Tree) },
        AsQuantifier: |p0| unsafe { Tree::AsQuantifier(p0 as *mut Tree) },
        IsQuantifier: |p0| unsafe { Tree::IsQuantifier(p0 as *mut Tree) },
        AsCapture: |p0| unsafe { Tree::AsCapture(p0 as *mut Tree) },
        IsCapture: |p0| unsafe { Tree::IsCapture(p0 as *mut Tree) },
        AsGroup: |p0| unsafe { Tree::AsGroup(p0 as *mut Tree) },
        IsGroup: |p0| unsafe { Tree::IsGroup(p0 as *mut Tree) },
        AsLookaround: |p0| unsafe { Tree::AsLookaround(p0 as *mut Tree) },
        IsLookaround: |p0| unsafe { Tree::IsLookaround(p0 as *mut Tree) },
        AsBackReference: |p0| unsafe { Tree::AsBackReference(p0 as *mut Tree) },
        IsBackReference: |p0| unsafe { Tree::IsBackReference(p0 as *mut Tree) },
        AsEmpty: |p0| unsafe { Tree::AsEmpty(p0 as *mut Tree) },
        IsEmpty: |p0| unsafe { Tree::IsEmpty(p0 as *mut Tree) },
        AsText: Text::AsText,
        IsText: Text::IsText,
    },
},));

impl Text {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Tree::dtor(this as *mut Tree); }

    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        let mut this = Self { base: Tree::new(), elements_: ZoneList::<TextElement>::new_i32(2, zone), length_: 0 };
        this.base.vptr = &raw const Text_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsTextElement(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { (*this).length_ }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { (*this).length_ }

    #[inline]
    pub unsafe fn AddElement(this: *mut Self, elm: TextElement, zone: *mut Zone) {
        ZoneList::<TextElement>::internal_Add_T_Zone_ptr_a1ac3(&raw mut (*this).elements_, &raw const elm, zone);
        let v_1 = TextElement::length(&raw const elm);
        (*this).length_ = (*this).length_.wrapping_add(v_1);
    }

    #[inline]
    pub unsafe fn elements(this: *mut Self) -> *mut ZoneList<TextElement> { &raw mut (*this).elements_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Quantifier {
    pub base: Tree,
    pub body_: *mut Tree,
    pub min_: i32,
    pub max_: i32,
    pub min_match_: i32,
    pub max_match_: i32,
    pub quantifier_type_: Quantifier_QuantifierType,
    pub index_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Quantifier_vtable {
    pub destroy: unsafe fn(*mut Quantifier),
    pub delete: unsafe fn(*mut Quantifier),
    pub Accept: unsafe fn(*mut Quantifier, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub ToNodeImpl: unsafe fn(*mut Quantifier, *mut Compiler, *mut Node) -> *mut Node,
    pub IsTextElement: unsafe fn(*mut Quantifier) -> bool,
    pub IsCertainlyAnchoredAtStart: unsafe fn(*mut Quantifier, i32) -> bool,
    pub IsCertainlyAnchoredAtEnd: unsafe fn(*mut Quantifier, i32) -> bool,
    pub min_match: unsafe fn(*mut Quantifier) -> i32,
    pub max_match: unsafe fn(*mut Quantifier) -> i32,
    pub CaptureRegisters: unsafe fn(*mut Quantifier, *mut StackLimiter) -> Interval,
    pub AppendToText: unsafe fn(*mut Quantifier, *mut Text, *mut Zone),
    pub AsDisjunction: unsafe fn(*mut Quantifier) -> *mut Disjunction,
    pub IsDisjunction: unsafe fn(*mut Quantifier) -> bool,
    pub AsAlternative: unsafe fn(*mut Quantifier) -> *mut Alternative,
    pub IsAlternative: unsafe fn(*mut Quantifier) -> bool,
    pub AsAssertion: unsafe fn(*mut Quantifier) -> *mut Assertion,
    pub IsAssertion: unsafe fn(*mut Quantifier) -> bool,
    pub AsClassRanges: unsafe fn(*mut Quantifier) -> *mut ClassRanges,
    pub IsClassRanges: unsafe fn(*mut Quantifier) -> bool,
    pub AsClassSetOperand: unsafe fn(*mut Quantifier) -> *mut ClassSetOperand,
    pub IsClassSetOperand: unsafe fn(*mut Quantifier) -> bool,
    pub AsClassSetExpression: unsafe fn(*mut Quantifier) -> *mut ClassSetExpression,
    pub IsClassSetExpression: unsafe fn(*mut Quantifier) -> bool,
    pub AsAtom: unsafe fn(*mut Quantifier) -> *mut Atom,
    pub IsAtom: unsafe fn(*mut Quantifier) -> bool,
    pub AsQuantifier: unsafe fn(*mut Quantifier) -> *mut Quantifier,
    pub IsQuantifier: unsafe fn(*mut Quantifier) -> bool,
    pub AsCapture: unsafe fn(*mut Quantifier) -> *mut Capture,
    pub IsCapture: unsafe fn(*mut Quantifier) -> bool,
    pub AsGroup: unsafe fn(*mut Quantifier) -> *mut Group,
    pub IsGroup: unsafe fn(*mut Quantifier) -> bool,
    pub AsLookaround: unsafe fn(*mut Quantifier) -> *mut Lookaround,
    pub IsLookaround: unsafe fn(*mut Quantifier) -> bool,
    pub AsBackReference: unsafe fn(*mut Quantifier) -> *mut BackReference,
    pub IsBackReference: unsafe fn(*mut Quantifier) -> bool,
    pub AsEmpty: unsafe fn(*mut Quantifier) -> *mut Empty,
    pub IsEmpty: unsafe fn(*mut Quantifier) -> bool,
    pub AsText: unsafe fn(*mut Quantifier) -> *mut Text,
    pub IsText: unsafe fn(*mut Quantifier) -> bool,
}

pub static Quantifier_VTABLE: rt::Const<(rt::VTable<Quantifier_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Quantifier_vtable {
        destroy: Quantifier::dtor,
        delete: |p0| unsafe {
            Quantifier::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Quantifier>());
        },
        Accept: Quantifier::Accept,
        ToNodeImpl: Quantifier::ToNodeImpl,
        IsTextElement: |p0| unsafe { Tree::IsTextElement(p0 as *mut Tree) },
        IsCertainlyAnchoredAtStart: |p0, p1| unsafe { Tree::IsCertainlyAnchoredAtStart(p0 as *mut Tree, p1) },
        IsCertainlyAnchoredAtEnd: |p0, p1| unsafe { Tree::IsCertainlyAnchoredAtEnd(p0 as *mut Tree, p1) },
        min_match: Quantifier::min_match,
        max_match: Quantifier::max_match,
        CaptureRegisters: Quantifier::CaptureRegisters,
        AppendToText: |p0, p1, p2| unsafe { Tree::AppendToText(p0 as *mut Tree, p1, p2) },
        AsDisjunction: |p0| unsafe { Tree::AsDisjunction(p0 as *mut Tree) },
        IsDisjunction: |p0| unsafe { Tree::IsDisjunction(p0 as *mut Tree) },
        AsAlternative: |p0| unsafe { Tree::AsAlternative(p0 as *mut Tree) },
        IsAlternative: |p0| unsafe { Tree::IsAlternative(p0 as *mut Tree) },
        AsAssertion: |p0| unsafe { Tree::AsAssertion(p0 as *mut Tree) },
        IsAssertion: |p0| unsafe { Tree::IsAssertion(p0 as *mut Tree) },
        AsClassRanges: |p0| unsafe { Tree::AsClassRanges(p0 as *mut Tree) },
        IsClassRanges: |p0| unsafe { Tree::IsClassRanges(p0 as *mut Tree) },
        AsClassSetOperand: |p0| unsafe { Tree::AsClassSetOperand(p0 as *mut Tree) },
        IsClassSetOperand: |p0| unsafe { Tree::IsClassSetOperand(p0 as *mut Tree) },
        AsClassSetExpression: |p0| unsafe { Tree::AsClassSetExpression(p0 as *mut Tree) },
        IsClassSetExpression: |p0| unsafe { Tree::IsClassSetExpression(p0 as *mut Tree) },
        AsAtom: |p0| unsafe { Tree::AsAtom(p0 as *mut Tree) },
        IsAtom: |p0| unsafe { Tree::IsAtom(p0 as *mut Tree) },
        AsQuantifier: Quantifier::AsQuantifier,
        IsQuantifier: Quantifier::IsQuantifier,
        AsCapture: |p0| unsafe { Tree::AsCapture(p0 as *mut Tree) },
        IsCapture: |p0| unsafe { Tree::IsCapture(p0 as *mut Tree) },
        AsGroup: |p0| unsafe { Tree::AsGroup(p0 as *mut Tree) },
        IsGroup: |p0| unsafe { Tree::IsGroup(p0 as *mut Tree) },
        AsLookaround: |p0| unsafe { Tree::AsLookaround(p0 as *mut Tree) },
        IsLookaround: |p0| unsafe { Tree::IsLookaround(p0 as *mut Tree) },
        AsBackReference: |p0| unsafe { Tree::AsBackReference(p0 as *mut Tree) },
        IsBackReference: |p0| unsafe { Tree::IsBackReference(p0 as *mut Tree) },
        AsEmpty: |p0| unsafe { Tree::AsEmpty(p0 as *mut Tree) },
        IsEmpty: |p0| unsafe { Tree::IsEmpty(p0 as *mut Tree) },
        AsText: |p0| unsafe { Tree::AsText(p0 as *mut Tree) },
        IsText: |p0| unsafe { Tree::IsText(p0 as *mut Tree) },
    },
},));

impl Quantifier {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Tree::dtor(this as *mut Tree); }
}

pub type Quantifier_QuantifierType = u32;
impl Quantifier {
    pub const GREEDY: Quantifier_QuantifierType = 0;
    pub const NON_GREEDY: Quantifier_QuantifierType = 1;
    pub const POSSESSIVE: Quantifier_QuantifierType = 2;

    #[inline]
    pub unsafe fn new(min: i32, max: i32, type_: Quantifier_QuantifierType, index: i32, body: *mut Tree) -> Self {
        let mut this = Self {
            base: Tree::new(),
            body_: body,
            min_: min,
            max_: max,
            min_match_: 0,
            max_match_: 0,
            quantifier_type_: type_,
            index_: index,
        };
        this.base.vptr = &raw const Quantifier_VTABLE.0.0.slots as *const rt::Table;
        if min > 0 && ((**(body as *const *const Tree_vtable)).min_match)(body) > rt::div(Tree::kInfinity, min) {
            this.min_match_ = Tree::kInfinity;
        } else {
            this.min_match_ = min.wrapping_mul(((**(body as *const *const Tree_vtable)).min_match)(body));
        }
        if max > 0 && ((**(body as *const *const Tree_vtable)).max_match)(body) > rt::div(Tree::kInfinity, max) {
            this.max_match_ = Tree::kInfinity;
        } else {
            this.max_match_ = max.wrapping_mul(((**(body as *const *const Tree_vtable)).max_match)(body));
        }
        this
    }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { (*this).min_match_ }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { (*this).max_match_ }

    #[inline]
    pub unsafe fn min(this: *const Self) -> i32 { (*this).min_ }

    #[inline]
    pub unsafe fn max(this: *const Self) -> i32 { (*this).max_ }

    #[inline]
    pub unsafe fn quantifier_type(this: *const Self) -> Quantifier_QuantifierType { (*this).quantifier_type_ }

    #[inline]
    pub unsafe fn index(this: *const Self) -> i32 { (*this).index_ }

    #[inline]
    pub unsafe fn is_greedy(this: *const Self) -> bool { (*this).quantifier_type_ == Self::GREEDY }

    #[inline]
    pub unsafe fn body(this: *const Self) -> *mut Tree { (*this).body_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Capture {
    pub base: Tree,
    pub body_: *mut Tree,
    pub index_: i32,
    pub min_match_: i32,
    pub max_match_: i32,
    pub name_: *const ZoneVector<u16>,
    /// Set during backreference lowering; queried after lowering is complete.
    pub is_backreferenced_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Capture_vtable {
    pub destroy: unsafe fn(*mut Capture),
    pub delete: unsafe fn(*mut Capture),
    pub Accept: unsafe fn(*mut Capture, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub ToNodeImpl: unsafe fn(*mut Capture, *mut Compiler, *mut Node) -> *mut Node,
    pub IsTextElement: unsafe fn(*mut Capture) -> bool,
    pub IsCertainlyAnchoredAtStart: unsafe fn(*mut Capture, i32) -> bool,
    pub IsCertainlyAnchoredAtEnd: unsafe fn(*mut Capture, i32) -> bool,
    pub min_match: unsafe fn(*mut Capture) -> i32,
    pub max_match: unsafe fn(*mut Capture) -> i32,
    pub CaptureRegisters: unsafe fn(*mut Capture, *mut StackLimiter) -> Interval,
    pub AppendToText: unsafe fn(*mut Capture, *mut Text, *mut Zone),
    pub AsDisjunction: unsafe fn(*mut Capture) -> *mut Disjunction,
    pub IsDisjunction: unsafe fn(*mut Capture) -> bool,
    pub AsAlternative: unsafe fn(*mut Capture) -> *mut Alternative,
    pub IsAlternative: unsafe fn(*mut Capture) -> bool,
    pub AsAssertion: unsafe fn(*mut Capture) -> *mut Assertion,
    pub IsAssertion: unsafe fn(*mut Capture) -> bool,
    pub AsClassRanges: unsafe fn(*mut Capture) -> *mut ClassRanges,
    pub IsClassRanges: unsafe fn(*mut Capture) -> bool,
    pub AsClassSetOperand: unsafe fn(*mut Capture) -> *mut ClassSetOperand,
    pub IsClassSetOperand: unsafe fn(*mut Capture) -> bool,
    pub AsClassSetExpression: unsafe fn(*mut Capture) -> *mut ClassSetExpression,
    pub IsClassSetExpression: unsafe fn(*mut Capture) -> bool,
    pub AsAtom: unsafe fn(*mut Capture) -> *mut Atom,
    pub IsAtom: unsafe fn(*mut Capture) -> bool,
    pub AsQuantifier: unsafe fn(*mut Capture) -> *mut Quantifier,
    pub IsQuantifier: unsafe fn(*mut Capture) -> bool,
    pub AsCapture: unsafe fn(*mut Capture) -> *mut Capture,
    pub IsCapture: unsafe fn(*mut Capture) -> bool,
    pub AsGroup: unsafe fn(*mut Capture) -> *mut Group,
    pub IsGroup: unsafe fn(*mut Capture) -> bool,
    pub AsLookaround: unsafe fn(*mut Capture) -> *mut Lookaround,
    pub IsLookaround: unsafe fn(*mut Capture) -> bool,
    pub AsBackReference: unsafe fn(*mut Capture) -> *mut BackReference,
    pub IsBackReference: unsafe fn(*mut Capture) -> bool,
    pub AsEmpty: unsafe fn(*mut Capture) -> *mut Empty,
    pub IsEmpty: unsafe fn(*mut Capture) -> bool,
    pub AsText: unsafe fn(*mut Capture) -> *mut Text,
    pub IsText: unsafe fn(*mut Capture) -> bool,
}

pub static Capture_VTABLE: rt::Const<(rt::VTable<Capture_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Capture_vtable {
        destroy: Capture::dtor,
        delete: |p0| unsafe {
            Capture::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Capture>());
        },
        Accept: Capture::Accept,
        ToNodeImpl: Capture::ToNodeImpl,
        IsTextElement: |p0| unsafe { Tree::IsTextElement(p0 as *mut Tree) },
        IsCertainlyAnchoredAtStart: Capture::IsCertainlyAnchoredAtStart,
        IsCertainlyAnchoredAtEnd: Capture::IsCertainlyAnchoredAtEnd,
        min_match: Capture::min_match,
        max_match: Capture::max_match,
        CaptureRegisters: Capture::CaptureRegisters,
        AppendToText: |p0, p1, p2| unsafe { Tree::AppendToText(p0 as *mut Tree, p1, p2) },
        AsDisjunction: |p0| unsafe { Tree::AsDisjunction(p0 as *mut Tree) },
        IsDisjunction: |p0| unsafe { Tree::IsDisjunction(p0 as *mut Tree) },
        AsAlternative: |p0| unsafe { Tree::AsAlternative(p0 as *mut Tree) },
        IsAlternative: |p0| unsafe { Tree::IsAlternative(p0 as *mut Tree) },
        AsAssertion: |p0| unsafe { Tree::AsAssertion(p0 as *mut Tree) },
        IsAssertion: |p0| unsafe { Tree::IsAssertion(p0 as *mut Tree) },
        AsClassRanges: |p0| unsafe { Tree::AsClassRanges(p0 as *mut Tree) },
        IsClassRanges: |p0| unsafe { Tree::IsClassRanges(p0 as *mut Tree) },
        AsClassSetOperand: |p0| unsafe { Tree::AsClassSetOperand(p0 as *mut Tree) },
        IsClassSetOperand: |p0| unsafe { Tree::IsClassSetOperand(p0 as *mut Tree) },
        AsClassSetExpression: |p0| unsafe { Tree::AsClassSetExpression(p0 as *mut Tree) },
        IsClassSetExpression: |p0| unsafe { Tree::IsClassSetExpression(p0 as *mut Tree) },
        AsAtom: |p0| unsafe { Tree::AsAtom(p0 as *mut Tree) },
        IsAtom: |p0| unsafe { Tree::IsAtom(p0 as *mut Tree) },
        AsQuantifier: |p0| unsafe { Tree::AsQuantifier(p0 as *mut Tree) },
        IsQuantifier: |p0| unsafe { Tree::IsQuantifier(p0 as *mut Tree) },
        AsCapture: Capture::AsCapture,
        IsCapture: Capture::IsCapture,
        AsGroup: |p0| unsafe { Tree::AsGroup(p0 as *mut Tree) },
        IsGroup: |p0| unsafe { Tree::IsGroup(p0 as *mut Tree) },
        AsLookaround: |p0| unsafe { Tree::AsLookaround(p0 as *mut Tree) },
        IsLookaround: |p0| unsafe { Tree::IsLookaround(p0 as *mut Tree) },
        AsBackReference: |p0| unsafe { Tree::AsBackReference(p0 as *mut Tree) },
        IsBackReference: |p0| unsafe { Tree::IsBackReference(p0 as *mut Tree) },
        AsEmpty: |p0| unsafe { Tree::AsEmpty(p0 as *mut Tree) },
        IsEmpty: |p0| unsafe { Tree::IsEmpty(p0 as *mut Tree) },
        AsText: |p0| unsafe { Tree::AsText(p0 as *mut Tree) },
        IsText: |p0| unsafe { Tree::IsText(p0 as *mut Tree) },
    },
},));

impl Capture {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Tree::dtor(this as *mut Tree); }

    #[inline]
    pub unsafe fn new(index: i32) -> Self {
        let mut this = Self {
            base: Tree::new(),
            body_: std::ptr::null_mut::<Tree>(),
            index_: index,
            min_match_: 0,
            max_match_: 0,
            name_: std::ptr::null::<ZoneVector<u16>>(),
            is_backreferenced_: false,
        };
        this.base.vptr = &raw const Capture_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { (*this).min_match_ }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { (*this).max_match_ }

    #[inline]
    pub unsafe fn body(this: *mut Self) -> *mut Tree { (*this).body_ }

    #[inline]
    pub unsafe fn set_body(this: *mut Self, body: *mut Tree) {
        (*this).body_ = body;
        (*this).min_match_ = ((**(body as *const *const Tree_vtable)).min_match)(body);
        (*this).max_match_ = ((**(body as *const *const Tree_vtable)).max_match)(body);
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> i32 { (*this).index_ }

    #[inline]
    pub unsafe fn is_backreferenced(this: *const Self) -> bool { (*this).is_backreferenced_ }

    #[inline]
    pub unsafe fn set_is_backreferenced(this: *mut Self) { (*this).is_backreferenced_ = true; }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const ZoneVector<u16> { (*this).name_ }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, name: *const ZoneVector<u16>) { (*this).name_ = name; }

    #[inline]
    pub unsafe fn StartRegister(index: i32) -> i32 { index.wrapping_mul(2) }

    #[inline]
    pub unsafe fn EndRegister(index: i32) -> i32 { index.wrapping_mul(2).wrapping_add(1) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Group {
    pub base: Tree,
    pub body_: *mut Tree,
    pub flags_: Flags<i32, i32>,
    pub min_match_: i32,
    pub max_match_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Group_vtable {
    pub destroy: unsafe fn(*mut Group),
    pub delete: unsafe fn(*mut Group),
    pub Accept: unsafe fn(*mut Group, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub ToNodeImpl: unsafe fn(*mut Group, *mut Compiler, *mut Node) -> *mut Node,
    pub IsTextElement: unsafe fn(*mut Group) -> bool,
    pub IsCertainlyAnchoredAtStart: unsafe fn(*mut Group, i32) -> bool,
    pub IsCertainlyAnchoredAtEnd: unsafe fn(*mut Group, i32) -> bool,
    pub min_match: unsafe fn(*mut Group) -> i32,
    pub max_match: unsafe fn(*mut Group) -> i32,
    pub CaptureRegisters: unsafe fn(*mut Group, *mut StackLimiter) -> Interval,
    pub AppendToText: unsafe fn(*mut Group, *mut Text, *mut Zone),
    pub AsDisjunction: unsafe fn(*mut Group) -> *mut Disjunction,
    pub IsDisjunction: unsafe fn(*mut Group) -> bool,
    pub AsAlternative: unsafe fn(*mut Group) -> *mut Alternative,
    pub IsAlternative: unsafe fn(*mut Group) -> bool,
    pub AsAssertion: unsafe fn(*mut Group) -> *mut Assertion,
    pub IsAssertion: unsafe fn(*mut Group) -> bool,
    pub AsClassRanges: unsafe fn(*mut Group) -> *mut ClassRanges,
    pub IsClassRanges: unsafe fn(*mut Group) -> bool,
    pub AsClassSetOperand: unsafe fn(*mut Group) -> *mut ClassSetOperand,
    pub IsClassSetOperand: unsafe fn(*mut Group) -> bool,
    pub AsClassSetExpression: unsafe fn(*mut Group) -> *mut ClassSetExpression,
    pub IsClassSetExpression: unsafe fn(*mut Group) -> bool,
    pub AsAtom: unsafe fn(*mut Group) -> *mut Atom,
    pub IsAtom: unsafe fn(*mut Group) -> bool,
    pub AsQuantifier: unsafe fn(*mut Group) -> *mut Quantifier,
    pub IsQuantifier: unsafe fn(*mut Group) -> bool,
    pub AsCapture: unsafe fn(*mut Group) -> *mut Capture,
    pub IsCapture: unsafe fn(*mut Group) -> bool,
    pub AsGroup: unsafe fn(*mut Group) -> *mut Group,
    pub IsGroup: unsafe fn(*mut Group) -> bool,
    pub AsLookaround: unsafe fn(*mut Group) -> *mut Lookaround,
    pub IsLookaround: unsafe fn(*mut Group) -> bool,
    pub AsBackReference: unsafe fn(*mut Group) -> *mut BackReference,
    pub IsBackReference: unsafe fn(*mut Group) -> bool,
    pub AsEmpty: unsafe fn(*mut Group) -> *mut Empty,
    pub IsEmpty: unsafe fn(*mut Group) -> bool,
    pub AsText: unsafe fn(*mut Group) -> *mut Text,
    pub IsText: unsafe fn(*mut Group) -> bool,
}

pub static Group_VTABLE: rt::Const<(rt::VTable<Group_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Group_vtable {
        destroy: Group::dtor,
        delete: |p0| unsafe {
            Group::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Group>());
        },
        Accept: Group::Accept,
        ToNodeImpl: Group::ToNodeImpl,
        IsTextElement: |p0| unsafe { Tree::IsTextElement(p0 as *mut Tree) },
        IsCertainlyAnchoredAtStart: Group::IsCertainlyAnchoredAtStart,
        IsCertainlyAnchoredAtEnd: Group::IsCertainlyAnchoredAtEnd,
        min_match: Group::min_match,
        max_match: Group::max_match,
        CaptureRegisters: Group::CaptureRegisters,
        AppendToText: |p0, p1, p2| unsafe { Tree::AppendToText(p0 as *mut Tree, p1, p2) },
        AsDisjunction: |p0| unsafe { Tree::AsDisjunction(p0 as *mut Tree) },
        IsDisjunction: |p0| unsafe { Tree::IsDisjunction(p0 as *mut Tree) },
        AsAlternative: |p0| unsafe { Tree::AsAlternative(p0 as *mut Tree) },
        IsAlternative: |p0| unsafe { Tree::IsAlternative(p0 as *mut Tree) },
        AsAssertion: |p0| unsafe { Tree::AsAssertion(p0 as *mut Tree) },
        IsAssertion: |p0| unsafe { Tree::IsAssertion(p0 as *mut Tree) },
        AsClassRanges: |p0| unsafe { Tree::AsClassRanges(p0 as *mut Tree) },
        IsClassRanges: |p0| unsafe { Tree::IsClassRanges(p0 as *mut Tree) },
        AsClassSetOperand: |p0| unsafe { Tree::AsClassSetOperand(p0 as *mut Tree) },
        IsClassSetOperand: |p0| unsafe { Tree::IsClassSetOperand(p0 as *mut Tree) },
        AsClassSetExpression: |p0| unsafe { Tree::AsClassSetExpression(p0 as *mut Tree) },
        IsClassSetExpression: |p0| unsafe { Tree::IsClassSetExpression(p0 as *mut Tree) },
        AsAtom: |p0| unsafe { Tree::AsAtom(p0 as *mut Tree) },
        IsAtom: |p0| unsafe { Tree::IsAtom(p0 as *mut Tree) },
        AsQuantifier: |p0| unsafe { Tree::AsQuantifier(p0 as *mut Tree) },
        IsQuantifier: |p0| unsafe { Tree::IsQuantifier(p0 as *mut Tree) },
        AsCapture: |p0| unsafe { Tree::AsCapture(p0 as *mut Tree) },
        IsCapture: |p0| unsafe { Tree::IsCapture(p0 as *mut Tree) },
        AsGroup: Group::AsGroup,
        IsGroup: Group::IsGroup,
        AsLookaround: |p0| unsafe { Tree::AsLookaround(p0 as *mut Tree) },
        IsLookaround: |p0| unsafe { Tree::IsLookaround(p0 as *mut Tree) },
        AsBackReference: |p0| unsafe { Tree::AsBackReference(p0 as *mut Tree) },
        IsBackReference: |p0| unsafe { Tree::IsBackReference(p0 as *mut Tree) },
        AsEmpty: |p0| unsafe { Tree::AsEmpty(p0 as *mut Tree) },
        IsEmpty: |p0| unsafe { Tree::IsEmpty(p0 as *mut Tree) },
        AsText: |p0| unsafe { Tree::AsText(p0 as *mut Tree) },
        IsText: |p0| unsafe { Tree::IsText(p0 as *mut Tree) },
    },
},));

impl Group {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Tree::dtor(this as *mut Tree); }

    #[inline]
    pub unsafe fn new(body: *mut Tree, flags: Flags<i32, i32>) -> Self {
        let mut this = Self {
            base: Tree::new(),
            body_: body,
            flags_: flags,
            min_match_: ((**(body as *const *const Tree_vtable)).min_match)(body),
            max_match_: ((**(body as *const *const Tree_vtable)).max_match)(body),
        };
        this.base.vptr = &raw const Group_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsCertainlyAnchoredAtStart(this: *mut Self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        ((**((*this).body_ as *const *const Tree_vtable)).IsCertainlyAnchoredAtStart)(
            (*this).body_,
            budget.wrapping_sub(1),
        )
    }

    #[inline]
    pub unsafe fn IsCertainlyAnchoredAtEnd(this: *mut Self, budget: i32) -> bool {
        if budget < 0 {
            return false;
        }
        ((**((*this).body_ as *const *const Tree_vtable)).IsCertainlyAnchoredAtEnd)(
            (*this).body_,
            budget.wrapping_sub(1),
        )
    }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { (*this).min_match_ }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { (*this).max_match_ }

    #[inline]
    pub unsafe fn body(this: *const Self) -> *mut Tree { (*this).body_ }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags<i32, i32> { (*this).flags_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lookaround {
    pub base: Tree,
    pub body_: *mut Tree,
    pub is_positive_: bool,
    pub capture_count_: i32,
    pub capture_from_: i32,
    pub type_: Lookaround_Type,
    pub index_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lookaround_vtable {
    pub destroy: unsafe fn(*mut Lookaround),
    pub delete: unsafe fn(*mut Lookaround),
    pub Accept: unsafe fn(*mut Lookaround, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub ToNodeImpl: unsafe fn(*mut Lookaround, *mut Compiler, *mut Node) -> *mut Node,
    pub IsTextElement: unsafe fn(*mut Lookaround) -> bool,
    pub IsCertainlyAnchoredAtStart: unsafe fn(*mut Lookaround, i32) -> bool,
    pub IsCertainlyAnchoredAtEnd: unsafe fn(*mut Lookaround, i32) -> bool,
    pub min_match: unsafe fn(*mut Lookaround) -> i32,
    pub max_match: unsafe fn(*mut Lookaround) -> i32,
    pub CaptureRegisters: unsafe fn(*mut Lookaround, *mut StackLimiter) -> Interval,
    pub AppendToText: unsafe fn(*mut Lookaround, *mut Text, *mut Zone),
    pub AsDisjunction: unsafe fn(*mut Lookaround) -> *mut Disjunction,
    pub IsDisjunction: unsafe fn(*mut Lookaround) -> bool,
    pub AsAlternative: unsafe fn(*mut Lookaround) -> *mut Alternative,
    pub IsAlternative: unsafe fn(*mut Lookaround) -> bool,
    pub AsAssertion: unsafe fn(*mut Lookaround) -> *mut Assertion,
    pub IsAssertion: unsafe fn(*mut Lookaround) -> bool,
    pub AsClassRanges: unsafe fn(*mut Lookaround) -> *mut ClassRanges,
    pub IsClassRanges: unsafe fn(*mut Lookaround) -> bool,
    pub AsClassSetOperand: unsafe fn(*mut Lookaround) -> *mut ClassSetOperand,
    pub IsClassSetOperand: unsafe fn(*mut Lookaround) -> bool,
    pub AsClassSetExpression: unsafe fn(*mut Lookaround) -> *mut ClassSetExpression,
    pub IsClassSetExpression: unsafe fn(*mut Lookaround) -> bool,
    pub AsAtom: unsafe fn(*mut Lookaround) -> *mut Atom,
    pub IsAtom: unsafe fn(*mut Lookaround) -> bool,
    pub AsQuantifier: unsafe fn(*mut Lookaround) -> *mut Quantifier,
    pub IsQuantifier: unsafe fn(*mut Lookaround) -> bool,
    pub AsCapture: unsafe fn(*mut Lookaround) -> *mut Capture,
    pub IsCapture: unsafe fn(*mut Lookaround) -> bool,
    pub AsGroup: unsafe fn(*mut Lookaround) -> *mut Group,
    pub IsGroup: unsafe fn(*mut Lookaround) -> bool,
    pub AsLookaround: unsafe fn(*mut Lookaround) -> *mut Lookaround,
    pub IsLookaround: unsafe fn(*mut Lookaround) -> bool,
    pub AsBackReference: unsafe fn(*mut Lookaround) -> *mut BackReference,
    pub IsBackReference: unsafe fn(*mut Lookaround) -> bool,
    pub AsEmpty: unsafe fn(*mut Lookaround) -> *mut Empty,
    pub IsEmpty: unsafe fn(*mut Lookaround) -> bool,
    pub AsText: unsafe fn(*mut Lookaround) -> *mut Text,
    pub IsText: unsafe fn(*mut Lookaround) -> bool,
}

pub static Lookaround_VTABLE: rt::Const<(rt::VTable<Lookaround_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Lookaround_vtable {
        destroy: Lookaround::dtor,
        delete: |p0| unsafe {
            Lookaround::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Lookaround>());
        },
        Accept: Lookaround::Accept,
        ToNodeImpl: Lookaround::ToNodeImpl,
        IsTextElement: |p0| unsafe { Tree::IsTextElement(p0 as *mut Tree) },
        IsCertainlyAnchoredAtStart: Lookaround::IsCertainlyAnchoredAtStart,
        IsCertainlyAnchoredAtEnd: |p0, p1| unsafe { Tree::IsCertainlyAnchoredAtEnd(p0 as *mut Tree, p1) },
        min_match: Lookaround::min_match,
        max_match: Lookaround::max_match,
        CaptureRegisters: Lookaround::CaptureRegisters,
        AppendToText: |p0, p1, p2| unsafe { Tree::AppendToText(p0 as *mut Tree, p1, p2) },
        AsDisjunction: |p0| unsafe { Tree::AsDisjunction(p0 as *mut Tree) },
        IsDisjunction: |p0| unsafe { Tree::IsDisjunction(p0 as *mut Tree) },
        AsAlternative: |p0| unsafe { Tree::AsAlternative(p0 as *mut Tree) },
        IsAlternative: |p0| unsafe { Tree::IsAlternative(p0 as *mut Tree) },
        AsAssertion: |p0| unsafe { Tree::AsAssertion(p0 as *mut Tree) },
        IsAssertion: |p0| unsafe { Tree::IsAssertion(p0 as *mut Tree) },
        AsClassRanges: |p0| unsafe { Tree::AsClassRanges(p0 as *mut Tree) },
        IsClassRanges: |p0| unsafe { Tree::IsClassRanges(p0 as *mut Tree) },
        AsClassSetOperand: |p0| unsafe { Tree::AsClassSetOperand(p0 as *mut Tree) },
        IsClassSetOperand: |p0| unsafe { Tree::IsClassSetOperand(p0 as *mut Tree) },
        AsClassSetExpression: |p0| unsafe { Tree::AsClassSetExpression(p0 as *mut Tree) },
        IsClassSetExpression: |p0| unsafe { Tree::IsClassSetExpression(p0 as *mut Tree) },
        AsAtom: |p0| unsafe { Tree::AsAtom(p0 as *mut Tree) },
        IsAtom: |p0| unsafe { Tree::IsAtom(p0 as *mut Tree) },
        AsQuantifier: |p0| unsafe { Tree::AsQuantifier(p0 as *mut Tree) },
        IsQuantifier: |p0| unsafe { Tree::IsQuantifier(p0 as *mut Tree) },
        AsCapture: |p0| unsafe { Tree::AsCapture(p0 as *mut Tree) },
        IsCapture: |p0| unsafe { Tree::IsCapture(p0 as *mut Tree) },
        AsGroup: |p0| unsafe { Tree::AsGroup(p0 as *mut Tree) },
        IsGroup: |p0| unsafe { Tree::IsGroup(p0 as *mut Tree) },
        AsLookaround: Lookaround::AsLookaround,
        IsLookaround: Lookaround::IsLookaround,
        AsBackReference: |p0| unsafe { Tree::AsBackReference(p0 as *mut Tree) },
        IsBackReference: |p0| unsafe { Tree::IsBackReference(p0 as *mut Tree) },
        AsEmpty: |p0| unsafe { Tree::AsEmpty(p0 as *mut Tree) },
        IsEmpty: |p0| unsafe { Tree::IsEmpty(p0 as *mut Tree) },
        AsText: |p0| unsafe { Tree::AsText(p0 as *mut Tree) },
        IsText: |p0| unsafe { Tree::IsText(p0 as *mut Tree) },
    },
},));

impl Lookaround {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Tree::dtor(this as *mut Tree); }
}

pub type Lookaround_Type = u32;
impl Lookaround {
    pub const LOOKAHEAD: Lookaround_Type = 0;
    pub const LOOKBEHIND: Lookaround_Type = 1;

    #[inline]
    pub unsafe fn new(
        body: *mut Tree,
        is_positive: bool,
        capture_count: i32,
        capture_from: i32,
        type_: Lookaround_Type,
        index: i32,
    ) -> Self {
        let mut this = Self {
            base: Tree::new(),
            body_: body,
            is_positive_: is_positive,
            capture_count_: capture_count,
            capture_from_: capture_from,
            type_,
            index_: index,
        };
        this.base.vptr = &raw const Lookaround_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { 0 }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { 0 }

    #[inline]
    pub unsafe fn body(this: *const Self) -> *mut Tree { (*this).body_ }

    #[inline]
    pub unsafe fn is_positive(this: *const Self) -> bool { (*this).is_positive_ }

    #[inline]
    pub unsafe fn capture_count(this: *const Self) -> i32 { (*this).capture_count_ }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> Lookaround_Type { (*this).type_ }

    #[inline]
    pub unsafe fn index(this: *const Self) -> i32 { (*this).index_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lookaround_Builder {
    pub is_positive_: bool,
    pub on_match_success_: *mut Node,
    pub on_success_: *mut Node,
    pub stack_pointer_register_: i32,
    pub position_register_: i32,
}

impl Lookaround_Builder {
    #[inline]
    pub unsafe fn on_match_success(this: *const Self) -> *mut Node { (*this).on_match_success_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackReference {
    pub base: Tree,
    pub captures_: ZoneList<*mut Capture>,
    pub name_: *const ZoneVector<u16>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackReference_vtable {
    pub destroy: unsafe fn(*mut BackReference),
    pub delete: unsafe fn(*mut BackReference),
    pub Accept: unsafe fn(*mut BackReference, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub ToNodeImpl: unsafe fn(*mut BackReference, *mut Compiler, *mut Node) -> *mut Node,
    pub IsTextElement: unsafe fn(*mut BackReference) -> bool,
    pub IsCertainlyAnchoredAtStart: unsafe fn(*mut BackReference, i32) -> bool,
    pub IsCertainlyAnchoredAtEnd: unsafe fn(*mut BackReference, i32) -> bool,
    pub min_match: unsafe fn(*mut BackReference) -> i32,
    pub max_match: unsafe fn(*mut BackReference) -> i32,
    pub CaptureRegisters: unsafe fn(*mut BackReference, *mut StackLimiter) -> Interval,
    pub AppendToText: unsafe fn(*mut BackReference, *mut Text, *mut Zone),
    pub AsDisjunction: unsafe fn(*mut BackReference) -> *mut Disjunction,
    pub IsDisjunction: unsafe fn(*mut BackReference) -> bool,
    pub AsAlternative: unsafe fn(*mut BackReference) -> *mut Alternative,
    pub IsAlternative: unsafe fn(*mut BackReference) -> bool,
    pub AsAssertion: unsafe fn(*mut BackReference) -> *mut Assertion,
    pub IsAssertion: unsafe fn(*mut BackReference) -> bool,
    pub AsClassRanges: unsafe fn(*mut BackReference) -> *mut ClassRanges,
    pub IsClassRanges: unsafe fn(*mut BackReference) -> bool,
    pub AsClassSetOperand: unsafe fn(*mut BackReference) -> *mut ClassSetOperand,
    pub IsClassSetOperand: unsafe fn(*mut BackReference) -> bool,
    pub AsClassSetExpression: unsafe fn(*mut BackReference) -> *mut ClassSetExpression,
    pub IsClassSetExpression: unsafe fn(*mut BackReference) -> bool,
    pub AsAtom: unsafe fn(*mut BackReference) -> *mut Atom,
    pub IsAtom: unsafe fn(*mut BackReference) -> bool,
    pub AsQuantifier: unsafe fn(*mut BackReference) -> *mut Quantifier,
    pub IsQuantifier: unsafe fn(*mut BackReference) -> bool,
    pub AsCapture: unsafe fn(*mut BackReference) -> *mut Capture,
    pub IsCapture: unsafe fn(*mut BackReference) -> bool,
    pub AsGroup: unsafe fn(*mut BackReference) -> *mut Group,
    pub IsGroup: unsafe fn(*mut BackReference) -> bool,
    pub AsLookaround: unsafe fn(*mut BackReference) -> *mut Lookaround,
    pub IsLookaround: unsafe fn(*mut BackReference) -> bool,
    pub AsBackReference: unsafe fn(*mut BackReference) -> *mut BackReference,
    pub IsBackReference: unsafe fn(*mut BackReference) -> bool,
    pub AsEmpty: unsafe fn(*mut BackReference) -> *mut Empty,
    pub IsEmpty: unsafe fn(*mut BackReference) -> bool,
    pub AsText: unsafe fn(*mut BackReference) -> *mut Text,
    pub IsText: unsafe fn(*mut BackReference) -> bool,
}

pub static BackReference_VTABLE: rt::Const<(rt::VTable<BackReference_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackReference_vtable {
        destroy: BackReference::dtor,
        delete: |p0| unsafe {
            BackReference::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<BackReference>());
        },
        Accept: BackReference::Accept,
        ToNodeImpl: BackReference::ToNodeImpl,
        IsTextElement: |p0| unsafe { Tree::IsTextElement(p0 as *mut Tree) },
        IsCertainlyAnchoredAtStart: |p0, p1| unsafe { Tree::IsCertainlyAnchoredAtStart(p0 as *mut Tree, p1) },
        IsCertainlyAnchoredAtEnd: |p0, p1| unsafe { Tree::IsCertainlyAnchoredAtEnd(p0 as *mut Tree, p1) },
        min_match: BackReference::min_match,
        max_match: BackReference::max_match,
        CaptureRegisters: |p0, p1| unsafe { Tree::CaptureRegisters(p0 as *mut Tree, p1) },
        AppendToText: |p0, p1, p2| unsafe { Tree::AppendToText(p0 as *mut Tree, p1, p2) },
        AsDisjunction: |p0| unsafe { Tree::AsDisjunction(p0 as *mut Tree) },
        IsDisjunction: |p0| unsafe { Tree::IsDisjunction(p0 as *mut Tree) },
        AsAlternative: |p0| unsafe { Tree::AsAlternative(p0 as *mut Tree) },
        IsAlternative: |p0| unsafe { Tree::IsAlternative(p0 as *mut Tree) },
        AsAssertion: |p0| unsafe { Tree::AsAssertion(p0 as *mut Tree) },
        IsAssertion: |p0| unsafe { Tree::IsAssertion(p0 as *mut Tree) },
        AsClassRanges: |p0| unsafe { Tree::AsClassRanges(p0 as *mut Tree) },
        IsClassRanges: |p0| unsafe { Tree::IsClassRanges(p0 as *mut Tree) },
        AsClassSetOperand: |p0| unsafe { Tree::AsClassSetOperand(p0 as *mut Tree) },
        IsClassSetOperand: |p0| unsafe { Tree::IsClassSetOperand(p0 as *mut Tree) },
        AsClassSetExpression: |p0| unsafe { Tree::AsClassSetExpression(p0 as *mut Tree) },
        IsClassSetExpression: |p0| unsafe { Tree::IsClassSetExpression(p0 as *mut Tree) },
        AsAtom: |p0| unsafe { Tree::AsAtom(p0 as *mut Tree) },
        IsAtom: |p0| unsafe { Tree::IsAtom(p0 as *mut Tree) },
        AsQuantifier: |p0| unsafe { Tree::AsQuantifier(p0 as *mut Tree) },
        IsQuantifier: |p0| unsafe { Tree::IsQuantifier(p0 as *mut Tree) },
        AsCapture: |p0| unsafe { Tree::AsCapture(p0 as *mut Tree) },
        IsCapture: |p0| unsafe { Tree::IsCapture(p0 as *mut Tree) },
        AsGroup: |p0| unsafe { Tree::AsGroup(p0 as *mut Tree) },
        IsGroup: |p0| unsafe { Tree::IsGroup(p0 as *mut Tree) },
        AsLookaround: |p0| unsafe { Tree::AsLookaround(p0 as *mut Tree) },
        IsLookaround: |p0| unsafe { Tree::IsLookaround(p0 as *mut Tree) },
        AsBackReference: BackReference::AsBackReference,
        IsBackReference: BackReference::IsBackReference,
        AsEmpty: |p0| unsafe { Tree::AsEmpty(p0 as *mut Tree) },
        IsEmpty: |p0| unsafe { Tree::IsEmpty(p0 as *mut Tree) },
        AsText: |p0| unsafe { Tree::AsText(p0 as *mut Tree) },
        IsText: |p0| unsafe { Tree::IsText(p0 as *mut Tree) },
    },
},));

impl BackReference {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Tree::dtor(this as *mut Tree); }

    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        let mut this = Self {
            base: Tree::new(),
            captures_: ZoneList::<*mut Capture>::new_i32(1, zone),
            name_: std::ptr::null::<ZoneVector<u16>>(),
        };
        this.base.vptr = &raw const BackReference_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_Capture_ptr(capture: *mut Capture, zone: *mut Zone) -> Self {
        let mut this = Self {
            base: Tree::new(),
            captures_: ZoneList::<*mut Capture>::new_i32(1, zone),
            name_: std::ptr::null::<ZoneVector<u16>>(),
        };
        this.base.vptr = &raw const BackReference_VTABLE.0.0.slots as *const rt::Table;
        ZoneList::<*mut Capture>::internal_Add_T_Zone_ptr_6ae47(&raw mut this.captures_, capture, zone);
        this
    }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { 0 }

    /// The back reference may be recursive, e.g. /(\2)(\1)/. To avoid infinite
    /// recursion, we give up. Ignorance is bliss.
    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { Tree::kInfinity }

    #[inline]
    pub unsafe fn captures(this: *const Self) -> *const ZoneList<*mut Capture> { &raw const (*this).captures_ }

    #[inline]
    pub unsafe fn add_capture(this: *mut Self, capture: *mut Capture, zone: *mut Zone) {
        ZoneList::<*mut Capture>::internal_Add_T_Zone_ptr_6ae47(&raw mut (*this).captures_, capture, zone);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const ZoneVector<u16> { (*this).name_ }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, name: *const ZoneVector<u16>) { (*this).name_ = name; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Empty {
    pub base: Tree,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Empty_vtable {
    pub destroy: unsafe fn(*mut Empty),
    pub delete: unsafe fn(*mut Empty),
    pub Accept: unsafe fn(*mut Empty, *mut Visitor, *mut rt::c_void) -> *mut rt::c_void,
    pub ToNodeImpl: unsafe fn(*mut Empty, *mut Compiler, *mut Node) -> *mut Node,
    pub IsTextElement: unsafe fn(*mut Empty) -> bool,
    pub IsCertainlyAnchoredAtStart: unsafe fn(*mut Empty, i32) -> bool,
    pub IsCertainlyAnchoredAtEnd: unsafe fn(*mut Empty, i32) -> bool,
    pub min_match: unsafe fn(*mut Empty) -> i32,
    pub max_match: unsafe fn(*mut Empty) -> i32,
    pub CaptureRegisters: unsafe fn(*mut Empty, *mut StackLimiter) -> Interval,
    pub AppendToText: unsafe fn(*mut Empty, *mut Text, *mut Zone),
    pub AsDisjunction: unsafe fn(*mut Empty) -> *mut Disjunction,
    pub IsDisjunction: unsafe fn(*mut Empty) -> bool,
    pub AsAlternative: unsafe fn(*mut Empty) -> *mut Alternative,
    pub IsAlternative: unsafe fn(*mut Empty) -> bool,
    pub AsAssertion: unsafe fn(*mut Empty) -> *mut Assertion,
    pub IsAssertion: unsafe fn(*mut Empty) -> bool,
    pub AsClassRanges: unsafe fn(*mut Empty) -> *mut ClassRanges,
    pub IsClassRanges: unsafe fn(*mut Empty) -> bool,
    pub AsClassSetOperand: unsafe fn(*mut Empty) -> *mut ClassSetOperand,
    pub IsClassSetOperand: unsafe fn(*mut Empty) -> bool,
    pub AsClassSetExpression: unsafe fn(*mut Empty) -> *mut ClassSetExpression,
    pub IsClassSetExpression: unsafe fn(*mut Empty) -> bool,
    pub AsAtom: unsafe fn(*mut Empty) -> *mut Atom,
    pub IsAtom: unsafe fn(*mut Empty) -> bool,
    pub AsQuantifier: unsafe fn(*mut Empty) -> *mut Quantifier,
    pub IsQuantifier: unsafe fn(*mut Empty) -> bool,
    pub AsCapture: unsafe fn(*mut Empty) -> *mut Capture,
    pub IsCapture: unsafe fn(*mut Empty) -> bool,
    pub AsGroup: unsafe fn(*mut Empty) -> *mut Group,
    pub IsGroup: unsafe fn(*mut Empty) -> bool,
    pub AsLookaround: unsafe fn(*mut Empty) -> *mut Lookaround,
    pub IsLookaround: unsafe fn(*mut Empty) -> bool,
    pub AsBackReference: unsafe fn(*mut Empty) -> *mut BackReference,
    pub IsBackReference: unsafe fn(*mut Empty) -> bool,
    pub AsEmpty: unsafe fn(*mut Empty) -> *mut Empty,
    pub IsEmpty: unsafe fn(*mut Empty) -> bool,
    pub AsText: unsafe fn(*mut Empty) -> *mut Text,
    pub IsText: unsafe fn(*mut Empty) -> bool,
}

pub static Empty_VTABLE: rt::Const<(rt::VTable<Empty_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Empty_vtable {
        destroy: Empty::dtor,
        delete: |p0| unsafe {
            Empty::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Empty>());
        },
        Accept: Empty::Accept,
        ToNodeImpl: Empty::ToNodeImpl,
        IsTextElement: |p0| unsafe { Tree::IsTextElement(p0 as *mut Tree) },
        IsCertainlyAnchoredAtStart: |p0, p1| unsafe { Tree::IsCertainlyAnchoredAtStart(p0 as *mut Tree, p1) },
        IsCertainlyAnchoredAtEnd: |p0, p1| unsafe { Tree::IsCertainlyAnchoredAtEnd(p0 as *mut Tree, p1) },
        min_match: Empty::min_match,
        max_match: Empty::max_match,
        CaptureRegisters: |p0, p1| unsafe { Tree::CaptureRegisters(p0 as *mut Tree, p1) },
        AppendToText: |p0, p1, p2| unsafe { Tree::AppendToText(p0 as *mut Tree, p1, p2) },
        AsDisjunction: |p0| unsafe { Tree::AsDisjunction(p0 as *mut Tree) },
        IsDisjunction: |p0| unsafe { Tree::IsDisjunction(p0 as *mut Tree) },
        AsAlternative: |p0| unsafe { Tree::AsAlternative(p0 as *mut Tree) },
        IsAlternative: |p0| unsafe { Tree::IsAlternative(p0 as *mut Tree) },
        AsAssertion: |p0| unsafe { Tree::AsAssertion(p0 as *mut Tree) },
        IsAssertion: |p0| unsafe { Tree::IsAssertion(p0 as *mut Tree) },
        AsClassRanges: |p0| unsafe { Tree::AsClassRanges(p0 as *mut Tree) },
        IsClassRanges: |p0| unsafe { Tree::IsClassRanges(p0 as *mut Tree) },
        AsClassSetOperand: |p0| unsafe { Tree::AsClassSetOperand(p0 as *mut Tree) },
        IsClassSetOperand: |p0| unsafe { Tree::IsClassSetOperand(p0 as *mut Tree) },
        AsClassSetExpression: |p0| unsafe { Tree::AsClassSetExpression(p0 as *mut Tree) },
        IsClassSetExpression: |p0| unsafe { Tree::IsClassSetExpression(p0 as *mut Tree) },
        AsAtom: |p0| unsafe { Tree::AsAtom(p0 as *mut Tree) },
        IsAtom: |p0| unsafe { Tree::IsAtom(p0 as *mut Tree) },
        AsQuantifier: |p0| unsafe { Tree::AsQuantifier(p0 as *mut Tree) },
        IsQuantifier: |p0| unsafe { Tree::IsQuantifier(p0 as *mut Tree) },
        AsCapture: |p0| unsafe { Tree::AsCapture(p0 as *mut Tree) },
        IsCapture: |p0| unsafe { Tree::IsCapture(p0 as *mut Tree) },
        AsGroup: |p0| unsafe { Tree::AsGroup(p0 as *mut Tree) },
        IsGroup: |p0| unsafe { Tree::IsGroup(p0 as *mut Tree) },
        AsLookaround: |p0| unsafe { Tree::AsLookaround(p0 as *mut Tree) },
        IsLookaround: |p0| unsafe { Tree::IsLookaround(p0 as *mut Tree) },
        AsBackReference: |p0| unsafe { Tree::AsBackReference(p0 as *mut Tree) },
        IsBackReference: |p0| unsafe { Tree::IsBackReference(p0 as *mut Tree) },
        AsEmpty: Empty::AsEmpty,
        IsEmpty: Empty::IsEmpty,
        AsText: |p0| unsafe { Tree::AsText(p0 as *mut Tree) },
        IsText: |p0| unsafe { Tree::IsText(p0 as *mut Tree) },
    },
},));

impl Empty {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Tree::new() };
        this.base.vptr = &raw const Empty_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Tree::dtor(this as *mut Tree); }

    #[inline]
    pub unsafe fn min_match(this: *mut Self) -> i32 { 0 }

    #[inline]
    pub unsafe fn max_match(this: *mut Self) -> i32 { 0 }
}
