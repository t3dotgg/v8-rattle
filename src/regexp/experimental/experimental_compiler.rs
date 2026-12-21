// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/experimental/experimental-compiler.cc, src/regexp/experimental/experimental-compiler.h

use std::marker::PhantomData;
use std::ptr;
use crate::lib::optional::{OptionalMoveBaseI32ZoneMap, optional};
use crate::src::base::flags::{Flags, bitand};
use crate::src::base::logging::unreachable;
use crate::src::common::globals::MAX_INT;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::regexp::experimental::experimental_bytecode::{Instruction, InstructionOpcode};
use crate::src::regexp::regexp_ast::{
    Alternative, Assertion, AssertionType, Atom, BackReference, Capture, CharacterRange, ClassRanges,
    ClassSetExpression, ClassSetOperand, Disjunction, Empty, Group, Interval, Lookaround, LookaroundType, Quantifier,
    QuantifierType, StackLimiter, Text, Tree, Visitor,
};
use crate::src::regexp::regexp_flags::{is_global, is_sticky};
use crate::src::regexp::regexp_nodes::Node;
use crate::src::sandbox::segmented_table::New;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneLinkedList, ZoneMapLess};
use crate::src::zone::zone_list::ZoneList;
use rt::{Place as _, Ptr, Text as _};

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
    pub flags: Flags<i32, i32, i32>,
}

rt::derives!(CanBeHandledVisitor, base: Visitor);

impl CanBeHandledVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { Visitor::destroy(self); }

    // Visitor to implement `ExperimentalRegExp::can_be_handled`.

    #[inline]
    pub unsafe fn check(tree: Ptr<Tree>, flags: Flags<i32, i32, i32>, capture_count: i32) -> bool {
        if !Self::are_suitable_flags(flags) {
            return false;
        }
        let mut visitor = Self::new(flags);
        tree.accept(visitor.p().cast(), Ptr::null());
        visitor.result
    }

    #[inline]
    pub unsafe fn new(flags: Flags<i32, i32, i32>) -> Self {
        let mut this = Self { base: Visitor::new(), replication_factor: 1, result: true, flags };
        this.vptr = Ptr::new(rt::table!(CAN_BE_HANDLED_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn are_suitable_flags(flags: Flags<i32, i32, i32>) -> bool {
        // TODO(mbid, v8:10765): We should be able to support all flags in the
        // future.
        // We support Unicode iff kUnicode is among the supported flags.
        bitand(flags, ALLOWED_FLAGS.bitnot()).to_mask_type() == 0
    }
}

/// TODO(mbid, v8:10765): We should be able to support all flags in the
/// future.
pub const ALLOWED_FLAGS: Flags<i32, i32, i32> = Flags::<i32, i32, i32> { mask: 109, _of: PhantomData };

impl CanBeHandledVisitor {
    #[inline]
    pub unsafe fn visit_disjunction(&self, node: Ptr<Disjunction>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        let range = node.alternatives();
        for alt in rt::values(range.begin_mut(), range.end_mut()) {
            alt.accept(self.p().cast(), Ptr::null());
            if !self.result {
                return Ptr::null();
            }
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_alternative(&self, node: Ptr<Alternative>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        let range = node.nodes();
        for child in rt::values(range.begin_mut(), range.end_mut()) {
            child.accept(self.p().cast(), Ptr::null());
            if !self.result {
                return Ptr::null();
            }
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_class_ranges(&self, node: Ptr<ClassRanges>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_class_set_operand(&self, node: Ptr<ClassSetOperand>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        self.m().result = !node.has_strings();
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_class_set_expression(
        &self,
        node: Ptr<ClassSetExpression>,
        p2: Ptr<rt::c_void>,
    ) -> Ptr<rt::c_void> {
        self.m().result = false;
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_assertion(&self, node: Ptr<Assertion>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> { Ptr::null() }

    #[inline]
    pub unsafe fn visit_atom(&self, node: Ptr<Atom>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> { Ptr::null() }

    #[inline]
    pub unsafe fn visit_text(&self, node: Ptr<Text>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        let range = node.elements();
        for el in rt::each(range.begin_mut(), range.end_mut()) {
            el.tree().accept(self.p().cast(), Ptr::null());
            if !self.result {
                return Ptr::null();
            }
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_quantifier(&self, node: Ptr<Quantifier>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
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
        if node.min() > MAX_REPLICATION_FACTOR || (node.max() != Tree::INFINITY && node.max() > MAX_REPLICATION_FACTOR)
        {
            self.m().result = false;
            return Ptr::null();
        }
        // Save the current replication factor so that it can be restored if we
        // return with `result == true`.
        let before_replication_factor = self.replication_factor;
        let local_replication: i32 = if node.max() == Tree::INFINITY {
            if node.min() > 0 && node.min_match() > 0 {
                // Quantifier can be reduced to a non nullable plus.
                node.min().max(1)
            } else {
                node.min().wrapping_add(1)
            }
        } else {
            node.max()
        };
        self.m().replication_factor = self.replication_factor.wrapping_mul(local_replication);
        if self.replication_factor > MAX_REPLICATION_FACTOR {
            self.m().result = false;
            return Ptr::null();
        }
        match node.quantifier_type() {
            QuantifierType::GREEDY | QuantifierType::NON_GREEDY => {}
            QuantifierType::POSSESSIVE => {
                // TODO(mbid, v8:10765): It's not clear to me whether this can be
                // supported in breadth-first mode. Re2 doesn't support it.
                self.m().result = false;
                return Ptr::null();
            }
        }
        node.body().accept(self.p().cast(), Ptr::null());
        self.m().replication_factor = before_replication_factor;
        Ptr::null()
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
    pub unsafe fn visit_capture(&self, node: Ptr<Capture>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        node.body().accept(self.p().cast(), Ptr::null());
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_group(&self, node: Ptr<Group>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        if self.flags().ne(node.flags()) {
            // Flags that aren't supported by the experimental engine at all, are not
            // supported via modifiers either.
            // TODO(pthier): Currently the only flag supported in modifiers and in
            // the experimental engine is multi-line, which is already handled in the
            // parser. If more flags are supported either by the experimental engine
            // or in modifiers we need to add general support for modifiers to the
            // experimental engine.
            if !Self::are_suitable_flags(node.flags()) {
                self.m().result = false;
                return Ptr::null();
            }
        }
        node.body().accept(self.p().cast(), Ptr::null());
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_lookaround(&self, node: Ptr<Lookaround>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        if is_global(self.flags()) || is_sticky(self.flags()) {
            self.m().result = false;
            return Ptr::null();
        }
        // If `experimental_regexp_engine_capture_group_opt` is false, reject all
        // lookaheads or capturing lookbehinds.
        if !V8_FLAGS.experimental_regexp_engine_capture_group_opt.to_value()
            && (matches!(node.type_(), LookaroundType::LOOKAHEAD) || node.capture_count() > 0)
        {
            self.m().result = false;
            return Ptr::null();
        }
        node.body().accept(self.p().cast(), Ptr::null());
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_back_reference(&self, node: Ptr<BackReference>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        // This can't be implemented without backtracking.
        self.m().result = false;
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_empty(&self, node: Ptr<Empty>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> { Ptr::null() }

    #[inline]
    pub unsafe fn flags(&self) -> Flags<i32, i32, i32> { self.flags }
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
        type_info: ptr::null(),
        slots: CanBeHandledVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_disjunction: |p0, p1, p2| unsafe { (*p0).visit_disjunction(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_alternative: |p0, p1, p2| unsafe { (*p0).visit_alternative(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_assertion: |p0, p1, p2| unsafe { (*p0).visit_assertion(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_class_ranges: |p0, p1, p2| unsafe { (*p0).visit_class_ranges(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_class_set_operand: |p0, p1, p2| unsafe {
                (*p0).visit_class_set_operand(Ptr::new(p1), Ptr::new(p2)).raw()
            },
            visit_class_set_expression: |p0, p1, p2| unsafe {
                (*p0).visit_class_set_expression(Ptr::new(p1), Ptr::new(p2)).raw()
            },
            visit_atom: |p0, p1, p2| unsafe { (*p0).visit_atom(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_quantifier: |p0, p1, p2| unsafe { (*p0).visit_quantifier(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_capture: |p0, p1, p2| unsafe { (*p0).visit_capture(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_group: |p0, p1, p2| unsafe { (*p0).visit_group(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_lookaround: |p0, p1, p2| unsafe { (*p0).visit_lookaround(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_back_reference: |p0, p1, p2| unsafe { (*p0).visit_back_reference(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_empty: |p0, p1, p2| unsafe { (*p0).visit_empty(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_text: |p0, p1, p2| unsafe { (*p0).visit_text(Ptr::new(p1), Ptr::new(p2)).raw() },
        },
    },));

impl ExperimentalCompiler {
    /// Checks whether a given Tree can be compiled into an experimental
    /// bytecode program.  This mostly amounts to the absence of back references,
    /// but see the definition.
    /// TODO(mbid,v8:10765): Currently more things are not handled, e.g. some
    /// quantifiers and unicode.
    pub unsafe fn can_be_handled(tree: Ptr<Tree>, flags: Flags<i32, i32, i32>, capture_count: i32) -> bool {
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
    pub unsafe fn bound_index(&self) -> Ptr<i32> { Ptr::new(&raw const self.unbound_patch_list_begin as *mut i32) }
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
    pub zone: Ptr<Zone>,
    pub code: ZoneList<Instruction>,
}

impl BytecodeAssembler {
    /// TODO(mbid,v8:10765): Use some upper bound for code capacity computed from
    /// the `tree` size we're going to compile?
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self { Self { zone, code: ZoneList::new(0, zone) } }

    #[inline]
    pub unsafe fn into_code(&self, ret: Ptr<ZoneList<Instruction>>) { ret.construct_move(self.code.p()); }

    #[inline]
    pub unsafe fn accept(&self) { self.code.add(Ptr::to(&mut Instruction::accept()), self.zone); }

    #[inline]
    pub unsafe fn assertion(&self, t: AssertionType) {
        self.code.add(Ptr::to(&mut Instruction::assertion(t)), self.zone);
    }

    #[inline]
    pub unsafe fn clear_register(&self, register_index: i32) {
        self.code.add(Ptr::to(&mut Instruction::clear_register(register_index)), self.zone);
    }

    #[inline]
    pub unsafe fn consume_range(&self, from: u16, to: u16) {
        self.code.add(Ptr::to(&mut Instruction::consume_range(from, to)), self.zone);
    }

    #[inline]
    pub unsafe fn consume_any_char(&self) { self.code.add(Ptr::to(&mut Instruction::consume_any_char()), self.zone); }

    #[inline]
    pub unsafe fn range_count(&self, num_ranges: i32) {
        self.code.add(Ptr::to(&mut Instruction::range_count(num_ranges)), self.zone);
    }

    #[inline]
    pub unsafe fn fork(&self, target: Ptr<Label>) { self.labelled_instr_impl(InstructionOpcode::FORK, target); }

    #[inline]
    pub unsafe fn jmp(&self, target: Ptr<Label>) { self.labelled_instr_impl(InstructionOpcode::JMP, target); }

    #[inline]
    pub unsafe fn set_register_to_cp(&self, register_index: i32) {
        self.code.add(Ptr::to(&mut Instruction::set_register_to_cp(register_index)), self.zone);
    }

    #[inline]
    pub unsafe fn begin_loop(&self) { self.code.add(Ptr::to(&mut Instruction::begin_loop()), self.zone); }

    #[inline]
    pub unsafe fn end_loop(&self) { self.code.add(Ptr::to(&mut Instruction::end_loop()), self.zone); }

    #[inline]
    pub unsafe fn start_lookaround(&self, lookaround_index: i32, is_positive: bool, type_: LookaroundType) {
        self.code.add(Ptr::to(&mut Instruction::start_lookaround(lookaround_index, is_positive, type_)), self.zone);
    }

    #[inline]
    pub unsafe fn end_lookaround(&self) { self.code.add(Ptr::to(&mut Instruction::end_lookaround()), self.zone); }

    #[inline]
    pub unsafe fn write_lookaround_table(&self, index: i32) {
        self.code.add(Ptr::to(&mut Instruction::write_look_table(index)), self.zone);
    }

    #[inline]
    pub unsafe fn read_lookaround_table(&self, index: i32, is_positive: bool, type_: LookaroundType) {
        self.code.add(Ptr::to(&mut Instruction::read_look_table(index, is_positive, type_)), self.zone);
    }

    #[inline]
    pub unsafe fn set_quantifier_to_clock(&self, quantifier_id: i32) {
        self.code.add(Ptr::to(&mut Instruction::set_quantifier_to_clock(quantifier_id)), self.zone);
    }

    #[inline]
    pub unsafe fn filter_quantifier(&self, quantifier_id: i32) {
        self.code.add(Ptr::to(&mut Instruction::filter_quantifier(quantifier_id)), self.zone);
    }

    #[inline]
    pub unsafe fn filter_group(&self, group_id: i32) {
        self.code.add(Ptr::to(&mut Instruction::filter_group(group_id)), self.zone);
    }

    #[inline]
    pub unsafe fn filter_lookaround(&self, lookaround_id: i32) {
        self.code.add(Ptr::to(&mut Instruction::filter_lookaround(lookaround_id)), self.zone);
    }

    #[inline]
    pub unsafe fn filter_child(&self, target: Ptr<Label>) {
        self.labelled_instr_impl(InstructionOpcode::FILTER_CHILD, target);
    }

    #[inline]
    pub unsafe fn bind(&self, target: Ptr<Label>) {
        rt::dcheck!(target.state == Label::UNBOUND);
        let index = self.code.length();
        while target.unbound_patch_list_begin != -1 {
            let inst = self.code.index(target.unbound_patch_list_begin);
            rt::dcheck!(matches!(
                inst.opcode,
                InstructionOpcode::FORK | InstructionOpcode::JMP | InstructionOpcode::FILTER_CHILD
            ));
            target.m().unbound_patch_list_begin = *inst.payload.pc();
            *inst.payload.pc().m() = index;
        }
        target.m().state = Label::BOUND;
        *target.bound_index().m() = index;
    }

    #[inline]
    pub unsafe fn fail(&self) { self.code.add(Ptr::to(&mut Instruction::fail()), self.zone); }

    #[inline]
    pub unsafe fn labelled_instr_impl(&self, op: InstructionOpcode, target: Ptr<Label>) {
        let mut result = rt::room!(Instruction);
        result.opcode = op;
        if target.state == Label::BOUND {
            *result.payload.pc().m() = *target.bound_index();
        } else {
            rt::dcheck!(target.state == Label::UNBOUND);
            let new_list_begin = self.code.length();
            rt::dcheck!(new_list_begin >= 0);
            *result.payload.pc().m() = target.unbound_patch_list_begin;
            target.m().unbound_patch_list_begin = new_list_begin;
        }
        self.code.add(result.p(), self.zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilterGroupsCompileVisitor {
    pub base: Visitor,
    pub zone: Ptr<Zone>,
    pub assembler: Ptr<BytecodeAssembler>,
    pub nodes: ZoneLinkedList<BFEntry>,
    /// Whether we can compile a node or we should add it to `nodes`. This is
    /// set to true after popping an element from the queue, and false after
    /// having compiled one.
    pub can_compile_node: bool,
    pub quantifier_id_remapping: Ptr<ZoneMapLess<i32, i32>>,
    /// The lookarounds ids are remapped to be contiguous. This may not already be
    /// the case, since parts of the AST may be optimized out during parsing.
    pub lookaround_id_remapping: Ptr<ZoneMapLess<i32, i32>>,
}

rt::derives!(FilterGroupsCompileVisitor, base: Visitor);

impl FilterGroupsCompileVisitor {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.nodes.destroy();
        Visitor::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BFEntry {
    pub label: Label,
    pub node: Ptr<Tree>,
}

impl BFEntry {
    #[inline]
    pub unsafe fn new(node: Ptr<Tree>) -> Self { Self { label: Label::new(), node } }
}

impl FilterGroupsCompileVisitor {
    #[inline]
    pub unsafe fn compile_filter(
        zone: Ptr<Zone>,
        tree: Ptr<Tree>,
        assembler: Ptr<BytecodeAssembler>,
        quantifier_id_remapping: Ptr<ZoneMapLess<i32, i32>>,
        lookaround_id_remapping: Ptr<ZoneMapLess<i32, i32>>,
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
        tree.accept(visitor.cast(), Ptr::null());
        while !visitor.nodes.empty() {
            let entry = visitor.nodes.front();
            visitor.assembler.bind(entry.label.p());
            visitor.m().can_compile_node = true;
            entry.node.accept(visitor.cast(), Ptr::null());
            visitor.nodes.pop_front();
        }
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        assembler: Ptr<BytecodeAssembler>,
        zone: Ptr<Zone>,
        quantifier_id_remapping: Ptr<ZoneMapLess<i32, i32>>,
        lookaround_id_remapping: Ptr<ZoneMapLess<i32, i32>>,
    ) {
        *self.p().cast::<Visitor>().m() = Visitor::new();
        self.m().vptr = Ptr::new(rt::table!(FILTER_GROUPS_COMPILE_VISITOR_VTABLE));
        self.m().zone = zone;
        self.m().assembler = assembler;
        self.nodes.construct(self.zone);
        self.m().can_compile_node = false;
        self.m().quantifier_id_remapping = quantifier_id_remapping;
        self.m().lookaround_id_remapping = lookaround_id_remapping;
    }

    #[inline]
    pub unsafe fn visit_disjunction(&self, node: Ptr<Disjunction>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        let range = node.alternatives();
        for alt in rt::values(range.begin_mut(), range.end_mut()) {
            alt.accept(self.p().cast(), Ptr::null());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_alternative(&self, node: Ptr<Alternative>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        let range = node.nodes();
        for alt in rt::values(range.begin_mut(), range.end_mut()) {
            alt.accept(self.p().cast(), Ptr::null());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_class_ranges(&self, node: Ptr<ClassRanges>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_class_set_operand(&self, node: Ptr<ClassSetOperand>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_class_set_expression(
        &self,
        node: Ptr<ClassSetExpression>,
        p2: Ptr<rt::c_void>,
    ) -> Ptr<rt::c_void> {
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_assertion(&self, node: Ptr<Assertion>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> { Ptr::null() }

    #[inline]
    pub unsafe fn visit_atom(&self, node: Ptr<Atom>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> { Ptr::null() }

    #[inline]
    pub unsafe fn visit_text(&self, node: Ptr<Text>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> { Ptr::null() }

    #[inline]
    pub unsafe fn visit_quantifier(&self, mut node: Ptr<Quantifier>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        if node.max() == 0 {
            return Ptr::null();
        }
        if self.can_compile_node {
            self.assembler.filter_quantifier(*self.quantifier_id_remapping.at(Ptr::to(&mut node.index())));
            self.m().can_compile_node = false;
            node.body().accept(self.p().cast(), Ptr::null());
        } else {
            // TODO(v8:10765): Handle stack overflow instead of passing unlimited max
            // depth here and below.
            if node.capture_registers(Ptr::to(&mut StackLimiter::new(MAX_INT))).is_empty() {
                return Ptr::null();
            }
            self.nodes.emplace_back::<Ptr<Ptr<Quantifier>>, Ptr<Quantifier>>(node.p());
            self.assembler.filter_child(self.nodes.back().label.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_capture(&self, mut node: Ptr<Capture>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        if self.can_compile_node {
            self.assembler.filter_group(node.index());
            self.m().can_compile_node = false;
            node.body().accept(self.p().cast(), Ptr::null());
        } else {
            self.nodes.emplace_back::<Ptr<Ptr<Capture>>, Ptr<Capture>>(node.p());
            self.assembler.filter_child(self.nodes.back().label.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_group(&self, node: Ptr<Group>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        node.body().accept(self.p().cast(), Ptr::null());
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_lookaround(&self, mut node: Ptr<Lookaround>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        if self.can_compile_node {
            self.assembler.filter_lookaround(*self.lookaround_id_remapping.at(Ptr::to(&mut node.index())));
            self.m().can_compile_node = false;
            node.body().accept(self.p().cast(), Ptr::null());
        } else {
            if node.capture_registers(Ptr::to(&mut StackLimiter::new(MAX_INT))).is_empty() {
                return Ptr::null();
            }
            self.nodes.emplace_back::<Ptr<Ptr<Lookaround>>, Ptr<Lookaround>>(node.p());
            self.assembler.filter_child(self.nodes.back().label.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_back_reference(&self, node: Ptr<BackReference>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_empty(&self, node: Ptr<Empty>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> { Ptr::null() }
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
    unsafe fn destroy(this: *mut FilterGroupsCompileVisitor) { FilterGroupsCompileVisitor::destroy(&*this) }
}

pub static FILTER_GROUPS_COMPILE_VISITOR_VTABLE: rt::Const<(rt::VTable<FilterGroupsCompileVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FilterGroupsCompileVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_disjunction: |p0, p1, p2| unsafe { (*p0).visit_disjunction(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_alternative: |p0, p1, p2| unsafe { (*p0).visit_alternative(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_assertion: |p0, p1, p2| unsafe { (*p0).visit_assertion(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_class_ranges: |p0, p1, p2| unsafe { (*p0).visit_class_ranges(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_class_set_operand: |p0, p1, p2| unsafe {
                (*p0).visit_class_set_operand(Ptr::new(p1), Ptr::new(p2)).raw()
            },
            visit_class_set_expression: |p0, p1, p2| unsafe {
                (*p0).visit_class_set_expression(Ptr::new(p1), Ptr::new(p2)).raw()
            },
            visit_atom: |p0, p1, p2| unsafe { (*p0).visit_atom(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_quantifier: |p0, p1, p2| unsafe { (*p0).visit_quantifier(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_capture: |p0, p1, p2| unsafe { (*p0).visit_capture(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_group: |p0, p1, p2| unsafe { (*p0).visit_group(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_lookaround: |p0, p1, p2| unsafe { (*p0).visit_lookaround(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_back_reference: |p0, p1, p2| unsafe { (*p0).visit_back_reference(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_empty: |p0, p1, p2| unsafe { (*p0).visit_empty(Ptr::new(p1), Ptr::new(p2)).raw() },
            visit_text: |p0, p1, p2| unsafe { (*p0).visit_text(Ptr::new(p1), Ptr::new(p2)).raw() },
        },
    },));

rt::forward!(BFEntry as New<Tree>: new(node: Ptr<Tree>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileVisitor {
    pub base: Visitor,
    pub zone: Ptr<Zone>,
    /// Stores the AST of the lookbehinds encountered in a queue. They are compiled
    /// after the main expression, in breadth-first order.
    pub lookarounds: ZoneLinkedList<Ptr<Lookaround>>,
    pub quantifier_id_remapping: optional<ZoneMapLess<i32, i32>, OptionalMoveBaseI32ZoneMap>,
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

rt::derives!(CompileVisitor, base: Visitor);

impl CompileVisitor {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(COMPILE_VISITOR_VTABLE));
        self.lookaround_id_remapping.destroy();
        self.quantifier_id_remapping.destroy();
        self.lookarounds.destroy();
        Visitor::destroy(self);
    }

    #[inline]
    pub unsafe fn compile(
        ret: Ptr<ZoneList<Instruction>>,
        tree: Ptr<Tree>,
        flags: Flags<i32, i32, i32>,
        zone: Ptr<Zone>,
    ) {
        rt::object!(compiler = Self::construct(zone));
        if !is_sticky(flags) && !tree.dyn_is_certainly_anchored_at_start(Node::RECURSION_BUDGET) {
            // The match is not anchored, i.e. may start at any input position, so we
            // emit a preamble corresponding to /.*?/.  This skips an arbitrary
            // prefix in the input non-greedily.
            compiler.compile_non_greedy_star(move || {
                compiler.assembler.consume_any_char();
            });
        }
        compiler.assembler.set_register_to_cp(0);
        tree.accept(compiler.cast(), Ptr::null());
        compiler.assembler.set_register_to_cp(1);
        compiler.assembler.accept();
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
        while !compiler.lookarounds.empty() {
            let node = *compiler.lookarounds.front();
            compiler.compile_lookaround(node);
            compiler.lookarounds.pop_front();
        }
        if V8_FLAGS.experimental_regexp_engine_capture_group_opt.to_value() {
            FilterGroupsCompileVisitor::compile_filter(
                zone,
                tree,
                compiler.assembler.p(),
                compiler.quantifier_id_remapping.value_mut(),
                compiler.lookaround_id_remapping.p(),
            );
        }
        compiler.assembler.into_code(ret);
    }

    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        *self.p().cast::<Visitor>().m() = Visitor::new();
        self.m().vptr = Ptr::new(rt::table!(COMPILE_VISITOR_VTABLE));
        self.m().zone = zone;
        self.lookarounds.construct(zone);
        self.quantifier_id_remapping.construct_move(Ptr::to(
            &mut rt::scoped(optional::<ZoneMapLess<i32, i32>, OptionalMoveBaseI32ZoneMap>::new()).0,
        ));
        self.lookaround_id_remapping.construct(zone);
        self.m().assembler = BytecodeAssembler::new(zone);
        self.m().reverse = false;
        self.m().ignore_captures = false;
        self.m().ignore_lookarounds = false;
        if V8_FLAGS.experimental_regexp_engine_capture_group_opt.to_value() {
            self.quantifier_id_remapping.emplace_with_arg_2::<Ptr<Ptr<Zone>>, Ptr<Zone>>(self.zone.p());
        }
    }

    /// Generate all the instructions to match and capture a lookaround.
    #[inline]
    pub unsafe fn compile_lookaround(&self, lookaround: Ptr<Lookaround>) {
        // Generate the first section, reversed in the case of a lookahead.
        self.assembler.start_lookaround(
            self.remap_lookaround(lookaround.index()),
            lookaround.is_positive(),
            lookaround.type_(),
        );
        // If the lookaround is not anchored, we add a /.*?/ at its start, such
        // that the resulting automaton will run over the whole input.
        if (matches!(lookaround.type_(), LookaroundType::LOOKAHEAD)
            && !lookaround.body().dyn_is_certainly_anchored_at_end(Node::RECURSION_BUDGET))
            || (matches!(lookaround.type_(), LookaroundType::LOOKBEHIND)
                && !lookaround.body().dyn_is_certainly_anchored_at_start(Node::RECURSION_BUDGET))
        {
            self.compile_non_greedy_star(move || {
                self.assembler.consume_any_char();
            });
        }
        self.m().reverse = matches!(lookaround.type_(), LookaroundType::LOOKAHEAD);
        self.m().ignore_captures = true;
        lookaround.body().accept(self.p().cast(), Ptr::null());
        self.m().ignore_captures = false;
        self.assembler.write_lookaround_table(self.remap_lookaround(lookaround.index()));
        // Generate the second sections, reversed in the case of a lookbehind.
        if lookaround.capture_count() > 0 && lookaround.is_positive() {
            self.m().reverse = matches!(lookaround.type_(), LookaroundType::LOOKBEHIND);
            self.m().ignore_lookarounds = true;
            lookaround.body().accept(self.p().cast(), Ptr::null());
            self.m().ignore_lookarounds = false;
        }
        self.assembler.end_lookaround();
    }

    /// Generate a disjunction of code fragments compiled by a function
    /// `alt_gen`. `alt_gen` is called repeatedly with argument `int i = 0, 1,
    /// ..., alt_num - 1` and should build code corresponding to the ith
    /// alternative.
    #[inline]
    pub unsafe fn compile_disjunction(&self, alt_num: i32, gen_alt: impl Fn(i32) + Copy) {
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
            self.assembler.fail();
            return;
        }
        let mut end = Label::new();
        let mut i: i32 = 0;
        while i != alt_num.wrapping_sub(1) {
            let mut tail = Label::new();
            self.assembler.fork(tail.p());
            gen_alt(i);
            self.assembler.jmp(end.p());
            self.assembler.bind(tail.p());
            i = i.wrapping_add(1);
        }
        gen_alt(alt_num.wrapping_sub(1));
        self.assembler.bind(end.p());
    }

    #[inline]
    pub unsafe fn visit_disjunction(&self, node: Ptr<Disjunction>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        let alts = node.alternatives();
        self.compile_disjunction(alts.length(), move |i: i32| {
            (*alts.index(i)).accept(self.p().cast(), Ptr::null());
        });
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_alternative(&self, node: Ptr<Alternative>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        if self.reverse {
            let children = node.nodes();
            let mut i = children.length().wrapping_sub(1);
            while i >= 0 {
                (*children.at(i)).accept(self.p().cast(), Ptr::null());
                i -= 1;
            }
        } else {
            let range = node.nodes();
            for child in rt::values(range.begin_mut(), range.end_mut()) {
                child.accept(self.p().cast(), Ptr::null());
            }
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_assertion(&self, node: Ptr<Assertion>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        self.assembler.assertion(node.assertion_type());
        Ptr::null()
    }

    #[inline]
    pub unsafe fn compile_character_ranges(&self, mut ranges: Ptr<ZoneList<CharacterRange>>, negated: bool) {
        // A character class is compiled as disjoint character ranges.
        // A single range is represented by a single `CONSUME_RANGE` instruction.
        // Disjoint ranges are represented by a `RANGE_COUNT` instruction followed
        // by `CONSUME_RANGE` instructions.
        CharacterRange::canonicalize(ranges);
        if negated {
            // The complement of a disjoint, non-adjacent (i.e. `canonicalize`d)
            // union of k intervals is a union of at most k + 1 intervals.
            let negated_ranges =
                self.zone.make(ZoneList::<CharacterRange>::new(ranges.length().wrapping_add(1), self.zone));
            CharacterRange::negate(ranges, negated_ranges, self.zone);
            // DCHECK_LE(negated_ranges->length(), ranges->length() + 1);
            ranges = negated_ranges;
        }
        if ranges.length() == 0 {
            self.assembler.fail();
            return;
        }
        if ranges.length() > 1 {
            // In the case of a multiple ranges, we need a RANGE_COUNT instruction.
            self.assembler.range_count(ranges.length());
        }
        let mut i: i32 = 0;
        while i < ranges.length() {
            // We don't support utf16 for now, so only ranges that can be specified
            // by (complements of) ranges with base::uc16 bounds.
            const { assert!(MAX_SUPPORTED_CODEPOINT <= u16::MAX as u32) };
            let from = ranges.index(i).from();
            let to = ranges.index(i).to();
            // Special case for [^\x00-\uFFFF]: This will create a from value outside
            // the supported codepoint range even in non-unicode mode. Since we can't
            // match any character for this pattern in non-unicode mode, we fail.
            if from > MAX_SUPPORTED_CODEPOINT && to > MAX_SUPPORTED_CODEPOINT {
                rt::dcheck!(negated);
                self.assembler.fail();
                return;
            }
            rt::dcheck!(from <= MAX_SUPPORTED_CODEPOINT);
            let from_uc16 = from as u16;
            // DCHECK_IMPLIES(to > MAX_SUPPORTED_CODEPOINT, to == MAX_CODE_POINT);
            let to_uc16 = to.min(MAX_SUPPORTED_CODEPOINT) as u16;
            self.assembler.consume_range(from_uc16, to_uc16);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn visit_class_ranges(&self, node: Ptr<ClassRanges>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        self.compile_character_ranges(node.ranges(self.zone), node.is_negated());
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_class_set_operand(&self, node: Ptr<ClassSetOperand>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        // TODO(v8:11935): Support strings.
        rt::dcheck!(!node.has_strings());
        self.compile_character_ranges(node.ranges(), false);
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_class_set_expression(
        &self,
        node: Ptr<ClassSetExpression>,
        p2: Ptr<rt::c_void>,
    ) -> Ptr<rt::c_void> {
        // TODO(v8:11935): Add support.
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_atom(&self, node: Ptr<Atom>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        if self.reverse {
            let data = node.data();
            let mut i = data.length().wrapping_sub(1);
            while i >= 0 {
                self.assembler.consume_range(*data.at(i as usize), *data.at(i as usize));
                i -= 1;
            }
        } else {
            let range = node.data();
            for c in rt::values(range.begin(), range.end()) {
                self.assembler.consume_range(c, c);
            }
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn clear_registers(&self, indices: Interval) {
        if indices.is_empty() {
            return;
        }
        rt::dcheck!(indices.from() % 2 == 0);
        rt::dcheck!(indices.to() % 2 == 1);
        let mut i = indices.from();
        while i <= indices.to() {
            // It suffices to clear the register containing the `begin` of a capture
            // because this indicates that the capture is undefined, regardless of
            // the value in the `end` register.
            self.assembler.clear_register(i);
            i = i.wrapping_add(2);
        }
    }

    /// Emit bytecode corresponding to /<emit_body>*/.
    #[inline]
    pub unsafe fn compile_greedy_star(&self, emit_body: impl Fn() + Copy) {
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
        self.assembler.bind(begin.p());
        self.assembler.fork(end.p());
        self.assembler.begin_loop();
        emit_body();
        self.assembler.end_loop();
        self.assembler.jmp(begin.p());
        self.assembler.bind(end.p());
    }

    /// Emit bytecode corresponding to /<emit_body>*?/.
    #[inline]
    pub unsafe fn compile_non_greedy_star(&self, emit_body: impl Fn() + Copy) {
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
        self.assembler.fork(body.p());
        self.assembler.jmp(end.p());
        self.assembler.bind(body.p());
        self.assembler.begin_loop();
        emit_body();
        self.assembler.end_loop();
        self.assembler.fork(body.p());
        self.assembler.bind(end.p());
    }

    /// Emit bytecode corresponding to /<emit_body>{0, max_repetition_num}/.
    #[inline]
    pub unsafe fn compile_greedy_repetition(&self, emit_body: impl Fn() + Copy, max_repetition_num: i32) {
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
            self.assembler.fork(end.p());
            self.assembler.begin_loop();
            emit_body();
            self.assembler.end_loop();
            i = i.wrapping_add(1);
        }
        self.assembler.bind(end.p());
    }

    /// Emit bytecode corresponding to /<emit_body>{0, max_repetition_num}?/.
    #[inline]
    pub unsafe fn compile_non_greedy_repetition(&self, emit_body: impl Fn() + Copy, max_repetition_num: i32) {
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
            self.assembler.fork(body.p());
            self.assembler.jmp(end.p());
            self.assembler.bind(body.p());
            self.assembler.begin_loop();
            emit_body();
            self.assembler.end_loop();
            i = i.wrapping_add(1);
        }
        self.assembler.bind(end.p());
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
    pub unsafe fn compile_non_nullable_greedy_plus(&self, emit_body: impl Fn() + Copy) {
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
        self.assembler.bind(begin.p());
        emit_body();
        self.assembler.fork(end.p());
        self.assembler.jmp(begin.p());
        self.assembler.bind(end.p());
    }

    /// Emit bytecode corresponding to /<emit_body>+?/, with <emit_body> not
    /// nullable.
    #[inline]
    pub unsafe fn compile_non_nullable_non_greedy_plus(&self, emit_body: impl Fn() + Copy) {
        // This is compiled into
        //
        //   begin:
        //     <body>
        //
        //     FORK begin
        //     ...
        let mut begin = Label::new();
        self.assembler.bind(begin.p());
        emit_body();
        self.assembler.fork(begin.p());
    }

    #[inline]
    pub unsafe fn visit_quantifier(&self, node: Ptr<Quantifier>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        // If the quantifier must match nothing, we do not produce its body, but
        // still need the `SET_QUANTIFIER_TO_CLOCK` for the Nfa to be able to
        // correctly determine the number of quantifiers.
        if V8_FLAGS.experimental_regexp_engine_capture_group_opt.to_value() && node.max() == 0 {
            return Ptr::null();
        }
        // Emit the body, but clear registers occurring in body first.
        //
        // TODO(mbid,v8:10765): It's not always necessary to a) capture registers
        // and b) clear them. For example, we don't have to capture anything for
        // the first 4 repetitions if node->min() >= 5, and then we don't have to
        // clear registers in the first node->min() repetitions.
        // Later, and if node->min() == 0, we don't have to clear registers before
        // the first optional repetition.
        let body_registers = node.body().dyn_capture_registers(Ptr::to(&mut StackLimiter::new(MAX_INT)));
        let emit_body = move || {
            if V8_FLAGS.experimental_regexp_engine_capture_group_opt.to_value() {
                self.assembler.set_quantifier_to_clock(self.remap_quantifier(node.index()));
            } else {
                self.clear_registers(body_registers);
            }
            node.body().accept(self.p().cast(), Ptr::null());
        };
        let can_be_reduced_to_non_nullable_plus =
            node.min() > 0 && node.max() == Tree::INFINITY && node.min_match() > 0;
        if can_be_reduced_to_non_nullable_plus {
            // Compile <body>+ with an optimization allowing linear sized bytecode in
            // the case of nested pluses. Repetitions with infinite upperbound like
            // <body>{n,}, with n != 0, are compiled into <body>{n-1}<body+>, avoiding
            // one repetition, compared to <body>{n}<body>*.

            // Compile the mandatory repetitions. We repeat `min() - 1` times, such
            // that the last repetition, compiled later, can be reused in a loop.
            let mut i: i32 = 0;
            while i < node.min().wrapping_sub(1) {
                emit_body();
                i += 1;
            }
            // Compile the optional repetitions, using an optimized plus when
            // possible.
            match node.quantifier_type() {
                QuantifierType::POSSESSIVE => {
                    unreachable!();
                }
                QuantifierType::GREEDY => {
                    // Compile both last mandatory repetition and optional ones.
                    self.compile_non_nullable_greedy_plus(emit_body);
                }
                QuantifierType::NON_GREEDY => {
                    // Compile both last mandatory repetition and optional ones.
                    self.compile_non_nullable_non_greedy_plus(emit_body);
                }
            }
        } else {
            // Compile <body>+ into <body><body>*, and <body>{n,}, with n != 0, into
            // <body>{n}<body>*.

            // Compile the first `min()` repetitions.
            let mut i: i32 = 0;
            while i < node.min() {
                emit_body();
                i += 1;
            }
            // Compile the optional repetitions, using stars or repetitions.
            match node.quantifier_type() {
                QuantifierType::POSSESSIVE => {
                    unreachable!();
                }
                QuantifierType::GREEDY => {
                    if node.max() == Tree::INFINITY {
                        self.compile_greedy_star(emit_body);
                    } else {
                        rt::dcheck!(node.max() != Tree::INFINITY);
                        self.compile_greedy_repetition(emit_body, node.max().wrapping_sub(node.min()));
                    }
                }
                QuantifierType::NON_GREEDY => {
                    if node.max() == Tree::INFINITY {
                        self.compile_non_greedy_star(emit_body);
                    } else {
                        rt::dcheck!(node.max() != Tree::INFINITY);
                        self.compile_non_greedy_repetition(emit_body, node.max().wrapping_sub(node.min()));
                    }
                }
            }
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_capture(&self, node: Ptr<Capture>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        if self.ignore_captures {
            // Skips the `SET_REGISTER_TO_CP` instructions.
            node.body().accept(self.p().cast(), Ptr::null());
        } else {
            let index = node.index();
            let start_register = Capture::start_register(index);
            let end_register = Capture::end_register(index);
            self.assembler.set_register_to_cp(if self.reverse { end_register } else { start_register });
            node.body().accept(self.p().cast(), Ptr::null());
            self.assembler.set_register_to_cp(if self.reverse { start_register } else { end_register });
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_group(&self, node: Ptr<Group>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        node.body().accept(self.p().cast(), Ptr::null());
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_lookaround(&self, node: Ptr<Lookaround>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        self.assembler.read_lookaround_table(self.remap_lookaround(node.index()), node.is_positive(), node.type_());
        // Add the lookbehind to the queue of lookbehinds to be compiled.
        if !self.ignore_lookarounds {
            self.lookarounds.push_back(node.p());
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn visit_back_reference(&self, node: Ptr<BackReference>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_empty(&self, node: Ptr<Empty>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> { Ptr::null() }

    #[inline]
    pub unsafe fn visit_text(&self, node: Ptr<Text>, p2: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        if self.reverse {
            let elements = node.elements();
            let mut i = elements.length().wrapping_sub(1);
            while i >= 0 {
                elements.at(i).tree().accept(self.p().cast(), Ptr::null());
                i -= 1;
            }
        } else {
            let range = node.elements();
            for text_el in rt::each(range.begin_mut(), range.end_mut()) {
                text_el.tree().accept(self.p().cast(), Ptr::null());
            }
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn remap_quantifier(&self, id: i32) -> i32 {
        // DCHECK(v8_flags.experimental_regexp_engine_capture_group_opt);
        // DCHECK(quantifier_id_remapping.has_value());
        let map = self.quantifier_id_remapping.value_mut();
        map.try_emplace::<i32>(id.p(), Ptr::to(&mut (map.size() as i32))).first.arrow().second
    }

    #[inline]
    pub unsafe fn remap_lookaround(&self, id: i32) -> i32 {
        self.lookaround_id_remapping
            .try_emplace::<i32>(id.p(), Ptr::to(&mut (self.lookaround_id_remapping.size() as i32)))
            .first
            .arrow()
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
    unsafe fn destroy(this: *mut CompileVisitor) { CompileVisitor::destroy(&*this) }
}

pub static COMPILE_VISITOR_VTABLE: rt::Const<(rt::VTable<CompileVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompileVisitorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_disjunction: |p0, p1, p2| unsafe { (*p0).visit_disjunction(Ptr::new(p1), Ptr::new(p2)).raw() },
        visit_alternative: |p0, p1, p2| unsafe { (*p0).visit_alternative(Ptr::new(p1), Ptr::new(p2)).raw() },
        visit_assertion: |p0, p1, p2| unsafe { (*p0).visit_assertion(Ptr::new(p1), Ptr::new(p2)).raw() },
        visit_class_ranges: |p0, p1, p2| unsafe { (*p0).visit_class_ranges(Ptr::new(p1), Ptr::new(p2)).raw() },
        visit_class_set_operand: |p0, p1, p2| unsafe {
            (*p0).visit_class_set_operand(Ptr::new(p1), Ptr::new(p2)).raw()
        },
        visit_class_set_expression: |p0, p1, p2| unsafe {
            (*p0).visit_class_set_expression(Ptr::new(p1), Ptr::new(p2)).raw()
        },
        visit_atom: |p0, p1, p2| unsafe { (*p0).visit_atom(Ptr::new(p1), Ptr::new(p2)).raw() },
        visit_quantifier: |p0, p1, p2| unsafe { (*p0).visit_quantifier(Ptr::new(p1), Ptr::new(p2)).raw() },
        visit_capture: |p0, p1, p2| unsafe { (*p0).visit_capture(Ptr::new(p1), Ptr::new(p2)).raw() },
        visit_group: |p0, p1, p2| unsafe { (*p0).visit_group(Ptr::new(p1), Ptr::new(p2)).raw() },
        visit_lookaround: |p0, p1, p2| unsafe { (*p0).visit_lookaround(Ptr::new(p1), Ptr::new(p2)).raw() },
        visit_back_reference: |p0, p1, p2| unsafe { (*p0).visit_back_reference(Ptr::new(p1), Ptr::new(p2)).raw() },
        visit_empty: |p0, p1, p2| unsafe { (*p0).visit_empty(Ptr::new(p1), Ptr::new(p2)).raw() },
        visit_text: |p0, p1, p2| unsafe { (*p0).visit_text(Ptr::new(p1), Ptr::new(p2)).raw() },
    },
},));

impl ExperimentalCompiler {
    /// Compile regexp into a bytecode program.  The regexp must be handlable by
    /// the experimental engine; see`can_be_handled`.  The program is returned as a
    /// ZoneList backed by the same Zone that is used in the Tree argument.
    pub unsafe fn compile(
        ret: Ptr<ZoneList<Instruction>>,
        tree: Ptr<Tree>,
        flags: Flags<i32, i32, i32>,
        zone: Ptr<Zone>,
    ) {
        CompileVisitor::compile(ret, tree, flags, zone);
    }
}
