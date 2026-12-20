// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/experimental/experimental-compiler.cc, src/regexp/experimental/experimental-compiler.h

use crate::lib::__optional::optional::optional_ZoneMap_i32_i32;
use crate::lib::__tree::__tree_iterator_730f;
use crate::lib::list::{list_BFEntry_ZoneAllocator_BFEntry, list_Lookaround_ptr_fa1f};
use crate::lib::map::{__map_iterator, map_i32_i32_less_i32_9142};
use crate::src::base::flags::{Flags, base_op_and_T_T_701e5};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::kMaxInt;
use crate::src::flags::flags::v8_flags;
use crate::src::regexp::experimental::experimental_bytecode::{Instruction, Instruction_Opcode};
use crate::src::regexp::regexp_ast::{
    Alternative, Assertion, Assertion_Type, Atom, BackReference, Capture, CharacterRange, ClassRanges,
    ClassSetExpression, ClassSetOperand, Disjunction, Empty, Group, Interval, Lookaround, Lookaround_Type, Quantifier,
    StackLimiter, Text, TextElement, Tree, Tree_vtable, Visitor,
};
use crate::src::regexp::regexp_flags::{IsGlobal, IsSticky};
use crate::src::regexp::regexp_nodes::Node;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneLinkedList, internal_ZoneMap_10317};
use crate::src::zone::zone_list::ZoneList;

/// TODO(mbid, v8:10765): Currently the experimental engine doesn't support
/// UTF-16, but this shouldn't be too hard to implement.
pub const kMaxSupportedCodepoint: u32 = 0xFFFF;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanBeHandledVisitor {
    pub base: Visitor,
    /// See comment in `VisitQuantifier`:
    pub replication_factor_: i32,
    pub result_: bool,
    pub flags_: Flags<i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanBeHandledVisitor_vtable {
    pub destroy: unsafe fn(*mut CanBeHandledVisitor),
    pub delete: unsafe fn(*mut CanBeHandledVisitor),
    pub VisitDisjunction: unsafe fn(*mut CanBeHandledVisitor, *mut Disjunction, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitAlternative: unsafe fn(*mut CanBeHandledVisitor, *mut Alternative, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitAssertion: unsafe fn(*mut CanBeHandledVisitor, *mut Assertion, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitClassRanges: unsafe fn(*mut CanBeHandledVisitor, *mut ClassRanges, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitClassSetOperand:
        unsafe fn(*mut CanBeHandledVisitor, *mut ClassSetOperand, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitClassSetExpression:
        unsafe fn(*mut CanBeHandledVisitor, *mut ClassSetExpression, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitAtom: unsafe fn(*mut CanBeHandledVisitor, *mut Atom, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitQuantifier: unsafe fn(*mut CanBeHandledVisitor, *mut Quantifier, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitCapture: unsafe fn(*mut CanBeHandledVisitor, *mut Capture, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitGroup: unsafe fn(*mut CanBeHandledVisitor, *mut Group, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitLookaround: unsafe fn(*mut CanBeHandledVisitor, *mut Lookaround, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitBackReference: unsafe fn(*mut CanBeHandledVisitor, *mut BackReference, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitEmpty: unsafe fn(*mut CanBeHandledVisitor, *mut Empty, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitText: unsafe fn(*mut CanBeHandledVisitor, *mut Text, *mut rt::c_void) -> *mut rt::c_void,
}

pub static CanBeHandledVisitor_VTABLE: rt::Const<(rt::VTable<CanBeHandledVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CanBeHandledVisitor_vtable {
            destroy: CanBeHandledVisitor::dtor,
            delete: |p0| unsafe {
                CanBeHandledVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitDisjunction: CanBeHandledVisitor::VisitDisjunction,
            VisitAlternative: CanBeHandledVisitor::VisitAlternative,
            VisitAssertion: CanBeHandledVisitor::VisitAssertion,
            VisitClassRanges: CanBeHandledVisitor::VisitClassRanges,
            VisitClassSetOperand: CanBeHandledVisitor::VisitClassSetOperand,
            VisitClassSetExpression: CanBeHandledVisitor::VisitClassSetExpression,
            VisitAtom: CanBeHandledVisitor::VisitAtom,
            VisitQuantifier: CanBeHandledVisitor::VisitQuantifier,
            VisitCapture: CanBeHandledVisitor::VisitCapture,
            VisitGroup: CanBeHandledVisitor::VisitGroup,
            VisitLookaround: CanBeHandledVisitor::VisitLookaround,
            VisitBackReference: CanBeHandledVisitor::VisitBackReference,
            VisitEmpty: CanBeHandledVisitor::VisitEmpty,
            VisitText: CanBeHandledVisitor::VisitText,
        },
    },));

impl CanBeHandledVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Visitor::dtor(this as *mut Visitor); }

    // Visitor to implement `ExperimentalRegExp::CanBeHandled`.

    #[inline]
    pub unsafe fn Check(tree: *mut Tree, flags: Flags<i32>, capture_count: i32) -> bool {
        if !Self::AreSuitableFlags(flags) {
            return false;
        }
        let mut visitor = Self::new(flags);
        ((**(tree as *const *const Tree_vtable)).Accept)(
            tree,
            &raw mut visitor as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
        visitor.result_
    }

    #[inline]
    pub unsafe fn new(flags: Flags<i32>) -> Self {
        let mut this = Self { base: Visitor::new(), replication_factor_: 1, result_: true, flags_: flags };
        this.base.vptr = &raw const CanBeHandledVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn AreSuitableFlags(flags: Flags<i32>) -> bool {
        // TODO(mbid, v8:10765): We should be able to support all flags in the
        // future.
        // We support Unicode iff kUnicode is among the supported flags.
        base_op_and_T_T_701e5(flags, CanBeHandledVisitor_AreSuitableFlags_kAllowedFlags.base_op_not_const_c5b67())
            .to_i32()
            == 0
    }
}

/// TODO(mbid, v8:10765): We should be able to support all flags in the
/// future.
pub const CanBeHandledVisitor_AreSuitableFlags_kAllowedFlags: Flags<i32> =
    Flags::<i32, i32> { mask_: 109, _of: std::marker::PhantomData };

impl CanBeHandledVisitor {
    #[inline]
    pub unsafe fn VisitDisjunction(this: *mut Self, node: *mut Disjunction, p2: *mut rt::c_void) -> *mut rt::c_void {
        let range_1 = Disjunction::alternatives(node);
        for alt in rt::values(ZoneList::<*mut Tree>::begin(range_1), ZoneList::<*mut Tree>::end(range_1)) {
            ((**(alt as *const *const Tree_vtable)).Accept)(
                alt,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
            if !(*this).result_ {
                return std::ptr::null_mut::<rt::c_void>();
            }
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitAlternative(this: *mut Self, node: *mut Alternative, p2: *mut rt::c_void) -> *mut rt::c_void {
        let range_1 = Alternative::nodes(node);
        for child in rt::values(ZoneList::<*mut Tree>::begin(range_1), ZoneList::<*mut Tree>::end(range_1)) {
            ((**(child as *const *const Tree_vtable)).Accept)(
                child,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
            if !(*this).result_ {
                return std::ptr::null_mut::<rt::c_void>();
            }
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitClassRanges(this: *mut Self, node: *mut ClassRanges, p2: *mut rt::c_void) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitClassSetOperand(
        this: *mut Self,
        node: *mut ClassSetOperand,
        p2: *mut rt::c_void,
    ) -> *mut rt::c_void {
        (*this).result_ = !ClassSetOperand::has_strings(node);
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitClassSetExpression(
        this: *mut Self,
        node: *mut ClassSetExpression,
        p2: *mut rt::c_void,
    ) -> *mut rt::c_void {
        (*this).result_ = false;
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitAssertion(this: *mut Self, node: *mut Assertion, p2: *mut rt::c_void) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitAtom(this: *mut Self, node: *mut Atom, p2: *mut rt::c_void) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitText(this: *mut Self, node: *mut Text, p2: *mut rt::c_void) -> *mut rt::c_void {
        let range_1 = Text::elements(node);
        for el in rt::each(ZoneList::<TextElement>::begin(range_1), ZoneList::<TextElement>::end(range_1)) {
            let this_1 = (*el).tree();
            ((**(this_1 as *const *const Tree_vtable)).Accept)(
                this_1,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
            if !(*this).result_ {
                return std::ptr::null_mut::<rt::c_void>();
            }
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitQuantifier(this: *mut Self, node: *mut Quantifier, p2: *mut rt::c_void) -> *mut rt::c_void {
        // Finite but large values of `min()` and `max()` are bad for the
        // breadth-first engine because finite (optional) repetition is dealt with
        // by replicating the bytecode of the body of the quantifier.  The number
        // of replications grows exponentially in how deeply quantifiers are nested.
        // `replication_factor_` keeps track of how often the current node will
        // have to be replicated in the generated bytecode, and we don't allow this
        // to exceed some small value.
        // First we rule out values for min and max that are too big even before
        // taking into account the ambient replication_factor_.  This also guards
        // against overflows in `local_replication` or `replication_factor_`.
        if Quantifier::min(node) > CanBeHandledVisitor_VisitQuantifier_kMaxReplicationFactor
            || (Quantifier::max(node) != Tree::kInfinity
                && Quantifier::max(node) > CanBeHandledVisitor_VisitQuantifier_kMaxReplicationFactor)
        {
            (*this).result_ = false;
            return std::ptr::null_mut::<rt::c_void>();
        }
        // Save the current replication factor so that it can be restored if we
        // return with `result_ == true`.
        let before_replication_factor = (*this).replication_factor_;
        let local_replication: i32 = if Quantifier::max(node) == Tree::kInfinity {
            if Quantifier::min(node) > 0 && Quantifier::min_match(node) > 0 {
                // Quantifier can be reduced to a non nullable plus.
                Quantifier::min(node).max(1)
            } else {
                Quantifier::min(node).wrapping_add(1)
            }
        } else {
            Quantifier::max(node)
        };
        (*this).replication_factor_ = (*this).replication_factor_.wrapping_mul(local_replication);
        if (*this).replication_factor_ > CanBeHandledVisitor_VisitQuantifier_kMaxReplicationFactor {
            (*this).result_ = false;
            return std::ptr::null_mut::<rt::c_void>();
        }
        match Quantifier::quantifier_type(node) {
            Quantifier::GREEDY | Quantifier::NON_GREEDY => {}
            Quantifier::POSSESSIVE => {
                // TODO(mbid, v8:10765): It's not clear to me whether this can be
                // supported in breadth-first mode. Re2 doesn't support it.
                (*this).result_ = false;
                return std::ptr::null_mut::<rt::c_void>();
            }
            _ => {}
        }
        let this_1 = Quantifier::body(node);
        ((**(this_1 as *const *const Tree_vtable)).Accept)(
            this_1,
            this as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
        (*this).replication_factor_ = before_replication_factor;
        std::ptr::null_mut::<rt::c_void>()
    }
}

/// Finite but large values of `min()` and `max()` are bad for the
/// breadth-first engine because finite (optional) repetition is dealt with
/// by replicating the bytecode of the body of the quantifier.  The number
/// of replications grows exponentially in how deeply quantifiers are nested.
/// `replication_factor_` keeps track of how often the current node will
/// have to be replicated in the generated bytecode, and we don't allow this
/// to exceed some small value.
pub const CanBeHandledVisitor_VisitQuantifier_kMaxReplicationFactor: i32 = 16;

impl CanBeHandledVisitor {
    #[inline]
    pub unsafe fn VisitCapture(this: *mut Self, node: *mut Capture, p2: *mut rt::c_void) -> *mut rt::c_void {
        let this_1 = Capture::body(node);
        ((**(this_1 as *const *const Tree_vtable)).Accept)(
            this_1,
            this as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitGroup(this: *mut Self, node: *mut Group, p2: *mut rt::c_void) -> *mut rt::c_void {
        if Self::flags(this).op_ne(Group::flags(node)) {
            // Flags that aren't supported by the experimental engine at all, are not
            // supported via modifiers either.
            // TODO(pthier): Currently the only flag supported in modifiers and in
            // the experimental engine is multi-line, which is already handled in the
            // parser. If more flags are supported either by the experimental engine
            // or in modifiers we need to add general support for modifiers to the
            // experimental engine.
            if !Self::AreSuitableFlags(Group::flags(node)) {
                (*this).result_ = false;
                return std::ptr::null_mut::<rt::c_void>();
            }
        }
        let this_2 = Group::body(node);
        ((**(this_2 as *const *const Tree_vtable)).Accept)(
            this_2,
            this as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitLookaround(this: *mut Self, node: *mut Lookaround, p2: *mut rt::c_void) -> *mut rt::c_void {
        if IsGlobal(Self::flags(this)) || IsSticky(Self::flags(this)) {
            (*this).result_ = false;
            return std::ptr::null_mut::<rt::c_void>();
        }
        // If `experimental_regexp_engine_capture_group_opt` is false, reject all
        // lookaheads or capturing lookbehinds.
        if !(*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool()
            && (Lookaround::type_(node) == Lookaround::LOOKAHEAD || Lookaround::capture_count(node) > 0)
        {
            (*this).result_ = false;
            return std::ptr::null_mut::<rt::c_void>();
        }
        let this_1 = Lookaround::body(node);
        ((**(this_1 as *const *const Tree_vtable)).Accept)(
            this_1,
            this as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitBackReference(
        this: *mut Self,
        node: *mut BackReference,
        p2: *mut rt::c_void,
    ) -> *mut rt::c_void {
        // This can't be implemented without backtracking.
        (*this).result_ = false;
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitEmpty(this: *mut Self, node: *mut Empty, p2: *mut rt::c_void) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags<i32> { (*this).flags_ }
}

impl ExperimentalCompiler {
    /// Checks whether a given Tree can be compiled into an experimental
    /// bytecode program.  This mostly amounts to the absence of back references,
    /// but see the definition.
    /// TODO(mbid,v8:10765): Currently more things are not handled, e.g. some
    /// quantifiers and unicode.
    pub unsafe fn CanBeHandled(tree: *mut Tree, flags: Flags<i32>, capture_count: i32) -> bool {
        CanBeHandledVisitor::Check(tree, flags, capture_count)
    }
}

/// A label in bytecode which starts with no known address. The address *must*
/// be bound with `Bind` before the label goes out of scope.
/// Implemented as a linked list through the `payload.pc` of FORK and JMP
/// instructions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Label {
    /// UNBOUND implies unbound_patch_list_begin_.
    /// BOUND implies bound_index_.
    pub state_: Label_Enum,
    pub unbound_patch_list_begin_: i32,
}

impl Label {
    #[inline(always)]
    pub unsafe fn bound_index_(&self) -> *mut i32 { (&raw const *self as *mut u8).add(4) as *mut i32 }
}

impl Label {
    #[inline]
    pub unsafe fn new() -> Self { Self { state_: Self::UNBOUND, unbound_patch_list_begin_: -1 } }
}

/// UNBOUND implies unbound_patch_list_begin_.
/// BOUND implies bound_index_.
pub type Label_Enum = u32;
impl Label {
    pub const UNBOUND: Label_Enum = 0;
    pub const BOUND: Label_Enum = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAssembler {
    pub zone_: *mut Zone,
    pub code_: ZoneList<Instruction>,
}

impl BytecodeAssembler {
    /// TODO(mbid,v8:10765): Use some upper bound for code_ capacity computed from
    /// the `tree` size we're going to compile?
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self { zone_: zone, code_: ZoneList::<Instruction>::new_i32(0, zone) }
    }

    #[inline]
    pub unsafe fn IntoCode(ret: *mut ZoneList<Instruction>, this: *mut Self) {
        ZoneList::<Instruction>::ctor(ret, &raw mut (*this).code_);
    }

    #[inline]
    pub unsafe fn Accept(this: *mut Self) {
        ZoneList::<Instruction>::internal_Add_T_Zone_ptr_a1ac3(
            &raw mut (*this).code_,
            &Instruction::Accept(),
            (*this).zone_,
        );
    }

    #[inline]
    pub unsafe fn Assertion(this: *mut Self, t: Assertion_Type) {
        ZoneList::<Instruction>::internal_Add_T_Zone_ptr_a1ac3(
            &raw mut (*this).code_,
            &Instruction::Assertion(t),
            (*this).zone_,
        );
    }

    #[inline]
    pub unsafe fn ClearRegister(this: *mut Self, register_index: i32) {
        ZoneList::<Instruction>::internal_Add_T_Zone_ptr_a1ac3(
            &raw mut (*this).code_,
            &Instruction::ClearRegister(register_index),
            (*this).zone_,
        );
    }

    #[inline]
    pub unsafe fn ConsumeRange(this: *mut Self, from: u16, to: u16) {
        ZoneList::<Instruction>::internal_Add_T_Zone_ptr_a1ac3(
            &raw mut (*this).code_,
            &Instruction::ConsumeRange(from, to),
            (*this).zone_,
        );
    }

    #[inline]
    pub unsafe fn ConsumeAnyChar(this: *mut Self) {
        ZoneList::<Instruction>::internal_Add_T_Zone_ptr_a1ac3(
            &raw mut (*this).code_,
            &Instruction::ConsumeAnyChar(),
            (*this).zone_,
        );
    }

    #[inline]
    pub unsafe fn RangeCount(this: *mut Self, num_ranges: i32) {
        ZoneList::<Instruction>::internal_Add_T_Zone_ptr_a1ac3(
            &raw mut (*this).code_,
            &Instruction::RangeCount(num_ranges),
            (*this).zone_,
        );
    }

    #[inline]
    pub unsafe fn Fork(this: *mut Self, target: *mut Label) {
        Self::LabelledInstrImpl(this, Instruction::FORK, target);
    }

    #[inline]
    pub unsafe fn Jmp(this: *mut Self, target: *mut Label) { Self::LabelledInstrImpl(this, Instruction::JMP, target); }

    #[inline]
    pub unsafe fn SetRegisterToCp(this: *mut Self, register_index: i32) {
        ZoneList::<Instruction>::internal_Add_T_Zone_ptr_a1ac3(
            &raw mut (*this).code_,
            &Instruction::SetRegisterToCp(register_index),
            (*this).zone_,
        );
    }

    #[inline]
    pub unsafe fn BeginLoop(this: *mut Self) {
        ZoneList::<Instruction>::internal_Add_T_Zone_ptr_a1ac3(
            &raw mut (*this).code_,
            &Instruction::BeginLoop(),
            (*this).zone_,
        );
    }

    #[inline]
    pub unsafe fn EndLoop(this: *mut Self) {
        ZoneList::<Instruction>::internal_Add_T_Zone_ptr_a1ac3(
            &raw mut (*this).code_,
            &Instruction::EndLoop(),
            (*this).zone_,
        );
    }

    #[inline]
    pub unsafe fn StartLookaround(this: *mut Self, lookaround_index: i32, is_positive: bool, type_: Lookaround_Type) {
        ZoneList::<Instruction>::internal_Add_T_Zone_ptr_a1ac3(
            &raw mut (*this).code_,
            &Instruction::StartLookaround(lookaround_index, is_positive, type_),
            (*this).zone_,
        );
    }

    #[inline]
    pub unsafe fn EndLookaround(this: *mut Self) {
        ZoneList::<Instruction>::internal_Add_T_Zone_ptr_a1ac3(
            &raw mut (*this).code_,
            &Instruction::EndLookaround(),
            (*this).zone_,
        );
    }

    #[inline]
    pub unsafe fn WriteLookaroundTable(this: *mut Self, index: i32) {
        ZoneList::<Instruction>::internal_Add_T_Zone_ptr_a1ac3(
            &raw mut (*this).code_,
            &Instruction::WriteLookTable(index),
            (*this).zone_,
        );
    }

    #[inline]
    pub unsafe fn ReadLookaroundTable(this: *mut Self, index: i32, is_positive: bool, type_: Lookaround_Type) {
        ZoneList::<Instruction>::internal_Add_T_Zone_ptr_a1ac3(
            &raw mut (*this).code_,
            &Instruction::ReadLookTable(index, is_positive, type_),
            (*this).zone_,
        );
    }

    #[inline]
    pub unsafe fn SetQuantifierToClock(this: *mut Self, quantifier_id: i32) {
        ZoneList::<Instruction>::internal_Add_T_Zone_ptr_a1ac3(
            &raw mut (*this).code_,
            &Instruction::SetQuantifierToClock(quantifier_id),
            (*this).zone_,
        );
    }

    #[inline]
    pub unsafe fn FilterQuantifier(this: *mut Self, quantifier_id: i32) {
        ZoneList::<Instruction>::internal_Add_T_Zone_ptr_a1ac3(
            &raw mut (*this).code_,
            &Instruction::FilterQuantifier(quantifier_id),
            (*this).zone_,
        );
    }

    #[inline]
    pub unsafe fn FilterGroup(this: *mut Self, group_id: i32) {
        ZoneList::<Instruction>::internal_Add_T_Zone_ptr_a1ac3(
            &raw mut (*this).code_,
            &Instruction::FilterGroup(group_id),
            (*this).zone_,
        );
    }

    #[inline]
    pub unsafe fn FilterLookaround(this: *mut Self, lookaround_id: i32) {
        ZoneList::<Instruction>::internal_Add_T_Zone_ptr_a1ac3(
            &raw mut (*this).code_,
            &Instruction::FilterLookaround(lookaround_id),
            (*this).zone_,
        );
    }

    #[inline]
    pub unsafe fn FilterChild(this: *mut Self, target: *mut Label) {
        Self::LabelledInstrImpl(this, Instruction::FILTER_CHILD, target);
    }

    #[inline]
    pub unsafe fn Bind(this: *mut Self, target: *mut Label) {
        let index = ZoneList::<Instruction>::length(&raw const (*this).code_);
        while (*target).unbound_patch_list_begin_ != -1 {
            let inst = ZoneList::<Instruction>::op_index(&raw const (*this).code_, (*target).unbound_patch_list_begin_);
            (*target).unbound_patch_list_begin_ = *(*inst).payload.pc();
            *(*inst).payload.pc() = index;
        }
        (*target).state_ = Label::BOUND;
        *(*target).bound_index_() = index;
    }

    #[inline]
    pub unsafe fn Fail(this: *mut Self) {
        ZoneList::<Instruction>::internal_Add_T_Zone_ptr_a1ac3(
            &raw mut (*this).code_,
            &Instruction::Fail(),
            (*this).zone_,
        );
    }

    #[inline]
    pub unsafe fn LabelledInstrImpl(this: *mut Self, op: Instruction_Opcode, target: *mut Label) {
        let mut result = rt::room!(Instruction);
        result.opcode = op;
        if (*target).state_ == Label::BOUND {
            *result.payload.pc() = *(*target).bound_index_();
        } else {
            let new_list_begin = ZoneList::<Instruction>::length(&raw const (*this).code_);
            *result.payload.pc() = (*target).unbound_patch_list_begin_;
            (*target).unbound_patch_list_begin_ = new_list_begin;
        }
        ZoneList::<Instruction>::internal_Add_T_Zone_ptr_a1ac3(
            &raw mut (*this).code_,
            &raw const result,
            (*this).zone_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilterGroupsCompileVisitor {
    pub base: Visitor,
    pub zone_: *mut Zone,
    pub assembler_: *mut BytecodeAssembler,
    pub nodes_: ZoneLinkedList<FilterGroupsCompileVisitor_BFEntry>,
    /// Whether we can compile a node or we should add it to `nodes_`. This is
    /// set to true after popping an element from the queue, and false after
    /// having compiled one.
    pub can_compile_node_: bool,
    pub quantifier_id_remapping_: *const internal_ZoneMap_10317<i32, i32>,
    /// The lookarounds ids are remapped to be contiguous. This may not already be
    /// the case, since parts of the AST may be optimized out during parsing.
    pub lookaround_id_remapping_: *const internal_ZoneMap_10317<i32, i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilterGroupsCompileVisitor_vtable {
    pub destroy: unsafe fn(*mut FilterGroupsCompileVisitor),
    pub delete: unsafe fn(*mut FilterGroupsCompileVisitor),
    pub VisitDisjunction:
        unsafe fn(*mut FilterGroupsCompileVisitor, *mut Disjunction, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitAlternative:
        unsafe fn(*mut FilterGroupsCompileVisitor, *mut Alternative, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitAssertion: unsafe fn(*mut FilterGroupsCompileVisitor, *mut Assertion, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitClassRanges:
        unsafe fn(*mut FilterGroupsCompileVisitor, *mut ClassRanges, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitClassSetOperand:
        unsafe fn(*mut FilterGroupsCompileVisitor, *mut ClassSetOperand, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitClassSetExpression:
        unsafe fn(*mut FilterGroupsCompileVisitor, *mut ClassSetExpression, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitAtom: unsafe fn(*mut FilterGroupsCompileVisitor, *mut Atom, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitQuantifier:
        unsafe fn(*mut FilterGroupsCompileVisitor, *mut Quantifier, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitCapture: unsafe fn(*mut FilterGroupsCompileVisitor, *mut Capture, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitGroup: unsafe fn(*mut FilterGroupsCompileVisitor, *mut Group, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitLookaround:
        unsafe fn(*mut FilterGroupsCompileVisitor, *mut Lookaround, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitBackReference:
        unsafe fn(*mut FilterGroupsCompileVisitor, *mut BackReference, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitEmpty: unsafe fn(*mut FilterGroupsCompileVisitor, *mut Empty, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitText: unsafe fn(*mut FilterGroupsCompileVisitor, *mut Text, *mut rt::c_void) -> *mut rt::c_void,
}

impl rt::Destroy for FilterGroupsCompileVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut FilterGroupsCompileVisitor) { FilterGroupsCompileVisitor::dtor(this) }
}

pub static FilterGroupsCompileVisitor_VTABLE: rt::Const<(rt::VTable<FilterGroupsCompileVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FilterGroupsCompileVisitor_vtable {
            destroy: FilterGroupsCompileVisitor::dtor,
            delete: |p0| unsafe {
                FilterGroupsCompileVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitDisjunction: FilterGroupsCompileVisitor::VisitDisjunction,
            VisitAlternative: FilterGroupsCompileVisitor::VisitAlternative,
            VisitAssertion: FilterGroupsCompileVisitor::VisitAssertion,
            VisitClassRanges: FilterGroupsCompileVisitor::VisitClassRanges,
            VisitClassSetOperand: FilterGroupsCompileVisitor::VisitClassSetOperand,
            VisitClassSetExpression: FilterGroupsCompileVisitor::VisitClassSetExpression,
            VisitAtom: FilterGroupsCompileVisitor::VisitAtom,
            VisitQuantifier: FilterGroupsCompileVisitor::VisitQuantifier,
            VisitCapture: FilterGroupsCompileVisitor::VisitCapture,
            VisitGroup: FilterGroupsCompileVisitor::VisitGroup,
            VisitLookaround: FilterGroupsCompileVisitor::VisitLookaround,
            VisitBackReference: FilterGroupsCompileVisitor::VisitBackReference,
            VisitEmpty: FilterGroupsCompileVisitor::VisitEmpty,
            VisitText: FilterGroupsCompileVisitor::VisitText,
        },
    },));

impl FilterGroupsCompileVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneLinkedList::<FilterGroupsCompileVisitor_BFEntry>::internal_dtor_75485(&raw mut (*this).nodes_);
        Visitor::dtor(this as *mut Visitor);
    }

    #[inline]
    pub unsafe fn CompileFilter(
        zone: *mut Zone,
        tree: *mut Tree,
        assembler: *mut BytecodeAssembler,
        quantifier_id_remapping: *const internal_ZoneMap_10317<i32, i32>,
        lookaround_id_remapping: *const internal_ZoneMap_10317<i32, i32>,
    ) {
        // To filter out groups that were not matched in the last iteration of a
        // quantifier, the regexp's AST is compiled using a special sets of
        // instructions: `FILTER_GROUP`, `FILTER_QUANTIFIER` and `FILTER_CHILD`.
        // They encode a simplified AST containing only the groups and quantifiers.
        // Each node is represented as either a `FILTER_GROUP` or a
        // `FILTER_QUANTIFIER` instruction, containing the index of the respective
        // group or quantifier, followed by a variable number of `FILTER_CHILD`
        // instructions each containing the index of their respective node in the
        // bytecode.
        //
        // The regexp's AST is traversed in breadth-first mode, compiling one node
        // at a time, while saving its children in a queue.

        rt::local!(visitor, Self);
        Self::ctor(visitor, assembler, zone, quantifier_id_remapping, lookaround_id_remapping);
        let _visitor = rt::guard(visitor);
        ((**(tree as *const *const Tree_vtable)).Accept)(
            tree,
            visitor as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
        while !list_BFEntry_ZoneAllocator_BFEntry::empty(&raw const (*visitor).nodes_.base) {
            let entry = list_BFEntry_ZoneAllocator_BFEntry::front(&raw mut (*visitor).nodes_.base);
            BytecodeAssembler::Bind((*visitor).assembler_, &raw mut (*entry).label);
            (*visitor).can_compile_node_ = true;
            ((**((*entry).node as *const *const Tree_vtable)).Accept)(
                (*entry).node,
                visitor as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
            list_BFEntry_ZoneAllocator_BFEntry::__Cr_pop_front_e4837(&raw mut (*visitor).nodes_.base);
        }
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        assembler: *mut BytecodeAssembler,
        zone: *mut Zone,
        quantifier_id_remapping: *const internal_ZoneMap_10317<i32, i32>,
        lookaround_id_remapping: *const internal_ZoneMap_10317<i32, i32>,
    ) {
        *(this as *mut Visitor) = Visitor::new();
        (*this).base.vptr = &raw const FilterGroupsCompileVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).zone_ = zone;
        (*this).assembler_ = assembler;
        ZoneLinkedList::<FilterGroupsCompileVisitor_BFEntry>::ctor(&raw mut (*this).nodes_, (*this).zone_);
        (*this).can_compile_node_ = false;
        (*this).quantifier_id_remapping_ = quantifier_id_remapping;
        (*this).lookaround_id_remapping_ = lookaround_id_remapping;
    }

    #[inline]
    pub unsafe fn VisitDisjunction(this: *mut Self, node: *mut Disjunction, p2: *mut rt::c_void) -> *mut rt::c_void {
        let range_1 = Disjunction::alternatives(node);
        for alt in rt::values(ZoneList::<*mut Tree>::begin(range_1), ZoneList::<*mut Tree>::end(range_1)) {
            ((**(alt as *const *const Tree_vtable)).Accept)(
                alt,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitAlternative(this: *mut Self, node: *mut Alternative, p2: *mut rt::c_void) -> *mut rt::c_void {
        let range_1 = Alternative::nodes(node);
        for alt in rt::values(ZoneList::<*mut Tree>::begin(range_1), ZoneList::<*mut Tree>::end(range_1)) {
            ((**(alt as *const *const Tree_vtable)).Accept)(
                alt,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitClassRanges(this: *mut Self, node: *mut ClassRanges, p2: *mut rt::c_void) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitClassSetOperand(
        this: *mut Self,
        node: *mut ClassSetOperand,
        p2: *mut rt::c_void,
    ) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitClassSetExpression(
        this: *mut Self,
        node: *mut ClassSetExpression,
        p2: *mut rt::c_void,
    ) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitAssertion(this: *mut Self, node: *mut Assertion, p2: *mut rt::c_void) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitAtom(this: *mut Self, node: *mut Atom, p2: *mut rt::c_void) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitText(this: *mut Self, node: *mut Text, p2: *mut rt::c_void) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitQuantifier(this: *mut Self, mut node: *mut Quantifier, p2: *mut rt::c_void) -> *mut rt::c_void {
        if Quantifier::max(node) == 0 {
            return std::ptr::null_mut::<rt::c_void>();
        }
        if (*this).can_compile_node_ {
            BytecodeAssembler::FilterQuantifier(
                (*this).assembler_,
                *map_i32_i32_less_i32_9142::at(
                    (*this).quantifier_id_remapping_ as *const map_i32_i32_less_i32_9142,
                    &Quantifier::index(node),
                ),
            );
            (*this).can_compile_node_ = false;
            let this_1 = Quantifier::body(node);
            ((**(this_1 as *const *const Tree_vtable)).Accept)(
                this_1,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
        } else {
            // TODO(v8:10765): Handle stack overflow instead of passing unlimited max
            // depth here and below.
            if Quantifier::CaptureRegisters(node, &mut StackLimiter::new(kMaxInt)).is_empty() {
                return std::ptr::null_mut::<rt::c_void>();
            }
            list_BFEntry_ZoneAllocator_BFEntry::emplace_back::<Quantifier>(&raw mut (*this).nodes_.base, &raw mut node);
            BytecodeAssembler::FilterChild(
                (*this).assembler_,
                &raw mut (*list_BFEntry_ZoneAllocator_BFEntry::back(&raw mut (*this).nodes_.base)).label,
            );
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitCapture(this: *mut Self, mut node: *mut Capture, p2: *mut rt::c_void) -> *mut rt::c_void {
        if (*this).can_compile_node_ {
            BytecodeAssembler::FilterGroup((*this).assembler_, Capture::index(node));
            (*this).can_compile_node_ = false;
            let this_1 = Capture::body(node);
            ((**(this_1 as *const *const Tree_vtable)).Accept)(
                this_1,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
        } else {
            list_BFEntry_ZoneAllocator_BFEntry::emplace_back::<Capture>(&raw mut (*this).nodes_.base, &raw mut node);
            BytecodeAssembler::FilterChild(
                (*this).assembler_,
                &raw mut (*list_BFEntry_ZoneAllocator_BFEntry::back(&raw mut (*this).nodes_.base)).label,
            );
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitGroup(this: *mut Self, node: *mut Group, p2: *mut rt::c_void) -> *mut rt::c_void {
        let this_1 = Group::body(node);
        ((**(this_1 as *const *const Tree_vtable)).Accept)(
            this_1,
            this as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitLookaround(this: *mut Self, mut node: *mut Lookaround, p2: *mut rt::c_void) -> *mut rt::c_void {
        if (*this).can_compile_node_ {
            BytecodeAssembler::FilterLookaround(
                (*this).assembler_,
                *map_i32_i32_less_i32_9142::at(
                    (*this).lookaround_id_remapping_ as *const map_i32_i32_less_i32_9142,
                    &Lookaround::index(node),
                ),
            );
            (*this).can_compile_node_ = false;
            let this_1 = Lookaround::body(node);
            ((**(this_1 as *const *const Tree_vtable)).Accept)(
                this_1,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
        } else {
            if Lookaround::CaptureRegisters(node, &mut StackLimiter::new(kMaxInt)).is_empty() {
                return std::ptr::null_mut::<rt::c_void>();
            }
            list_BFEntry_ZoneAllocator_BFEntry::emplace_back::<Lookaround>(&raw mut (*this).nodes_.base, &raw mut node);
            BytecodeAssembler::FilterChild(
                (*this).assembler_,
                &raw mut (*list_BFEntry_ZoneAllocator_BFEntry::back(&raw mut (*this).nodes_.base)).label,
            );
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitBackReference(
        this: *mut Self,
        node: *mut BackReference,
        p2: *mut rt::c_void,
    ) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitEmpty(this: *mut Self, node: *mut Empty, p2: *mut rt::c_void) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilterGroupsCompileVisitor_BFEntry {
    pub label: Label,
    pub node: *mut Tree,
}

impl FilterGroupsCompileVisitor_BFEntry {
    #[inline]
    pub unsafe fn new(node: *mut Tree) -> Self { Self { label: Label::new(), node } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileVisitor {
    pub base: Visitor,
    pub zone_: *mut Zone,
    /// Stores the AST of the lookbehinds encountered in a queue. They are compiled
    /// after the main expression, in breadth-first order.
    pub lookarounds_: ZoneLinkedList<*mut Lookaround>,
    pub quantifier_id_remapping_: optional_ZoneMap_i32_i32,
    pub lookaround_id_remapping_: internal_ZoneMap_10317<i32, i32>,
    pub assembler_: BytecodeAssembler,
    pub reverse_: bool,
    /// Do not produce `SET_REGISTER_TO_CP` instructions. Used when compiling
    /// the lookarounds' matching automata, since the capture results will be never
    /// be used.
    pub ignore_captures_: bool,
    /// Indicates whether the encountered lookarounds should be pushed into the
    /// queue. Set when compiling the lookarounds' capturing automata, as the
    /// children lookarounds where already pushed while compiling the matching
    /// automata.
    pub ignore_lookarounds_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileVisitor_vtable {
    pub destroy: unsafe fn(*mut CompileVisitor),
    pub delete: unsafe fn(*mut CompileVisitor),
    pub VisitDisjunction: unsafe fn(*mut CompileVisitor, *mut Disjunction, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitAlternative: unsafe fn(*mut CompileVisitor, *mut Alternative, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitAssertion: unsafe fn(*mut CompileVisitor, *mut Assertion, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitClassRanges: unsafe fn(*mut CompileVisitor, *mut ClassRanges, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitClassSetOperand: unsafe fn(*mut CompileVisitor, *mut ClassSetOperand, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitClassSetExpression:
        unsafe fn(*mut CompileVisitor, *mut ClassSetExpression, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitAtom: unsafe fn(*mut CompileVisitor, *mut Atom, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitQuantifier: unsafe fn(*mut CompileVisitor, *mut Quantifier, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitCapture: unsafe fn(*mut CompileVisitor, *mut Capture, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitGroup: unsafe fn(*mut CompileVisitor, *mut Group, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitLookaround: unsafe fn(*mut CompileVisitor, *mut Lookaround, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitBackReference: unsafe fn(*mut CompileVisitor, *mut BackReference, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitEmpty: unsafe fn(*mut CompileVisitor, *mut Empty, *mut rt::c_void) -> *mut rt::c_void,
    pub VisitText: unsafe fn(*mut CompileVisitor, *mut Text, *mut rt::c_void) -> *mut rt::c_void,
}

impl rt::Destroy for CompileVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompileVisitor) { CompileVisitor::dtor(this) }
}

pub static CompileVisitor_VTABLE: rt::Const<(rt::VTable<CompileVisitor_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompileVisitor_vtable {
        destroy: CompileVisitor::dtor,
        delete: |p0| unsafe {
            CompileVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitDisjunction: CompileVisitor::VisitDisjunction,
        VisitAlternative: CompileVisitor::VisitAlternative,
        VisitAssertion: CompileVisitor::VisitAssertion,
        VisitClassRanges: CompileVisitor::VisitClassRanges,
        VisitClassSetOperand: CompileVisitor::VisitClassSetOperand,
        VisitClassSetExpression: CompileVisitor::VisitClassSetExpression,
        VisitAtom: CompileVisitor::VisitAtom,
        VisitQuantifier: CompileVisitor::VisitQuantifier,
        VisitCapture: CompileVisitor::VisitCapture,
        VisitGroup: CompileVisitor::VisitGroup,
        VisitLookaround: CompileVisitor::VisitLookaround,
        VisitBackReference: CompileVisitor::VisitBackReference,
        VisitEmpty: CompileVisitor::VisitEmpty,
        VisitText: CompileVisitor::VisitText,
    },
},));

impl CompileVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const CompileVisitor_VTABLE.0.0.slots as *const rt::Table;
        internal_ZoneMap_10317::<i32, i32>::dtor(&raw mut (*this).lookaround_id_remapping_);
        optional_ZoneMap_i32_i32::__Cr_dtor_a61c0(&raw mut (*this).quantifier_id_remapping_);
        ZoneLinkedList::<*mut Lookaround>::internal_dtor_69a63(&raw mut (*this).lookarounds_);
        Visitor::dtor(this as *mut Visitor);
    }

    #[inline]
    pub unsafe fn Compile(ret: *mut ZoneList<Instruction>, tree: *mut Tree, flags: Flags<i32>, zone: *mut Zone) {
        rt::local!(compiler, Self);
        Self::ctor(compiler, zone);
        let _compiler = rt::guard(compiler);
        if !IsSticky(flags)
            && !((**(tree as *const *const Tree_vtable)).IsCertainlyAnchoredAtStart)(tree, Node::kRecursionBudget)
        {
            // The match is not anchored, i.e. may start at any input position, so we
            // emit a preamble corresponding to /.*?/.  This skips an arbitrary
            // prefix in the input non-greedily.
            Self::local_CompileNonGreedyStar_Lambda_Lambda_ref_865_9c59d(
                compiler,
                &mut CompileVisitor_Compile_Lambda { compiler },
            );
        }
        BytecodeAssembler::SetRegisterToCp(&raw mut (*compiler).assembler_, 0);
        ((**(tree as *const *const Tree_vtable)).Accept)(
            tree,
            compiler as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
        BytecodeAssembler::SetRegisterToCp(&raw mut (*compiler).assembler_, 1);
        BytecodeAssembler::Accept(&raw mut (*compiler).assembler_);
        // Each lookaround is compiled as two different bytecode sections: a
        // reverse, captureless automaton and a capturing one. The indexes are
        // remapped to avoid holes in the lookaround table, which would occur when
        // lookarounds are optimized out of the AST. The resulting indexes have the
        // following order: lookarounds can only depend on ones with a higher index.
        //
        // During the compilation of the main expression, lookarounds are not
        // immediately compiled, and are instead pushed at the back of a queue.
        // After compiling the filtering instructions, the queue is emptied and
        // each lookaround body is compiled into two sections:
        //
        // 1. A non-capturing automaton, which is reversed if it is a lookahead.
        // 2. A capturing automaton, reversed if it is a lookbehind. Since it is
        //    only used for capturing, it can be empty if the lookaround does
        //    not contain any captures.
        //
        // See the comment on `NfaInterpreter` in experimental-interpreter.cc for
        // detailed explanation on the reversal's reasons. The sections are
        // delimited by `START_LOOKAROUND` and `END_LOOKAROUND`, and the separation
        // occurs right after `WRITE_LOOKAROUND_TABLE`.
        //
        // If another lookaround is encountered during this phase, it is added
        // at the back of the queue.
        //
        // This approach prevents the use of the sticky or global flags. In both
        // cases, when resuming the search, it starts at a non null index, while the
        // lookbehinds always need to start at the beginning of the string. A future
        // implementation for the global flag may store the active lookbehind
        // threads in the regexp to resume the execution of the lookbehinds
        // automata.
        while !list_Lookaround_ptr_fa1f::empty(&raw const (*compiler).lookarounds_.base) {
            let node = *list_Lookaround_ptr_fa1f::front(&raw mut (*compiler).lookarounds_.base);
            Self::CompileLookaround(compiler, node);
            list_Lookaround_ptr_fa1f::__Cr_pop_front_9736a(&raw mut (*compiler).lookarounds_.base);
        }
        if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
            FilterGroupsCompileVisitor::CompileFilter(
                zone,
                tree,
                &raw mut (*compiler).assembler_,
                optional_ZoneMap_i32_i32::__Cr_value_cdb01(&raw mut (*compiler).quantifier_id_remapping_),
                &raw const (*compiler).lookaround_id_remapping_,
            );
        }
        BytecodeAssembler::IntoCode(ret, &raw mut (*compiler).assembler_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileVisitor_Compile_Lambda {
    pub compiler: *mut CompileVisitor,
}

impl CompileVisitor_Compile_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeAssembler::ConsumeAnyChar(&raw mut (*(*this).compiler).assembler_);
    }
}

impl CompileVisitor {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        *(this as *mut Visitor) = Visitor::new();
        (*this).base.vptr = &raw const CompileVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).zone_ = zone;
        ZoneLinkedList::<*mut Lookaround>::ctor(&raw mut (*this).lookarounds_, zone);
        optional_ZoneMap_i32_i32::ctor_optional_ZoneMap_i32_i32_ref(
            &raw mut (*this).quantifier_id_remapping_,
            &mut rt::scoped(optional_ZoneMap_i32_i32::__Cr_new_5e35f()).0,
        );
        internal_ZoneMap_10317::<i32, i32>::ctor(&raw mut (*this).lookaround_id_remapping_, zone);
        (*this).assembler_ = BytecodeAssembler::new(zone);
        (*this).reverse_ = false;
        (*this).ignore_captures_ = false;
        (*this).ignore_lookarounds_ = false;
        if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
            optional_ZoneMap_i32_i32::__Cr_emplace_Zone_ptr_ref_0_Zone_ptr_ref_467_aaea3(
                &raw mut (*this).quantifier_id_remapping_,
                &raw mut (*this).zone_,
            );
        }
    }

    /// Generate all the instructions to match and capture a lookaround.
    #[inline]
    pub unsafe fn CompileLookaround(this: *mut Self, lookaround: *mut Lookaround) {
        // Generate the first section, reversed in the case of a lookahead.
        BytecodeAssembler::StartLookaround(
            &raw mut (*this).assembler_,
            Self::RemapLookaround(this, Lookaround::index(lookaround)),
            Lookaround::is_positive(lookaround),
            Lookaround::type_(lookaround),
        );
        // If the lookaround is not anchored, we add a /.*?/ at its start, such
        // that the resulting automaton will run over the whole input.
        if (Lookaround::type_(lookaround) == Lookaround::LOOKAHEAD
            && !{
                let this_1 = Lookaround::body(lookaround);
                ((**(this_1 as *const *const Tree_vtable)).IsCertainlyAnchoredAtEnd)(this_1, Node::kRecursionBudget)
            })
            || (Lookaround::type_(lookaround) == Lookaround::LOOKBEHIND
                && !{
                    let this_2 = Lookaround::body(lookaround);
                    ((**(this_2 as *const *const Tree_vtable)).IsCertainlyAnchoredAtStart)(
                        this_2,
                        Node::kRecursionBudget,
                    )
                })
        {
            Self::local_CompileNonGreedyStar_Lambda_Lambda_ref_865_c70b5(
                this,
                &mut CompileVisitor_CompileLookaround_Lambda { this_: this },
            );
        }
        (*this).reverse_ = Lookaround::type_(lookaround) == Lookaround::LOOKAHEAD;
        (*this).ignore_captures_ = true;
        let this_3 = Lookaround::body(lookaround);
        ((**(this_3 as *const *const Tree_vtable)).Accept)(
            this_3,
            this as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
        (*this).ignore_captures_ = false;
        BytecodeAssembler::WriteLookaroundTable(
            &raw mut (*this).assembler_,
            Self::RemapLookaround(this, Lookaround::index(lookaround)),
        );
        // Generate the second sections, reversed in the case of a lookbehind.
        if Lookaround::capture_count(lookaround) > 0 && Lookaround::is_positive(lookaround) {
            (*this).reverse_ = Lookaround::type_(lookaround) == Lookaround::LOOKBEHIND;
            (*this).ignore_lookarounds_ = true;
            let this_4 = Lookaround::body(lookaround);
            ((**(this_4 as *const *const Tree_vtable)).Accept)(
                this_4,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
            (*this).ignore_lookarounds_ = false;
        }
        BytecodeAssembler::EndLookaround(&raw mut (*this).assembler_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileVisitor_CompileLookaround_Lambda {
    pub this_: *mut CompileVisitor,
}

impl CompileVisitor_CompileLookaround_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { BytecodeAssembler::ConsumeAnyChar(&raw mut (*(*this).this_).assembler_); }
}

impl CompileVisitor {
    /// Generate a disjunction of code fragments compiled by a function
    /// `alt_gen`. `alt_gen` is called repeatedly with argument `int i = 0, 1,
    /// ..., alt_num - 1` and should build code corresponding to the ith
    /// alternative.
    #[inline]
    pub unsafe fn CompileDisjunction_Lambda(
        this: *mut Self,
        alt_num: i32,
        gen_alt: *mut CompileVisitor_VisitDisjunction_Lambda,
    ) {
        // An alternative a1 | ... | an is compiled into
        //
        //     FORK tail1
        //     <a1>
        //     JMP end
        //   tail1:
        //     FORK tail2
        //     <a2>
        //     JMP end
        //   tail2:
        //     ...
        //     ...
        //   tail{n -1}:
        //     <an>
        //   end:
        //
        // By the semantics of the FORK instruction (see above at definition and
        // semantics), a forked thread has lower priority than the thread that
        // spawned it.  This means that with the code we're generating here, the
        // thread matching the alternative a1 has indeed highest priority, followed
        // by the thread for a2 and so on.

        if alt_num == 0 {
            // The empty disjunction.  This can never match.
            BytecodeAssembler::Fail(&raw mut (*this).assembler_);
            return;
        }
        let mut end = Label::new();
        let mut i: i32 = 0;
        while i != alt_num.wrapping_sub(1) {
            let mut tail = Label::new();
            BytecodeAssembler::Fork(&raw mut (*this).assembler_, &raw mut tail);
            CompileVisitor_VisitDisjunction_Lambda::call(gen_alt, i);
            BytecodeAssembler::Jmp(&raw mut (*this).assembler_, &raw mut end);
            BytecodeAssembler::Bind(&raw mut (*this).assembler_, &raw mut tail);
            i = i.wrapping_add(1);
        }
        CompileVisitor_VisitDisjunction_Lambda::call(gen_alt, alt_num.wrapping_sub(1));
        BytecodeAssembler::Bind(&raw mut (*this).assembler_, &raw mut end);
    }

    #[inline]
    pub unsafe fn VisitDisjunction(this: *mut Self, node: *mut Disjunction, p2: *mut rt::c_void) -> *mut rt::c_void {
        let alts = Disjunction::alternatives(node);
        Self::CompileDisjunction_Lambda(
            this,
            ZoneList::<*mut Tree>::length(alts),
            &mut CompileVisitor_VisitDisjunction_Lambda { alts, this_: this },
        );
        std::ptr::null_mut::<rt::c_void>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileVisitor_VisitDisjunction_Lambda {
    pub alts: *mut ZoneList<*mut Tree>,
    pub this_: *mut CompileVisitor,
}

impl CompileVisitor_VisitDisjunction_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, i: i32) {
        let this_1 = *ZoneList::<*mut Tree>::op_index((*this).alts, i);
        ((**(this_1 as *const *const Tree_vtable)).Accept)(
            this_1,
            (*this).this_ as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

impl CompileVisitor {
    #[inline]
    pub unsafe fn VisitAlternative(this: *mut Self, node: *mut Alternative, p2: *mut rt::c_void) -> *mut rt::c_void {
        if (*this).reverse_ {
            let children = Alternative::nodes(node);
            let mut i = ZoneList::<*mut Tree>::length(children).wrapping_sub(1);
            while i >= 0 {
                let this_1 = *ZoneList::<*mut Tree>::at(children, i);
                ((**(this_1 as *const *const Tree_vtable)).Accept)(
                    this_1,
                    this as *mut Visitor,
                    std::ptr::null_mut::<rt::c_void>(),
                );
                i = i.wrapping_sub(1);
            }
        } else {
            let range_1 = Alternative::nodes(node);
            for child in rt::values(ZoneList::<*mut Tree>::begin(range_1), ZoneList::<*mut Tree>::end(range_1)) {
                ((**(child as *const *const Tree_vtable)).Accept)(
                    child,
                    this as *mut Visitor,
                    std::ptr::null_mut::<rt::c_void>(),
                );
            }
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitAssertion(this: *mut Self, node: *mut Assertion, p2: *mut rt::c_void) -> *mut rt::c_void {
        BytecodeAssembler::Assertion(&raw mut (*this).assembler_, Assertion::assertion_type(node));
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn CompileCharacterRanges(this: *mut Self, mut ranges: *mut ZoneList<CharacterRange>, negated: bool) {
        // A character class is compiled as disjoint character ranges.
        // A single range is represented by a single `CONSUME_RANGE` instruction.
        // Disjoint ranges are represented by a `RANGE_COUNT` instruction followed
        // by `CONSUME_RANGE` instructions.
        CharacterRange::Canonicalize(ranges);
        if negated {
            // The complement of a disjoint, non-adjacent (i.e. `Canonicalize`d)
            // union of k intervals is a union of at most k + 1 intervals.
            let negated_ranges = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(
                (*this).zone_,
                ZoneList::<CharacterRange>::new_i32(
                    ZoneList::<CharacterRange>::length(ranges).wrapping_add(1),
                    (*this).zone_,
                ),
            );
            CharacterRange::Negate(ranges, negated_ranges, (*this).zone_);
            ranges = negated_ranges;
        }
        if ZoneList::<CharacterRange>::length(ranges) == 0 {
            BytecodeAssembler::Fail(&raw mut (*this).assembler_);
            return;
        }
        if ZoneList::<CharacterRange>::length(ranges) > 1 {
            // In the case of a multiple ranges, we need a RANGE_COUNT instruction.
            BytecodeAssembler::RangeCount(&raw mut (*this).assembler_, ZoneList::<CharacterRange>::length(ranges));
        }
        let mut i: i32 = 0;
        while i < ZoneList::<CharacterRange>::length(ranges) {
            // We don't support utf16 for now, so only ranges that can be specified
            // by (complements of) ranges with base::uc16 bounds.
            const { assert!(kMaxSupportedCodepoint <= u16::MAX as u32) };
            let from = (*ZoneList::<CharacterRange>::op_index(ranges, i)).from();
            let to = (*ZoneList::<CharacterRange>::op_index(ranges, i)).to();
            // Special case for [^\x00-\uFFFF]: This will create a from value outside
            // the supported codepoint range even in non-unicode mode. Since we can't
            // match any character for this pattern in non-unicode mode, we fail.
            if from > kMaxSupportedCodepoint && to > kMaxSupportedCodepoint {
                BytecodeAssembler::Fail(&raw mut (*this).assembler_);
                return;
            }
            let from_uc16 = from as u16;
            let to_uc16 = to.min(kMaxSupportedCodepoint) as u16;
            BytecodeAssembler::ConsumeRange(&raw mut (*this).assembler_, from_uc16, to_uc16);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn VisitClassRanges(this: *mut Self, node: *mut ClassRanges, p2: *mut rt::c_void) -> *mut rt::c_void {
        Self::CompileCharacterRanges(this, ClassRanges::ranges(node, (*this).zone_), ClassRanges::is_negated(node));
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitClassSetOperand(
        this: *mut Self,
        node: *mut ClassSetOperand,
        p2: *mut rt::c_void,
    ) -> *mut rt::c_void {
        // TODO(v8:11935): Support strings.
        Self::CompileCharacterRanges(this, ClassSetOperand::ranges(node), false);
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitClassSetExpression(
        this: *mut Self,
        node: *mut ClassSetExpression,
        p2: *mut rt::c_void,
    ) -> *mut rt::c_void {
        // TODO(v8:11935): Add support.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn VisitAtom(this: *mut Self, node: *mut Atom, p2: *mut rt::c_void) -> *mut rt::c_void {
        if (*this).reverse_ {
            let data = Atom::data(node);
            let mut i = data.length().wrapping_sub(1);
            while i >= 0 {
                BytecodeAssembler::ConsumeRange(
                    &raw mut (*this).assembler_,
                    *data.at(i as usize),
                    *data.at(i as usize),
                );
                i = i.wrapping_sub(1);
            }
        } else {
            let range_1 = Atom::data(node);
            for c in rt::values(range_1.begin(), range_1.end()) {
                BytecodeAssembler::ConsumeRange(&raw mut (*this).assembler_, c, c);
            }
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn ClearRegisters(this: *mut Self, indices: Interval) {
        if indices.is_empty() {
            return;
        }
        let mut i = indices.from();
        while i <= indices.to() {
            // It suffices to clear the register containing the `begin` of a capture
            // because this indicates that the capture is undefined, regardless of
            // the value in the `end` register.
            BytecodeAssembler::ClearRegister(&raw mut (*this).assembler_, i);
            i = i.wrapping_add(2);
        }
    }

    /// Emit bytecode corresponding to /<emit_body>*/.
    #[inline]
    pub unsafe fn CompileGreedyStar_Lambda_ref(this: *mut Self, emit_body: *mut CompileVisitor_VisitQuantifier_Lambda) {
        // This is compiled into
        //
        //   begin:
        //     FORK end
        //     BEGIN_LOOP
        //     <body>
        //     END_LOOP
        //     JMP begin
        //   end:
        //     ...
        //
        // This is greedy because a forked thread has lower priority than the
        // thread that spawned it.
        let mut begin = Label::new();
        let mut end = Label::new();
        BytecodeAssembler::Bind(&raw mut (*this).assembler_, &raw mut begin);
        BytecodeAssembler::Fork(&raw mut (*this).assembler_, &raw mut end);
        BytecodeAssembler::BeginLoop(&raw mut (*this).assembler_);
        CompileVisitor_VisitQuantifier_Lambda::call(emit_body);
        BytecodeAssembler::EndLoop(&raw mut (*this).assembler_);
        BytecodeAssembler::Jmp(&raw mut (*this).assembler_, &raw mut begin);
        BytecodeAssembler::Bind(&raw mut (*this).assembler_, &raw mut end);
    }

    /// Emit bytecode corresponding to /<emit_body>*?/.
    #[inline]
    pub unsafe fn CompileNonGreedyStar_Lambda_ref(
        this: *mut Self,
        emit_body: *mut CompileVisitor_VisitQuantifier_Lambda,
    ) {
        // This is compiled into
        //
        //     FORK body
        //     JMP end
        //   body:
        //     BEGIN_LOOP
        //     <body>
        //     END_LOOP
        //     FORK body
        //   end:
        //     ...

        let mut body = Label::new();
        let mut end = Label::new();
        BytecodeAssembler::Fork(&raw mut (*this).assembler_, &raw mut body);
        BytecodeAssembler::Jmp(&raw mut (*this).assembler_, &raw mut end);
        BytecodeAssembler::Bind(&raw mut (*this).assembler_, &raw mut body);
        BytecodeAssembler::BeginLoop(&raw mut (*this).assembler_);
        CompileVisitor_VisitQuantifier_Lambda::call(emit_body);
        BytecodeAssembler::EndLoop(&raw mut (*this).assembler_);
        BytecodeAssembler::Fork(&raw mut (*this).assembler_, &raw mut body);
        BytecodeAssembler::Bind(&raw mut (*this).assembler_, &raw mut end);
    }

    #[inline]
    pub unsafe fn local_CompileNonGreedyStar_Lambda_Lambda_ref_865_9c59d(
        this: *mut Self,
        emit_body: *mut CompileVisitor_Compile_Lambda,
    ) {
        // This is compiled into
        //
        //     FORK body
        //     JMP end
        //   body:
        //     BEGIN_LOOP
        //     <body>
        //     END_LOOP
        //     FORK body
        //   end:
        //     ...

        let mut body = Label::new();
        let mut end = Label::new();
        BytecodeAssembler::Fork(&raw mut (*this).assembler_, &raw mut body);
        BytecodeAssembler::Jmp(&raw mut (*this).assembler_, &raw mut end);
        BytecodeAssembler::Bind(&raw mut (*this).assembler_, &raw mut body);
        BytecodeAssembler::BeginLoop(&raw mut (*this).assembler_);
        CompileVisitor_Compile_Lambda::call(emit_body);
        BytecodeAssembler::EndLoop(&raw mut (*this).assembler_);
        BytecodeAssembler::Fork(&raw mut (*this).assembler_, &raw mut body);
        BytecodeAssembler::Bind(&raw mut (*this).assembler_, &raw mut end);
    }

    #[inline]
    pub unsafe fn local_CompileNonGreedyStar_Lambda_Lambda_ref_865_c70b5(
        this: *mut Self,
        emit_body: *mut CompileVisitor_CompileLookaround_Lambda,
    ) {
        // This is compiled into
        //
        //     FORK body
        //     JMP end
        //   body:
        //     BEGIN_LOOP
        //     <body>
        //     END_LOOP
        //     FORK body
        //   end:
        //     ...

        let mut body = Label::new();
        let mut end = Label::new();
        BytecodeAssembler::Fork(&raw mut (*this).assembler_, &raw mut body);
        BytecodeAssembler::Jmp(&raw mut (*this).assembler_, &raw mut end);
        BytecodeAssembler::Bind(&raw mut (*this).assembler_, &raw mut body);
        BytecodeAssembler::BeginLoop(&raw mut (*this).assembler_);
        CompileVisitor_CompileLookaround_Lambda::call(emit_body);
        BytecodeAssembler::EndLoop(&raw mut (*this).assembler_);
        BytecodeAssembler::Fork(&raw mut (*this).assembler_, &raw mut body);
        BytecodeAssembler::Bind(&raw mut (*this).assembler_, &raw mut end);
    }

    /// Emit bytecode corresponding to /<emit_body>{0, max_repetition_num}/.
    #[inline]
    pub unsafe fn CompileGreedyRepetition_Lambda_ref(
        this: *mut Self,
        emit_body: *mut CompileVisitor_VisitQuantifier_Lambda,
        max_repetition_num: i32,
    ) {
        // This is compiled into
        //
        //     FORK end
        //     BEGIN_LOOP
        //     <body>
        //     END_LOOP
        //     FORK end
        //     BEGIN_LOOP
        //     <body>
        //     END_LOOP
        //     ...
        //     ...
        //     FORK end
        //     <body>
        //   end:
        //     ...
        //
        // We add `BEGIN_LOOP` and `END_LOOP` instructions because these optional
        // repetitions of the body cannot match the empty string.

        let mut end = Label::new();
        let mut i: i32 = 0;
        while i != max_repetition_num {
            BytecodeAssembler::Fork(&raw mut (*this).assembler_, &raw mut end);
            BytecodeAssembler::BeginLoop(&raw mut (*this).assembler_);
            CompileVisitor_VisitQuantifier_Lambda::call(emit_body);
            BytecodeAssembler::EndLoop(&raw mut (*this).assembler_);
            i = i.wrapping_add(1);
        }
        BytecodeAssembler::Bind(&raw mut (*this).assembler_, &raw mut end);
    }

    /// Emit bytecode corresponding to /<emit_body>{0, max_repetition_num}?/.
    #[inline]
    pub unsafe fn CompileNonGreedyRepetition_Lambda_ref(
        this: *mut Self,
        emit_body: *mut CompileVisitor_VisitQuantifier_Lambda,
        max_repetition_num: i32,
    ) {
        // This is compiled into
        //
        //     FORK body0
        //     JMP end
        //   body0:
        //     BEGIN_LOOP
        //     <body>
        //     END_LOOP
        //
        //     FORK body1
        //     JMP end
        //   body1:
        //     BEGIN_LOOP
        //     <body>
        //     END_LOOP
        //     ...
        //     ...
        //   body{max_repetition_num - 1}:
        //     BEGIN_LOOP
        //     <body>
        //     END_LOOP
        //   end:
        //     ...
        //
        // We add `BEGIN_LOOP` and `END_LOOP` instructions because these optional
        // repetitions of the body cannot match the empty string.

        let mut end = Label::new();
        let mut i: i32 = 0;
        while i != max_repetition_num {
            let mut body = Label::new();
            BytecodeAssembler::Fork(&raw mut (*this).assembler_, &raw mut body);
            BytecodeAssembler::Jmp(&raw mut (*this).assembler_, &raw mut end);
            BytecodeAssembler::Bind(&raw mut (*this).assembler_, &raw mut body);
            BytecodeAssembler::BeginLoop(&raw mut (*this).assembler_);
            CompileVisitor_VisitQuantifier_Lambda::call(emit_body);
            BytecodeAssembler::EndLoop(&raw mut (*this).assembler_);
            i = i.wrapping_add(1);
        }
        BytecodeAssembler::Bind(&raw mut (*this).assembler_, &raw mut end);
    }

    // In the general case, the first repetition of <body>+ is different
    // from the following ones as it is allowed to match the empty string. This is
    // compiled by repeating <body>, but it can result in a bytecode that grows
    // quadratically with the size of the regex when nesting pluses or repetition
    // upper-bounded with infinity.
    //
    // In the particular case where <body> cannot match the empty string, the
    // plus can be compiled without duplicating the bytecode of <body>, resulting
    // in a bytecode linear in the size of the regex in case of nested
    // non-nullable pluses.
    //
    // E.g. `/.+/` will compile `/./` once, while `/(?:.?)+/` will be compiled as
    // `/(?:.?)(?:.?)*/`, resulting in two repetitions of the body.

    /// Emit bytecode corresponding to /<emit_body>+/, with <emit_body> not
    /// nullable.
    #[inline]
    pub unsafe fn CompileNonNullableGreedyPlus_Lambda_ref(
        this: *mut Self,
        emit_body: *mut CompileVisitor_VisitQuantifier_Lambda,
    ) {
        // This is compiled into
        //
        //   begin:
        //     <body>
        //
        //     FORK end
        //     JMP begin
        //   end:
        //     ...
        let mut begin = Label::new();
        let mut end = Label::new();
        BytecodeAssembler::Bind(&raw mut (*this).assembler_, &raw mut begin);
        CompileVisitor_VisitQuantifier_Lambda::call(emit_body);
        BytecodeAssembler::Fork(&raw mut (*this).assembler_, &raw mut end);
        BytecodeAssembler::Jmp(&raw mut (*this).assembler_, &raw mut begin);
        BytecodeAssembler::Bind(&raw mut (*this).assembler_, &raw mut end);
    }

    /// Emit bytecode corresponding to /<emit_body>+?/, with <emit_body> not
    /// nullable.
    #[inline]
    pub unsafe fn CompileNonNullableNonGreedyPlus_Lambda_ref(
        this: *mut Self,
        emit_body: *mut CompileVisitor_VisitQuantifier_Lambda,
    ) {
        // This is compiled into
        //
        //   begin:
        //     <body>
        //
        //     FORK begin
        //     ...
        let mut begin = Label::new();
        BytecodeAssembler::Bind(&raw mut (*this).assembler_, &raw mut begin);
        CompileVisitor_VisitQuantifier_Lambda::call(emit_body);
        BytecodeAssembler::Fork(&raw mut (*this).assembler_, &raw mut begin);
    }

    #[inline]
    pub unsafe fn VisitQuantifier(this: *mut Self, mut node: *mut Quantifier, p2: *mut rt::c_void) -> *mut rt::c_void {
        // If the quantifier must match nothing, we do not produce its body, but
        // still need the `SET_QUANTIFIER_TO_CLOCK` for the Nfa to be able to
        // correctly determine the number of quantifiers.
        if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() && Quantifier::max(node) == 0 {
            return std::ptr::null_mut::<rt::c_void>();
        }
        // Emit the body, but clear registers occurring in body first.
        //
        // TODO(mbid,v8:10765): It's not always necessary to a) capture registers
        // and b) clear them. For example, we don't have to capture anything for
        // the first 4 repetitions if node->min() >= 5, and then we don't have to
        // clear registers in the first node->min() repetitions.
        // Later, and if node->min() == 0, we don't have to clear registers before
        // the first optional repetition.
        let this_1 = Quantifier::body(node);
        let mut body_registers: Interval =
            ((**(this_1 as *const *const Tree_vtable)).CaptureRegisters)(this_1, &mut StackLimiter::new(kMaxInt));
        let mut emit_body = CompileVisitor_VisitQuantifier_Lambda {
            this_: this,
            node: &raw mut node,
            body_registers: &raw mut body_registers,
        };
        let can_be_reduced_to_non_nullable_plus =
            Quantifier::min(node) > 0 && Quantifier::max(node) == Tree::kInfinity && Quantifier::min_match(node) > 0;
        if can_be_reduced_to_non_nullable_plus {
            // Compile <body>+ with an optimization allowing linear sized bytecode in
            // the case of nested pluses. Repetitions with infinite upperbound like
            // <body>{n,}, with n != 0, are compiled into <body>{n-1}<body+>, avoiding
            // one repetition, compared to <body>{n}<body>*.

            // Compile the mandatory repetitions. We repeat `min() - 1` times, such
            // that the last repetition, compiled later, can be reused in a loop.
            let mut i: i32 = 0;
            while i < Quantifier::min(node).wrapping_sub(1) {
                CompileVisitor_VisitQuantifier_Lambda::call(&raw const emit_body);
                i = i.wrapping_add(1);
            }
            // Compile the optional repetitions, using an optimized plus when
            // possible.
            match Quantifier::quantifier_type(node) {
                Quantifier::POSSESSIVE => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                Quantifier::GREEDY => {
                    // Compile both last mandatory repetition and optional ones.
                    Self::CompileNonNullableGreedyPlus_Lambda_ref(this, &raw mut emit_body);
                }
                Quantifier::NON_GREEDY => {
                    // Compile both last mandatory repetition and optional ones.
                    Self::CompileNonNullableNonGreedyPlus_Lambda_ref(this, &raw mut emit_body);
                }
                _ => {}
            }
        } else {
            // Compile <body>+ into <body><body>*, and <body>{n,}, with n != 0, into
            // <body>{n}<body>*.

            // Compile the first `min()` repetitions.
            let mut i: i32 = 0;
            while i < Quantifier::min(node) {
                CompileVisitor_VisitQuantifier_Lambda::call(&raw const emit_body);
                i = i.wrapping_add(1);
            }
            // Compile the optional repetitions, using stars or repetitions.
            match Quantifier::quantifier_type(node) {
                Quantifier::POSSESSIVE => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                Quantifier::GREEDY => {
                    if Quantifier::max(node) == Tree::kInfinity {
                        Self::CompileGreedyStar_Lambda_ref(this, &raw mut emit_body);
                    } else {
                        Self::CompileGreedyRepetition_Lambda_ref(
                            this,
                            &raw mut emit_body,
                            Quantifier::max(node).wrapping_sub(Quantifier::min(node)),
                        );
                    }
                }
                Quantifier::NON_GREEDY => {
                    if Quantifier::max(node) == Tree::kInfinity {
                        Self::CompileNonGreedyStar_Lambda_ref(this, &raw mut emit_body);
                    } else {
                        Self::CompileNonGreedyRepetition_Lambda_ref(
                            this,
                            &raw mut emit_body,
                            Quantifier::max(node).wrapping_sub(Quantifier::min(node)),
                        );
                    }
                }
                _ => {}
            }
        }
        std::ptr::null_mut::<rt::c_void>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileVisitor_VisitQuantifier_Lambda {
    pub this_: *mut CompileVisitor,
    pub node: *mut *mut Quantifier,
    pub body_registers: *mut Interval,
}

impl CompileVisitor_VisitQuantifier_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if (*v8_flags.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
            BytecodeAssembler::SetQuantifierToClock(
                &raw mut (*(*this).this_).assembler_,
                CompileVisitor::RemapQuantifier((*this).this_, Quantifier::index(*(*this).node)),
            );
        } else {
            CompileVisitor::ClearRegisters((*this).this_, *(*this).body_registers);
        }
        let this_1 = Quantifier::body(*(*this).node);
        ((**(this_1 as *const *const Tree_vtable)).Accept)(
            this_1,
            (*this).this_ as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

impl CompileVisitor {
    #[inline]
    pub unsafe fn VisitCapture(this: *mut Self, node: *mut Capture, p2: *mut rt::c_void) -> *mut rt::c_void {
        if (*this).ignore_captures_ {
            // Skips the `SET_REGISTER_TO_CP` instructions.
            let this_1 = Capture::body(node);
            ((**(this_1 as *const *const Tree_vtable)).Accept)(
                this_1,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
        } else {
            let index = Capture::index(node);
            let start_register = Capture::StartRegister(index);
            let end_register = Capture::EndRegister(index);
            BytecodeAssembler::SetRegisterToCp(
                &raw mut (*this).assembler_,
                if (*this).reverse_ { end_register } else { start_register },
            );
            let this_2 = Capture::body(node);
            ((**(this_2 as *const *const Tree_vtable)).Accept)(
                this_2,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
            BytecodeAssembler::SetRegisterToCp(
                &raw mut (*this).assembler_,
                if (*this).reverse_ { start_register } else { end_register },
            );
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitGroup(this: *mut Self, node: *mut Group, p2: *mut rt::c_void) -> *mut rt::c_void {
        let this_1 = Group::body(node);
        ((**(this_1 as *const *const Tree_vtable)).Accept)(
            this_1,
            this as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitLookaround(this: *mut Self, node: *mut Lookaround, p2: *mut rt::c_void) -> *mut rt::c_void {
        BytecodeAssembler::ReadLookaroundTable(
            &raw mut (*this).assembler_,
            Self::RemapLookaround(this, Lookaround::index(node)),
            Lookaround::is_positive(node),
            Lookaround::type_(node),
        );
        // Add the lookbehind to the queue of lookbehinds to be compiled.
        if !(*this).ignore_lookarounds_ {
            list_Lookaround_ptr_fa1f::push_back_Lookaround_ptr_ref(&raw mut (*this).lookarounds_.base, &raw const node);
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitBackReference(
        this: *mut Self,
        node: *mut BackReference,
        p2: *mut rt::c_void,
    ) -> *mut rt::c_void {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn VisitEmpty(this: *mut Self, node: *mut Empty, p2: *mut rt::c_void) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn VisitText(this: *mut Self, node: *mut Text, p2: *mut rt::c_void) -> *mut rt::c_void {
        if (*this).reverse_ {
            let elements = Text::elements(node);
            let mut i = ZoneList::<TextElement>::length(elements).wrapping_sub(1);
            while i >= 0 {
                let this_1 = (*ZoneList::<TextElement>::at(elements, i)).tree();
                ((**(this_1 as *const *const Tree_vtable)).Accept)(
                    this_1,
                    this as *mut Visitor,
                    std::ptr::null_mut::<rt::c_void>(),
                );
                i = i.wrapping_sub(1);
            }
        } else {
            let range_1 = Text::elements(node);
            for text_el in rt::each(ZoneList::<TextElement>::begin(range_1), ZoneList::<TextElement>::end(range_1)) {
                let this_2 = (*text_el).tree();
                ((**(this_2 as *const *const Tree_vtable)).Accept)(
                    this_2,
                    this as *mut Visitor,
                    std::ptr::null_mut::<rt::c_void>(),
                );
            }
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn RemapQuantifier(this: *mut Self, id: i32) -> i32 {
        let map = optional_ZoneMap_i32_i32::__Cr_value_cdb01(&raw mut (*this).quantifier_id_remapping_);
        (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
            &map_i32_i32_less_i32_9142::try_emplace_i32(
                map as *mut map_i32_i32_less_i32_9142,
                &raw const id,
                &mut (map_i32_i32_less_i32_9142::size(map as *const map_i32_i32_less_i32_9142) as i32),
            )
            .first,
        ))
        .second
    }

    #[inline]
    pub unsafe fn RemapLookaround(this: *mut Self, id: i32) -> i32 {
        (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(
            &map_i32_i32_less_i32_9142::try_emplace_i32(
                &raw mut (*this).lookaround_id_remapping_.base,
                &raw const id,
                &mut (map_i32_i32_less_i32_9142::size(&raw const (*this).lookaround_id_remapping_.base) as i32),
            )
            .first,
        ))
        .second
    }
}

impl ExperimentalCompiler {
    /// Compile regexp into a bytecode program.  The regexp must be handlable by
    /// the experimental engine; see`CanBeHandled`.  The program is returned as a
    /// ZoneList backed by the same Zone that is used in the Tree argument.
    pub unsafe fn Compile(ret: *mut ZoneList<Instruction>, tree: *mut Tree, flags: Flags<i32>, zone: *mut Zone) {
        CompileVisitor::Compile(ret, tree, flags, zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExperimentalCompiler {
    pub _empty: u8,
}
