// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/control-flow-builders.cc, src/interpreter/control-flow-builders.h

use std::ptr;
use crate::lib::map::MapCaseClause;
use crate::src::ast::ast::{
    AstNode, BreakableStatement, CaseClause, SwitchStatement, TryCatchStatement, TryFinallyStatement,
};
use crate::src::ast::ast_source_ranges::SourceRangeKind;
use crate::src::codegen::handler_table::CatchPrediction;
use crate::src::common::globals::NO_SOURCE_POSITION;
use crate::src::interpreter::block_coverage_builder::BlockCoverageBuilder;
use crate::src::interpreter::bytecode_array_builder::{BytecodeArrayBuilder, ToBooleanMode};
use crate::src::interpreter::bytecode_jump_table::BytecodeJumpTable;
use crate::src::interpreter::bytecode_label::{BytecodeLabel, BytecodeLabels, BytecodeLoopHeader};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::objects::feedback_vector::{FeedbackVector, FeedbackVectorSpec};
use crate::src::zone::zone_containers::{IntVector, ZoneVector};
use crate::src::zone::zone_list::ZoneList;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowBuilder {
    pub vptr: Ptr<rt::Table>,
    pub builder: Ptr<BytecodeArrayBuilder>,
}

impl ControlFlowBuilder {
    #[inline]
    pub unsafe fn new(builder: Ptr<BytecodeArrayBuilder>) -> Self {
        Self { vptr: Ptr::new(rt::table!(CONTROL_FLOW_BUILDER_VTABLE)), builder }
    }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn builder(&self) -> Ptr<BytecodeArrayBuilder> { self.builder }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowBuilderVtable {
    pub destroy: unsafe fn(*mut ControlFlowBuilder),
    pub delete: unsafe fn(*mut ControlFlowBuilder),
}

pub static CONTROL_FLOW_BUILDER_VTABLE: rt::Const<(rt::VTable<ControlFlowBuilderVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ControlFlowBuilderVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakableControlFlowBuilder {
    pub base: ControlFlowBuilder,
    /// Unbound labels that identify jumps for break statements in the code.
    pub break_labels: BytecodeLabels,
    /// A continuation counter (for block coverage) is needed e.g. when
    /// encountering a break statement.
    pub node: Ptr<AstNode>,
    pub block_coverage_builder: Ptr<BlockCoverageBuilder>,
}

rt::derives!(BreakableControlFlowBuilder, base: ControlFlowBuilder);

impl BreakableControlFlowBuilder {
    #[inline]
    pub unsafe fn construct(
        &self,
        builder: Ptr<BytecodeArrayBuilder>,
        block_coverage_builder: Ptr<BlockCoverageBuilder>,
        node: Ptr<AstNode>,
    ) {
        *self.p().cast::<ControlFlowBuilder>().m() = ControlFlowBuilder::new(builder);
        self.m().vptr = Ptr::new(rt::table!(BREAKABLE_CONTROL_FLOW_BUILDER_VTABLE));
        self.break_labels.construct(builder.zone());
        self.m().node = node;
        self.m().block_coverage_builder = block_coverage_builder;
    }

    /// This method is called when visiting break statements in the AST.
    /// Inserts a jump to an unbound label that is patched when the corresponding
    /// bind_break_target is called.
    #[inline]
    pub unsafe fn break_(&self) { self.emit_jump(self.break_labels.p()); }

    #[inline]
    pub unsafe fn break_if_true(&self, mode: ToBooleanMode) { self.emit_jump_if_true(mode, self.break_labels.p()); }

    #[inline]
    pub unsafe fn break_if_for_in_done(&self, index: Register, cache_length: Register) {
        self.emit_jump_if_for_in_done(self.break_labels.p(), index, cache_length);
    }

    #[inline]
    pub unsafe fn break_labels(&self) -> Ptr<BytecodeLabels> { self.break_labels.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakableControlFlowBuilderVtable {
    pub destroy: unsafe fn(*mut BreakableControlFlowBuilder),
    pub delete: unsafe fn(*mut BreakableControlFlowBuilder),
}

pub static BREAKABLE_CONTROL_FLOW_BUILDER_VTABLE: rt::Const<(rt::VTable<BreakableControlFlowBuilderVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BreakableControlFlowBuilderVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

/// Class to track control flow for block statements (which can break in JS).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockBuilder {
    pub base: BreakableControlFlowBuilder,
}

rt::derives!(BlockBuilder, base: BreakableControlFlowBuilder);

impl BlockBuilder {
    #[inline]
    pub unsafe fn destroy(&self) { BreakableControlFlowBuilder::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        builder: Ptr<BytecodeArrayBuilder>,
        block_coverage_builder: Ptr<BlockCoverageBuilder>,
        statement: Ptr<BreakableStatement>,
    ) {
        BreakableControlFlowBuilder::construct(self, builder, block_coverage_builder, statement.base.base.p());
        self.m().vptr = Ptr::new(rt::table!(BLOCK_BUILDER_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockBuilderVtable {
    pub destroy: unsafe fn(*mut BlockBuilder),
    pub delete: unsafe fn(*mut BlockBuilder),
}

impl rt::Destroy for BlockBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut BlockBuilder) { BlockBuilder::destroy(&*this) }
}

pub static BLOCK_BUILDER_VTABLE: rt::Const<(rt::VTable<BlockBuilderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BlockBuilderVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

/// A class to help with co-ordinating break and continue statements with
/// their loop.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopBuilder {
    pub base: BreakableControlFlowBuilder,
    pub loop_header: BytecodeLoopHeader,
    /// Unbound labels that identify jumps for continue statements in the code and
    /// jumps from checking the loop condition to the header for do-while loops.
    pub continue_labels: BytecodeLabels,
    /// Unbound labels that identify jumps for nested inner loops which share the
    /// same header offset as this loop. Said inner loops will Jump to our end
    /// label, which could be a JumpLoop or, iff we are a nested inner loop too, a
    /// Jump to our parent's end label.
    pub end_labels: BytecodeLabels,
    pub block_coverage_body_slot: i32,
    pub source_position: i32,
    pub feedback_vector_spec: Ptr<FeedbackVectorSpec>,
}

rt::derives!(LoopBuilder, base: BreakableControlFlowBuilder);

impl LoopBuilder {
    #[inline]
    pub unsafe fn construct(
        &self,
        builder: Ptr<BytecodeArrayBuilder>,
        block_coverage_builder: Ptr<BlockCoverageBuilder>,
        node: Ptr<AstNode>,
        feedback_vector_spec: Ptr<FeedbackVectorSpec>,
    ) {
        BreakableControlFlowBuilder::construct(self, builder, block_coverage_builder, node);
        self.m().vptr = Ptr::new(rt::table!(LOOP_BUILDER_VTABLE));
        self.m().loop_header = BytecodeLoopHeader::new();
        self.continue_labels.construct(builder.zone());
        self.end_labels.construct(builder.zone());
        self.m().feedback_vector_spec = feedback_vector_spec;
        if !self.block_coverage_builder.is_null() {
            self.m().block_coverage_body_slot =
                self.block_coverage_builder.allocate_block_coverage_slot(node.cast(), SourceRangeKind::Body);
        }
        self.m().source_position = if !node.is_null() { node.position() } else { NO_SOURCE_POSITION };
    }

    /// This method is called when visiting continue statements in the AST.
    /// Inserts a jump to an unbound label that is patched when bind_continue_target
    /// is called.
    #[inline]
    pub unsafe fn continue_(&self) { self.emit_jump(self.continue_labels.p()); }

    #[inline]
    pub unsafe fn continue_if_undefined(&self) { self.emit_jump_if_undefined(self.continue_labels.p()); }

    /// Emit a Jump to our parent_loop's end label which could be a JumpLoop or,
    /// iff they are a nested inner loop with the same loop header bytecode offset
    /// as their parent's, a Jump to its parent's end label.
    #[inline]
    pub unsafe fn jump_to_loop_end(&self) { self.emit_jump(self.end_labels.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopBuilderVtable {
    pub destroy: unsafe fn(*mut LoopBuilder),
    pub delete: unsafe fn(*mut LoopBuilder),
}

impl rt::Destroy for LoopBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoopBuilder) { LoopBuilder::destroy(&*this) }
}

pub static LOOP_BUILDER_VTABLE: rt::Const<(rt::VTable<LoopBuilderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopBuilderVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

/// A class to help with co-ordinating break statements with their switch.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchBuilder {
    pub base: BreakableControlFlowBuilder,
    /// Unbound labels that identify jumps for case statements in the code.
    pub case_sites: ZoneVector<BytecodeLabel>,
    pub default: BytecodeLabels,
    pub fall_through: BytecodeLabels,
    pub jump_table: Ptr<BytecodeJumpTable>,
}

rt::derives!(SwitchBuilder, base: BreakableControlFlowBuilder);

impl SwitchBuilder {
    #[inline]
    pub unsafe fn construct(
        &self,
        builder: Ptr<BytecodeArrayBuilder>,
        block_coverage_builder: Ptr<BlockCoverageBuilder>,
        statement: Ptr<SwitchStatement>,
        number_of_cases: i32,
        jump_table: Ptr<BytecodeJumpTable>,
    ) {
        BreakableControlFlowBuilder::construct(self, builder, block_coverage_builder, statement.base.base.base.p());
        self.m().vptr = Ptr::new(rt::table!(SWITCH_BUILDER_VTABLE));
        self.m().case_sites = ZoneVector::<BytecodeLabel>::new(builder.zone());
        self.default.construct(builder.zone());
        self.fall_through.construct(builder.zone());
        self.m().jump_table = jump_table;
        self.case_sites.resize(number_of_cases as usize);
    }

    #[inline]
    pub unsafe fn build_block_coverage(&self, clause: Ptr<CaseClause>) {
        if !self.block_coverage_builder.is_null() && !clause.is_null() {
            self.block_coverage_builder.increment_block_counter_zone_object(clause.cast(), SourceRangeKind::Body);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchBuilderVtable {
    pub destroy: unsafe fn(*mut SwitchBuilder),
    pub delete: unsafe fn(*mut SwitchBuilder),
}

impl rt::Destroy for SwitchBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut SwitchBuilder) { SwitchBuilder::destroy(&*this) }
}

pub static SWITCH_BUILDER_VTABLE: rt::Const<(rt::VTable<SwitchBuilderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwitchBuilderVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

/// A class to help with co-ordinating control flow in try-catch statements.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchBuilder {
    pub base: ControlFlowBuilder,
    pub handler_id: i32,
    pub catch_prediction: CatchPrediction,
    pub exit: BytecodeLabel,
    pub block_coverage_builder: Ptr<BlockCoverageBuilder>,
    pub statement: Ptr<TryCatchStatement>,
}

rt::derives!(TryCatchBuilder, base: ControlFlowBuilder);

impl TryCatchBuilder {
    #[inline]
    pub unsafe fn new(
        builder: Ptr<BytecodeArrayBuilder>,
        block_coverage_builder: Ptr<BlockCoverageBuilder>,
        statement: Ptr<TryCatchStatement>,
        catch_prediction: CatchPrediction,
    ) -> Self {
        let mut this = Self {
            base: ControlFlowBuilder::new(builder),
            handler_id: builder.new_handler_entry(),
            catch_prediction,
            exit: BytecodeLabel::new(),
            block_coverage_builder,
            statement,
        };
        this.vptr = Ptr::new(rt::table!(TRY_CATCH_BUILDER_VTABLE));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchBuilderVtable {
    pub destroy: unsafe fn(*mut TryCatchBuilder),
    pub delete: unsafe fn(*mut TryCatchBuilder),
}

impl rt::Destroy for TryCatchBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut TryCatchBuilder) { TryCatchBuilder::destroy(&*this) }
}

pub static TRY_CATCH_BUILDER_VTABLE: rt::Const<(rt::VTable<TryCatchBuilderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TryCatchBuilderVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

/// A class to help with co-ordinating control flow in try-finally statements.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryFinallyBuilder {
    pub base: ControlFlowBuilder,
    pub handler_id: i32,
    pub catch_prediction: CatchPrediction,
    pub handler: BytecodeLabel,
    /// Unbound labels that identify jumps to the finally block in the code.
    pub finalization_sites: BytecodeLabels,
    pub block_coverage_builder: Ptr<BlockCoverageBuilder>,
    pub statement: Ptr<TryFinallyStatement>,
}

rt::derives!(TryFinallyBuilder, base: ControlFlowBuilder);

impl TryFinallyBuilder {
    #[inline]
    pub unsafe fn construct(
        &self,
        builder: Ptr<BytecodeArrayBuilder>,
        block_coverage_builder: Ptr<BlockCoverageBuilder>,
        statement: Ptr<TryFinallyStatement>,
        catch_prediction: CatchPrediction,
    ) {
        *self.p().cast::<ControlFlowBuilder>().m() = ControlFlowBuilder::new(builder);
        self.m().vptr = Ptr::new(rt::table!(TRY_FINALLY_BUILDER_VTABLE));
        self.m().handler_id = builder.new_handler_entry();
        self.m().catch_prediction = catch_prediction;
        self.m().handler = BytecodeLabel::new();
        self.finalization_sites.construct(builder.zone());
        self.m().block_coverage_builder = block_coverage_builder;
        self.m().statement = statement;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryFinallyBuilderVtable {
    pub destroy: unsafe fn(*mut TryFinallyBuilder),
    pub delete: unsafe fn(*mut TryFinallyBuilder),
}

impl rt::Destroy for TryFinallyBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut TryFinallyBuilder) { TryFinallyBuilder::destroy(&*this) }
}

pub static TRY_FINALLY_BUILDER_VTABLE: rt::Const<(rt::VTable<TryFinallyBuilderVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TryFinallyBuilderVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalChainControlFlowBuilder {
    pub base: ControlFlowBuilder,
    pub end_labels: BytecodeLabels,
    pub then_count: usize,
    pub then_labels_list: ZoneList<Ptr<BytecodeLabels>>,
    pub else_labels_list: ZoneList<Ptr<BytecodeLabels>>,
    pub block_coverage_then_slots: IntVector,
    pub block_coverage_else_slots: IntVector,
    pub block_coverage_builder: Ptr<BlockCoverageBuilder>,
}

rt::derives!(ConditionalChainControlFlowBuilder, base: ControlFlowBuilder);

impl ConditionalChainControlFlowBuilder {
    #[inline]
    pub unsafe fn construct(
        &self,
        builder: Ptr<BytecodeArrayBuilder>,
        block_coverage_builder: Ptr<BlockCoverageBuilder>,
        node: Ptr<AstNode>,
        then_count: usize,
    ) {
        *self.p().cast::<ControlFlowBuilder>().m() = ControlFlowBuilder::new(builder);
        self.m().vptr = Ptr::new(rt::table!(CONDITIONAL_CHAIN_CONTROL_FLOW_BUILDER_VTABLE));
        self.end_labels.construct(builder.zone());
        self.m().then_count = then_count;
        self.m().then_labels_list = ZoneList::<Ptr<BytecodeLabels>>::new(self.then_count as i32, builder.zone());
        self.m().else_labels_list = ZoneList::<Ptr<BytecodeLabels>>::new(self.then_count as i32, builder.zone());
        self.m().block_coverage_then_slots = IntVector::with_size_i32(self.then_count, builder.zone());
        self.m().block_coverage_else_slots = IntVector::with_size_i32(self.then_count, builder.zone());
        self.m().block_coverage_builder = block_coverage_builder;
        rt::dcheck!(node.is_conditional_chain());
        let zone = builder.zone();
        let mut i: usize = 0;
        while i < self.then_count {
            self.then_labels_list.add_2(zone.make_bytecode_labels(zone), zone);
            self.else_labels_list.add_2(zone.make_bytecode_labels(zone), zone);
            i += 1;
        }
        if !block_coverage_builder.is_null() {
            let conditional_chain = node.as_conditional_chain();
            self.block_coverage_then_slots.resize_i32(self.then_count);
            self.block_coverage_else_slots.resize_i32(self.then_count);
            let mut i: usize = 0;
            while i < self.then_count {
                *self.block_coverage_then_slots.index_mut(i).m() = block_coverage_builder
                    .allocate_conditional_chain_block_coverage_slot(conditional_chain, SourceRangeKind::Then, i);
                *self.block_coverage_else_slots.index_mut(i).m() = block_coverage_builder
                    .allocate_conditional_chain_block_coverage_slot(conditional_chain, SourceRangeKind::Else, i);
                i += 1;
            }
        }
    }

    #[inline]
    // DCHECK_LT(index, then_count);
    pub unsafe fn then_labels_at(&self, index: usize) -> Ptr<BytecodeLabels> {
        *self.then_labels_list.index(index as i32)
    }

    #[inline]
    pub unsafe fn else_labels_at(&self, index: usize) -> Ptr<BytecodeLabels> {
        *self.else_labels_list.index(index as i32)
    }

    #[inline]
    // DCHECK_LT(index, then_count);
    pub unsafe fn block_coverage_then_slot_at(&self, index: usize) -> i32 {
        *self.block_coverage_then_slots.index(index)
    }

    #[inline]
    pub unsafe fn block_coverage_else_slot_at(&self, index: usize) -> i32 {
        *self.block_coverage_else_slots.index(index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalChainControlFlowBuilderVtable {
    pub destroy: unsafe fn(*mut ConditionalChainControlFlowBuilder),
    pub delete: unsafe fn(*mut ConditionalChainControlFlowBuilder),
}

impl rt::Destroy for ConditionalChainControlFlowBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConditionalChainControlFlowBuilder) {
        ConditionalChainControlFlowBuilder::destroy(&*this)
    }
}

pub static CONDITIONAL_CHAIN_CONTROL_FLOW_BUILDER_VTABLE: rt::Const<(
    rt::VTable<ConditionalChainControlFlowBuilderVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConditionalChainControlFlowBuilderVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalControlFlowBuilder {
    pub base: ControlFlowBuilder,
    pub end_labels: BytecodeLabels,
    pub then_labels: BytecodeLabels,
    pub else_labels: BytecodeLabels,
    pub node: Ptr<AstNode>,
    pub block_coverage_then_slot: i32,
    pub block_coverage_else_slot: i32,
    pub block_coverage_builder: Ptr<BlockCoverageBuilder>,
}

rt::derives!(ConditionalControlFlowBuilder, base: ControlFlowBuilder);

impl ConditionalControlFlowBuilder {
    #[inline]
    pub unsafe fn construct(
        &self,
        builder: Ptr<BytecodeArrayBuilder>,
        block_coverage_builder: Ptr<BlockCoverageBuilder>,
        node: Ptr<AstNode>,
    ) {
        *self.p().cast::<ControlFlowBuilder>().m() = ControlFlowBuilder::new(builder);
        self.m().vptr = Ptr::new(rt::table!(CONDITIONAL_CONTROL_FLOW_BUILDER_VTABLE));
        self.end_labels.construct(builder.zone());
        self.then_labels.construct(builder.zone());
        self.else_labels.construct(builder.zone());
        self.m().node = node;
        self.m().block_coverage_builder = block_coverage_builder;
        // DCHECK(node->is_if_statement() || node->IsConditional());
        if !block_coverage_builder.is_null() {
            self.m().block_coverage_then_slot =
                block_coverage_builder.allocate_block_coverage_slot(node.cast(), SourceRangeKind::Then);
            self.m().block_coverage_else_slot =
                block_coverage_builder.allocate_block_coverage_slot(node.cast(), SourceRangeKind::Else);
        }
    }

    #[inline]
    pub unsafe fn then_labels(&self) -> Ptr<BytecodeLabels> { self.then_labels.p() }

    #[inline]
    pub unsafe fn else_labels(&self) -> Ptr<BytecodeLabels> { self.else_labels.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalControlFlowBuilderVtable {
    pub destroy: unsafe fn(*mut ConditionalControlFlowBuilder),
    pub delete: unsafe fn(*mut ConditionalControlFlowBuilder),
}

impl rt::Destroy for ConditionalControlFlowBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConditionalControlFlowBuilder) { ConditionalControlFlowBuilder::destroy(&*this) }
}

pub static CONDITIONAL_CONTROL_FLOW_BUILDER_VTABLE: rt::Const<(rt::VTable<ConditionalControlFlowBuilderVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConditionalControlFlowBuilderVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

impl BreakableControlFlowBuilder {
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(BREAKABLE_CONTROL_FLOW_BUILDER_VTABLE));
        self.bind_break_target();
        rt::dcheck!(self.break_labels.empty() || self.break_labels.is_bound());
        if !self.block_coverage_builder.is_null() {
            self.block_coverage_builder
                .increment_block_counter_zone_object(self.node.cast(), SourceRangeKind::Continuation);
        }
        self.break_labels.destroy();
        ControlFlowBuilder::destroy(self);
    }

    /// Called from the destructor to update sites that emit jumps for break.
    pub unsafe fn bind_break_target(&self) { self.break_labels.bind(self.builder()); }

    pub unsafe fn emit_jump(&self, sites: Ptr<BytecodeLabels>) { self.builder().jump(sites.make()); }

    pub unsafe fn emit_jump_if_true(&self, mode: ToBooleanMode, sites: Ptr<BytecodeLabels>) {
        self.builder().jump_if_true(mode, sites.make());
    }

    pub unsafe fn emit_jump_if_false(&self, mode: ToBooleanMode, sites: Ptr<BytecodeLabels>) {
        self.builder().jump_if_false(mode, sites.make());
    }

    pub unsafe fn emit_jump_if_undefined(&self, sites: Ptr<BytecodeLabels>) {
        self.builder().jump_if_undefined(sites.make());
    }

    pub unsafe fn emit_jump_if_for_in_done(&self, sites: Ptr<BytecodeLabels>, index: Register, cache_length: Register) {
        self.builder().jump_if_for_in_done(sites.make(), index, cache_length);
    }
}

impl LoopBuilder {
    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.continue_labels.empty() || self.continue_labels.is_bound());
        rt::dcheck!(self.end_labels.empty() || self.end_labels.is_bound());
        self.end_labels.destroy();
        self.continue_labels.destroy();
        BreakableControlFlowBuilder::destroy(self);
    }

    pub unsafe fn loop_header(&self) {
        // Jumps from before the loop header into the loop violate ordering
        // requirements of bytecode basic blocks. The only entry into a loop
        // must be the loop header. Surely breaks is okay? Not if nested
        // and misplaced between the headers.
        rt::dcheck!(self.break_labels.empty() && self.continue_labels.empty() && self.end_labels.empty());
        self.builder().bind_bytecode_loop_header(self.loop_header.p());
    }

    pub unsafe fn loop_body(&self) {
        if !self.block_coverage_builder.is_null() {
            self.block_coverage_builder.increment_block_counter(self.block_coverage_body_slot);
        }
    }

    pub unsafe fn jump_to_header(&self, loop_depth: i32, parent_loop: Ptr<Self>) {
        self.bind_loop_end();
        if !parent_loop.is_null() && self.loop_header.offset() == parent_loop.loop_header.offset() {
            // TurboFan can't cope with multiple loops that have the same loop header
            // bytecode offset. If we have an inner loop with the same header offset
            // than its parent loop, we do not create a JumpLoop bytecode. Instead, we
            // Jump to our parent's jump_to_header which in turn can be a JumpLoop or, iff
            // they are a nested inner loop too, a Jump to its parent's jump_to_header.
            parent_loop.jump_to_loop_end();
        } else {
            // Pass the proper loop depth to the backwards branch for triggering OSR.
            // For purposes of OSR, the loop depth is capped at `MAX_OSR_URGENCY - 1`.
            // Once that urgency is reached, all loops become OSR candidates.
            //
            // The loop must have closed form, i.e. all loop elements are within the
            // loop, the loop header precedes the body and next elements in the loop.
            let slot_index = self.feedback_vector_spec.add_jump_loop_slot().to_int();
            self.builder().jump_loop(
                self.loop_header.p(),
                loop_depth.min(FeedbackVector::MAX_OSR_URGENCY - 1),
                self.source_position,
                slot_index,
            );
        }
    }

    pub unsafe fn bind_continue_target(&self) { self.continue_labels.bind(self.builder()); }

    pub unsafe fn bind_loop_end(&self) { self.end_labels.bind(self.builder()); }
}

impl SwitchBuilder {
    pub unsafe fn destroy(&self) {
        self.fall_through.destroy();
        self.default.destroy();
        BreakableControlFlowBuilder::destroy(self);
    }

    pub unsafe fn bind_case_target_for_jump_table(&self, case_value: i32, clause: Ptr<CaseClause>) {
        self.builder().bind_bytecode_jump_table(self.jump_table, case_value);
        self.build_block_coverage(clause);
    }

    pub unsafe fn bind_case_target_for_compare_jump(&self, index: i32, clause: Ptr<CaseClause>) {
        self.builder().bind(self.case_sites.at_mut(index as usize));
        self.build_block_coverage(clause);
    }

    /// This method is called when visiting case comparison operation for |index|.
    /// Inserts a jump_if_true with ToBooleanMode |mode| to a unbound label that is
    /// patched when the corresponding SetCaseTarget is called.
    pub unsafe fn jump_to_case_if_true(&self, mode: ToBooleanMode, index: i32) {
        self.builder().jump_if_true(mode, self.case_sites.at_mut(index as usize));
    }

    /// Precondition: tag is in the accumulator
    pub unsafe fn emit_jump_table_if_exists(&self, min_case: i32, max_case: i32, covered_cases: Ptr<MapCaseClause>) {
        self.builder().switch_on_smi_no_feedback(self.jump_table);
        self.fall_through.bind(self.builder());
        // Bind any uncovered cases.
        let mut j = min_case;
        loop {
            if !covered_cases.contains(j.p()) {
                self.bind_case_target_for_jump_table(j, Ptr::null());
            }
            // Check for the exit condition here rather than the for in case
            // `max_case == INT_MAX` and we can't go above it.
            if j >= max_case {
                break;
            }
            j = j.wrapping_add(1);
        }
    }

    pub unsafe fn bind_default(&self, clause: Ptr<CaseClause>) {
        self.default.bind(self.builder());
        self.build_block_coverage(clause);
    }

    pub unsafe fn jump_to_default(&self) { self.emit_jump(self.default.p()); }

    pub unsafe fn jump_to_fall_through_if_false(&self) {
        self.emit_jump_if_false(ToBooleanMode::AlreadyBoolean, self.fall_through.p());
    }
}

impl TryCatchBuilder {
    pub unsafe fn destroy(&self) {
        if !self.block_coverage_builder.is_null() {
            self.block_coverage_builder
                .increment_block_counter_zone_object(self.statement.cast(), SourceRangeKind::Continuation);
        }
        ControlFlowBuilder::destroy(self);
    }

    pub unsafe fn begin_try(&self, context: Register) { self.builder().mark_try_begin(self.handler_id, context); }

    pub unsafe fn end_try(&self, emit_catch: bool) {
        self.builder().mark_try_end(self.handler_id);
        if emit_catch {
            self.builder().jump(self.exit.p());
            self.builder().mark_handler(self.handler_id, self.catch_prediction);
            if !self.block_coverage_builder.is_null() {
                self.block_coverage_builder
                    .increment_block_counter_zone_object(self.statement.cast(), SourceRangeKind::Catch);
            }
        } else {
            self.builder().drop_handler_entry(self.handler_id);
            if !self.block_coverage_builder.is_null() {
                self.block_coverage_builder.allocate_block_coverage_slot(self.statement.cast(), SourceRangeKind::Catch);
            }
        }
    }

    pub unsafe fn end_catch(&self) { self.builder().bind(self.exit.p()); }
}

impl TryFinallyBuilder {
    pub unsafe fn destroy(&self) {
        if !self.block_coverage_builder.is_null() {
            self.block_coverage_builder
                .increment_block_counter_zone_object(self.statement.cast(), SourceRangeKind::Continuation);
        }
        self.finalization_sites.destroy();
        ControlFlowBuilder::destroy(self);
    }

    pub unsafe fn begin_try(&self, context: Register) { self.builder().mark_try_begin(self.handler_id, context); }

    pub unsafe fn leave_try(&self) { self.builder().jump(self.finalization_sites.make()); }

    pub unsafe fn end_try(&self) { self.builder().mark_try_end(self.handler_id); }

    pub unsafe fn begin_handler(&self) {
        self.builder().bind(self.handler.p());
        self.builder().mark_handler(self.handler_id, self.catch_prediction);
    }

    pub unsafe fn begin_finally(&self) {
        self.finalization_sites.bind(self.builder());
        if !self.block_coverage_builder.is_null() {
            self.block_coverage_builder
                .increment_block_counter_zone_object(self.statement.cast(), SourceRangeKind::Finally);
        }
    }

    pub unsafe fn end_finally(&self) {
        // Nothing to be done here.
    }
}

impl ConditionalChainControlFlowBuilder {
    pub unsafe fn destroy(&self) {
        self.end_labels.bind(self.builder());
        self.end_labels.destroy();
        ControlFlowBuilder::destroy(self);
    }

    pub unsafe fn jump_to_end(&self) { self.builder().jump(self.end_labels.make()); }

    pub unsafe fn then_at(&self, index: usize) {
        // DCHECK_LT(index, then_labels_list.length());
        self.then_labels_at(index).bind(self.builder());
        if !self.block_coverage_builder.is_null() {
            self.block_coverage_builder.increment_block_counter(self.block_coverage_then_slot_at(index));
        }
    }

    pub unsafe fn else_at(&self, index: usize) {
        // DCHECK_LT(index, else_labels_list.length());
        self.else_labels_at(index).bind(self.builder());
        if !self.block_coverage_builder.is_null() {
            self.block_coverage_builder.increment_block_counter(self.block_coverage_else_slot_at(index));
        }
    }
}

impl ConditionalControlFlowBuilder {
    pub unsafe fn destroy(&self) {
        if !self.else_labels.is_bound() {
            self.else_labels.bind(self.builder());
        }
        self.end_labels.bind(self.builder());
        rt::dcheck!(self.end_labels.empty() || self.end_labels.is_bound());
        rt::dcheck!(self.then_labels.empty() || self.then_labels.is_bound());
        rt::dcheck!(self.else_labels.empty() || self.else_labels.is_bound());
        // IfStatement requires a continuation counter, Conditional does not (as it
        // can only contain expressions).
        if !self.block_coverage_builder.is_null() && self.node.is_if_statement() {
            self.block_coverage_builder
                .increment_block_counter_zone_object(self.node.cast(), SourceRangeKind::Continuation);
        }
        self.else_labels.destroy();
        self.then_labels.destroy();
        self.end_labels.destroy();
        ControlFlowBuilder::destroy(self);
    }

    pub unsafe fn jump_to_end(&self) {
        rt::dcheck!(self.end_labels.empty()); // May only be called once.
        self.builder().jump(self.end_labels.make());
    }

    pub unsafe fn then(&self) {
        self.then_labels().bind(self.builder());
        if !self.block_coverage_builder.is_null() {
            self.block_coverage_builder.increment_block_counter(self.block_coverage_then_slot);
        }
    }

    pub unsafe fn else_(&self) {
        self.else_labels().bind(self.builder());
        if !self.block_coverage_builder.is_null() {
            self.block_coverage_builder.increment_block_counter(self.block_coverage_else_slot);
        }
    }
}
