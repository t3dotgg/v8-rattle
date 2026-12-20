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
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{IntVector, ZoneVector};
use crate::src::zone::zone_list::ZoneList;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowBuilder {
    pub vptr: *const rt::Table,
    pub builder: *mut BytecodeArrayBuilder,
}

impl ControlFlowBuilder {
    #[inline]
    pub unsafe fn new(builder: *mut BytecodeArrayBuilder) -> Self {
        Self { vptr: rt::table!(CONTROL_FLOW_BUILDER_VTABLE), builder }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn builder(this: *const Self) -> *mut BytecodeArrayBuilder { (*this).builder }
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
            destroy: ControlFlowBuilder::destroy,
            delete: |p0| unsafe {
                ControlFlowBuilder::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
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
    pub node: *mut AstNode,
    pub block_coverage_builder: *mut BlockCoverageBuilder,
}

impl BreakableControlFlowBuilder {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        builder: *mut BytecodeArrayBuilder,
        block_coverage_builder: *mut BlockCoverageBuilder,
        node: *mut AstNode,
    ) {
        *(this as *mut ControlFlowBuilder) = ControlFlowBuilder::new(builder);
        (*this).base.vptr = rt::table!(BREAKABLE_CONTROL_FLOW_BUILDER_VTABLE);
        BytecodeLabels::construct(&raw mut (*this).break_labels, BytecodeArrayBuilder::zone(builder));
        (*this).node = node;
        (*this).block_coverage_builder = block_coverage_builder;
    }

    /// This method is called when visiting break statements in the AST.
    /// Inserts a jump to an unbound label that is patched when the corresponding
    /// bind_break_target is called.
    #[inline]
    pub unsafe fn break_(this: *mut Self) { Self::emit_jump(this, &raw mut (*this).break_labels); }

    #[inline]
    pub unsafe fn break_if_true(this: *mut Self, mode: ToBooleanMode) {
        Self::emit_jump_if_true(this, mode, &raw mut (*this).break_labels);
    }

    #[inline]
    pub unsafe fn break_if_for_in_done(this: *mut Self, index: Register, cache_length: Register) {
        Self::emit_jump_if_for_in_done(this, &raw mut (*this).break_labels, index, cache_length);
    }

    #[inline]
    pub unsafe fn break_labels(this: *mut Self) -> *mut BytecodeLabels { &raw mut (*this).break_labels }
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
            destroy: BreakableControlFlowBuilder::destroy,
            delete: |p0| unsafe {
                BreakableControlFlowBuilder::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

/// Class to track control flow for block statements (which can break in JS).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockBuilder {
    pub base: BreakableControlFlowBuilder,
}

impl BlockBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BreakableControlFlowBuilder::destroy(this as *mut BreakableControlFlowBuilder);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        builder: *mut BytecodeArrayBuilder,
        block_coverage_builder: *mut BlockCoverageBuilder,
        statement: *mut BreakableStatement,
    ) {
        BreakableControlFlowBuilder::construct(
            this as *mut BreakableControlFlowBuilder,
            builder,
            block_coverage_builder,
            &raw mut (*statement).base.base,
        );
        (*this).base.base.vptr = rt::table!(BLOCK_BUILDER_VTABLE);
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
    unsafe fn destroy(this: *mut BlockBuilder) { BlockBuilder::destroy(this) }
}

pub static BLOCK_BUILDER_VTABLE: rt::Const<(rt::VTable<BlockBuilderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BlockBuilderVtable {
        destroy: BlockBuilder::destroy,
        delete: |p0| unsafe {
            BlockBuilder::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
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
    pub feedback_vector_spec: *mut FeedbackVectorSpec,
}

impl LoopBuilder {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        builder: *mut BytecodeArrayBuilder,
        block_coverage_builder: *mut BlockCoverageBuilder,
        node: *mut AstNode,
        feedback_vector_spec: *mut FeedbackVectorSpec,
    ) {
        BreakableControlFlowBuilder::construct(
            this as *mut BreakableControlFlowBuilder,
            builder,
            block_coverage_builder,
            node,
        );
        (*this).base.base.vptr = rt::table!(LOOP_BUILDER_VTABLE);
        (*this).loop_header = BytecodeLoopHeader::new();
        BytecodeLabels::construct(&raw mut (*this).continue_labels, BytecodeArrayBuilder::zone(builder));
        BytecodeLabels::construct(&raw mut (*this).end_labels, BytecodeArrayBuilder::zone(builder));
        (*this).feedback_vector_spec = feedback_vector_spec;
        if !(*this).base.block_coverage_builder.is_null() {
            (*this).block_coverage_body_slot = BlockCoverageBuilder::allocate_block_coverage_slot(
                (*this).base.block_coverage_builder,
                node as *mut ZoneObject,
                SourceRangeKind::Body,
            );
        }
        (*this).source_position = if !node.is_null() { (*node).position() } else { NO_SOURCE_POSITION };
    }

    /// This method is called when visiting continue statements in the AST.
    /// Inserts a jump to an unbound label that is patched when bind_continue_target
    /// is called.
    #[inline]
    pub unsafe fn continue_(this: *mut Self) {
        BreakableControlFlowBuilder::emit_jump(
            this as *mut BreakableControlFlowBuilder,
            &raw mut (*this).continue_labels,
        );
    }

    #[inline]
    pub unsafe fn continue_if_undefined(this: *mut Self) {
        BreakableControlFlowBuilder::emit_jump_if_undefined(
            this as *mut BreakableControlFlowBuilder,
            &raw mut (*this).continue_labels,
        );
    }

    /// Emit a Jump to our parent_loop's end label which could be a JumpLoop or,
    /// iff they are a nested inner loop with the same loop header bytecode offset
    /// as their parent's, a Jump to its parent's end label.
    #[inline]
    pub unsafe fn jump_to_loop_end(this: *mut Self) {
        BreakableControlFlowBuilder::emit_jump(this as *mut BreakableControlFlowBuilder, &raw mut (*this).end_labels);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopBuilderVtable {
    pub destroy: unsafe fn(*mut LoopBuilder),
    pub delete: unsafe fn(*mut LoopBuilder),
}

impl rt::Destroy for LoopBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoopBuilder) { LoopBuilder::destroy(this) }
}

pub static LOOP_BUILDER_VTABLE: rt::Const<(rt::VTable<LoopBuilderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopBuilderVtable {
        destroy: LoopBuilder::destroy,
        delete: |p0| unsafe {
            LoopBuilder::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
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
    pub jump_table: *mut BytecodeJumpTable,
}

impl SwitchBuilder {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        builder: *mut BytecodeArrayBuilder,
        block_coverage_builder: *mut BlockCoverageBuilder,
        statement: *mut SwitchStatement,
        number_of_cases: i32,
        jump_table: *mut BytecodeJumpTable,
    ) {
        BreakableControlFlowBuilder::construct(
            this as *mut BreakableControlFlowBuilder,
            builder,
            block_coverage_builder,
            &raw mut (*statement).base.base.base,
        );
        (*this).base.base.vptr = rt::table!(SWITCH_BUILDER_VTABLE);
        (*this).case_sites = ZoneVector::new(BytecodeArrayBuilder::zone(builder));
        BytecodeLabels::construct(&raw mut (*this).default, BytecodeArrayBuilder::zone(builder));
        BytecodeLabels::construct(&raw mut (*this).fall_through, BytecodeArrayBuilder::zone(builder));
        (*this).jump_table = jump_table;
        ZoneVector::resize(&raw mut (*this).case_sites, number_of_cases as usize);
    }

    #[inline]
    pub unsafe fn build_block_coverage(this: *mut Self, clause: *mut CaseClause) {
        if !(*this).base.block_coverage_builder.is_null() && !clause.is_null() {
            BlockCoverageBuilder::increment_block_counter_zone_object(
                (*this).base.block_coverage_builder,
                clause as *mut ZoneObject,
                SourceRangeKind::Body,
            );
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
    unsafe fn destroy(this: *mut SwitchBuilder) { SwitchBuilder::destroy(this) }
}

pub static SWITCH_BUILDER_VTABLE: rt::Const<(rt::VTable<SwitchBuilderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwitchBuilderVtable {
        destroy: SwitchBuilder::destroy,
        delete: |p0| unsafe {
            SwitchBuilder::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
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
    pub block_coverage_builder: *mut BlockCoverageBuilder,
    pub statement: *mut TryCatchStatement,
}

impl TryCatchBuilder {
    #[inline]
    pub unsafe fn new(
        builder: *mut BytecodeArrayBuilder,
        block_coverage_builder: *mut BlockCoverageBuilder,
        statement: *mut TryCatchStatement,
        catch_prediction: CatchPrediction,
    ) -> Self {
        let mut this = Self {
            base: ControlFlowBuilder::new(builder),
            handler_id: BytecodeArrayBuilder::new_handler_entry(builder),
            catch_prediction,
            exit: BytecodeLabel::new(),
            block_coverage_builder,
            statement,
        };
        this.base.vptr = rt::table!(TRY_CATCH_BUILDER_VTABLE);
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
    unsafe fn destroy(this: *mut TryCatchBuilder) { TryCatchBuilder::destroy(this) }
}

pub static TRY_CATCH_BUILDER_VTABLE: rt::Const<(rt::VTable<TryCatchBuilderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TryCatchBuilderVtable {
        destroy: TryCatchBuilder::destroy,
        delete: |p0| unsafe {
            TryCatchBuilder::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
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
    pub block_coverage_builder: *mut BlockCoverageBuilder,
    pub statement: *mut TryFinallyStatement,
}

impl TryFinallyBuilder {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        builder: *mut BytecodeArrayBuilder,
        block_coverage_builder: *mut BlockCoverageBuilder,
        statement: *mut TryFinallyStatement,
        catch_prediction: CatchPrediction,
    ) {
        *(this as *mut ControlFlowBuilder) = ControlFlowBuilder::new(builder);
        (*this).base.vptr = rt::table!(TRY_FINALLY_BUILDER_VTABLE);
        (*this).handler_id = BytecodeArrayBuilder::new_handler_entry(builder);
        (*this).catch_prediction = catch_prediction;
        (*this).handler = BytecodeLabel::new();
        BytecodeLabels::construct(&raw mut (*this).finalization_sites, BytecodeArrayBuilder::zone(builder));
        (*this).block_coverage_builder = block_coverage_builder;
        (*this).statement = statement;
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
    unsafe fn destroy(this: *mut TryFinallyBuilder) { TryFinallyBuilder::destroy(this) }
}

pub static TRY_FINALLY_BUILDER_VTABLE: rt::Const<(rt::VTable<TryFinallyBuilderVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TryFinallyBuilderVtable {
            destroy: TryFinallyBuilder::destroy,
            delete: |p0| unsafe {
                TryFinallyBuilder::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalChainControlFlowBuilder {
    pub base: ControlFlowBuilder,
    pub end_labels: BytecodeLabels,
    pub then_count: usize,
    pub then_labels_list: ZoneList<*mut BytecodeLabels>,
    pub else_labels_list: ZoneList<*mut BytecodeLabels>,
    pub block_coverage_then_slots: IntVector,
    pub block_coverage_else_slots: IntVector,
    pub block_coverage_builder: *mut BlockCoverageBuilder,
}

impl ConditionalChainControlFlowBuilder {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        builder: *mut BytecodeArrayBuilder,
        block_coverage_builder: *mut BlockCoverageBuilder,
        node: *mut AstNode,
        then_count: usize,
    ) {
        *(this as *mut ControlFlowBuilder) = ControlFlowBuilder::new(builder);
        (*this).base.vptr = rt::table!(CONDITIONAL_CHAIN_CONTROL_FLOW_BUILDER_VTABLE);
        BytecodeLabels::construct(&raw mut (*this).end_labels, BytecodeArrayBuilder::zone(builder));
        (*this).then_count = then_count;
        (*this).then_labels_list = ZoneList::new((*this).then_count as i32, BytecodeArrayBuilder::zone(builder));
        (*this).else_labels_list = ZoneList::new((*this).then_count as i32, BytecodeArrayBuilder::zone(builder));
        (*this).block_coverage_then_slots =
            IntVector::with_size_i32((*this).then_count, BytecodeArrayBuilder::zone(builder));
        (*this).block_coverage_else_slots =
            IntVector::with_size_i32((*this).then_count, BytecodeArrayBuilder::zone(builder));
        (*this).block_coverage_builder = block_coverage_builder;
        rt::dcheck!((*node).is_conditional_chain());
        let zone = BytecodeArrayBuilder::zone(builder);
        let mut i: usize = 0;
        while i < (*this).then_count {
            ZoneList::add_2(&raw mut (*this).then_labels_list, Zone::make_zone::<BytecodeLabels>(zone, zone), zone);
            ZoneList::add_2(&raw mut (*this).else_labels_list, Zone::make_zone::<BytecodeLabels>(zone, zone), zone);
            i += 1;
        }
        if !block_coverage_builder.is_null() {
            let conditional_chain = AstNode::as_conditional_chain(node);
            IntVector::resize_i32(&raw mut (*this).block_coverage_then_slots, (*this).then_count);
            IntVector::resize_i32(&raw mut (*this).block_coverage_else_slots, (*this).then_count);
            let mut i: usize = 0;
            while i < (*this).then_count {
                *IntVector::index_mut(&raw mut (*this).block_coverage_then_slots, i) =
                    BlockCoverageBuilder::allocate_conditional_chain_block_coverage_slot(
                        block_coverage_builder,
                        conditional_chain,
                        SourceRangeKind::Then,
                        i,
                    );
                *IntVector::index_mut(&raw mut (*this).block_coverage_else_slots, i) =
                    BlockCoverageBuilder::allocate_conditional_chain_block_coverage_slot(
                        block_coverage_builder,
                        conditional_chain,
                        SourceRangeKind::Else,
                        i,
                    );
                i += 1;
            }
        }
    }

    #[inline]
    // DCHECK_LT(index, then_count);
    pub unsafe fn then_labels_at(this: *mut Self, index: usize) -> *mut BytecodeLabels {
        *ZoneList::index(&raw const (*this).then_labels_list, index as i32)
    }

    #[inline]
    pub unsafe fn else_labels_at(this: *mut Self, index: usize) -> *mut BytecodeLabels {
        *ZoneList::index(&raw const (*this).else_labels_list, index as i32)
    }

    #[inline]
    // DCHECK_LT(index, then_count);
    pub unsafe fn block_coverage_then_slot_at(this: *const Self, index: usize) -> i32 {
        *IntVector::index(&raw const (*this).block_coverage_then_slots, index)
    }

    #[inline]
    pub unsafe fn block_coverage_else_slot_at(this: *const Self, index: usize) -> i32 {
        *IntVector::index(&raw const (*this).block_coverage_else_slots, index)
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
        ConditionalChainControlFlowBuilder::destroy(this)
    }
}

pub static CONDITIONAL_CHAIN_CONTROL_FLOW_BUILDER_VTABLE: rt::Const<(
    rt::VTable<ConditionalChainControlFlowBuilderVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConditionalChainControlFlowBuilderVtable {
        destroy: ConditionalChainControlFlowBuilder::destroy,
        delete: |p0| unsafe {
            ConditionalChainControlFlowBuilder::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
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
    pub node: *mut AstNode,
    pub block_coverage_then_slot: i32,
    pub block_coverage_else_slot: i32,
    pub block_coverage_builder: *mut BlockCoverageBuilder,
}

impl ConditionalControlFlowBuilder {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        builder: *mut BytecodeArrayBuilder,
        block_coverage_builder: *mut BlockCoverageBuilder,
        node: *mut AstNode,
    ) {
        *(this as *mut ControlFlowBuilder) = ControlFlowBuilder::new(builder);
        (*this).base.vptr = rt::table!(CONDITIONAL_CONTROL_FLOW_BUILDER_VTABLE);
        BytecodeLabels::construct(&raw mut (*this).end_labels, BytecodeArrayBuilder::zone(builder));
        BytecodeLabels::construct(&raw mut (*this).then_labels, BytecodeArrayBuilder::zone(builder));
        BytecodeLabels::construct(&raw mut (*this).else_labels, BytecodeArrayBuilder::zone(builder));
        (*this).node = node;
        (*this).block_coverage_builder = block_coverage_builder;
        // DCHECK(node->is_if_statement() || node->IsConditional());
        if !block_coverage_builder.is_null() {
            (*this).block_coverage_then_slot = BlockCoverageBuilder::allocate_block_coverage_slot(
                block_coverage_builder,
                node as *mut ZoneObject,
                SourceRangeKind::Then,
            );
            (*this).block_coverage_else_slot = BlockCoverageBuilder::allocate_block_coverage_slot(
                block_coverage_builder,
                node as *mut ZoneObject,
                SourceRangeKind::Else,
            );
        }
    }

    #[inline]
    pub unsafe fn then_labels(this: *mut Self) -> *mut BytecodeLabels { &raw mut (*this).then_labels }

    #[inline]
    pub unsafe fn else_labels(this: *mut Self) -> *mut BytecodeLabels { &raw mut (*this).else_labels }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalControlFlowBuilderVtable {
    pub destroy: unsafe fn(*mut ConditionalControlFlowBuilder),
    pub delete: unsafe fn(*mut ConditionalControlFlowBuilder),
}

impl rt::Destroy for ConditionalControlFlowBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConditionalControlFlowBuilder) { ConditionalControlFlowBuilder::destroy(this) }
}

pub static CONDITIONAL_CONTROL_FLOW_BUILDER_VTABLE: rt::Const<(rt::VTable<ConditionalControlFlowBuilderVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConditionalControlFlowBuilderVtable {
            destroy: ConditionalControlFlowBuilder::destroy,
            delete: |p0| unsafe {
                ConditionalControlFlowBuilder::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl BreakableControlFlowBuilder {
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(BREAKABLE_CONTROL_FLOW_BUILDER_VTABLE);
        Self::bind_break_target(this);
        rt::dcheck!(
            BytecodeLabels::empty(&raw const (*this).break_labels)
                || BytecodeLabels::is_bound(&raw const (*this).break_labels)
        );
        if !(*this).block_coverage_builder.is_null() {
            BlockCoverageBuilder::increment_block_counter_zone_object(
                (*this).block_coverage_builder,
                (*this).node as *mut ZoneObject,
                SourceRangeKind::Continuation,
            );
        }
        BytecodeLabels::destroy(&raw mut (*this).break_labels);
        ControlFlowBuilder::destroy(this as *mut ControlFlowBuilder);
    }

    /// Called from the destructor to update sites that emit jumps for break.
    pub unsafe fn bind_break_target(this: *mut Self) {
        BytecodeLabels::bind(
            &raw mut (*this).break_labels,
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
        );
    }

    pub unsafe fn emit_jump(this: *mut Self, sites: *mut BytecodeLabels) {
        BytecodeArrayBuilder::jump(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            BytecodeLabels::make(sites),
        );
    }

    pub unsafe fn emit_jump_if_true(this: *mut Self, mode: ToBooleanMode, sites: *mut BytecodeLabels) {
        BytecodeArrayBuilder::jump_if_true(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            mode,
            BytecodeLabels::make(sites),
        );
    }

    pub unsafe fn emit_jump_if_false(this: *mut Self, mode: ToBooleanMode, sites: *mut BytecodeLabels) {
        BytecodeArrayBuilder::jump_if_false(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            mode,
            BytecodeLabels::make(sites),
        );
    }

    pub unsafe fn emit_jump_if_undefined(this: *mut Self, sites: *mut BytecodeLabels) {
        BytecodeArrayBuilder::jump_if_undefined(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            BytecodeLabels::make(sites),
        );
    }

    pub unsafe fn emit_jump_if_for_in_done(
        this: *mut Self,
        sites: *mut BytecodeLabels,
        index: Register,
        cache_length: Register,
    ) {
        BytecodeArrayBuilder::jump_if_for_in_done(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            BytecodeLabels::make(sites),
            index,
            cache_length,
        );
    }
}

impl LoopBuilder {
    pub unsafe fn destroy(this: *mut Self) {
        rt::dcheck!(
            BytecodeLabels::empty(&raw const (*this).continue_labels)
                || BytecodeLabels::is_bound(&raw const (*this).continue_labels)
        );
        rt::dcheck!(
            BytecodeLabels::empty(&raw const (*this).end_labels)
                || BytecodeLabels::is_bound(&raw const (*this).end_labels)
        );
        BytecodeLabels::destroy(&raw mut (*this).end_labels);
        BytecodeLabels::destroy(&raw mut (*this).continue_labels);
        BreakableControlFlowBuilder::destroy(this as *mut BreakableControlFlowBuilder);
    }

    pub unsafe fn loop_header(this: *mut Self) {
        // Jumps from before the loop header into the loop violate ordering
        // requirements of bytecode basic blocks. The only entry into a loop
        // must be the loop header. Surely breaks is okay? Not if nested
        // and misplaced between the headers.
        rt::dcheck!(
            BytecodeLabels::empty(&raw const (*this).base.break_labels)
                && BytecodeLabels::empty(&raw const (*this).continue_labels)
                && BytecodeLabels::empty(&raw const (*this).end_labels)
        );
        BytecodeArrayBuilder::bind_bytecode_loop_header(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            &raw mut (*this).loop_header,
        );
    }

    pub unsafe fn loop_body(this: *mut Self) {
        if !(*this).base.block_coverage_builder.is_null() {
            BlockCoverageBuilder::increment_block_counter(
                (*this).base.block_coverage_builder,
                (*this).block_coverage_body_slot,
            );
        }
    }

    pub unsafe fn jump_to_header(this: *mut Self, loop_depth: i32, parent_loop: *mut Self) {
        Self::bind_loop_end(this);
        if !parent_loop.is_null() && (*this).loop_header.offset() == (*parent_loop).loop_header.offset() {
            // TurboFan can't cope with multiple loops that have the same loop header
            // bytecode offset. If we have an inner loop with the same header offset
            // than its parent loop, we do not create a JumpLoop bytecode. Instead, we
            // Jump to our parent's jump_to_header which in turn can be a JumpLoop or, iff
            // they are a nested inner loop too, a Jump to its parent's jump_to_header.
            Self::jump_to_loop_end(parent_loop);
        } else {
            // Pass the proper loop depth to the backwards branch for triggering OSR.
            // For purposes of OSR, the loop depth is capped at `MAX_OSR_URGENCY - 1`.
            // Once that urgency is reached, all loops become OSR candidates.
            //
            // The loop must have closed form, i.e. all loop elements are within the
            // loop, the loop header precedes the body and next elements in the loop.
            let slot_index = FeedbackVectorSpec::add_jump_loop_slot((*this).feedback_vector_spec).to_int();
            BytecodeArrayBuilder::jump_loop(
                ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
                &raw mut (*this).loop_header,
                loop_depth.min(FeedbackVector::MAX_OSR_URGENCY - 1),
                (*this).source_position,
                slot_index,
            );
        }
    }

    pub unsafe fn bind_continue_target(this: *mut Self) {
        BytecodeLabels::bind(
            &raw mut (*this).continue_labels,
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
        );
    }

    pub unsafe fn bind_loop_end(this: *mut Self) {
        BytecodeLabels::bind(
            &raw mut (*this).end_labels,
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
        );
    }
}

impl SwitchBuilder {
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeLabels::destroy(&raw mut (*this).fall_through);
        BytecodeLabels::destroy(&raw mut (*this).default);
        BreakableControlFlowBuilder::destroy(this as *mut BreakableControlFlowBuilder);
    }

    pub unsafe fn bind_case_target_for_jump_table(this: *mut Self, case_value: i32, clause: *mut CaseClause) {
        BytecodeArrayBuilder::bind_bytecode_jump_table(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            (*this).jump_table,
            case_value,
        );
        Self::build_block_coverage(this, clause);
    }

    pub unsafe fn bind_case_target_for_compare_jump(this: *mut Self, index: i32, clause: *mut CaseClause) {
        BytecodeArrayBuilder::bind(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            ZoneVector::at_mut(&raw mut (*this).case_sites, index as usize),
        );
        Self::build_block_coverage(this, clause);
    }

    /// This method is called when visiting case comparison operation for |index|.
    /// Inserts a jump_if_true with ToBooleanMode |mode| to a unbound label that is
    /// patched when the corresponding SetCaseTarget is called.
    pub unsafe fn jump_to_case_if_true(this: *mut Self, mode: ToBooleanMode, index: i32) {
        BytecodeArrayBuilder::jump_if_true(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            mode,
            ZoneVector::at_mut(&raw mut (*this).case_sites, index as usize),
        );
    }

    /// Precondition: tag is in the accumulator
    pub unsafe fn emit_jump_table_if_exists(
        this: *mut Self,
        min_case: i32,
        max_case: i32,
        covered_cases: *mut MapCaseClause,
    ) {
        BytecodeArrayBuilder::switch_on_smi_no_feedback(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            (*this).jump_table,
        );
        BytecodeLabels::bind(
            &raw mut (*this).fall_through,
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
        );
        // Bind any uncovered cases.
        let mut j = min_case;
        loop {
            if !MapCaseClause::contains(covered_cases, &raw const j) {
                Self::bind_case_target_for_jump_table(this, j, ptr::null_mut());
            }
            // Check for the exit condition here rather than the for in case
            // `max_case == INT_MAX` and we can't go above it.
            if j >= max_case {
                break;
            }
            j = j.wrapping_add(1);
        }
    }

    pub unsafe fn bind_default(this: *mut Self, clause: *mut CaseClause) {
        BytecodeLabels::bind(&raw mut (*this).default, ControlFlowBuilder::builder(this as *const ControlFlowBuilder));
        Self::build_block_coverage(this, clause);
    }

    pub unsafe fn jump_to_default(this: *mut Self) {
        BreakableControlFlowBuilder::emit_jump(this as *mut BreakableControlFlowBuilder, &raw mut (*this).default);
    }

    pub unsafe fn jump_to_fall_through_if_false(this: *mut Self) {
        BreakableControlFlowBuilder::emit_jump_if_false(
            this as *mut BreakableControlFlowBuilder,
            ToBooleanMode::AlreadyBoolean,
            &raw mut (*this).fall_through,
        );
    }
}

impl TryCatchBuilder {
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).block_coverage_builder.is_null() {
            BlockCoverageBuilder::increment_block_counter_zone_object(
                (*this).block_coverage_builder,
                (*this).statement as *mut ZoneObject,
                SourceRangeKind::Continuation,
            );
        }
        ControlFlowBuilder::destroy(this as *mut ControlFlowBuilder);
    }

    pub unsafe fn begin_try(this: *mut Self, context: Register) {
        BytecodeArrayBuilder::mark_try_begin(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            (*this).handler_id,
            context,
        );
    }

    pub unsafe fn end_try(this: *mut Self, emit_catch: bool) {
        BytecodeArrayBuilder::mark_try_end(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            (*this).handler_id,
        );
        if emit_catch {
            BytecodeArrayBuilder::jump(
                ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
                &raw mut (*this).exit,
            );
            BytecodeArrayBuilder::mark_handler(
                ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
                (*this).handler_id,
                (*this).catch_prediction,
            );
            if !(*this).block_coverage_builder.is_null() {
                BlockCoverageBuilder::increment_block_counter_zone_object(
                    (*this).block_coverage_builder,
                    (*this).statement as *mut ZoneObject,
                    SourceRangeKind::Catch,
                );
            }
        } else {
            BytecodeArrayBuilder::drop_handler_entry(
                ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
                (*this).handler_id,
            );
            if !(*this).block_coverage_builder.is_null() {
                BlockCoverageBuilder::allocate_block_coverage_slot(
                    (*this).block_coverage_builder,
                    (*this).statement as *mut ZoneObject,
                    SourceRangeKind::Catch,
                );
            }
        }
    }

    pub unsafe fn end_catch(this: *mut Self) {
        BytecodeArrayBuilder::bind(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            &raw mut (*this).exit,
        );
    }
}

impl TryFinallyBuilder {
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).block_coverage_builder.is_null() {
            BlockCoverageBuilder::increment_block_counter_zone_object(
                (*this).block_coverage_builder,
                (*this).statement as *mut ZoneObject,
                SourceRangeKind::Continuation,
            );
        }
        BytecodeLabels::destroy(&raw mut (*this).finalization_sites);
        ControlFlowBuilder::destroy(this as *mut ControlFlowBuilder);
    }

    pub unsafe fn begin_try(this: *mut Self, context: Register) {
        BytecodeArrayBuilder::mark_try_begin(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            (*this).handler_id,
            context,
        );
    }

    pub unsafe fn leave_try(this: *mut Self) {
        BytecodeArrayBuilder::jump(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            BytecodeLabels::make(&raw mut (*this).finalization_sites),
        );
    }

    pub unsafe fn end_try(this: *mut Self) {
        BytecodeArrayBuilder::mark_try_end(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            (*this).handler_id,
        );
    }

    pub unsafe fn begin_handler(this: *mut Self) {
        BytecodeArrayBuilder::bind(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            &raw mut (*this).handler,
        );
        BytecodeArrayBuilder::mark_handler(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            (*this).handler_id,
            (*this).catch_prediction,
        );
    }

    pub unsafe fn begin_finally(this: *mut Self) {
        BytecodeLabels::bind(
            &raw mut (*this).finalization_sites,
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
        );
        if !(*this).block_coverage_builder.is_null() {
            BlockCoverageBuilder::increment_block_counter_zone_object(
                (*this).block_coverage_builder,
                (*this).statement as *mut ZoneObject,
                SourceRangeKind::Finally,
            );
        }
    }

    pub unsafe fn end_finally(this: *mut Self) {
        // Nothing to be done here.
    }
}

impl ConditionalChainControlFlowBuilder {
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeLabels::bind(
            &raw mut (*this).end_labels,
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
        );
        BytecodeLabels::destroy(&raw mut (*this).end_labels);
        ControlFlowBuilder::destroy(this as *mut ControlFlowBuilder);
    }

    pub unsafe fn jump_to_end(this: *mut Self) {
        BytecodeArrayBuilder::jump(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            BytecodeLabels::make(&raw mut (*this).end_labels),
        );
    }

    pub unsafe fn then_at(this: *mut Self, index: usize) {
        // DCHECK_LT(index, then_labels_list.length());
        BytecodeLabels::bind(
            Self::then_labels_at(this, index),
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
        );
        if !(*this).block_coverage_builder.is_null() {
            BlockCoverageBuilder::increment_block_counter(
                (*this).block_coverage_builder,
                Self::block_coverage_then_slot_at(this, index),
            );
        }
    }

    pub unsafe fn else_at(this: *mut Self, index: usize) {
        // DCHECK_LT(index, else_labels_list.length());
        BytecodeLabels::bind(
            Self::else_labels_at(this, index),
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
        );
        if !(*this).block_coverage_builder.is_null() {
            BlockCoverageBuilder::increment_block_counter(
                (*this).block_coverage_builder,
                Self::block_coverage_else_slot_at(this, index),
            );
        }
    }
}

impl ConditionalControlFlowBuilder {
    pub unsafe fn destroy(this: *mut Self) {
        if !BytecodeLabels::is_bound(&raw const (*this).else_labels) {
            BytecodeLabels::bind(
                &raw mut (*this).else_labels,
                ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            );
        }
        BytecodeLabels::bind(
            &raw mut (*this).end_labels,
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
        );
        rt::dcheck!(
            BytecodeLabels::empty(&raw const (*this).end_labels)
                || BytecodeLabels::is_bound(&raw const (*this).end_labels)
        );
        rt::dcheck!(
            BytecodeLabels::empty(&raw const (*this).then_labels)
                || BytecodeLabels::is_bound(&raw const (*this).then_labels)
        );
        rt::dcheck!(
            BytecodeLabels::empty(&raw const (*this).else_labels)
                || BytecodeLabels::is_bound(&raw const (*this).else_labels)
        );
        // IfStatement requires a continuation counter, Conditional does not (as it
        // can only contain expressions).
        if !(*this).block_coverage_builder.is_null() && (*(*this).node).is_if_statement() {
            BlockCoverageBuilder::increment_block_counter_zone_object(
                (*this).block_coverage_builder,
                (*this).node as *mut ZoneObject,
                SourceRangeKind::Continuation,
            );
        }
        BytecodeLabels::destroy(&raw mut (*this).else_labels);
        BytecodeLabels::destroy(&raw mut (*this).then_labels);
        BytecodeLabels::destroy(&raw mut (*this).end_labels);
        ControlFlowBuilder::destroy(this as *mut ControlFlowBuilder);
    }

    pub unsafe fn jump_to_end(this: *mut Self) {
        rt::dcheck!(BytecodeLabels::empty(&raw const (*this).end_labels)); // May only be called once.
        BytecodeArrayBuilder::jump(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            BytecodeLabels::make(&raw mut (*this).end_labels),
        );
    }

    pub unsafe fn then(this: *mut Self) {
        BytecodeLabels::bind(Self::then_labels(this), ControlFlowBuilder::builder(this as *const ControlFlowBuilder));
        if !(*this).block_coverage_builder.is_null() {
            BlockCoverageBuilder::increment_block_counter(
                (*this).block_coverage_builder,
                (*this).block_coverage_then_slot,
            );
        }
    }

    pub unsafe fn else_(this: *mut Self) {
        BytecodeLabels::bind(Self::else_labels(this), ControlFlowBuilder::builder(this as *const ControlFlowBuilder));
        if !(*this).block_coverage_builder.is_null() {
            BlockCoverageBuilder::increment_block_counter(
                (*this).block_coverage_builder,
                (*this).block_coverage_else_slot,
            );
        }
    }
}
