// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/random-rescheduling-phase.cc, src/compiler/turboshaft/random-rescheduling-phase.h

use crate::imports::cout;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::iomanip::{op_shl_i8_char_traits_i8, setw};
use crate::lib::string_view::string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::SmallVector_const_Block_ptr_128;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface_17cd, Assembler_ReschedulingReducer_GraphVisitor};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor_23ef;
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OpIndexIterator, block_kind};
use crate::src::compiler::turboshaft::index::{OpIndex, V_None_};
use crate::src::compiler::turboshaft::operations::{
    CheckExceptionOp, EffectDimensions, EffectHandler, IsBlockTerminator, Operation, op_shl_BlockIndex,
    op_shl_Operation_ref,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::sidetable::{
    FixedOpIndexSidetable_OpIndex, FixedOpIndexSidetable_OpState, FixedSidetable_Block_ptr_BlockIndex,
};
use crate::src::copies::base::iterator::{DerefPtrIterator_const_Block, iterator_range_OpIndexIterator};
use crate::src::copies::base::logging::CmpEQImpl_OpState_OpState;
use crate::src::copies::lib::__optional::optional::optional_54ef;
use crate::src::flags::flags::v8_flags;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector_OpIndex;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReschedulingReducer_60b4 {
    pub base: GraphVisitor_23ef,
    pub graph_: *const Graph,
    pub trace_scheduling_: bool,
    pub op_states_: FixedOpIndexSidetable_OpState,
}

impl ReschedulingReducer_60b4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphVisitor_23ef::dtor(this as *mut GraphVisitor_23ef); }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_ReschedulingReducer_GraphVisitor {
        (this as *mut u8).sub(32) as *mut Assembler_ReschedulingReducer_GraphVisitor
    }
}

pub type ReschedulingReducer_60b4_OpState = i32;
pub mod rescheduling_reducer_60b4_op_state {
    pub const kPending: i32 = 0;
    pub const kReady: i32 = 1;
    pub const kFixed: i32 = 2;
    pub const kScheduled: i32 = 3;
}

impl ReschedulingReducer_60b4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphVisitor_23ef::ctor(this as *mut GraphVisitor_23ef);
        (*this).graph_ = Assembler_ReschedulingReducer_GraphVisitor::input_graph(Self::Asm(this));
        (*this).trace_scheduling_ = false;
        (*this).op_states_ = FixedOpIndexSidetable_OpState::new(
            Graph::op_id_count(Assembler_ReschedulingReducer_GraphVisitor::input_graph(Self::Asm(this))) as usize,
            rescheduling_reducer_60b4_op_state::kPending,
            Assembler_ReschedulingReducer_GraphVisitor::phase_zone(Self::Asm(this)),
            Assembler_ReschedulingReducer_GraphVisitor::input_graph(Self::Asm(this)),
        );
    }

    #[inline]
    pub unsafe fn AssembleOutputGraphCheckException(this: *mut Self, op: *const CheckExceptionOp) -> V_None_ {
        let mut catch_scope = optional_54ef::new();
        let _catch_scope = rt::guard(&raw mut catch_scope);
        if !(*op).catch_block.is_null() {
            optional_54ef::emplace_80c2(
                &raw mut catch_scope,
                Self::Asm(this),
                &mut GraphVisitor_23ef::MapToNewGraph(this as *const GraphVisitor_23ef, (*op).catch_block),
            );
        }
        if !(*op).effect_handlers.empty() {
            let output_handlers = Zone::AllocateVector_EffectHandler_b27f(
                Assembler_ReschedulingReducer_GraphVisitor::graph_zone(Self::Asm(this)),
                (*op).effect_handlers.size(),
            );
            let mut i: i32 = 0;
            while i < (*op).effect_handlers.length() {
                (*output_handlers.op_index(i as usize)).tag_and_kind =
                    (*(*op).effect_handlers.op_index(i as usize)).tag_and_kind;
                (*output_handlers.op_index(i as usize)).sig = (*(*op).effect_handlers.op_index(i as usize)).sig;
                if !EffectHandler::is_switch((*op).effect_handlers.op_index(i as usize)) {
                    (*output_handlers.op_index(i as usize)).block = GraphVisitor_23ef::MapToNewGraph(
                        this as *const GraphVisitor_23ef,
                        (*(*op).effect_handlers.op_index(i as usize)).block,
                    );
                } else {
                    (*output_handlers.op_index(i as usize)).block = std::ptr::null_mut::<Block>();
                }
                i = i.wrapping_add(1);
            }
            Assembler_ReschedulingReducer_GraphVisitor::set_effect_handlers_for_next_call(
                Self::Asm(this),
                output_handlers,
            );
        }
        // We only inline the DidntThrowOp (which triggers the actual
        // reduction/emission of the throwing operation), but we do not inline the
        // rest of the success block here. Inlining the rest of the success block
        // inline would cause its operations to evade rescheduling. Instead, we emit
        // a Goto to the mapped success block, allowing its operations to be
        // properly scheduled when the rescheduler visits that block later. Note
        // that this will result in the DidntThrowOp being visited twice (once here,
        // and once when the success block is processed normally). This is safe
        // because the rescheduler's `VisitOpAndUpdateMapping` will see that it has
        // already been mapped and return early without emitting it again.
        let it = Graph_OpIndexIterator::new(Block::begin((*op).didnt_throw_block), (*this).graph_);
        rt::check!(
            Operation::Is_DidntThrowOp(Graph::Get_const((*this).graph_, it.op_deref())),
            V8_Fatal,
            c"graph_.Get(*it).template Is<DidntThrowOp>()"
        );
        if !GraphVisitor_23ef::InlineOp(
            &raw mut (*Self::Asm(this)).base_ReschedulingReducer_60b4.base,
            it.op_deref(),
            (*op).didnt_throw_block,
        ) {
            Assembler_ReschedulingReducer_GraphVisitor::clear_effect_handlers(Self::Asm(this));
            return V_None_::Invalid();
        }
        *FixedOpIndexSidetable_OpState::op_index(&raw mut (*this).op_states_, it.op_deref()) =
            rescheduling_reducer_60b4_op_state::kScheduled;
        Assembler_ReschedulingReducer_GraphVisitor::clear_effect_handlers(Self::Asm(this));
        let successor_block =
            GraphVisitor_23ef::MapToNewGraph(this as *const GraphVisitor_23ef, (*op).didnt_throw_block);
        if (*this).trace_scheduling_ {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_BlockIndex(
                            op_shl_char_traits_i8_i8_ptr(cout.p(), c"CheckException: successor_block=".as_ptr()),
                            Block::index(successor_block),
                        ),
                        c" predecessor_count=".as_ptr(),
                    ),
                    Block::PredecessorCount(successor_block),
                ),
                c"\n".as_ptr(),
            );
        }
        AssemblerOpInterface_17cd::Goto(
            &raw mut (*Self::Asm(this)).base_ReschedulingReducer_60b4.base.base.base.base.base.base.base,
            successor_block,
        );
        if (*this).trace_scheduling_ {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(cout.p(), c"CheckException: after Goto, predecessor_count=".as_ptr()),
                    Block::PredecessorCount(successor_block),
                ),
                c"\n".as_ptr(),
            );
        }
        V_None_::Invalid()
    }

    // We want to prevent automatically inlining blocks, because those blocks
    // would evade the rescheduling.
    #[inline]
    pub unsafe fn CanAutoInlineBlocksWithSinglePredecessor(this: *const Self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomRescheduler {
    pub base: Assembler_ReschedulingReducer_GraphVisitor,
    pub ready_ops_: ZoneVector_OpIndex,
    pub rng_: RandomNumberGenerator,
}

impl rt::Destroy for RandomRescheduler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RandomRescheduler) { RandomRescheduler::dtor(this) }
}

impl RandomRescheduler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Assembler_ReschedulingReducer_GraphVisitor::dtor(this as *mut Assembler_ReschedulingReducer_GraphVisitor);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        Assembler_ReschedulingReducer_GraphVisitor::ctor(
            this as *mut Assembler_ReschedulingReducer_GraphVisitor,
            data,
            input_graph,
            output_graph,
            phase_zone,
        );
        (*this).ready_ops_ = ZoneVector_OpIndex::new(phase_zone);
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            ((*v8_flags.p()).random_seed.to_i32() as u32 ^ Graph::op_id_count(input_graph)) as isize,
        );
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        // Creating initial old-to-new Block mapping.
        let range_1 = Graph::blocks_const((*this).base.base_ReschedulingReducer_60b4.graph_);
        let mut begin_1: DerefPtrIterator_const_Block = range_1.begin();
        let end_1: DerefPtrIterator_const_Block = range_1.end();
        while !begin_1.op_eq(end_1) {
            let input_block: *const Block = begin_1.op_deref();
            *FixedSidetable_Block_ptr_BlockIndex::op_index(
                &raw mut (*this).base.base_ReschedulingReducer_60b4.base.block_mapping_.base,
                Block::index(input_block),
            ) = Graph::NewBlock_Kind(
                Assembler_ReschedulingReducer_GraphVisitor::output_graph(ReschedulingReducer_60b4::Asm(
                    &raw mut (*this).base.base_ReschedulingReducer_60b4,
                )),
                if Block::IsLoop(input_block) { block_kind::kLoopHeader } else { block_kind::kMerge },
                input_block,
            );
            // Set Parameters, Phis and CatchBlockBegin to fixed.
            let range_2 = Graph::OperationIndices((*this).base.base_ReschedulingReducer_60b4.graph_, input_block);
            let mut begin_2 = iterator_range_OpIndexIterator::begin(&raw const range_2);
            let end_2 = iterator_range_OpIndexIterator::end(&raw const range_2);
            while begin_2.op_ne(end_2) {
                let index: OpIndex = begin_2.op_deref();
                let op: *const Operation = Graph::Get_const((*this).base.base_ReschedulingReducer_60b4.graph_, index);
                if Operation::Is_ParameterOp(op) || Operation::Is_PhiOp(op) || Operation::Is_CatchBlockBeginOp(op) {
                    *FixedOpIndexSidetable_OpState::op_index(
                        &raw mut (*this).base.base_ReschedulingReducer_60b4.op_states_,
                        index,
                    ) = rescheduling_reducer_60b4_op_state::kFixed;
                }
                Graph_OpIndexIterator::op_inc(&raw mut begin_2);
            }
            // Set block terminators to fixed.
            let last_op: *const Operation = Block::turboshaft_LastOperation_Graph_ref_const_7c866(
                input_block,
                (*this).base.base_ReschedulingReducer_60b4.graph_,
            );
            rt::check!(IsBlockTerminator((*last_op).opcode), V8_Fatal, c"IsBlockTerminator(last_op.opcode)");
            *FixedOpIndexSidetable_OpState::op_index(
                &raw mut (*this).base.base_ReschedulingReducer_60b4.op_states_,
                Graph::Index((*this).base.base_ReschedulingReducer_60b4.graph_, last_op),
            ) = rescheduling_reducer_60b4_op_state::kFixed;
            DerefPtrIterator_const_Block::op_inc(&raw mut begin_1);
        }
        // Visiting the graph.
        Self::VisitAllBlocks(this);
        GraphVisitor_23ef::Finalize(&raw mut (*this).base.base_ReschedulingReducer_60b4.base);
    }

    #[inline]
    pub unsafe fn VisitAllBlocks(this: *mut Self) {
        rt::local!(visit_stack, SmallVector_const_Block_ptr_128);
        SmallVector_const_Block_ptr_128::ctor(visit_stack);
        let _visit_stack = rt::guard(visit_stack);
        SmallVector_const_Block_ptr_128::push_back(
            visit_stack,
            Graph::StartBlock_const((*this).base.base_ReschedulingReducer_60b4.graph_),
        );
        while !SmallVector_const_Block_ptr_128::empty(visit_stack) {
            let block = *SmallVector_const_Block_ptr_128::back(visit_stack);
            SmallVector_const_Block_ptr_128::pop_back(visit_stack, 1);
            Self::VisitBlock(this, block);
            let mut child: *mut Block = (*block).base.base.LastChild();
            while !child.is_null() {
                SmallVector_const_Block_ptr_128::push_back(visit_stack, child);
                child = (*child).base.base.NeighboringChild();
            }
        }
    }

    #[inline]
    pub unsafe fn VisitBlock(this: *mut Self, input_block: *const Block) {
        if !(*this).base.base_ReschedulingReducer_60b4.base.tick_counter_.is_null() {
            TickCounter::TickAndMaybeEnterSafepoint((*this).base.base_ReschedulingReducer_60b4.base.tick_counter_);
        }
        Assembler_ReschedulingReducer_GraphVisitor::SetCurrentOrigin(
            ReschedulingReducer_60b4::Asm(&raw mut (*this).base.base_ReschedulingReducer_60b4),
            OpIndex::Invalid(),
        );
        let new_block =
            GraphVisitor_23ef::MapToNewGraph(&raw const (*this).base.base_ReschedulingReducer_60b4.base, input_block);
        Assembler_ReschedulingReducer_GraphVisitor::BindReachable(
            ReschedulingReducer_60b4::Asm(&raw mut (*this).base.base_ReschedulingReducer_60b4),
            new_block,
        );
        if (*this).base.base_ReschedulingReducer_60b4.trace_scheduling_ {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_BlockIndex(
                    op_shl_char_traits_i8_i8_ptr(cout.p(), c"VisitBlock: input ".as_ptr()),
                    Block::index(input_block),
                ),
                c"\n".as_ptr(),
            );
        }
        Self::VisitBlockBody(this, input_block, -1);
    }

    #[inline]
    pub unsafe fn VisitBlockBody(this: *mut Self, input_block: *const Block, added_block_phi_input: i32) {
        rt::check!(
            !Assembler_ReschedulingReducer_GraphVisitor::current_block(ReschedulingReducer_60b4::Asm(
                &raw mut (*this).base.base_ReschedulingReducer_60b4
            ))
            .is_null(),
            V8_Fatal,
            c"(Asm(). current_block()) != nullptr"
        );
        (*this).base.base_ReschedulingReducer_60b4.base.current_input_block_ = input_block;
        if (*this).base.base_ReschedulingReducer_60b4.trace_scheduling_ {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_BlockIndex(
                    op_shl_char_traits_i8_i8_ptr(cout.p(), c"=== Processing block ".as_ptr()),
                    Block::index(input_block),
                ),
                c"===\n".as_ptr(),
            );
        }
        // Entry block contains parameters and they need to stay in place.
        if Block::index(input_block)
            .op_eq(Block::index(Graph::StartBlock_const((*this).base.base_ReschedulingReducer_60b4.graph_)))
        {
            // Nothing to do for the entry block. The parameters are already in place.
            let range_1 = Graph::OperationIndices((*this).base.base_ReschedulingReducer_60b4.graph_, input_block);
            let mut begin_1 = iterator_range_OpIndexIterator::begin(&raw const range_1);
            let end_1 = iterator_range_OpIndexIterator::end(&raw const range_1);
            while begin_1.op_ne(end_1) {
                let index: OpIndex = begin_1.op_deref();
                if Operation::Is_ParameterOp(Graph::Get_const((*this).base.base_ReschedulingReducer_60b4.graph_, index))
                {
                    let _cmp = CmpEQImpl_OpState_OpState(
                        *FixedOpIndexSidetable_OpState::op_index(
                            &raw mut (*this).base.base_ReschedulingReducer_60b4.op_states_,
                            index,
                        ),
                        rescheduling_reducer_60b4_op_state::kFixed,
                    );
                    rt::check!(_cmp, V8_Fatal, c"op_states_[index] == OpState::kFixed");
                    Self::VisitOpAndUpdateMapping(this, index, input_block);
                    *FixedOpIndexSidetable_OpState::op_index(
                        &raw mut (*this).base.base_ReschedulingReducer_60b4.op_states_,
                        index,
                    ) = rescheduling_reducer_60b4_op_state::kScheduled;
                    if (*this).base.base_ReschedulingReducer_60b4.trace_scheduling_ {
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_Operation_ref(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_u32(op_shl_i8_char_traits_i8(cout.p(), setw(4)), index.id()),
                                    c":".as_ptr(),
                                ),
                                Graph::Get_const((*this).base.base_ReschedulingReducer_60b4.graph_, index),
                            ),
                            c" (because Parameter)\n".as_ptr(),
                        );
                    }
                }
                Graph_OpIndexIterator::op_inc(&raw mut begin_1);
            }
        }
        // Visit CatchBlockBeginOp if present.
        let it =
            Graph_OpIndexIterator::new(Block::begin(input_block), (*this).base.base_ReschedulingReducer_60b4.graph_);
        if Operation::Is_CatchBlockBeginOp(Graph::Get_const(
            (*this).base.base_ReschedulingReducer_60b4.graph_,
            it.op_deref(),
        )) {
            let _cmp = CmpEQImpl_OpState_OpState(
                *FixedOpIndexSidetable_OpState::op_index(
                    &raw mut (*this).base.base_ReschedulingReducer_60b4.op_states_,
                    it.op_deref(),
                ),
                rescheduling_reducer_60b4_op_state::kFixed,
            );
            rt::check!(_cmp, V8_Fatal, c"op_states_[*it] == OpState::kFixed");
            Self::VisitOpAndUpdateMapping(this, it.op_deref(), input_block);
            *FixedOpIndexSidetable_OpState::op_index(
                &raw mut (*this).base.base_ReschedulingReducer_60b4.op_states_,
                it.op_deref(),
            ) = rescheduling_reducer_60b4_op_state::kScheduled;
            if (*this).base.base_ReschedulingReducer_60b4.trace_scheduling_ {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_Operation_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_u32(op_shl_i8_char_traits_i8(cout.p(), setw(4)), it.op_deref().id()),
                            c":".as_ptr(),
                        ),
                        Graph::Get_const((*this).base.base_ReschedulingReducer_60b4.graph_, it.op_deref()),
                    ),
                    c" (because CatchBlockBegin)\n".as_ptr(),
                );
            }
        }
        // Visiting Phis.
        let range_2 = Graph::OperationIndices((*this).base.base_ReschedulingReducer_60b4.graph_, input_block);
        let mut begin_2 = iterator_range_OpIndexIterator::begin(&raw const range_2);
        let end_2 = iterator_range_OpIndexIterator::end(&raw const range_2);
        while begin_2.op_ne(end_2) {
            let index: OpIndex = begin_2.op_deref();
            rt::check!(
                !Assembler_ReschedulingReducer_GraphVisitor::current_block(ReschedulingReducer_60b4::Asm(
                    &raw mut (*this).base.base_ReschedulingReducer_60b4
                ))
                .is_null(),
                V8_Fatal,
                c"(Asm(). current_block()) != nullptr"
            );
            if Operation::Is_PhiOp(Graph::Get_const((*this).base.base_ReschedulingReducer_60b4.graph_, index)) {
                let _cmp = CmpEQImpl_OpState_OpState(
                    *FixedOpIndexSidetable_OpState::op_index(
                        &raw mut (*this).base.base_ReschedulingReducer_60b4.op_states_,
                        index,
                    ),
                    rescheduling_reducer_60b4_op_state::kFixed,
                );
                rt::check!(_cmp, V8_Fatal, c"op_states_[index] == OpState::kFixed");
                Self::VisitOpAndUpdateMapping(this, index, input_block);
                *FixedOpIndexSidetable_OpState::op_index(
                    &raw mut (*this).base.base_ReschedulingReducer_60b4.op_states_,
                    index,
                ) = rescheduling_reducer_60b4_op_state::kScheduled;
                if (*this).base.base_ReschedulingReducer_60b4.trace_scheduling_ {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_Operation_ref(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_u32(op_shl_i8_char_traits_i8(cout.p(), setw(4)), index.id()),
                                c":".as_ptr(),
                            ),
                            Graph::Get_const((*this).base.base_ReschedulingReducer_60b4.graph_, index),
                        ),
                        c" (because Phi)\n".as_ptr(),
                    );
                }
            }
            Graph_OpIndexIterator::op_inc(&raw mut begin_2);
        }
        // Now visit and schedule everything else.
        let mut first_unscheduled_iter = iterator_range_OpIndexIterator::begin(&Graph::OperationIndices(
            (*this).base.base_ReschedulingReducer_60b4.graph_,
            input_block,
        ));
        loop {
            Self::ComputeReadyOperations(this, input_block, &raw mut first_unscheduled_iter);
            let next_op = Self::PickNextOperation(this);
            if !next_op.valid() {
                break;
            }
            let _cmp = CmpEQImpl_OpState_OpState(
                *FixedOpIndexSidetable_OpState::op_index(
                    &raw mut (*this).base.base_ReschedulingReducer_60b4.op_states_,
                    next_op,
                ),
                rescheduling_reducer_60b4_op_state::kReady,
            );
            rt::check!(_cmp, V8_Fatal, c"op_states_[next_op] == OpState::kReady");
            Self::VisitOpAndUpdateMapping(this, next_op, input_block);
            *FixedOpIndexSidetable_OpState::op_index(
                &raw mut (*this).base.base_ReschedulingReducer_60b4.op_states_,
                next_op,
            ) = rescheduling_reducer_60b4_op_state::kScheduled;
            if (*this).base.base_ReschedulingReducer_60b4.trace_scheduling_ {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_Operation_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_u32(op_shl_i8_char_traits_i8(cout.p(), setw(4)), next_op.id()),
                            c":".as_ptr(),
                        ),
                        Graph::Get_const((*this).base.base_ReschedulingReducer_60b4.graph_, next_op),
                    ),
                    c" out of {".as_ptr(),
                );
                for ready_op in rt::values(
                    ZoneVector_OpIndex::begin(&raw mut (*this).ready_ops_),
                    ZoneVector_OpIndex::end(&raw mut (*this).ready_ops_),
                ) {
                    op_shl_char_traits_i8_i8_ptr(ostream::op_shl_u32(cout.p(), ready_op.id()), c", ".as_ptr());
                }
                op_shl_char_traits_i8_i8_ptr(cout.p(), c"}\n".as_ptr());
            }
        }
        // The final operation (which should be a block terminator) of the block
        // is processed separately, because it is generally fixed.
        let terminator: *const Operation = Block::turboshaft_LastOperation_Graph_ref_const_7c866(
            input_block,
            (*this).base.base_ReschedulingReducer_60b4.graph_,
        );
        rt::check!(Operation::IsBlockTerminator(terminator), V8_Fatal, c"terminator.IsBlockTerminator()");
        let terminator_index = Graph::Index((*this).base.base_ReschedulingReducer_60b4.graph_, terminator);
        let _cmp = CmpEQImpl_OpState_OpState(
            *FixedOpIndexSidetable_OpState::op_index(
                &raw mut (*this).base.base_ReschedulingReducer_60b4.op_states_,
                terminator_index,
            ),
            rescheduling_reducer_60b4_op_state::kFixed,
        );
        rt::check!(_cmp, V8_Fatal, c"op_states_[terminator_index] == OpState::kFixed");
        GraphVisitor_23ef::VisitBlockTerminator_0(
            &raw mut (*this).base.base_ReschedulingReducer_60b4.base,
            terminator,
            input_block,
        );
        *FixedOpIndexSidetable_OpState::op_index(
            &raw mut (*this).base.base_ReschedulingReducer_60b4.op_states_,
            terminator_index,
        ) = rescheduling_reducer_60b4_op_state::kScheduled;
        if (*this).base.base_ReschedulingReducer_60b4.trace_scheduling_ {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_Operation_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(op_shl_i8_char_traits_i8(cout.p(), setw(4)), terminator_index.id()),
                        c":".as_ptr(),
                    ),
                    terminator,
                ),
                c" (because block terminator)\n".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn VisitOpAndUpdateMapping(this: *mut Self, index: OpIndex, input_block: *const Block) -> bool {
        if Assembler_ReschedulingReducer_GraphVisitor::current_block(ReschedulingReducer_60b4::Asm(
            &raw mut (*this).base.base_ReschedulingReducer_60b4,
        ))
        .is_null()
        {
            return false;
        }
        // DidntThrowOp is emitted already during processing of CheckException, so
        // we need to prevent it being processed again here.
        if (*FixedOpIndexSidetable_OpIndex::op_index(
            &raw mut (*this).base.base_ReschedulingReducer_60b4.base.op_mapping_,
            index,
        ))
        .valid()
        {
            rt::check!(
                Operation::Is_DidntThrowOp(Graph::Get_const((*this).base.base_ReschedulingReducer_60b4.graph_, index)),
                V8_Fatal,
                c"graph_.Get(index).Is<DidntThrowOp>()"
            );
            return true;
        }
        GraphVisitor_23ef::VisitOpAndUpdateMapping_0(
            &raw mut (*(this as *mut Assembler_ReschedulingReducer_GraphVisitor)).base_ReschedulingReducer_60b4.base,
            index,
            input_block,
        )
    }

    #[inline]
    pub unsafe fn PickNextOperation(this: *mut Self) -> OpIndex {
        let ready_op_count = ZoneVector_OpIndex::size(&raw const (*this).ready_ops_);
        if ready_op_count == 0 {
            return OpIndex::Invalid();
        }
        let pick: usize = rt::rem(RandomNumberGenerator::NextInt64(&raw mut (*this).rng_) as usize, ready_op_count);
        *ZoneVector_OpIndex::op_index(&raw mut (*this).ready_ops_, pick)
    }

    #[inline]
    pub unsafe fn AllInputsScheduled(this: *mut Self, index: OpIndex) -> bool {
        let range_1 = Operation::inputs(Graph::Get_const((*this).base.base_ReschedulingReducer_60b4.graph_, index));
        for input in rt::values(range_1.begin(), range_1.end()) {
            if *FixedOpIndexSidetable_OpState::op_index(
                &raw mut (*this).base.base_ReschedulingReducer_60b4.op_states_,
                input,
            ) != rescheduling_reducer_60b4_op_state::kScheduled
            {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn IsReady(this: *mut Self, index: OpIndex, op: *const Operation, produced_effects: u8) -> bool {
        // To be ready for scheduling, the operation has to satisfy two
        // requirements: 1.) None of the effects currently walked over during block
        // iteration does prevent this operation to flow up (because none of the
        // produced effects is consumed by this operation). 2.) All its inputs must
        // have been scheduled.
        let consumed_effects = EffectDimensions::bits(&Operation::Effects(op).consumes);
        if (consumed_effects & produced_effects) != 0 {
            return false;
        }
        Self::AllInputsScheduled(this, index)
    }

    #[inline]
    pub unsafe fn ComputeReadyOperations(
        this: *mut Self,
        input_block: *const Block,
        first_unscheduled_iter: *mut Graph_OpIndexIterator,
    ) {
        ZoneVector_OpIndex::clear(&raw mut (*this).ready_ops_);
        let block_end = iterator_range_OpIndexIterator::end(&Graph::OperationIndices(
            (*this).base.base_ReschedulingReducer_60b4.graph_,
            input_block,
        ));
        // When considering the next operation to schedule, this is the sum of all
        // effects that we have seen from the current position up to that operation,
        // so this is the effects that the operation would observe in the input
        // schedule.
        let mut produced_effects: u8 = 0;
        // Whether we found at least one new unscheduled operation.
        let mut has_advanced: bool = false;
        let mut iter = *first_unscheduled_iter;
        while iter.op_ne(block_end) {
            'next: {
                let index: OpIndex = iter.op_deref();
                let op: *const Operation = Graph::Get_const((*this).base.base_ReschedulingReducer_60b4.graph_, index);
                let on_1 = *FixedOpIndexSidetable_OpState::op_index(
                    &raw mut (*this).base.base_ReschedulingReducer_60b4.op_states_,
                    index,
                );
                match on_1 {
                    rescheduling_reducer_60b4_op_state::kPending
                    | rescheduling_reducer_60b4_op_state::kReady => 'switch: {
                        if on_1 == rescheduling_reducer_60b4_op_state::kPending {
                            if !Self::IsReady(this, index, op, produced_effects) {
                                break 'switch;
                            }
                            *FixedOpIndexSidetable_OpState::op_index(
                                &raw mut (*this).base.base_ReschedulingReducer_60b4.op_states_,
                                index,
                            ) = rescheduling_reducer_60b4_op_state::kReady;
                        }
                        rt::check!(
                            Self::IsReady(this, index, op, produced_effects),
                            V8_Fatal,
                            c"IsReady(index, op, produced_effects)"
                        );
                        ZoneVector_OpIndex::internal_push_back_OpIndex_ref_57b10(
                            &raw mut (*this).ready_ops_,
                            &raw const index,
                        );
                        if !has_advanced {
                            has_advanced = true;
                            *first_unscheduled_iter = iter;
                        }
                        if ZoneVector_OpIndex::size(&raw const (*this).ready_ops_) == 30 {
                            return;
                        }
                    }
                    rescheduling_reducer_60b4_op_state::kFixed => {
                        // This operation has a fixed position and cannot be rescheduled, but
                        // we need to record its effect.
                    }
                    rescheduling_reducer_60b4_op_state::kScheduled => {
                        // This operation is already scheduled and we can ignore it.
                        break 'next;
                    }
                    _ => {}
                }
                // Record this operation's produced effects, so that following
                // operations will prevented from flowing up if they consume any of
                // them.
                produced_effects |= EffectDimensions::bits(&Operation::Effects(op).produces);
            }
            Graph_OpIndexIterator::op_inc(&raw mut iter);
        }
    }
}

impl RandomReschedulingPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let input_graph: *mut Graph = PipelineData::graph(data);
        rt::local!(rescheduler, RandomRescheduler);
        RandomRescheduler::ctor(rescheduler, data, input_graph, Graph::GetOrCreateCompanion(input_graph), temp_zone);
        let _rescheduler = rt::guard(rescheduler);
        RandomRescheduler::Run(rescheduler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomReschedulingPhase {
    pub _empty: u8,
}

impl RandomReschedulingPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftRandomRescheduling".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view {
        string_view { __data_: c"TurboshaftRandomRescheduling".as_ptr(), __size_: 28 }
    }
}
