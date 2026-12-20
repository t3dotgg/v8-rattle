// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/control-flow-builders.cc, src/interpreter/control-flow-builders.h

use crate::lib::map::map_i32_CaseClause_ptr;
use crate::src::ast::ast::{
    AstNode, BreakableStatement, CaseClause, SwitchStatement, TryCatchStatement, TryFinallyStatement,
};
use crate::src::ast::ast_source_ranges::source_range_kind;
use crate::src::codegen::handler_table::HandlerTable_CatchPrediction;
use crate::src::common::globals::kNoSourcePosition;
use crate::src::interpreter::block_coverage_builder::BlockCoverageBuilder;
use crate::src::interpreter::bytecode_array_builder::{
    BytecodeArrayBuilder, BytecodeArrayBuilder_ToBooleanMode, bytecode_array_builder_to_boolean_mode,
};
use crate::src::interpreter::bytecode_jump_table::BytecodeJumpTable;
use crate::src::interpreter::bytecode_label::{BytecodeLabel, BytecodeLabels, BytecodeLoopHeader};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::objects::feedback_vector::{FeedbackVector, FeedbackVectorSpec};
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::ZoneVector;
use crate::src::zone::zone_list::ZoneList;

impl BreakableControlFlowBuilder {
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const BreakableControlFlowBuilder_VTABLE.0.0.slots as *const rt::Table;
        Self::BindBreakTarget(this);
        if !(*this).block_coverage_builder_.is_null() {
            BlockCoverageBuilder::IncrementBlockCounter_ZoneObject_ptr(
                (*this).block_coverage_builder_,
                (*this).node_ as *mut ZoneObject,
                source_range_kind::kContinuation,
            );
        }
        BytecodeLabels::dtor(&raw mut (*this).break_labels_);
        ControlFlowBuilder::dtor(this as *mut ControlFlowBuilder);
    }

    /// Called from the destructor to update sites that emit jumps for break.
    pub unsafe fn BindBreakTarget(this: *mut Self) {
        BytecodeLabels::Bind(
            &raw mut (*this).break_labels_,
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
        );
    }

    pub unsafe fn EmitJump(this: *mut Self, sites: *mut BytecodeLabels) {
        BytecodeArrayBuilder::Jump(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            BytecodeLabels::New(sites),
        );
    }

    pub unsafe fn EmitJumpIfTrue(
        this: *mut Self,
        mode: BytecodeArrayBuilder_ToBooleanMode,
        sites: *mut BytecodeLabels,
    ) {
        BytecodeArrayBuilder::JumpIfTrue(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            mode,
            BytecodeLabels::New(sites),
        );
    }

    pub unsafe fn EmitJumpIfFalse(
        this: *mut Self,
        mode: BytecodeArrayBuilder_ToBooleanMode,
        sites: *mut BytecodeLabels,
    ) {
        BytecodeArrayBuilder::JumpIfFalse(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            mode,
            BytecodeLabels::New(sites),
        );
    }

    pub unsafe fn EmitJumpIfUndefined(this: *mut Self, sites: *mut BytecodeLabels) {
        BytecodeArrayBuilder::JumpIfUndefined(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            BytecodeLabels::New(sites),
        );
    }

    pub unsafe fn EmitJumpIfForInDone(
        this: *mut Self,
        sites: *mut BytecodeLabels,
        index: Register,
        cache_length: Register,
    ) {
        BytecodeArrayBuilder::JumpIfForInDone(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            BytecodeLabels::New(sites),
            index,
            cache_length,
        );
    }
}

impl LoopBuilder {
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeLabels::dtor(&raw mut (*this).end_labels_);
        BytecodeLabels::dtor(&raw mut (*this).continue_labels_);
        BreakableControlFlowBuilder::dtor(this as *mut BreakableControlFlowBuilder);
    }

    pub unsafe fn LoopHeader(this: *mut Self) {
        // Jumps from before the loop header into the loop violate ordering
        // requirements of bytecode basic blocks. The only entry into a loop
        // must be the loop header. Surely breaks is okay? Not if nested
        // and misplaced between the headers.
        BytecodeArrayBuilder::Bind_BytecodeLoopHeader_ptr(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            &raw mut (*this).loop_header_,
        );
    }

    pub unsafe fn LoopBody(this: *mut Self) {
        if !(*this).base.block_coverage_builder_.is_null() {
            BlockCoverageBuilder::IncrementBlockCounter(
                (*this).base.block_coverage_builder_,
                (*this).block_coverage_body_slot_,
            );
        }
    }

    pub unsafe fn JumpToHeader(this: *mut Self, loop_depth: i32, parent_loop: *mut Self) {
        Self::BindLoopEnd(this);
        if !parent_loop.is_null() && (*this).loop_header_.offset() == (*parent_loop).loop_header_.offset() {
            // TurboFan can't cope with multiple loops that have the same loop header
            // bytecode offset. If we have an inner loop with the same header offset
            // than its parent loop, we do not create a JumpLoop bytecode. Instead, we
            // Jump to our parent's JumpToHeader which in turn can be a JumpLoop or, iff
            // they are a nested inner loop too, a Jump to its parent's JumpToHeader.
            Self::JumpToLoopEnd(parent_loop);
        } else {
            // Pass the proper loop depth to the backwards branch for triggering OSR.
            // For purposes of OSR, the loop depth is capped at `kMaxOsrUrgency - 1`.
            // Once that urgency is reached, all loops become OSR candidates.
            //
            // The loop must have closed form, i.e. all loop elements are within the
            // loop, the loop header precedes the body and next elements in the loop.
            let slot_index = FeedbackVectorSpec::AddJumpLoopSlot((*this).feedback_vector_spec_).ToInt();
            BytecodeArrayBuilder::JumpLoop(
                ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
                &raw mut (*this).loop_header_,
                loop_depth.min(FeedbackVector::kMaxOsrUrgency - 1),
                (*this).source_position_,
                slot_index,
            );
        }
    }

    pub unsafe fn BindContinueTarget(this: *mut Self) {
        BytecodeLabels::Bind(
            &raw mut (*this).continue_labels_,
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
        );
    }

    pub unsafe fn BindLoopEnd(this: *mut Self) {
        BytecodeLabels::Bind(
            &raw mut (*this).end_labels_,
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
        );
    }
}

impl SwitchBuilder {
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeLabels::dtor(&raw mut (*this).fall_through_);
        BytecodeLabels::dtor(&raw mut (*this).default_);
        BreakableControlFlowBuilder::dtor(this as *mut BreakableControlFlowBuilder);
    }

    pub unsafe fn BindCaseTargetForJumpTable(this: *mut Self, case_value: i32, clause: *mut CaseClause) {
        BytecodeArrayBuilder::Bind_BytecodeJumpTable_ptr(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            (*this).jump_table_,
            case_value,
        );
        Self::BuildBlockCoverage(this, clause);
    }

    pub unsafe fn BindCaseTargetForCompareJump(this: *mut Self, index: i32, clause: *mut CaseClause) {
        BytecodeArrayBuilder::Bind(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            ZoneVector::<BytecodeLabel>::at(&raw mut (*this).case_sites_, index as usize),
        );
        Self::BuildBlockCoverage(this, clause);
    }

    /// This method is called when visiting case comparison operation for |index|.
    /// Inserts a JumpIfTrue with ToBooleanMode |mode| to a unbound label that is
    /// patched when the corresponding SetCaseTarget is called.
    pub unsafe fn JumpToCaseIfTrue(this: *mut Self, mode: BytecodeArrayBuilder_ToBooleanMode, index: i32) {
        BytecodeArrayBuilder::JumpIfTrue(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            mode,
            ZoneVector::<BytecodeLabel>::at(&raw mut (*this).case_sites_, index as usize),
        );
    }

    /// Precondition: tag is in the accumulator
    pub unsafe fn EmitJumpTableIfExists(
        this: *mut Self,
        min_case: i32,
        max_case: i32,
        covered_cases: *mut map_i32_CaseClause_ptr,
    ) {
        BytecodeArrayBuilder::SwitchOnSmiNoFeedback(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            (*this).jump_table_,
        );
        BytecodeLabels::Bind(
            &raw mut (*this).fall_through_,
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
        );
        // Bind any uncovered cases.
        let mut j = min_case;
        loop {
            if !map_i32_CaseClause_ptr::contains(covered_cases, &raw const j) {
                Self::BindCaseTargetForJumpTable(this, j, std::ptr::null_mut::<CaseClause>());
            }
            // Check for the exit condition here rather than the for in case
            // `max_case == INT_MAX` and we can't go above it.
            if j >= max_case {
                break;
            }
            j = j.wrapping_add(1);
        }
    }

    pub unsafe fn BindDefault(this: *mut Self, clause: *mut CaseClause) {
        BytecodeLabels::Bind(&raw mut (*this).default_, ControlFlowBuilder::builder(this as *const ControlFlowBuilder));
        Self::BuildBlockCoverage(this, clause);
    }

    pub unsafe fn JumpToDefault(this: *mut Self) {
        BreakableControlFlowBuilder::EmitJump(this as *mut BreakableControlFlowBuilder, &raw mut (*this).default_);
    }

    pub unsafe fn JumpToFallThroughIfFalse(this: *mut Self) {
        BreakableControlFlowBuilder::EmitJumpIfFalse(
            this as *mut BreakableControlFlowBuilder,
            bytecode_array_builder_to_boolean_mode::kAlreadyBoolean,
            &raw mut (*this).fall_through_,
        );
    }
}

impl TryCatchBuilder {
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).block_coverage_builder_.is_null() {
            BlockCoverageBuilder::IncrementBlockCounter_ZoneObject_ptr(
                (*this).block_coverage_builder_,
                (*this).statement_ as *mut ZoneObject,
                source_range_kind::kContinuation,
            );
        }
        ControlFlowBuilder::dtor(this as *mut ControlFlowBuilder);
    }

    pub unsafe fn BeginTry(this: *mut Self, context: Register) {
        BytecodeArrayBuilder::MarkTryBegin(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            (*this).handler_id_,
            context,
        );
    }

    pub unsafe fn EndTry(this: *mut Self, emit_catch: bool) {
        BytecodeArrayBuilder::MarkTryEnd(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            (*this).handler_id_,
        );
        if emit_catch {
            BytecodeArrayBuilder::Jump(
                ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
                &raw mut (*this).exit_,
            );
            BytecodeArrayBuilder::MarkHandler(
                ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
                (*this).handler_id_,
                (*this).catch_prediction_,
            );
            if !(*this).block_coverage_builder_.is_null() {
                BlockCoverageBuilder::IncrementBlockCounter_ZoneObject_ptr(
                    (*this).block_coverage_builder_,
                    (*this).statement_ as *mut ZoneObject,
                    source_range_kind::kCatch,
                );
            }
        } else {
            BytecodeArrayBuilder::DropHandlerEntry(
                ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
                (*this).handler_id_,
            );
            if !(*this).block_coverage_builder_.is_null() {
                BlockCoverageBuilder::AllocateBlockCoverageSlot(
                    (*this).block_coverage_builder_,
                    (*this).statement_ as *mut ZoneObject,
                    source_range_kind::kCatch,
                );
            }
        }
    }

    pub unsafe fn EndCatch(this: *mut Self) {
        BytecodeArrayBuilder::Bind(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            &raw mut (*this).exit_,
        );
    }
}

impl TryFinallyBuilder {
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).block_coverage_builder_.is_null() {
            BlockCoverageBuilder::IncrementBlockCounter_ZoneObject_ptr(
                (*this).block_coverage_builder_,
                (*this).statement_ as *mut ZoneObject,
                source_range_kind::kContinuation,
            );
        }
        BytecodeLabels::dtor(&raw mut (*this).finalization_sites_);
        ControlFlowBuilder::dtor(this as *mut ControlFlowBuilder);
    }

    pub unsafe fn BeginTry(this: *mut Self, context: Register) {
        BytecodeArrayBuilder::MarkTryBegin(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            (*this).handler_id_,
            context,
        );
    }

    pub unsafe fn LeaveTry(this: *mut Self) {
        BytecodeArrayBuilder::Jump(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            BytecodeLabels::New(&raw mut (*this).finalization_sites_),
        );
    }

    pub unsafe fn EndTry(this: *mut Self) {
        BytecodeArrayBuilder::MarkTryEnd(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            (*this).handler_id_,
        );
    }

    pub unsafe fn BeginHandler(this: *mut Self) {
        BytecodeArrayBuilder::Bind(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            &raw mut (*this).handler_,
        );
        BytecodeArrayBuilder::MarkHandler(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            (*this).handler_id_,
            (*this).catch_prediction_,
        );
    }

    pub unsafe fn BeginFinally(this: *mut Self) {
        BytecodeLabels::Bind(
            &raw mut (*this).finalization_sites_,
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
        );
        if !(*this).block_coverage_builder_.is_null() {
            BlockCoverageBuilder::IncrementBlockCounter_ZoneObject_ptr(
                (*this).block_coverage_builder_,
                (*this).statement_ as *mut ZoneObject,
                source_range_kind::kFinally,
            );
        }
    }

    pub unsafe fn EndFinally(this: *mut Self) {
        // Nothing to be done here.
    }
}

impl ConditionalChainControlFlowBuilder {
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeLabels::Bind(
            &raw mut (*this).end_labels_,
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
        );
        BytecodeLabels::dtor(&raw mut (*this).end_labels_);
        ControlFlowBuilder::dtor(this as *mut ControlFlowBuilder);
    }

    pub unsafe fn JumpToEnd(this: *mut Self) {
        BytecodeArrayBuilder::Jump(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            BytecodeLabels::New(&raw mut (*this).end_labels_),
        );
    }

    pub unsafe fn ThenAt(this: *mut Self, index: usize) {
        BytecodeLabels::Bind(
            Self::then_labels_at(this, index),
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
        );
        if !(*this).block_coverage_builder_.is_null() {
            BlockCoverageBuilder::IncrementBlockCounter(
                (*this).block_coverage_builder_,
                Self::block_coverage_then_slot_at(this, index),
            );
        }
    }

    pub unsafe fn ElseAt(this: *mut Self, index: usize) {
        BytecodeLabels::Bind(
            Self::else_labels_at(this, index),
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
        );
        if !(*this).block_coverage_builder_.is_null() {
            BlockCoverageBuilder::IncrementBlockCounter(
                (*this).block_coverage_builder_,
                Self::block_coverage_else_slot_at(this, index),
            );
        }
    }
}

impl ConditionalControlFlowBuilder {
    pub unsafe fn dtor(this: *mut Self) {
        if !BytecodeLabels::is_bound(&raw const (*this).else_labels_) {
            BytecodeLabels::Bind(
                &raw mut (*this).else_labels_,
                ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            );
        }
        BytecodeLabels::Bind(
            &raw mut (*this).end_labels_,
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
        );
        // IfStatement requires a continuation counter, Conditional does not (as it
        // can only contain expressions).
        if !(*this).block_coverage_builder_.is_null() && (*(*this).node_).IsIfStatement() {
            BlockCoverageBuilder::IncrementBlockCounter_ZoneObject_ptr(
                (*this).block_coverage_builder_,
                (*this).node_ as *mut ZoneObject,
                source_range_kind::kContinuation,
            );
        }
        BytecodeLabels::dtor(&raw mut (*this).else_labels_);
        BytecodeLabels::dtor(&raw mut (*this).then_labels_);
        BytecodeLabels::dtor(&raw mut (*this).end_labels_);
        ControlFlowBuilder::dtor(this as *mut ControlFlowBuilder);
    }

    pub unsafe fn JumpToEnd(this: *mut Self) {
        BytecodeArrayBuilder::Jump(
            ControlFlowBuilder::builder(this as *const ControlFlowBuilder),
            BytecodeLabels::New(&raw mut (*this).end_labels_),
        );
    }

    pub unsafe fn Then(this: *mut Self) {
        BytecodeLabels::Bind(Self::then_labels(this), ControlFlowBuilder::builder(this as *const ControlFlowBuilder));
        if !(*this).block_coverage_builder_.is_null() {
            BlockCoverageBuilder::IncrementBlockCounter(
                (*this).block_coverage_builder_,
                (*this).block_coverage_then_slot_,
            );
        }
    }

    pub unsafe fn Else(this: *mut Self) {
        BytecodeLabels::Bind(Self::else_labels(this), ControlFlowBuilder::builder(this as *const ControlFlowBuilder));
        if !(*this).block_coverage_builder_.is_null() {
            BlockCoverageBuilder::IncrementBlockCounter(
                (*this).block_coverage_builder_,
                (*this).block_coverage_else_slot_,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowBuilder_vtable {
    pub destroy: unsafe fn(*mut ControlFlowBuilder),
    pub delete: unsafe fn(*mut ControlFlowBuilder),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlFlowBuilder {
    pub vptr: *const rt::Table,
    pub builder_: *mut BytecodeArrayBuilder,
}

pub static ControlFlowBuilder_VTABLE: rt::Const<(rt::VTable<ControlFlowBuilder_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ControlFlowBuilder_vtable {
            destroy: ControlFlowBuilder::dtor,
            delete: |p0| unsafe {
                ControlFlowBuilder::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ControlFlowBuilder {
    #[inline]
    pub unsafe fn new(builder: *mut BytecodeArrayBuilder) -> Self {
        Self { vptr: &raw const ControlFlowBuilder_VTABLE.0.0.slots as *const rt::Table, builder_: builder }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn builder(this: *const Self) -> *mut BytecodeArrayBuilder { (*this).builder_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakableControlFlowBuilder {
    pub base: ControlFlowBuilder,
    /// Unbound labels that identify jumps for break statements in the code.
    pub break_labels_: BytecodeLabels,
    /// A continuation counter (for block coverage) is needed e.g. when
    /// encountering a break statement.
    pub node_: *mut AstNode,
    pub block_coverage_builder_: *mut BlockCoverageBuilder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakableControlFlowBuilder_vtable {
    pub destroy: unsafe fn(*mut BreakableControlFlowBuilder),
    pub delete: unsafe fn(*mut BreakableControlFlowBuilder),
}

pub static BreakableControlFlowBuilder_VTABLE: rt::Const<(rt::VTable<BreakableControlFlowBuilder_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BreakableControlFlowBuilder_vtable {
            destroy: BreakableControlFlowBuilder::dtor,
            delete: |p0| unsafe {
                BreakableControlFlowBuilder::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl BreakableControlFlowBuilder {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        builder: *mut BytecodeArrayBuilder,
        block_coverage_builder: *mut BlockCoverageBuilder,
        node: *mut AstNode,
    ) {
        *(this as *mut ControlFlowBuilder) = ControlFlowBuilder::new(builder);
        (*this).base.vptr = &raw const BreakableControlFlowBuilder_VTABLE.0.0.slots as *const rt::Table;
        BytecodeLabels::ctor(&raw mut (*this).break_labels_, BytecodeArrayBuilder::zone(builder));
        (*this).node_ = node;
        (*this).block_coverage_builder_ = block_coverage_builder;
    }

    /// This method is called when visiting break statements in the AST.
    /// Inserts a jump to an unbound label that is patched when the corresponding
    /// BindBreakTarget is called.
    #[inline]
    pub unsafe fn Break(this: *mut Self) { Self::EmitJump(this, &raw mut (*this).break_labels_); }

    #[inline]
    pub unsafe fn BreakIfTrue(this: *mut Self, mode: BytecodeArrayBuilder_ToBooleanMode) {
        Self::EmitJumpIfTrue(this, mode, &raw mut (*this).break_labels_);
    }

    #[inline]
    pub unsafe fn BreakIfForInDone(this: *mut Self, index: Register, cache_length: Register) {
        Self::EmitJumpIfForInDone(this, &raw mut (*this).break_labels_, index, cache_length);
    }

    #[inline]
    pub unsafe fn break_labels(this: *mut Self) -> *mut BytecodeLabels { &raw mut (*this).break_labels_ }
}

/// Class to track control flow for block statements (which can break in JS).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockBuilder {
    pub base: BreakableControlFlowBuilder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockBuilder_vtable {
    pub destroy: unsafe fn(*mut BlockBuilder),
    pub delete: unsafe fn(*mut BlockBuilder),
}

impl rt::Destroy for BlockBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut BlockBuilder) { BlockBuilder::dtor(this) }
}

pub static BlockBuilder_VTABLE: rt::Const<(rt::VTable<BlockBuilder_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BlockBuilder_vtable {
        destroy: BlockBuilder::dtor,
        delete: |p0| unsafe {
            BlockBuilder::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl BlockBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BreakableControlFlowBuilder::dtor(this as *mut BreakableControlFlowBuilder); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        builder: *mut BytecodeArrayBuilder,
        block_coverage_builder: *mut BlockCoverageBuilder,
        statement: *mut BreakableStatement,
    ) {
        BreakableControlFlowBuilder::ctor(
            this as *mut BreakableControlFlowBuilder,
            builder,
            block_coverage_builder,
            &raw mut (*statement).base.base,
        );
        (*this).base.base.vptr = &raw const BlockBuilder_VTABLE.0.0.slots as *const rt::Table;
    }
}

/// A class to help with co-ordinating break and continue statements with
/// their loop.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopBuilder {
    pub base: BreakableControlFlowBuilder,
    pub loop_header_: BytecodeLoopHeader,
    /// Unbound labels that identify jumps for continue statements in the code and
    /// jumps from checking the loop condition to the header for do-while loops.
    pub continue_labels_: BytecodeLabels,
    /// Unbound labels that identify jumps for nested inner loops which share the
    /// same header offset as this loop. Said inner loops will Jump to our end
    /// label, which could be a JumpLoop or, iff we are a nested inner loop too, a
    /// Jump to our parent's end label.
    pub end_labels_: BytecodeLabels,
    pub block_coverage_body_slot_: i32,
    pub source_position_: i32,
    pub feedback_vector_spec_: *mut FeedbackVectorSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopBuilder_vtable {
    pub destroy: unsafe fn(*mut LoopBuilder),
    pub delete: unsafe fn(*mut LoopBuilder),
}

impl rt::Destroy for LoopBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoopBuilder) { LoopBuilder::dtor(this) }
}

pub static LoopBuilder_VTABLE: rt::Const<(rt::VTable<LoopBuilder_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopBuilder_vtable {
        destroy: LoopBuilder::dtor,
        delete: |p0| unsafe {
            LoopBuilder::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl LoopBuilder {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        builder: *mut BytecodeArrayBuilder,
        block_coverage_builder: *mut BlockCoverageBuilder,
        node: *mut AstNode,
        feedback_vector_spec: *mut FeedbackVectorSpec,
    ) {
        BreakableControlFlowBuilder::ctor(
            this as *mut BreakableControlFlowBuilder,
            builder,
            block_coverage_builder,
            node,
        );
        (*this).base.base.vptr = &raw const LoopBuilder_VTABLE.0.0.slots as *const rt::Table;
        (*this).loop_header_ = BytecodeLoopHeader::new();
        BytecodeLabels::ctor(&raw mut (*this).continue_labels_, BytecodeArrayBuilder::zone(builder));
        BytecodeLabels::ctor(&raw mut (*this).end_labels_, BytecodeArrayBuilder::zone(builder));
        (*this).feedback_vector_spec_ = feedback_vector_spec;
        if !(*this).base.block_coverage_builder_.is_null() {
            (*this).block_coverage_body_slot_ = BlockCoverageBuilder::AllocateBlockCoverageSlot(
                (*this).base.block_coverage_builder_,
                node as *mut ZoneObject,
                source_range_kind::kBody,
            );
        }
        (*this).source_position_ = if !node.is_null() { (*node).position() } else { kNoSourcePosition };
    }

    /// This method is called when visiting continue statements in the AST.
    /// Inserts a jump to an unbound label that is patched when BindContinueTarget
    /// is called.
    #[inline]
    pub unsafe fn Continue(this: *mut Self) {
        BreakableControlFlowBuilder::EmitJump(
            this as *mut BreakableControlFlowBuilder,
            &raw mut (*this).continue_labels_,
        );
    }

    #[inline]
    pub unsafe fn ContinueIfUndefined(this: *mut Self) {
        BreakableControlFlowBuilder::EmitJumpIfUndefined(
            this as *mut BreakableControlFlowBuilder,
            &raw mut (*this).continue_labels_,
        );
    }

    /// Emit a Jump to our parent_loop_'s end label which could be a JumpLoop or,
    /// iff they are a nested inner loop with the same loop header bytecode offset
    /// as their parent's, a Jump to its parent's end label.
    #[inline]
    pub unsafe fn JumpToLoopEnd(this: *mut Self) {
        BreakableControlFlowBuilder::EmitJump(this as *mut BreakableControlFlowBuilder, &raw mut (*this).end_labels_);
    }
}

/// A class to help with co-ordinating break statements with their switch.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchBuilder {
    pub base: BreakableControlFlowBuilder,
    /// Unbound labels that identify jumps for case statements in the code.
    pub case_sites_: ZoneVector<BytecodeLabel>,
    pub default_: BytecodeLabels,
    pub fall_through_: BytecodeLabels,
    pub jump_table_: *mut BytecodeJumpTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchBuilder_vtable {
    pub destroy: unsafe fn(*mut SwitchBuilder),
    pub delete: unsafe fn(*mut SwitchBuilder),
}

impl rt::Destroy for SwitchBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut SwitchBuilder) { SwitchBuilder::dtor(this) }
}

pub static SwitchBuilder_VTABLE: rt::Const<(rt::VTable<SwitchBuilder_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwitchBuilder_vtable {
        destroy: SwitchBuilder::dtor,
        delete: |p0| unsafe {
            SwitchBuilder::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl SwitchBuilder {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        builder: *mut BytecodeArrayBuilder,
        block_coverage_builder: *mut BlockCoverageBuilder,
        statement: *mut SwitchStatement,
        number_of_cases: i32,
        jump_table: *mut BytecodeJumpTable,
    ) {
        BreakableControlFlowBuilder::ctor(
            this as *mut BreakableControlFlowBuilder,
            builder,
            block_coverage_builder,
            &raw mut (*statement).base.base.base,
        );
        (*this).base.base.vptr = &raw const SwitchBuilder_VTABLE.0.0.slots as *const rt::Table;
        (*this).case_sites_ = ZoneVector::<BytecodeLabel>::new(BytecodeArrayBuilder::zone(builder));
        BytecodeLabels::ctor(&raw mut (*this).default_, BytecodeArrayBuilder::zone(builder));
        BytecodeLabels::ctor(&raw mut (*this).fall_through_, BytecodeArrayBuilder::zone(builder));
        (*this).jump_table_ = jump_table;
        ZoneVector::<BytecodeLabel>::internal_resize_usize_c71b0(
            &raw mut (*this).case_sites_,
            number_of_cases as usize,
        );
    }

    #[inline]
    pub unsafe fn BuildBlockCoverage(this: *mut Self, clause: *mut CaseClause) {
        if !(*this).base.block_coverage_builder_.is_null() && !clause.is_null() {
            BlockCoverageBuilder::IncrementBlockCounter_ZoneObject_ptr(
                (*this).base.block_coverage_builder_,
                clause as *mut ZoneObject,
                source_range_kind::kBody,
            );
        }
    }
}

/// A class to help with co-ordinating control flow in try-catch statements.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchBuilder {
    pub base: ControlFlowBuilder,
    pub handler_id_: i32,
    pub catch_prediction_: HandlerTable_CatchPrediction,
    pub exit_: BytecodeLabel,
    pub block_coverage_builder_: *mut BlockCoverageBuilder,
    pub statement_: *mut TryCatchStatement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchBuilder_vtable {
    pub destroy: unsafe fn(*mut TryCatchBuilder),
    pub delete: unsafe fn(*mut TryCatchBuilder),
}

impl rt::Destroy for TryCatchBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut TryCatchBuilder) { TryCatchBuilder::dtor(this) }
}

pub static TryCatchBuilder_VTABLE: rt::Const<(rt::VTable<TryCatchBuilder_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TryCatchBuilder_vtable {
        destroy: TryCatchBuilder::dtor,
        delete: |p0| unsafe {
            TryCatchBuilder::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl TryCatchBuilder {
    #[inline]
    pub unsafe fn new(
        builder: *mut BytecodeArrayBuilder,
        block_coverage_builder: *mut BlockCoverageBuilder,
        statement: *mut TryCatchStatement,
        catch_prediction: HandlerTable_CatchPrediction,
    ) -> Self {
        let mut this = Self {
            base: ControlFlowBuilder::new(builder),
            handler_id_: BytecodeArrayBuilder::NewHandlerEntry(builder),
            catch_prediction_: catch_prediction,
            exit_: BytecodeLabel::new(),
            block_coverage_builder_: block_coverage_builder,
            statement_: statement,
        };
        this.base.vptr = &raw const TryCatchBuilder_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

/// A class to help with co-ordinating control flow in try-finally statements.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryFinallyBuilder {
    pub base: ControlFlowBuilder,
    pub handler_id_: i32,
    pub catch_prediction_: HandlerTable_CatchPrediction,
    pub handler_: BytecodeLabel,
    /// Unbound labels that identify jumps to the finally block in the code.
    pub finalization_sites_: BytecodeLabels,
    pub block_coverage_builder_: *mut BlockCoverageBuilder,
    pub statement_: *mut TryFinallyStatement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryFinallyBuilder_vtable {
    pub destroy: unsafe fn(*mut TryFinallyBuilder),
    pub delete: unsafe fn(*mut TryFinallyBuilder),
}

impl rt::Destroy for TryFinallyBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut TryFinallyBuilder) { TryFinallyBuilder::dtor(this) }
}

pub static TryFinallyBuilder_VTABLE: rt::Const<(rt::VTable<TryFinallyBuilder_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TryFinallyBuilder_vtable {
            destroy: TryFinallyBuilder::dtor,
            delete: |p0| unsafe {
                TryFinallyBuilder::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl TryFinallyBuilder {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        builder: *mut BytecodeArrayBuilder,
        block_coverage_builder: *mut BlockCoverageBuilder,
        statement: *mut TryFinallyStatement,
        catch_prediction: HandlerTable_CatchPrediction,
    ) {
        *(this as *mut ControlFlowBuilder) = ControlFlowBuilder::new(builder);
        (*this).base.vptr = &raw const TryFinallyBuilder_VTABLE.0.0.slots as *const rt::Table;
        (*this).handler_id_ = BytecodeArrayBuilder::NewHandlerEntry(builder);
        (*this).catch_prediction_ = catch_prediction;
        (*this).handler_ = BytecodeLabel::new();
        BytecodeLabels::ctor(&raw mut (*this).finalization_sites_, BytecodeArrayBuilder::zone(builder));
        (*this).block_coverage_builder_ = block_coverage_builder;
        (*this).statement_ = statement;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalChainControlFlowBuilder {
    pub base: ControlFlowBuilder,
    pub end_labels_: BytecodeLabels,
    pub then_count_: usize,
    pub then_labels_list_: ZoneList<*mut BytecodeLabels>,
    pub else_labels_list_: ZoneList<*mut BytecodeLabels>,
    pub block_coverage_then_slots_: ZoneVector<i32>,
    pub block_coverage_else_slots_: ZoneVector<i32>,
    pub block_coverage_builder_: *mut BlockCoverageBuilder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalChainControlFlowBuilder_vtable {
    pub destroy: unsafe fn(*mut ConditionalChainControlFlowBuilder),
    pub delete: unsafe fn(*mut ConditionalChainControlFlowBuilder),
}

impl rt::Destroy for ConditionalChainControlFlowBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConditionalChainControlFlowBuilder) { ConditionalChainControlFlowBuilder::dtor(this) }
}

pub static ConditionalChainControlFlowBuilder_VTABLE: rt::Const<(
    rt::VTable<ConditionalChainControlFlowBuilder_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConditionalChainControlFlowBuilder_vtable {
        destroy: ConditionalChainControlFlowBuilder::dtor,
        delete: |p0| unsafe {
            ConditionalChainControlFlowBuilder::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ConditionalChainControlFlowBuilder {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        builder: *mut BytecodeArrayBuilder,
        block_coverage_builder: *mut BlockCoverageBuilder,
        node: *mut AstNode,
        then_count: usize,
    ) {
        *(this as *mut ControlFlowBuilder) = ControlFlowBuilder::new(builder);
        (*this).base.vptr = &raw const ConditionalChainControlFlowBuilder_VTABLE.0.0.slots as *const rt::Table;
        BytecodeLabels::ctor(&raw mut (*this).end_labels_, BytecodeArrayBuilder::zone(builder));
        (*this).then_count_ = then_count;
        (*this).then_labels_list_ = ZoneList::<*mut BytecodeLabels>::internal_new_i32_Zone_ptr_73e29(
            (*this).then_count_ as i32,
            BytecodeArrayBuilder::zone(builder),
        );
        (*this).else_labels_list_ = ZoneList::<*mut BytecodeLabels>::internal_new_i32_Zone_ptr_73e29(
            (*this).then_count_ as i32,
            BytecodeArrayBuilder::zone(builder),
        );
        (*this).block_coverage_then_slots_ = ZoneVector::<i32>::internal_new_usize_Zone_ptr_a5152(
            (*this).then_count_,
            BytecodeArrayBuilder::zone(builder),
        );
        (*this).block_coverage_else_slots_ = ZoneVector::<i32>::internal_new_usize_Zone_ptr_a5152(
            (*this).then_count_,
            BytecodeArrayBuilder::zone(builder),
        );
        (*this).block_coverage_builder_ = block_coverage_builder;
        let zone = BytecodeArrayBuilder::zone(builder);
        let mut i: usize = 0;
        while i < (*this).then_count_ {
            ZoneList::<*mut BytecodeLabels>::internal_Add_T_Zone_ptr_b3f8d(
                &raw mut (*this).then_labels_list_,
                Zone::New_BytecodeLabels(zone, zone),
                zone,
            );
            ZoneList::<*mut BytecodeLabels>::internal_Add_T_Zone_ptr_b3f8d(
                &raw mut (*this).else_labels_list_,
                Zone::New_BytecodeLabels(zone, zone),
                zone,
            );
            i += 1;
        }
        if !block_coverage_builder.is_null() {
            let conditional_chain = AstNode::AsConditionalChain(node);
            ZoneVector::<i32>::internal_resize_usize_1c5bd(
                &raw mut (*this).block_coverage_then_slots_,
                (*this).then_count_,
            );
            ZoneVector::<i32>::internal_resize_usize_1c5bd(
                &raw mut (*this).block_coverage_else_slots_,
                (*this).then_count_,
            );
            let mut i: usize = 0;
            while i < (*this).then_count_ {
                *ZoneVector::<i32>::op_index(&raw mut (*this).block_coverage_then_slots_, i) =
                    BlockCoverageBuilder::AllocateConditionalChainBlockCoverageSlot(
                        block_coverage_builder,
                        conditional_chain,
                        source_range_kind::kThen,
                        i,
                    );
                *ZoneVector::<i32>::op_index(&raw mut (*this).block_coverage_else_slots_, i) =
                    BlockCoverageBuilder::AllocateConditionalChainBlockCoverageSlot(
                        block_coverage_builder,
                        conditional_chain,
                        source_range_kind::kElse,
                        i,
                    );
                i += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn then_labels_at(this: *mut Self, index: usize) -> *mut BytecodeLabels {
        *ZoneList::<*mut BytecodeLabels>::op_index(&raw const (*this).then_labels_list_, index as i32)
    }

    #[inline]
    pub unsafe fn else_labels_at(this: *mut Self, index: usize) -> *mut BytecodeLabels {
        *ZoneList::<*mut BytecodeLabels>::op_index(&raw const (*this).else_labels_list_, index as i32)
    }

    #[inline]
    pub unsafe fn block_coverage_then_slot_at(this: *const Self, index: usize) -> i32 {
        *ZoneVector::<i32>::op_index_const(&raw const (*this).block_coverage_then_slots_, index)
    }

    #[inline]
    pub unsafe fn block_coverage_else_slot_at(this: *const Self, index: usize) -> i32 {
        *ZoneVector::<i32>::op_index_const(&raw const (*this).block_coverage_else_slots_, index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalControlFlowBuilder {
    pub base: ControlFlowBuilder,
    pub end_labels_: BytecodeLabels,
    pub then_labels_: BytecodeLabels,
    pub else_labels_: BytecodeLabels,
    pub node_: *mut AstNode,
    pub block_coverage_then_slot_: i32,
    pub block_coverage_else_slot_: i32,
    pub block_coverage_builder_: *mut BlockCoverageBuilder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalControlFlowBuilder_vtable {
    pub destroy: unsafe fn(*mut ConditionalControlFlowBuilder),
    pub delete: unsafe fn(*mut ConditionalControlFlowBuilder),
}

impl rt::Destroy for ConditionalControlFlowBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConditionalControlFlowBuilder) { ConditionalControlFlowBuilder::dtor(this) }
}

pub static ConditionalControlFlowBuilder_VTABLE: rt::Const<(rt::VTable<ConditionalControlFlowBuilder_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalControlFlowBuilder_vtable {
            destroy: ConditionalControlFlowBuilder::dtor,
            delete: |p0| unsafe {
                ConditionalControlFlowBuilder::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ConditionalControlFlowBuilder {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        builder: *mut BytecodeArrayBuilder,
        block_coverage_builder: *mut BlockCoverageBuilder,
        node: *mut AstNode,
    ) {
        *(this as *mut ControlFlowBuilder) = ControlFlowBuilder::new(builder);
        (*this).base.vptr = &raw const ConditionalControlFlowBuilder_VTABLE.0.0.slots as *const rt::Table;
        BytecodeLabels::ctor(&raw mut (*this).end_labels_, BytecodeArrayBuilder::zone(builder));
        BytecodeLabels::ctor(&raw mut (*this).then_labels_, BytecodeArrayBuilder::zone(builder));
        BytecodeLabels::ctor(&raw mut (*this).else_labels_, BytecodeArrayBuilder::zone(builder));
        (*this).node_ = node;
        (*this).block_coverage_builder_ = block_coverage_builder;
        if !block_coverage_builder.is_null() {
            (*this).block_coverage_then_slot_ = BlockCoverageBuilder::AllocateBlockCoverageSlot(
                block_coverage_builder,
                node as *mut ZoneObject,
                source_range_kind::kThen,
            );
            (*this).block_coverage_else_slot_ = BlockCoverageBuilder::AllocateBlockCoverageSlot(
                block_coverage_builder,
                node as *mut ZoneObject,
                source_range_kind::kElse,
            );
        }
    }

    #[inline]
    pub unsafe fn then_labels(this: *mut Self) -> *mut BytecodeLabels { &raw mut (*this).then_labels_ }

    #[inline]
    pub unsafe fn else_labels(this: *mut Self) -> *mut BytecodeLabels { &raw mut (*this).else_labels_ }
}
