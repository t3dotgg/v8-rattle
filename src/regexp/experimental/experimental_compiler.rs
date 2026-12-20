// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/experimental/experimental-compiler.cc, src/regexp/experimental/experimental-compiler.h

use crate::lib::list::{ListBFEntry, ListLookaround};
use crate::lib::map::{MapI32I32PairZoneAllocator, __map_iterator};
use crate::lib::optional::OptionalI32ZoneMap;
use crate::lib::tree::TreeIteratorI32I32ValueType;
use crate::src::base::flags::{FlagsPropertyHandlerFlags, bitand_2};
use crate::src::base::logging::unreachable;
use crate::src::common::globals::MAX_INT;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::regexp::experimental::experimental_bytecode::{Instruction, InstructionOpcode};
use crate::src::regexp::regexp_ast::{
    Alternative, Assertion, AssertionType, Atom, BackReference, Capture, CharacterRange, ClassRanges,
    ClassSetExpression, ClassSetOperand, Disjunction, Empty, Group, Interval, Lookaround, LookaroundType, Quantifier,
    QuantifierType, StackLimiter, Text, TextElement, Tree, TreeVtable, Visitor,
};
use crate::src::regexp::regexp_flags::{Flag, is_global, is_sticky};
use crate::src::regexp::regexp_nodes::Node;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneLinkedList, ZoneMapLess};
use crate::src::zone::zone_list::ZoneList;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExperimentalCompiler {
    pub _empty: u8,
}

/// TODO(mbid, v8:10765): Currently the experimental engine doesn't support
/// UTF-16, but this shouldn't be too hard to implement.
pub const MAX_SUPPORTED_CODEPOINT: u32 = 0xFFFF;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanBeHandledVisitor {
    pub base: Visitor,
    /// See comment in `visit_quantifier`:
    pub replication_factor: i32,
    pub result: bool,
    pub flags: FlagsPropertyHandlerFlags,
}

impl CanBeHandledVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Visitor::destroy(this as *mut Visitor); }

    // Visitor to implement `ExperimentalRegExp::can_be_handled`.

    #[inline]
    pub unsafe fn check(tree: *mut Tree, flags: FlagsPropertyHandlerFlags, capture_count: i32) -> bool {
        if !Self::are_suitable_flags(flags) {
            return false;
        }
        let mut visitor = Self::new(flags);
        ((**(tree as *const *const TreeVtable)).accept)(
            tree,
            &raw mut visitor as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
        visitor.result
    }

    #[inline]
    pub unsafe fn new(flags: FlagsPropertyHandlerFlags) -> Self {
        let mut this = Self { base: Visitor::new(), replication_factor: 1, result: true, flags };
        this.base.vptr = &raw const CAN_BE_HANDLED_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn are_suitable_flags(flags: FlagsPropertyHandlerFlags) -> bool {
        // TODO(mbid, v8:10765): We should be able to support all flags in the
        // future.
        // We support Unicode iff kUnicode is among the supported flags.
        bitand_2::<Flag>(flags, ALLOWED_FLAGS.bitnot_3()).to_i32() == 0
    }
}

/// TODO(mbid, v8:10765): We should be able to support all flags in the
/// future.
pub const ALLOWED_FLAGS: FlagsPropertyHandlerFlags =
    FlagsPropertyHandlerFlags { mask: 109, _of: std::marker::PhantomData };

impl CanBeHandledVisitor {
    #[inline]
    pub unsafe fn visit_disjunction(this: *mut Self, node: *mut Disjunction, p2: *mut rt::c_void) -> *mut rt::c_void {
        let range = Disjunction::alternatives(node);
        for alt in rt::values(ZoneList::<*mut Tree>::begin(range), ZoneList::<*mut Tree>::end(range)) {
            ((**(alt as *const *const TreeVtable)).accept)(
                alt,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
            if !(*this).result {
                return std::ptr::null_mut::<rt::c_void>();
            }
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_alternative(this: *mut Self, node: *mut Alternative, p2: *mut rt::c_void) -> *mut rt::c_void {
        let range = Alternative::nodes(node);
        for child in rt::values(ZoneList::<*mut Tree>::begin(range), ZoneList::<*mut Tree>::end(range)) {
            ((**(child as *const *const TreeVtable)).accept)(
                child,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
            if !(*this).result {
                return std::ptr::null_mut::<rt::c_void>();
            }
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_class_ranges(this: *mut Self, node: *mut ClassRanges, p2: *mut rt::c_void) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_class_set_operand(
        this: *mut Self,
        node: *mut ClassSetOperand,
        p2: *mut rt::c_void,
    ) -> *mut rt::c_void {
        (*this).result = !ClassSetOperand::has_strings(node);
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_class_set_expression(
        this: *mut Self,
        node: *mut ClassSetExpression,
        p2: *mut rt::c_void,
    ) -> *mut rt::c_void {
        (*this).result = false;
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_assertion(this: *mut Self, node: *mut Assertion, p2: *mut rt::c_void) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_atom(this: *mut Self, node: *mut Atom, p2: *mut rt::c_void) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_text(this: *mut Self, node: *mut Text, p2: *mut rt::c_void) -> *mut rt::c_void {
        let range = Text::elements(node);
        for el in rt::each(ZoneList::<TextElement>::begin(range), ZoneList::<TextElement>::end(range)) {
            let object = (*el).tree();
            ((**(object as *const *const TreeVtable)).accept)(
                object,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
            if !(*this).result {
                return std::ptr::null_mut::<rt::c_void>();
            }
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_quantifier(this: *mut Self, node: *mut Quantifier, p2: *mut rt::c_void) -> *mut rt::c_void {
        // Finite but large values of `min()` and `max()` are bad for the
        // breadth-first engine because finite (optional) repetition is dealt with
        // by replicating the bytecode of the body of the quantifier.  The number
        // of replications grows exponentially in how deeply quantifiers are nested.
        // `replication_factor` keeps track of how often the current node will
        // have to be replicated in the generated bytecode, and we don't allow this
        // to exceed some small value.
        // First we rule out values for min and max that are too big even before
        // taking into account the ambient replication_factor.  This also guards
        // against overflows in `local_replication` or `replication_factor`.
        if Quantifier::min(node) > MAX_REPLICATION_FACTOR
            || (Quantifier::max(node) != Tree::INFINITY && Quantifier::max(node) > MAX_REPLICATION_FACTOR)
        {
            (*this).result = false;
            return std::ptr::null_mut::<rt::c_void>();
        }
        // Save the current replication factor so that it can be restored if we
        // return with `result == true`.
        let before_replication_factor = (*this).replication_factor;
        let local_replication: i32 = if Quantifier::max(node) == Tree::INFINITY {
            if Quantifier::min(node) > 0 && Quantifier::min_match(node) > 0 {
                // Quantifier can be reduced to a non nullable plus.
                Quantifier::min(node).max(1)
            } else {
                Quantifier::min(node).wrapping_add(1)
            }
        } else {
            Quantifier::max(node)
        };
        (*this).replication_factor = (*this).replication_factor.wrapping_mul(local_replication);
        if (*this).replication_factor > MAX_REPLICATION_FACTOR {
            (*this).result = false;
            return std::ptr::null_mut::<rt::c_void>();
        }
        match Quantifier::quantifier_type(node) {
            QuantifierType::GREEDY | QuantifierType::NON_GREEDY => {}
            QuantifierType::POSSESSIVE => {
                // TODO(mbid, v8:10765): It's not clear to me whether this can be
                // supported in breadth-first mode. Re2 doesn't support it.
                (*this).result = false;
                return std::ptr::null_mut::<rt::c_void>();
            }
        }
        let object = Quantifier::body(node);
        ((**(object as *const *const TreeVtable)).accept)(
            object,
            this as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
        (*this).replication_factor = before_replication_factor;
        std::ptr::null_mut::<rt::c_void>()
    }
}

/// Finite but large values of `min()` and `max()` are bad for the
/// breadth-first engine because finite (optional) repetition is dealt with
/// by replicating the bytecode of the body of the quantifier.  The number
/// of replications grows exponentially in how deeply quantifiers are nested.
/// `replication_factor` keeps track of how often the current node will
/// have to be replicated in the generated bytecode, and we don't allow this
/// to exceed some small value.
pub const MAX_REPLICATION_FACTOR: i32 = 16;

impl CanBeHandledVisitor {
    #[inline]
    pub unsafe fn visit_capture(this: *mut Self, node: *mut Capture, p2: *mut rt::c_void) -> *mut rt::c_void {
        let object = Capture::body(node);
        ((**(object as *const *const TreeVtable)).accept)(
            object,
            this as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_group(this: *mut Self, node: *mut Group, p2: *mut rt::c_void) -> *mut rt::c_void {
        if Self::flags(this).ne(Group::flags(node)) {
            // Flags that aren't supported by the experimental engine at all, are not
            // supported via modifiers either.
            // TODO(pthier): Currently the only flag supported in modifiers and in
            // the experimental engine is multi-line, which is already handled in the
            // parser. If more flags are supported either by the experimental engine
            // or in modifiers we need to add general support for modifiers to the
            // experimental engine.
            if !Self::are_suitable_flags(Group::flags(node)) {
                (*this).result = false;
                return std::ptr::null_mut::<rt::c_void>();
            }
        }
        let object = Group::body(node);
        ((**(object as *const *const TreeVtable)).accept)(
            object,
            this as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_lookaround(this: *mut Self, node: *mut Lookaround, p2: *mut rt::c_void) -> *mut rt::c_void {
        if is_global(Self::flags(this)) || is_sticky(Self::flags(this)) {
            (*this).result = false;
            return std::ptr::null_mut::<rt::c_void>();
        }
        // If `experimental_regexp_engine_capture_group_opt` is false, reject all
        // lookaheads or capturing lookbehinds.
        if !(*V8_FLAGS.p()).experimental_regexp_engine_capture_group_opt.to_bool()
            && (matches!(Lookaround::type_(node), LookaroundType::LOOKAHEAD) || Lookaround::capture_count(node) > 0)
        {
            (*this).result = false;
            return std::ptr::null_mut::<rt::c_void>();
        }
        let object = Lookaround::body(node);
        ((**(object as *const *const TreeVtable)).accept)(
            object,
            this as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_back_reference(
        this: *mut Self,
        node: *mut BackReference,
        p2: *mut rt::c_void,
    ) -> *mut rt::c_void {
        // This can't be implemented without backtracking.
        (*this).result = false;
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_empty(this: *mut Self, node: *mut Empty, p2: *mut rt::c_void) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> FlagsPropertyHandlerFlags { (*this).flags }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanBeHandledVisitorVtable {
    pub destroy: unsafe fn(*mut CanBeHandledVisitor),
    pub delete: unsafe fn(*mut CanBeHandledVisitor),
    pub visit_disjunction: unsafe fn(*mut CanBeHandledVisitor, *mut Disjunction, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_alternative: unsafe fn(*mut CanBeHandledVisitor, *mut Alternative, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_assertion: unsafe fn(*mut CanBeHandledVisitor, *mut Assertion, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_class_ranges: unsafe fn(*mut CanBeHandledVisitor, *mut ClassRanges, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_class_set_operand:
        unsafe fn(*mut CanBeHandledVisitor, *mut ClassSetOperand, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_class_set_expression:
        unsafe fn(*mut CanBeHandledVisitor, *mut ClassSetExpression, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_atom: unsafe fn(*mut CanBeHandledVisitor, *mut Atom, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_quantifier: unsafe fn(*mut CanBeHandledVisitor, *mut Quantifier, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_capture: unsafe fn(*mut CanBeHandledVisitor, *mut Capture, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_group: unsafe fn(*mut CanBeHandledVisitor, *mut Group, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_lookaround: unsafe fn(*mut CanBeHandledVisitor, *mut Lookaround, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_back_reference:
        unsafe fn(*mut CanBeHandledVisitor, *mut BackReference, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_empty: unsafe fn(*mut CanBeHandledVisitor, *mut Empty, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_text: unsafe fn(*mut CanBeHandledVisitor, *mut Text, *mut rt::c_void) -> *mut rt::c_void,
}

pub static CAN_BE_HANDLED_VISITOR_VTABLE: rt::Const<(rt::VTable<CanBeHandledVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CanBeHandledVisitorVtable {
            destroy: CanBeHandledVisitor::destroy,
            delete: |p0| unsafe {
                CanBeHandledVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_disjunction: CanBeHandledVisitor::visit_disjunction,
            visit_alternative: CanBeHandledVisitor::visit_alternative,
            visit_assertion: CanBeHandledVisitor::visit_assertion,
            visit_class_ranges: CanBeHandledVisitor::visit_class_ranges,
            visit_class_set_operand: CanBeHandledVisitor::visit_class_set_operand,
            visit_class_set_expression: CanBeHandledVisitor::visit_class_set_expression,
            visit_atom: CanBeHandledVisitor::visit_atom,
            visit_quantifier: CanBeHandledVisitor::visit_quantifier,
            visit_capture: CanBeHandledVisitor::visit_capture,
            visit_group: CanBeHandledVisitor::visit_group,
            visit_lookaround: CanBeHandledVisitor::visit_lookaround,
            visit_back_reference: CanBeHandledVisitor::visit_back_reference,
            visit_empty: CanBeHandledVisitor::visit_empty,
            visit_text: CanBeHandledVisitor::visit_text,
        },
    },));

impl ExperimentalCompiler {
    /// Checks whether a given Tree can be compiled into an experimental
    /// bytecode program.  This mostly amounts to the absence of back references,
    /// but see the definition.
    /// TODO(mbid,v8:10765): Currently more things are not handled, e.g. some
    /// quantifiers and unicode.
    pub unsafe fn can_be_handled(tree: *mut Tree, flags: FlagsPropertyHandlerFlags, capture_count: i32) -> bool {
        CanBeHandledVisitor::check(tree, flags, capture_count)
    }
}

/// A label in bytecode which starts with no known address. The address *must*
/// be bound with `Bind` before the label goes out of scope.
/// Implemented as a linked list through the `payload.pc` of FORK and JMP
/// instructions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Label {
    /// UNBOUND implies unbound_patch_list_begin.
    /// BOUND implies bound_index.
    pub state: LabelEnum,
    pub unbound_patch_list_begin: i32,
}

impl Label {
    #[inline(always)]
    pub unsafe fn bound_index(&self) -> *mut i32 { &raw const self.unbound_patch_list_begin as *mut i32 }
}

/// UNBOUND implies unbound_patch_list_begin.
/// BOUND implies bound_index.
pub type LabelEnum = u32;
impl Label {
    pub const UNBOUND: LabelEnum = 0;
    pub const BOUND: LabelEnum = 1;

    #[inline]
    pub unsafe fn new() -> Self { Self { state: Self::UNBOUND, unbound_patch_list_begin: -1 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAssembler {
    pub zone: *mut Zone,
    pub code: ZoneList<Instruction>,
}

impl BytecodeAssembler {
    /// TODO(mbid,v8:10765): Use some upper bound for code capacity computed from
    /// the `tree` size we're going to compile?
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone, code: ZoneList::<Instruction>::new(0, zone) } }

    #[inline]
    pub unsafe fn into_code(ret: *mut ZoneList<Instruction>, this: *mut Self) {
        ZoneList::<Instruction>::construct_move(ret, &raw mut (*this).code);
    }

    #[inline]
    pub unsafe fn accept(this: *mut Self) {
        ZoneList::<Instruction>::add(&raw mut (*this).code, &Instruction::accept(), (*this).zone);
    }

    #[inline]
    pub unsafe fn assertion(this: *mut Self, t: AssertionType) {
        ZoneList::<Instruction>::add(&raw mut (*this).code, &Instruction::assertion(t), (*this).zone);
    }

    #[inline]
    pub unsafe fn clear_register(this: *mut Self, register_index: i32) {
        ZoneList::<Instruction>::add(&raw mut (*this).code, &Instruction::clear_register(register_index), (*this).zone);
    }

    #[inline]
    pub unsafe fn consume_range(this: *mut Self, from: u16, to: u16) {
        ZoneList::<Instruction>::add(&raw mut (*this).code, &Instruction::consume_range(from, to), (*this).zone);
    }

    #[inline]
    pub unsafe fn consume_any_char(this: *mut Self) {
        ZoneList::<Instruction>::add(&raw mut (*this).code, &Instruction::consume_any_char(), (*this).zone);
    }

    #[inline]
    pub unsafe fn range_count(this: *mut Self, num_ranges: i32) {
        ZoneList::<Instruction>::add(&raw mut (*this).code, &Instruction::range_count(num_ranges), (*this).zone);
    }

    #[inline]
    pub unsafe fn fork(this: *mut Self, target: *mut Label) {
        Self::labelled_instr_impl(this, InstructionOpcode::FORK, target);
    }

    #[inline]
    pub unsafe fn jmp(this: *mut Self, target: *mut Label) {
        Self::labelled_instr_impl(this, InstructionOpcode::JMP, target);
    }

    #[inline]
    pub unsafe fn set_register_to_cp(this: *mut Self, register_index: i32) {
        ZoneList::<Instruction>::add(
            &raw mut (*this).code,
            &Instruction::set_register_to_cp(register_index),
            (*this).zone,
        );
    }

    #[inline]
    pub unsafe fn begin_loop(this: *mut Self) {
        ZoneList::<Instruction>::add(&raw mut (*this).code, &Instruction::begin_loop(), (*this).zone);
    }

    #[inline]
    pub unsafe fn end_loop(this: *mut Self) {
        ZoneList::<Instruction>::add(&raw mut (*this).code, &Instruction::end_loop(), (*this).zone);
    }

    #[inline]
    pub unsafe fn start_lookaround(this: *mut Self, lookaround_index: i32, is_positive: bool, type_: LookaroundType) {
        ZoneList::<Instruction>::add(
            &raw mut (*this).code,
            &Instruction::start_lookaround(lookaround_index, is_positive, type_),
            (*this).zone,
        );
    }

    #[inline]
    pub unsafe fn end_lookaround(this: *mut Self) {
        ZoneList::<Instruction>::add(&raw mut (*this).code, &Instruction::end_lookaround(), (*this).zone);
    }

    #[inline]
    pub unsafe fn write_lookaround_table(this: *mut Self, index: i32) {
        ZoneList::<Instruction>::add(&raw mut (*this).code, &Instruction::write_look_table(index), (*this).zone);
    }

    #[inline]
    pub unsafe fn read_lookaround_table(this: *mut Self, index: i32, is_positive: bool, type_: LookaroundType) {
        ZoneList::<Instruction>::add(
            &raw mut (*this).code,
            &Instruction::read_look_table(index, is_positive, type_),
            (*this).zone,
        );
    }

    #[inline]
    pub unsafe fn set_quantifier_to_clock(this: *mut Self, quantifier_id: i32) {
        ZoneList::<Instruction>::add(
            &raw mut (*this).code,
            &Instruction::set_quantifier_to_clock(quantifier_id),
            (*this).zone,
        );
    }

    #[inline]
    pub unsafe fn filter_quantifier(this: *mut Self, quantifier_id: i32) {
        ZoneList::<Instruction>::add(
            &raw mut (*this).code,
            &Instruction::filter_quantifier(quantifier_id),
            (*this).zone,
        );
    }

    #[inline]
    pub unsafe fn filter_group(this: *mut Self, group_id: i32) {
        ZoneList::<Instruction>::add(&raw mut (*this).code, &Instruction::filter_group(group_id), (*this).zone);
    }

    #[inline]
    pub unsafe fn filter_lookaround(this: *mut Self, lookaround_id: i32) {
        ZoneList::<Instruction>::add(
            &raw mut (*this).code,
            &Instruction::filter_lookaround(lookaround_id),
            (*this).zone,
        );
    }

    #[inline]
    pub unsafe fn filter_child(this: *mut Self, target: *mut Label) {
        Self::labelled_instr_impl(this, InstructionOpcode::FILTER_CHILD, target);
    }

    #[inline]
    pub unsafe fn bind(this: *mut Self, target: *mut Label) {
        let index = ZoneList::<Instruction>::length(&raw const (*this).code);
        while (*target).unbound_patch_list_begin != -1 {
            let inst = ZoneList::<Instruction>::index(&raw const (*this).code, (*target).unbound_patch_list_begin);
            (*target).unbound_patch_list_begin = *(*inst).payload.pc();
            *(*inst).payload.pc() = index;
        }
        (*target).state = Label::BOUND;
        *(*target).bound_index() = index;
    }

    #[inline]
    pub unsafe fn fail(this: *mut Self) {
        ZoneList::<Instruction>::add(&raw mut (*this).code, &Instruction::fail(), (*this).zone);
    }

    #[inline]
    pub unsafe fn labelled_instr_impl(this: *mut Self, op: InstructionOpcode, target: *mut Label) {
        let mut result = rt::room!(Instruction);
        result.opcode = op;
        if (*target).state == Label::BOUND {
            *result.payload.pc() = *(*target).bound_index();
        } else {
            let new_list_begin = ZoneList::<Instruction>::length(&raw const (*this).code);
            *result.payload.pc() = (*target).unbound_patch_list_begin;
            (*target).unbound_patch_list_begin = new_list_begin;
        }
        ZoneList::<Instruction>::add(&raw mut (*this).code, &raw const result, (*this).zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilterGroupsCompileVisitor {
    pub base: Visitor,
    pub zone: *mut Zone,
    pub assembler: *mut BytecodeAssembler,
    pub nodes: ZoneLinkedList<BFEntry>,
    /// Whether we can compile a node or we should add it to `nodes`. This is
    /// set to true after popping an element from the queue, and false after
    /// having compiled one.
    pub can_compile_node: bool,
    pub quantifier_id_remapping: *const ZoneMapLess<i32, i32>,
    /// The lookarounds ids are remapped to be contiguous. This may not already be
    /// the case, since parts of the AST may be optimized out during parsing.
    pub lookaround_id_remapping: *const ZoneMapLess<i32, i32>,
}

impl FilterGroupsCompileVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneLinkedList::<BFEntry>::destroy_bf_entry(&raw mut (*this).nodes);
        Visitor::destroy(this as *mut Visitor);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BFEntry {
    pub label: Label,
    pub node: *mut Tree,
}

impl BFEntry {
    #[inline]
    pub unsafe fn new(node: *mut Tree) -> Self { Self { label: Label::new(), node } }
}

impl FilterGroupsCompileVisitor {
    #[inline]
    pub unsafe fn compile_filter(
        zone: *mut Zone,
        tree: *mut Tree,
        assembler: *mut BytecodeAssembler,
        quantifier_id_remapping: *const ZoneMapLess<i32, i32>,
        lookaround_id_remapping: *const ZoneMapLess<i32, i32>,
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

        rt::object!(visitor = Self::construct(assembler, zone, quantifier_id_remapping, lookaround_id_remapping));
        ((**(tree as *const *const TreeVtable)).accept)(
            tree,
            visitor as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
        while !ListBFEntry::empty(&raw const (*visitor).nodes.base) {
            let entry = ListBFEntry::front(&raw mut (*visitor).nodes.base);
            BytecodeAssembler::bind((*visitor).assembler, &raw mut (*entry).label);
            (*visitor).can_compile_node = true;
            ((**((*entry).node as *const *const TreeVtable)).accept)(
                (*entry).node,
                visitor as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
            ListBFEntry::pop_front(&raw mut (*visitor).nodes.base);
        }
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        assembler: *mut BytecodeAssembler,
        zone: *mut Zone,
        quantifier_id_remapping: *const ZoneMapLess<i32, i32>,
        lookaround_id_remapping: *const ZoneMapLess<i32, i32>,
    ) {
        *(this as *mut Visitor) = Visitor::new();
        (*this).base.vptr = &raw const FILTER_GROUPS_COMPILE_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).zone = zone;
        (*this).assembler = assembler;
        ZoneLinkedList::<BFEntry>::construct(&raw mut (*this).nodes, (*this).zone);
        (*this).can_compile_node = false;
        (*this).quantifier_id_remapping = quantifier_id_remapping;
        (*this).lookaround_id_remapping = lookaround_id_remapping;
    }

    #[inline]
    pub unsafe fn visit_disjunction(this: *mut Self, node: *mut Disjunction, p2: *mut rt::c_void) -> *mut rt::c_void {
        let range = Disjunction::alternatives(node);
        for alt in rt::values(ZoneList::<*mut Tree>::begin(range), ZoneList::<*mut Tree>::end(range)) {
            ((**(alt as *const *const TreeVtable)).accept)(
                alt,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_alternative(this: *mut Self, node: *mut Alternative, p2: *mut rt::c_void) -> *mut rt::c_void {
        let range = Alternative::nodes(node);
        for alt in rt::values(ZoneList::<*mut Tree>::begin(range), ZoneList::<*mut Tree>::end(range)) {
            ((**(alt as *const *const TreeVtable)).accept)(
                alt,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_class_ranges(this: *mut Self, node: *mut ClassRanges, p2: *mut rt::c_void) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_class_set_operand(
        this: *mut Self,
        node: *mut ClassSetOperand,
        p2: *mut rt::c_void,
    ) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_class_set_expression(
        this: *mut Self,
        node: *mut ClassSetExpression,
        p2: *mut rt::c_void,
    ) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_assertion(this: *mut Self, node: *mut Assertion, p2: *mut rt::c_void) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_atom(this: *mut Self, node: *mut Atom, p2: *mut rt::c_void) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_text(this: *mut Self, node: *mut Text, p2: *mut rt::c_void) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_quantifier(this: *mut Self, mut node: *mut Quantifier, p2: *mut rt::c_void) -> *mut rt::c_void {
        if Quantifier::max(node) == 0 {
            return std::ptr::null_mut::<rt::c_void>();
        }
        if (*this).can_compile_node {
            BytecodeAssembler::filter_quantifier(
                (*this).assembler,
                *MapI32I32PairZoneAllocator::at(
                    (*this).quantifier_id_remapping as *const MapI32I32PairZoneAllocator,
                    &Quantifier::index(node),
                ),
            );
            (*this).can_compile_node = false;
            let object = Quantifier::body(node);
            ((**(object as *const *const TreeVtable)).accept)(
                object,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
        } else {
            // TODO(v8:10765): Handle stack overflow instead of passing unlimited max
            // depth here and below.
            if Quantifier::capture_registers(node, &mut StackLimiter::new(MAX_INT)).is_empty() {
                return std::ptr::null_mut::<rt::c_void>();
            }
            ListBFEntry::emplace_back::<*mut Quantifier, *mut *mut Quantifier>(
                &raw mut (*this).nodes.base,
                &raw mut node,
            );
            BytecodeAssembler::filter_child(
                (*this).assembler,
                &raw mut (*ListBFEntry::back(&raw mut (*this).nodes.base)).label,
            );
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_capture(this: *mut Self, mut node: *mut Capture, p2: *mut rt::c_void) -> *mut rt::c_void {
        if (*this).can_compile_node {
            BytecodeAssembler::filter_group((*this).assembler, Capture::index(node));
            (*this).can_compile_node = false;
            let object = Capture::body(node);
            ((**(object as *const *const TreeVtable)).accept)(
                object,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
        } else {
            ListBFEntry::emplace_back::<*mut Capture, *mut *mut Capture>(&raw mut (*this).nodes.base, &raw mut node);
            BytecodeAssembler::filter_child(
                (*this).assembler,
                &raw mut (*ListBFEntry::back(&raw mut (*this).nodes.base)).label,
            );
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_group(this: *mut Self, node: *mut Group, p2: *mut rt::c_void) -> *mut rt::c_void {
        let object = Group::body(node);
        ((**(object as *const *const TreeVtable)).accept)(
            object,
            this as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_lookaround(this: *mut Self, mut node: *mut Lookaround, p2: *mut rt::c_void) -> *mut rt::c_void {
        if (*this).can_compile_node {
            BytecodeAssembler::filter_lookaround(
                (*this).assembler,
                *MapI32I32PairZoneAllocator::at(
                    (*this).lookaround_id_remapping as *const MapI32I32PairZoneAllocator,
                    &Lookaround::index(node),
                ),
            );
            (*this).can_compile_node = false;
            let object = Lookaround::body(node);
            ((**(object as *const *const TreeVtable)).accept)(
                object,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
        } else {
            if Lookaround::capture_registers(node, &mut StackLimiter::new(MAX_INT)).is_empty() {
                return std::ptr::null_mut::<rt::c_void>();
            }
            ListBFEntry::emplace_back::<*mut Lookaround, *mut *mut Lookaround>(
                &raw mut (*this).nodes.base,
                &raw mut node,
            );
            BytecodeAssembler::filter_child(
                (*this).assembler,
                &raw mut (*ListBFEntry::back(&raw mut (*this).nodes.base)).label,
            );
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_back_reference(
        this: *mut Self,
        node: *mut BackReference,
        p2: *mut rt::c_void,
    ) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_empty(this: *mut Self, node: *mut Empty, p2: *mut rt::c_void) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilterGroupsCompileVisitorVtable {
    pub destroy: unsafe fn(*mut FilterGroupsCompileVisitor),
    pub delete: unsafe fn(*mut FilterGroupsCompileVisitor),
    pub visit_disjunction:
        unsafe fn(*mut FilterGroupsCompileVisitor, *mut Disjunction, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_alternative:
        unsafe fn(*mut FilterGroupsCompileVisitor, *mut Alternative, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_assertion: unsafe fn(*mut FilterGroupsCompileVisitor, *mut Assertion, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_class_ranges:
        unsafe fn(*mut FilterGroupsCompileVisitor, *mut ClassRanges, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_class_set_operand:
        unsafe fn(*mut FilterGroupsCompileVisitor, *mut ClassSetOperand, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_class_set_expression:
        unsafe fn(*mut FilterGroupsCompileVisitor, *mut ClassSetExpression, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_atom: unsafe fn(*mut FilterGroupsCompileVisitor, *mut Atom, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_quantifier:
        unsafe fn(*mut FilterGroupsCompileVisitor, *mut Quantifier, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_capture: unsafe fn(*mut FilterGroupsCompileVisitor, *mut Capture, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_group: unsafe fn(*mut FilterGroupsCompileVisitor, *mut Group, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_lookaround:
        unsafe fn(*mut FilterGroupsCompileVisitor, *mut Lookaround, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_back_reference:
        unsafe fn(*mut FilterGroupsCompileVisitor, *mut BackReference, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_empty: unsafe fn(*mut FilterGroupsCompileVisitor, *mut Empty, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_text: unsafe fn(*mut FilterGroupsCompileVisitor, *mut Text, *mut rt::c_void) -> *mut rt::c_void,
}

impl rt::Destroy for FilterGroupsCompileVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut FilterGroupsCompileVisitor) { FilterGroupsCompileVisitor::destroy(this) }
}

pub static FILTER_GROUPS_COMPILE_VISITOR_VTABLE: rt::Const<(rt::VTable<FilterGroupsCompileVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FilterGroupsCompileVisitorVtable {
            destroy: FilterGroupsCompileVisitor::destroy,
            delete: |p0| unsafe {
                FilterGroupsCompileVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_disjunction: FilterGroupsCompileVisitor::visit_disjunction,
            visit_alternative: FilterGroupsCompileVisitor::visit_alternative,
            visit_assertion: FilterGroupsCompileVisitor::visit_assertion,
            visit_class_ranges: FilterGroupsCompileVisitor::visit_class_ranges,
            visit_class_set_operand: FilterGroupsCompileVisitor::visit_class_set_operand,
            visit_class_set_expression: FilterGroupsCompileVisitor::visit_class_set_expression,
            visit_atom: FilterGroupsCompileVisitor::visit_atom,
            visit_quantifier: FilterGroupsCompileVisitor::visit_quantifier,
            visit_capture: FilterGroupsCompileVisitor::visit_capture,
            visit_group: FilterGroupsCompileVisitor::visit_group,
            visit_lookaround: FilterGroupsCompileVisitor::visit_lookaround,
            visit_back_reference: FilterGroupsCompileVisitor::visit_back_reference,
            visit_empty: FilterGroupsCompileVisitor::visit_empty,
            visit_text: FilterGroupsCompileVisitor::visit_text,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileVisitor {
    pub base: Visitor,
    pub zone: *mut Zone,
    /// Stores the AST of the lookbehinds encountered in a queue. They are compiled
    /// after the main expression, in breadth-first order.
    pub lookarounds: ZoneLinkedList<*mut Lookaround>,
    pub quantifier_id_remapping: OptionalI32ZoneMap,
    pub lookaround_id_remapping: ZoneMapLess<i32, i32>,
    pub assembler: BytecodeAssembler,
    pub reverse: bool,
    /// Do not produce `SET_REGISTER_TO_CP` instructions. Used when compiling
    /// the lookarounds' matching automata, since the capture results will be never
    /// be used.
    pub ignore_captures: bool,
    /// Indicates whether the encountered lookarounds should be pushed into the
    /// queue. Set when compiling the lookarounds' capturing automata, as the
    /// children lookarounds where already pushed while compiling the matching
    /// automata.
    pub ignore_lookarounds: bool,
}

impl CompileVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const COMPILE_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        ZoneMapLess::<i32, i32>::destroy(&raw mut (*this).lookaround_id_remapping);
        OptionalI32ZoneMap::destroy(&raw mut (*this).quantifier_id_remapping);
        ZoneLinkedList::<*mut Lookaround>::destroy(&raw mut (*this).lookarounds);
        Visitor::destroy(this as *mut Visitor);
    }

    #[inline]
    pub unsafe fn compile(
        ret: *mut ZoneList<Instruction>,
        tree: *mut Tree,
        flags: FlagsPropertyHandlerFlags,
        zone: *mut Zone,
    ) {
        rt::object!(compiler = Self::construct(zone));
        if !is_sticky(flags)
            && !((**(tree as *const *const TreeVtable)).is_certainly_anchored_at_start)(tree, Node::RECURSION_BUDGET)
        {
            // The match is not anchored, i.e. may start at any input position, so we
            // emit a preamble corresponding to /.*?/.  This skips an arbitrary
            // prefix in the input non-greedily.
            Self::compile_non_greedy_star::<CompileVisitorCompileClosure>(
                compiler,
                &mut CompileVisitorCompileClosure { compiler },
            );
        }
        BytecodeAssembler::set_register_to_cp(&raw mut (*compiler).assembler, 0);
        ((**(tree as *const *const TreeVtable)).accept)(
            tree,
            compiler as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
        BytecodeAssembler::set_register_to_cp(&raw mut (*compiler).assembler, 1);
        BytecodeAssembler::accept(&raw mut (*compiler).assembler);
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
        while !ListLookaround::empty(&raw const (*compiler).lookarounds.base) {
            let node = *ListLookaround::front(&raw mut (*compiler).lookarounds.base);
            Self::compile_lookaround(compiler, node);
            ListLookaround::pop_front(&raw mut (*compiler).lookarounds.base);
        }
        if (*V8_FLAGS.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
            FilterGroupsCompileVisitor::compile_filter(
                zone,
                tree,
                &raw mut (*compiler).assembler,
                OptionalI32ZoneMap::value_mut(&raw mut (*compiler).quantifier_id_remapping),
                &raw const (*compiler).lookaround_id_remapping,
            );
        }
        BytecodeAssembler::into_code(ret, &raw mut (*compiler).assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileVisitorCompileClosure {
    pub compiler: *mut CompileVisitor,
}

impl CompileVisitorCompileClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeAssembler::consume_any_char(&raw mut (*(*this).compiler).assembler);
    }
}

impl CompileVisitor {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        *(this as *mut Visitor) = Visitor::new();
        (*this).base.vptr = &raw const COMPILE_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).zone = zone;
        ZoneLinkedList::<*mut Lookaround>::construct(&raw mut (*this).lookarounds, zone);
        OptionalI32ZoneMap::construct_move_optional_move(
            &raw mut (*this).quantifier_id_remapping,
            &mut rt::scoped(OptionalI32ZoneMap::new()).0,
        );
        ZoneMapLess::<i32, i32>::construct(&raw mut (*this).lookaround_id_remapping, zone);
        (*this).assembler = BytecodeAssembler::new(zone);
        (*this).reverse = false;
        (*this).ignore_captures = false;
        (*this).ignore_lookarounds = false;
        if (*V8_FLAGS.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
            OptionalI32ZoneMap::emplace_zone(&raw mut (*this).quantifier_id_remapping, &raw mut (*this).zone);
        }
    }

    /// Generate all the instructions to match and capture a lookaround.
    #[inline]
    pub unsafe fn compile_lookaround(this: *mut Self, lookaround: *mut Lookaround) {
        // Generate the first section, reversed in the case of a lookahead.
        BytecodeAssembler::start_lookaround(
            &raw mut (*this).assembler,
            Self::remap_lookaround(this, Lookaround::index(lookaround)),
            Lookaround::is_positive(lookaround),
            Lookaround::type_(lookaround),
        );
        // If the lookaround is not anchored, we add a /.*?/ at its start, such
        // that the resulting automaton will run over the whole input.
        if (matches!(Lookaround::type_(lookaround), LookaroundType::LOOKAHEAD)
            && !{
                let object = Lookaround::body(lookaround);
                ((**(object as *const *const TreeVtable)).is_certainly_anchored_at_end)(object, Node::RECURSION_BUDGET)
            })
            || (matches!(Lookaround::type_(lookaround), LookaroundType::LOOKBEHIND)
                && !{
                    let object = Lookaround::body(lookaround);
                    ((**(object as *const *const TreeVtable)).is_certainly_anchored_at_start)(
                        object,
                        Node::RECURSION_BUDGET,
                    )
                })
        {
            Self::compile_non_greedy_star::<CompileLookaroundClosure>(
                this,
                &mut CompileLookaroundClosure { this_: this },
            );
        }
        (*this).reverse = matches!(Lookaround::type_(lookaround), LookaroundType::LOOKAHEAD);
        (*this).ignore_captures = true;
        let object = Lookaround::body(lookaround);
        ((**(object as *const *const TreeVtable)).accept)(
            object,
            this as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
        (*this).ignore_captures = false;
        BytecodeAssembler::write_lookaround_table(
            &raw mut (*this).assembler,
            Self::remap_lookaround(this, Lookaround::index(lookaround)),
        );
        // Generate the second sections, reversed in the case of a lookbehind.
        if Lookaround::capture_count(lookaround) > 0 && Lookaround::is_positive(lookaround) {
            (*this).reverse = matches!(Lookaround::type_(lookaround), LookaroundType::LOOKBEHIND);
            (*this).ignore_lookarounds = true;
            let object_2 = Lookaround::body(lookaround);
            ((**(object_2 as *const *const TreeVtable)).accept)(
                object_2,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
            (*this).ignore_lookarounds = false;
        }
        BytecodeAssembler::end_lookaround(&raw mut (*this).assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileLookaroundClosure {
    pub this_: *mut CompileVisitor,
}

impl CompileLookaroundClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { BytecodeAssembler::consume_any_char(&raw mut (*(*this).this_).assembler); }
}

impl CompileVisitor {
    /// Generate a disjunction of code fragments compiled by a function
    /// `alt_gen`. `alt_gen` is called repeatedly with argument `int i = 0, 1,
    /// ..., alt_num - 1` and should build code corresponding to the ith
    /// alternative.
    #[inline]
    pub unsafe fn compile_disjunction(this: *mut Self, alt_num: i32, gen_alt: *mut VisitDisjunctionClosure) {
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
            BytecodeAssembler::fail(&raw mut (*this).assembler);
            return;
        }
        let mut end = Label::new();
        let mut i: i32 = 0;
        while i != alt_num.wrapping_sub(1) {
            let mut tail = Label::new();
            BytecodeAssembler::fork(&raw mut (*this).assembler, &raw mut tail);
            VisitDisjunctionClosure::call(gen_alt, i);
            BytecodeAssembler::jmp(&raw mut (*this).assembler, &raw mut end);
            BytecodeAssembler::bind(&raw mut (*this).assembler, &raw mut tail);
            i = i.wrapping_add(1);
        }
        VisitDisjunctionClosure::call(gen_alt, alt_num.wrapping_sub(1));
        BytecodeAssembler::bind(&raw mut (*this).assembler, &raw mut end);
    }

    #[inline]
    pub unsafe fn visit_disjunction(this: *mut Self, node: *mut Disjunction, p2: *mut rt::c_void) -> *mut rt::c_void {
        let alts = Disjunction::alternatives(node);
        Self::compile_disjunction(
            this,
            ZoneList::<*mut Tree>::length(alts),
            &mut VisitDisjunctionClosure { alts, this_: this },
        );
        std::ptr::null_mut::<rt::c_void>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitDisjunctionClosure {
    pub alts: *mut ZoneList<*mut Tree>,
    pub this_: *mut CompileVisitor,
}

impl VisitDisjunctionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: i32) {
        let object = *ZoneList::<*mut Tree>::index((*this).alts, i);
        ((**(object as *const *const TreeVtable)).accept)(
            object,
            (*this).this_ as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

impl CompileVisitor {
    #[inline]
    pub unsafe fn visit_alternative(this: *mut Self, node: *mut Alternative, p2: *mut rt::c_void) -> *mut rt::c_void {
        if (*this).reverse {
            let children = Alternative::nodes(node);
            let mut i = ZoneList::<*mut Tree>::length(children).wrapping_sub(1);
            while i >= 0 {
                let object = *ZoneList::<*mut Tree>::at(children, i);
                ((**(object as *const *const TreeVtable)).accept)(
                    object,
                    this as *mut Visitor,
                    std::ptr::null_mut::<rt::c_void>(),
                );
                i -= 1;
            }
        } else {
            let range = Alternative::nodes(node);
            for child in rt::values(ZoneList::<*mut Tree>::begin(range), ZoneList::<*mut Tree>::end(range)) {
                ((**(child as *const *const TreeVtable)).accept)(
                    child,
                    this as *mut Visitor,
                    std::ptr::null_mut::<rt::c_void>(),
                );
            }
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_assertion(this: *mut Self, node: *mut Assertion, p2: *mut rt::c_void) -> *mut rt::c_void {
        BytecodeAssembler::assertion(&raw mut (*this).assembler, Assertion::assertion_type(node));
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn compile_character_ranges(this: *mut Self, mut ranges: *mut ZoneList<CharacterRange>, negated: bool) {
        // A character class is compiled as disjoint character ranges.
        // A single range is represented by a single `CONSUME_RANGE` instruction.
        // Disjoint ranges are represented by a `RANGE_COUNT` instruction followed
        // by `CONSUME_RANGE` instructions.
        CharacterRange::canonicalize(ranges);
        if negated {
            // The complement of a disjoint, non-adjacent (i.e. `canonicalize`d)
            // union of k intervals is a union of at most k + 1 intervals.
            let negated_ranges = Zone::make::<ZoneList<CharacterRange>>(
                (*this).zone,
                ZoneList::<CharacterRange>::new(
                    ZoneList::<CharacterRange>::length(ranges).wrapping_add(1),
                    (*this).zone,
                ),
            );
            CharacterRange::negate(ranges, negated_ranges, (*this).zone);
            ranges = negated_ranges;
        }
        if ZoneList::<CharacterRange>::length(ranges) == 0 {
            BytecodeAssembler::fail(&raw mut (*this).assembler);
            return;
        }
        if ZoneList::<CharacterRange>::length(ranges) > 1 {
            // In the case of a multiple ranges, we need a RANGE_COUNT instruction.
            BytecodeAssembler::range_count(&raw mut (*this).assembler, ZoneList::<CharacterRange>::length(ranges));
        }
        let mut i: i32 = 0;
        while i < ZoneList::<CharacterRange>::length(ranges) {
            // We don't support utf16 for now, so only ranges that can be specified
            // by (complements of) ranges with base::uc16 bounds.
            const { assert!(MAX_SUPPORTED_CODEPOINT <= u16::MAX as u32) };
            let from = (*ZoneList::<CharacterRange>::index(ranges, i)).from();
            let to = (*ZoneList::<CharacterRange>::index(ranges, i)).to();
            // Special case for [^\x00-\uFFFF]: This will create a from value outside
            // the supported codepoint range even in non-unicode mode. Since we can't
            // match any character for this pattern in non-unicode mode, we fail.
            if from > MAX_SUPPORTED_CODEPOINT && to > MAX_SUPPORTED_CODEPOINT {
                BytecodeAssembler::fail(&raw mut (*this).assembler);
                return;
            }
            let from_uc16 = from as u16;
            let to_uc16 = to.min(MAX_SUPPORTED_CODEPOINT) as u16;
            BytecodeAssembler::consume_range(&raw mut (*this).assembler, from_uc16, to_uc16);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn visit_class_ranges(this: *mut Self, node: *mut ClassRanges, p2: *mut rt::c_void) -> *mut rt::c_void {
        Self::compile_character_ranges(this, ClassRanges::ranges(node, (*this).zone), ClassRanges::is_negated(node));
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_class_set_operand(
        this: *mut Self,
        node: *mut ClassSetOperand,
        p2: *mut rt::c_void,
    ) -> *mut rt::c_void {
        // TODO(v8:11935): Support strings.
        Self::compile_character_ranges(this, ClassSetOperand::ranges(node), false);
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_class_set_expression(
        this: *mut Self,
        node: *mut ClassSetExpression,
        p2: *mut rt::c_void,
    ) -> *mut rt::c_void {
        // TODO(v8:11935): Add support.
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_atom(this: *mut Self, node: *mut Atom, p2: *mut rt::c_void) -> *mut rt::c_void {
        if (*this).reverse {
            let data = Atom::data(node);
            let mut i = data.length().wrapping_sub(1);
            while i >= 0 {
                BytecodeAssembler::consume_range(
                    &raw mut (*this).assembler,
                    *data.at(i as usize),
                    *data.at(i as usize),
                );
                i -= 1;
            }
        } else {
            let range = Atom::data(node);
            for c in rt::values(range.begin(), range.end()) {
                BytecodeAssembler::consume_range(&raw mut (*this).assembler, c, c);
            }
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn clear_registers(this: *mut Self, indices: Interval) {
        if indices.is_empty() {
            return;
        }
        let mut i = indices.from();
        while i <= indices.to() {
            // It suffices to clear the register containing the `begin` of a capture
            // because this indicates that the capture is undefined, regardless of
            // the value in the `end` register.
            BytecodeAssembler::clear_register(&raw mut (*this).assembler, i);
            i = i.wrapping_add(2);
        }
    }

    /// Emit bytecode corresponding to /<emit_body>*/.
    #[inline]
    pub unsafe fn compile_greedy_star(this: *mut Self, emit_body: *mut VisitQuantifierClosure) {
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
        BytecodeAssembler::bind(&raw mut (*this).assembler, &raw mut begin);
        BytecodeAssembler::fork(&raw mut (*this).assembler, &raw mut end);
        BytecodeAssembler::begin_loop(&raw mut (*this).assembler);
        VisitQuantifierClosure::call(emit_body);
        BytecodeAssembler::end_loop(&raw mut (*this).assembler);
        BytecodeAssembler::jmp(&raw mut (*this).assembler, &raw mut begin);
        BytecodeAssembler::bind(&raw mut (*this).assembler, &raw mut end);
    }

    /// Emit bytecode corresponding to /<emit_body>*?/.
    #[inline]
    pub unsafe fn compile_non_greedy_star<T: Copy>(this: *mut Self, emit_body: *mut T)
    where
        T: Call,
    {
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
        BytecodeAssembler::fork(&raw mut (*this).assembler, &raw mut body);
        BytecodeAssembler::jmp(&raw mut (*this).assembler, &raw mut end);
        BytecodeAssembler::bind(&raw mut (*this).assembler, &raw mut body);
        BytecodeAssembler::begin_loop(&raw mut (*this).assembler);
        <T as Call>::call(emit_body);
        BytecodeAssembler::end_loop(&raw mut (*this).assembler);
        BytecodeAssembler::fork(&raw mut (*this).assembler, &raw mut body);
        BytecodeAssembler::bind(&raw mut (*this).assembler, &raw mut end);
    }

    /// Emit bytecode corresponding to /<emit_body>{0, max_repetition_num}/.
    #[inline]
    pub unsafe fn compile_greedy_repetition(
        this: *mut Self,
        emit_body: *mut VisitQuantifierClosure,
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
            BytecodeAssembler::fork(&raw mut (*this).assembler, &raw mut end);
            BytecodeAssembler::begin_loop(&raw mut (*this).assembler);
            VisitQuantifierClosure::call(emit_body);
            BytecodeAssembler::end_loop(&raw mut (*this).assembler);
            i = i.wrapping_add(1);
        }
        BytecodeAssembler::bind(&raw mut (*this).assembler, &raw mut end);
    }

    /// Emit bytecode corresponding to /<emit_body>{0, max_repetition_num}?/.
    #[inline]
    pub unsafe fn compile_non_greedy_repetition(
        this: *mut Self,
        emit_body: *mut VisitQuantifierClosure,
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
            BytecodeAssembler::fork(&raw mut (*this).assembler, &raw mut body);
            BytecodeAssembler::jmp(&raw mut (*this).assembler, &raw mut end);
            BytecodeAssembler::bind(&raw mut (*this).assembler, &raw mut body);
            BytecodeAssembler::begin_loop(&raw mut (*this).assembler);
            VisitQuantifierClosure::call(emit_body);
            BytecodeAssembler::end_loop(&raw mut (*this).assembler);
            i = i.wrapping_add(1);
        }
        BytecodeAssembler::bind(&raw mut (*this).assembler, &raw mut end);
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
    pub unsafe fn compile_non_nullable_greedy_plus(this: *mut Self, emit_body: *mut VisitQuantifierClosure) {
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
        BytecodeAssembler::bind(&raw mut (*this).assembler, &raw mut begin);
        VisitQuantifierClosure::call(emit_body);
        BytecodeAssembler::fork(&raw mut (*this).assembler, &raw mut end);
        BytecodeAssembler::jmp(&raw mut (*this).assembler, &raw mut begin);
        BytecodeAssembler::bind(&raw mut (*this).assembler, &raw mut end);
    }

    /// Emit bytecode corresponding to /<emit_body>+?/, with <emit_body> not
    /// nullable.
    #[inline]
    pub unsafe fn compile_non_nullable_non_greedy_plus(this: *mut Self, emit_body: *mut VisitQuantifierClosure) {
        // This is compiled into
        //
        //   begin:
        //     <body>
        //
        //     FORK begin
        //     ...
        let mut begin = Label::new();
        BytecodeAssembler::bind(&raw mut (*this).assembler, &raw mut begin);
        VisitQuantifierClosure::call(emit_body);
        BytecodeAssembler::fork(&raw mut (*this).assembler, &raw mut begin);
    }

    #[inline]
    pub unsafe fn visit_quantifier(this: *mut Self, mut node: *mut Quantifier, p2: *mut rt::c_void) -> *mut rt::c_void {
        // If the quantifier must match nothing, we do not produce its body, but
        // still need the `SET_QUANTIFIER_TO_CLOCK` for the Nfa to be able to
        // correctly determine the number of quantifiers.
        if (*V8_FLAGS.p()).experimental_regexp_engine_capture_group_opt.to_bool() && Quantifier::max(node) == 0 {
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
        let object = Quantifier::body(node);
        let mut body_registers: Interval =
            ((**(object as *const *const TreeVtable)).capture_registers)(object, &mut StackLimiter::new(MAX_INT));
        let mut emit_body =
            VisitQuantifierClosure { this_: this, node: &raw mut node, body_registers: &raw mut body_registers };
        let can_be_reduced_to_non_nullable_plus =
            Quantifier::min(node) > 0 && Quantifier::max(node) == Tree::INFINITY && Quantifier::min_match(node) > 0;
        if can_be_reduced_to_non_nullable_plus {
            // Compile <body>+ with an optimization allowing linear sized bytecode in
            // the case of nested pluses. Repetitions with infinite upperbound like
            // <body>{n,}, with n != 0, are compiled into <body>{n-1}<body+>, avoiding
            // one repetition, compared to <body>{n}<body>*.

            // Compile the mandatory repetitions. We repeat `min() - 1` times, such
            // that the last repetition, compiled later, can be reused in a loop.
            let mut i: i32 = 0;
            while i < Quantifier::min(node).wrapping_sub(1) {
                VisitQuantifierClosure::call(&raw const emit_body);
                i += 1;
            }
            // Compile the optional repetitions, using an optimized plus when
            // possible.
            match Quantifier::quantifier_type(node) {
                QuantifierType::POSSESSIVE => {
                    unreachable!();
                }
                QuantifierType::GREEDY => {
                    // Compile both last mandatory repetition and optional ones.
                    Self::compile_non_nullable_greedy_plus(this, &raw mut emit_body);
                }
                QuantifierType::NON_GREEDY => {
                    // Compile both last mandatory repetition and optional ones.
                    Self::compile_non_nullable_non_greedy_plus(this, &raw mut emit_body);
                }
            }
        } else {
            // Compile <body>+ into <body><body>*, and <body>{n,}, with n != 0, into
            // <body>{n}<body>*.

            // Compile the first `min()` repetitions.
            let mut i: i32 = 0;
            while i < Quantifier::min(node) {
                VisitQuantifierClosure::call(&raw const emit_body);
                i += 1;
            }
            // Compile the optional repetitions, using stars or repetitions.
            match Quantifier::quantifier_type(node) {
                QuantifierType::POSSESSIVE => {
                    unreachable!();
                }
                QuantifierType::GREEDY => {
                    if Quantifier::max(node) == Tree::INFINITY {
                        Self::compile_greedy_star(this, &raw mut emit_body);
                    } else {
                        Self::compile_greedy_repetition(
                            this,
                            &raw mut emit_body,
                            Quantifier::max(node).wrapping_sub(Quantifier::min(node)),
                        );
                    }
                }
                QuantifierType::NON_GREEDY => {
                    if Quantifier::max(node) == Tree::INFINITY {
                        Self::compile_non_greedy_star::<VisitQuantifierClosure>(this, &raw mut emit_body);
                    } else {
                        Self::compile_non_greedy_repetition(
                            this,
                            &raw mut emit_body,
                            Quantifier::max(node).wrapping_sub(Quantifier::min(node)),
                        );
                    }
                }
            }
        }
        std::ptr::null_mut::<rt::c_void>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitQuantifierClosure {
    pub this_: *mut CompileVisitor,
    pub node: *mut *mut Quantifier,
    pub body_registers: *mut Interval,
}

impl VisitQuantifierClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if (*V8_FLAGS.p()).experimental_regexp_engine_capture_group_opt.to_bool() {
            BytecodeAssembler::set_quantifier_to_clock(
                &raw mut (*(*this).this_).assembler,
                CompileVisitor::remap_quantifier((*this).this_, Quantifier::index(*(*this).node)),
            );
        } else {
            CompileVisitor::clear_registers((*this).this_, *(*this).body_registers);
        }
        let object = Quantifier::body(*(*this).node);
        ((**(object as *const *const TreeVtable)).accept)(
            object,
            (*this).this_ as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

impl CompileVisitor {
    #[inline]
    pub unsafe fn visit_capture(this: *mut Self, node: *mut Capture, p2: *mut rt::c_void) -> *mut rt::c_void {
        if (*this).ignore_captures {
            // Skips the `SET_REGISTER_TO_CP` instructions.
            let object = Capture::body(node);
            ((**(object as *const *const TreeVtable)).accept)(
                object,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
        } else {
            let index = Capture::index(node);
            let start_register = Capture::start_register(index);
            let end_register = Capture::end_register(index);
            BytecodeAssembler::set_register_to_cp(
                &raw mut (*this).assembler,
                if (*this).reverse { end_register } else { start_register },
            );
            let object = Capture::body(node);
            ((**(object as *const *const TreeVtable)).accept)(
                object,
                this as *mut Visitor,
                std::ptr::null_mut::<rt::c_void>(),
            );
            BytecodeAssembler::set_register_to_cp(
                &raw mut (*this).assembler,
                if (*this).reverse { start_register } else { end_register },
            );
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_group(this: *mut Self, node: *mut Group, p2: *mut rt::c_void) -> *mut rt::c_void {
        let object = Group::body(node);
        ((**(object as *const *const TreeVtable)).accept)(
            object,
            this as *mut Visitor,
            std::ptr::null_mut::<rt::c_void>(),
        );
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_lookaround(this: *mut Self, node: *mut Lookaround, p2: *mut rt::c_void) -> *mut rt::c_void {
        BytecodeAssembler::read_lookaround_table(
            &raw mut (*this).assembler,
            Self::remap_lookaround(this, Lookaround::index(node)),
            Lookaround::is_positive(node),
            Lookaround::type_(node),
        );
        // Add the lookbehind to the queue of lookbehinds to be compiled.
        if !(*this).ignore_lookarounds {
            ListLookaround::push_back(&raw mut (*this).lookarounds.base, &raw const node);
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_back_reference(
        this: *mut Self,
        node: *mut BackReference,
        p2: *mut rt::c_void,
    ) -> *mut rt::c_void {
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_empty(this: *mut Self, node: *mut Empty, p2: *mut rt::c_void) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn visit_text(this: *mut Self, node: *mut Text, p2: *mut rt::c_void) -> *mut rt::c_void {
        if (*this).reverse {
            let elements = Text::elements(node);
            let mut i = ZoneList::<TextElement>::length(elements).wrapping_sub(1);
            while i >= 0 {
                let object = (*ZoneList::<TextElement>::at(elements, i)).tree();
                ((**(object as *const *const TreeVtable)).accept)(
                    object,
                    this as *mut Visitor,
                    std::ptr::null_mut::<rt::c_void>(),
                );
                i -= 1;
            }
        } else {
            let range = Text::elements(node);
            for text_el in rt::each(ZoneList::<TextElement>::begin(range), ZoneList::<TextElement>::end(range)) {
                let object = (*text_el).tree();
                ((**(object as *const *const TreeVtable)).accept)(
                    object,
                    this as *mut Visitor,
                    std::ptr::null_mut::<rt::c_void>(),
                );
            }
        }
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn remap_quantifier(this: *mut Self, id: i32) -> i32 {
        let map = OptionalI32ZoneMap::value_mut(&raw mut (*this).quantifier_id_remapping);
        (*__map_iterator::<TreeIteratorI32I32ValueType>::arrow(
            &MapI32I32PairZoneAllocator::try_emplace::<i32, (), ()>(
                map as *mut MapI32I32PairZoneAllocator,
                &raw const id,
                &mut (MapI32I32PairZoneAllocator::size(map as *const MapI32I32PairZoneAllocator) as i32),
            )
            .first,
        ))
        .second
    }

    #[inline]
    pub unsafe fn remap_lookaround(this: *mut Self, id: i32) -> i32 {
        (*__map_iterator::<TreeIteratorI32I32ValueType>::arrow(
            &MapI32I32PairZoneAllocator::try_emplace::<i32, (), ()>(
                &raw mut (*this).lookaround_id_remapping.base,
                &raw const id,
                &mut (MapI32I32PairZoneAllocator::size(&raw const (*this).lookaround_id_remapping.base) as i32),
            )
            .first,
        ))
        .second
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileVisitorVtable {
    pub destroy: unsafe fn(*mut CompileVisitor),
    pub delete: unsafe fn(*mut CompileVisitor),
    pub visit_disjunction: unsafe fn(*mut CompileVisitor, *mut Disjunction, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_alternative: unsafe fn(*mut CompileVisitor, *mut Alternative, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_assertion: unsafe fn(*mut CompileVisitor, *mut Assertion, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_class_ranges: unsafe fn(*mut CompileVisitor, *mut ClassRanges, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_class_set_operand:
        unsafe fn(*mut CompileVisitor, *mut ClassSetOperand, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_class_set_expression:
        unsafe fn(*mut CompileVisitor, *mut ClassSetExpression, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_atom: unsafe fn(*mut CompileVisitor, *mut Atom, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_quantifier: unsafe fn(*mut CompileVisitor, *mut Quantifier, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_capture: unsafe fn(*mut CompileVisitor, *mut Capture, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_group: unsafe fn(*mut CompileVisitor, *mut Group, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_lookaround: unsafe fn(*mut CompileVisitor, *mut Lookaround, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_back_reference: unsafe fn(*mut CompileVisitor, *mut BackReference, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_empty: unsafe fn(*mut CompileVisitor, *mut Empty, *mut rt::c_void) -> *mut rt::c_void,
    pub visit_text: unsafe fn(*mut CompileVisitor, *mut Text, *mut rt::c_void) -> *mut rt::c_void,
}

impl rt::Destroy for CompileVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompileVisitor) { CompileVisitor::destroy(this) }
}

pub static COMPILE_VISITOR_VTABLE: rt::Const<(rt::VTable<CompileVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompileVisitorVtable {
        destroy: CompileVisitor::destroy,
        delete: |p0| unsafe {
            CompileVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_disjunction: CompileVisitor::visit_disjunction,
        visit_alternative: CompileVisitor::visit_alternative,
        visit_assertion: CompileVisitor::visit_assertion,
        visit_class_ranges: CompileVisitor::visit_class_ranges,
        visit_class_set_operand: CompileVisitor::visit_class_set_operand,
        visit_class_set_expression: CompileVisitor::visit_class_set_expression,
        visit_atom: CompileVisitor::visit_atom,
        visit_quantifier: CompileVisitor::visit_quantifier,
        visit_capture: CompileVisitor::visit_capture,
        visit_group: CompileVisitor::visit_group,
        visit_lookaround: CompileVisitor::visit_lookaround,
        visit_back_reference: CompileVisitor::visit_back_reference,
        visit_empty: CompileVisitor::visit_empty,
        visit_text: CompileVisitor::visit_text,
    },
},));

pub trait Call: Sized {
    unsafe fn call(this: *const Self);
}

impl Call for CompileVisitorCompileClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { CompileVisitorCompileClosure::call(this) }
}

impl Call for CompileLookaroundClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { CompileLookaroundClosure::call(this) }
}

impl Call for VisitQuantifierClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { VisitQuantifierClosure::call(this) }
}

impl ExperimentalCompiler {
    /// Compile regexp into a bytecode program.  The regexp must be handlable by
    /// the experimental engine; see`can_be_handled`.  The program is returned as a
    /// ZoneList backed by the same Zone that is used in the Tree argument.
    pub unsafe fn compile(
        ret: *mut ZoneList<Instruction>,
        tree: *mut Tree,
        flags: FlagsPropertyHandlerFlags,
        zone: *mut Zone,
    ) {
        CompileVisitor::compile(ret, tree, flags, zone);
    }
}
