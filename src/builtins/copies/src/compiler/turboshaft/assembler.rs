// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/assembler.h

use crate::include::v8_internal::{ExternalPointerTag, SMI_SHIFT_SIZE, SMI_TAG_SIZE};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::find_if;
use crate::lib::optional::{optional_2, optional_3};
use crate::lib::string::string;
use crate::lib::tuple::{tuple_0, tuple_cat};
use crate::lib::utility::{__integer_sequence, __integer_sequence_0};
use crate::src::base::logging::unreachable;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::LazyDeoptOnThrow;
use crate::src::base::template_meta_programming::list::List1_2;
use crate::src::base::vector::{Vector, vector_of, vector_of_with_size};
use crate::src::builtins::copies::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceAllocateContinuationEmitProjectionReducer, ReduceBranchContinuationEmitProjectionReducer,
    ReduceCallContinuationEmitProjectionReducer, ReduceCommentContinuationNumberBuiltinsReducer,
    ReduceFloatUnaryContinuationNumberBuiltinsReducer, ReduceFrameConstantContinuationNumberBuiltinsReducer,
    ReduceFrameStateContinuationEmitProjectionReducer, ReduceGotoContinuationEmitProjectionReducer,
    ReduceLoadContinuationEmitProjectionReducer, ReduceLoadExternalPointerContinuationEmitProjectionReducer,
    ReduceLoadRootRegisterContinuationEmitProjectionReducer, ReduceMakeTupleContinuationEmitProjectionReducer,
    ReduceOverflowCheckedBinopContinuationEmitProjectionReducer, ReduceParameterContinuationEmitProjectionReducer,
    ReducePendingLoopPhiContinuationEmitProjectionReducer, ReducePhiContinuationEmitProjectionReducer,
    ReduceProjectionContinuationEmitProjectionReducer, ReduceRttCanonContinuationEmitProjectionReducer,
    ReduceStoreContinuationEmitProjectionReducer, ReduceTaggedBitcastContinuationEmitProjectionReducer,
    ReduceTailCallContinuationNumberBuiltinsReducer, ReduceUnreachableContinuationEmitProjectionReducer,
};
use crate::src::builtins::number_builtins_reducer::NumberBuiltinsReducer;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::turboshaft_builtins_assembler::{BuiltinsReducer, FeedbackCollectorReducer};
use crate::src::common::globals::{AllocationAlignment, AllocationType, BranchHint, StubCallMode};
use crate::src::compiler::globals::CheckForMinusZeroMode;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer, BRANCH, CatchScopeImpl, ConditionWithHint,
    ConditionalGotoStatus, ControlFlowHelperIfStateBytecodeHandlerReducer, EmitProjectionReducer, GOTO_DESTINATION,
    GraphEmitter, Label, LabelBaseLikelyness, LabelBase_2, LoopLabel_2, ReducerBase, ScopedVar, StackBottom, Var,
    canonicalize_embedded_builtins_constant_if_needed_impl, make_shadowy, make_shadowy_any, make_shadowy_v,
    make_shadowy_vector,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    BuiltinDescriptor, NonNumberToNumeric, NonNumberToNumericArguments,
};
use crate::src::compiler::turboshaft::call_descriptors_util::CallDescriptorBuilder;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::{Block, BlockKind, Graph};
use crate::src::compiler::turboshaft::index::{
    Any, AnyOrNone, CallTarget, ConstOrV, Float, Float64, LazyFrameState, None_, OpIndex, OptionalOpIndex, OptionalV,
    ShadowyOpIndex, Untagged, V, Word32, Word64,
};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{
    AllocateOp, BranchOp, CallOp, CatchBlockBeginOp, ChangeOpAssumption, ChangeOpKind, CheckExceptionOp, CommentOp,
    ComparisonOp, ComparisonOpKind, ConvertUntaggedToJSPrimitiveOpInputInterpretation,
    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, DidntThrowOp, EffectHandler, FloatUnaryOp, FloatUnaryOpKind,
    FrameConstantOp, FrameConstantOpKind, FrameStateOp, GotoOp, LoadExternalPointerOp, LoadOp, LoadOpKind,
    LoadRootRegisterOp, MakeTupleOp, NumericKind, OpEffects, Opcode, Operation, OperationT, OverflowCheckedBinopOp,
    OverflowCheckedBinopOpKind, ParameterOp, PendingLoopPhiOp, PhiOp, ProjectionOp, RttCanonOp, StoreOp,
    SupportedOperations, SwitchOp, TSCallDescriptor, TaggedBitcastOp, TaggedBitcastOpKind, TailCallOp, UnreachableOp,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::tuple::{TupleBool, get_mut_bool_0_bool};
use crate::src::handles::handles::Handle_2;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::Numeric;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::memcopy::mem_copy;
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

impl LabelBase_2<false> {
    #[inline]
    pub unsafe fn goto_if(
        &self,
        assembler: Ptr<AssemblerBytecodeHandlerReducer>,
        condition: OpIndex,
        mut hint: BranchHint,
        values: Ptr<tuple_0>,
    ) {
        if assembler.generating_unreachable_operations() {
            return;
        }
        self.m().has_incoming_jump = true;
        let current_block = assembler.current_block();
        // DCHECK_NOT_NULL(current_block);
        // We give the block likelyness a preference here.
        if matches!(self.data.likelyness, LabelBaseLikelyness::Likely) {
            hint = BranchHint::True;
        }
        if matches!(self.data.likelyness, LabelBaseLikelyness::Unlikely) {
            hint = BranchHint::False;
        }
        if (rt::base_after!(assembler, AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).goto_if_word32(
            V::from_op_index(condition),
            self.data.block,
            hint,
        ) & GOTO_DESTINATION) as i32
            != 0
        {
            Self::record_values(current_block, self.data.p(), *values);
        }
    }

    #[inline]
    pub unsafe fn goto_if_not(
        &self,
        assembler: Ptr<AssemblerBytecodeHandlerReducer>,
        condition: OpIndex,
        mut hint: BranchHint,
        values: Ptr<tuple_0>,
    ) {
        if assembler.generating_unreachable_operations() {
            return;
        }
        self.m().has_incoming_jump = true;
        let current_block = assembler.current_block();
        // DCHECK_NOT_NULL(current_block);
        // We give the block likelyness a preference here.
        if matches!(self.data.likelyness, LabelBaseLikelyness::Likely) {
            hint = BranchHint::False;
        }
        if matches!(self.data.likelyness, LabelBaseLikelyness::Unlikely) {
            hint = BranchHint::True;
        }
        if (rt::base_after!(assembler, AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).goto_if_not_word32(
            V::from_op_index(condition),
            self.data.block,
            hint,
        ) & GOTO_DESTINATION) as i32
            != 0
        {
            Self::record_values(current_block, self.data.p(), *values);
        }
    }
}

impl Label<LabelBase_2<false>> {
    #[inline]
    pub unsafe fn construct(
        &self,
        reducer: Ptr<FeedbackCollectorReducer>,
        likelyness: LabelBaseLikelyness,
        l: SourceLocation,
    ) {
        LabelBase_2::<false>::construct(self, reducer.asm().new_block(), likelyness, l);
    }

    #[inline]
    pub unsafe fn construct_assembler_stack_bottom(
        &self,
        reducer: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
        likelyness: LabelBaseLikelyness,
        l: SourceLocation,
    ) {
        LabelBase_2::<false>::construct(self, reducer.asm().new_block(), likelyness, l);
    }

    #[inline]
    pub unsafe fn construct_graph_emitter_machine_lowering_reducer(
        &self,
        reducer: Ptr<
            MachineLoweringReducer<VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>>,
        >,
        likelyness: LabelBaseLikelyness,
        l: SourceLocation,
    ) {
        LabelBase_2::<false>::construct(self, reducer.asm().new_block(), likelyness, l);
    }
}

impl LoopLabel_2 {
    #[inline]
    pub unsafe fn construct_assembler(
        &self,
        reducer: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
        def_location: SourceLocation,
    ) {
        LabelBase_2::<true>::construct(self, reducer.asm().new_block(), LabelBaseLikelyness::Unknown, def_location);
        self.loop_header_data.construct(reducer.asm().new_loop_header(), LabelBaseLikelyness::Unknown, def_location);
        self.m().pending_loop_phis = optional_3::<tuple_0>::new();
    }

    #[inline]
    pub unsafe fn goto_assembler(&self, assembler: Ptr<AssemblerBytecodeHandlerReducer>, values: Ptr<tuple_0>) {
        if assembler.generating_unreachable_operations() {
            return;
        }
        if !self.loop_header_data.block.is_bound() {
            // If the loop header is not bound yet, we have the forward edge to the
            // loop.
            // DCHECK_EQ(0, loop_header_data.block->predecessor_count());
            let current_block = assembler.current_block();
            // DCHECK_NOT_NULL(current_block);
            rt::base_after!(assembler, AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .goto(self.loop_header_data.block);
            LabelBase_2::record_values(current_block, self.loop_header_data.p(), *values);
        } else {
            // We have a jump back to the loop header and wire it to the single
            // backedge block.
            LabelBase_2::<true>::goto(self, assembler, values);
        }
    }

    #[inline]
    pub unsafe fn bind_loop_assembler(
        &self,
        assembler: Ptr<AssemblerBytecodeHandlerReducer>,
        bind_location: SourceLocation,
    ) -> TupleBool {
        if !assembler.bind(self.loop_header_data.block) {
            return tuple_cat::<
                TupleBool,
                tuple_0,
                Ptr<TupleBool>,
                tuple_0,
                _,
                _,
                __integer_sequence_0,
                __integer_sequence,
            >(Ptr::to(&mut TupleBool::new(false)), rt::zeroed!(tuple_0));
        }
        // DCHECK_EQ(loop_header_data.block, assembler.current_block());
        let mut pending_loop_phis = Self::materialize_loop_phis(assembler, self.loop_header_data.p());
        self.pending_loop_phis.assign_value_tuple(pending_loop_phis.p());
        tuple_cat::<TupleBool, Ptr<tuple_0>, Ptr<TupleBool>, _, _, _, __integer_sequence_0, __integer_sequence>(
            Ptr::to(&mut TupleBool::new(true)),
            pending_loop_phis,
        )
    }

    #[inline]
    pub unsafe fn end_loop_assembler(&self, assembler: Ptr<AssemblerBytecodeHandlerReducer>) {
        // First, we need to bind the backedge block.
        let mut bind_result = LabelBase_2::<true>::bind(self, assembler, SourceLocation::current_if_debug());
        // `Bind` returns a tuple with a `bool` as first entry that indicates
        // whether the block was bound. The rest of the tuple contains the phi
        // values. Check if this block was bound (aka is reachable).
        if *get_mut_bool_0_bool(bind_result.p()) {
            // The block is bound.
            // DCHECK_EQ(assembler.current_block(), this->super::block());
            // Now we build a jump from this block to the loop header.
            // Remove the "bound"-flag from the beginning of the tuple.
            rt::base_after!(assembler, AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .goto(self.loop_header_data.block);
            // Finalize Phis in the loop header.
        }
        assembler.finalize_loop(self.loop_header_data.block);
    }
}

impl Var<HeapObject, AssemblerBytecodeHandlerReducer> {
    #[inline]
    pub unsafe fn from_reducer_base(reducer: Ptr<BuiltinsReducer>) -> Self {
        Self::from_assembler_2::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>(reducer.asm())
    }
}

impl Var<Smi, AssemblerBytecodeHandlerReducer> {
    #[inline]
    pub unsafe fn from_graph_emitter(reducer: Ptr<FeedbackCollectorReducer>) -> Self {
        Self::from_assembler_2::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>(reducer.asm())
    }
}

impl rt::Destroy for ScopedVar<HeapObject, AssemblerBytecodeHandlerReducer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedVar<HeapObject, AssemblerBytecodeHandlerReducer>) {
        ScopedVar::<HeapObject, AssemblerBytecodeHandlerReducer>::destroy::<
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
        >(&*this)
    }
}

impl EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer> {
    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerBytecodeHandlerReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn reduce_operation_allocate(
        &self,
        args: V<Word64>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        let new_idx =
            ReduceAllocateContinuationEmitProjectionReducer::new(self.p().cast()).reduce(args, args_2, args_3);
        let op = self.asm().output_graph().get_mut(new_idx);
        self.wrap_in_tuple_if_needed_allocate_op::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<AllocateOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_branch(
        &self,
        args: V<Word32>,
        args_2: Ptr<Block>,
        args_3: Ptr<Block>,
        args_4: BranchHint,
    ) -> OpIndex {
        let new_idx = ReduceBranchContinuationEmitProjectionReducer::new(self.p().cast())
            .reduce(args, args_2, args_3, args_4)
            .base;
        let op = self.asm().output_graph().get_mut(new_idx);
        self.wrap_in_tuple_if_needed_branch_op::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<BranchOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_call_feedback_collector_reducer(
        &self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: Ptr<TSCallDescriptor>,
        args_5: OpEffects,
    ) -> OpIndex {
        let new_idx = ReduceCallContinuationEmitProjectionReducer::new(self.p().cast())
            .reduce(args, args_2, args_3, args_4, args_5)
            .base;
        let op = self.asm().output_graph().get_mut(new_idx);
        // Operations that can throw are lowered to an Op+DidntThrow, and what we
        // get from Next::Reduce is the DidntThrow.
        self.wrap_in_tuple_if_needed::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<DidntThrowOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_comment(&self, args: Ptr<i8>) -> OpIndex {
        let new_idx = ReduceCommentContinuationNumberBuiltinsReducer::new(self.p().cast()).reduce(args);
        let op = self.asm().output_graph().get_mut(new_idx);
        self.wrap_in_tuple_if_needed_comment_op::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<CommentOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_float_unary(
        &self,
        args: V<Float>,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        let new_idx =
            ReduceFloatUnaryContinuationNumberBuiltinsReducer::new(self.p().cast()).reduce(args, args_2, args_3);
        let op = self.asm().output_graph().get_mut(new_idx);
        self.wrap_in_tuple_if_needed_float_unary_op::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<FloatUnaryOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_constant(&self, args: FrameConstantOpKind) -> OpIndex {
        let new_idx = ReduceFrameConstantContinuationNumberBuiltinsReducer::new(self.p().cast()).reduce(args);
        let op = self.asm().output_graph().get_mut(new_idx);
        self.wrap_in_tuple_if_needed_frame_constant_op::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<FrameConstantOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_state_feedback_collector_reducer(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        let new_idx =
            ReduceFrameStateContinuationEmitProjectionReducer::new(self.p().cast()).reduce(args, args_2, args_3);
        let op = self.asm().output_graph().get_mut(new_idx);
        self.wrap_in_tuple_if_needed_frame_state_op::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<FrameStateOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_goto(&self, args: Ptr<Block>, args_2: bool) -> OpIndex {
        let new_idx = ReduceGotoContinuationEmitProjectionReducer::new(self.p().cast()).reduce(args, args_2).base;
        let op = self.asm().output_graph().get_mut(new_idx);
        self.wrap_in_tuple_if_needed_goto_op::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<GotoOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        let new_idx = ReduceLoadContinuationEmitProjectionReducer::new(self.p().cast())
            .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7);
        let op = self.asm().output_graph().get_mut(new_idx);
        self.wrap_in_tuple_if_needed_load_op::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<LoadOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load_external_pointer(
        &self,
        args: V<Word32>,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        let new_idx =
            ReduceLoadExternalPointerContinuationEmitProjectionReducer::new(self.p().cast()).reduce(args, args_2);
        let op = self.asm().output_graph().get_mut(new_idx);
        self.wrap_in_tuple_if_needed_load_external_pointer_op::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<LoadExternalPointerOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load_root_register(&self) -> OpIndex {
        let new_idx = ReduceLoadRootRegisterContinuationEmitProjectionReducer::new(self.p().cast()).reduce();
        let op = self.asm().output_graph().get_mut(new_idx);
        self.wrap_in_tuple_if_needed_load_root_register_op::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<LoadRootRegisterOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_make_tuple(&self, args: Vector<V<Any>>) -> OpIndex {
        let new_idx = ReduceMakeTupleContinuationEmitProjectionReducer::new(self.p().cast()).reduce(args);
        let op = self.asm().output_graph().get_mut(new_idx);
        self.wrap_in_tuple_if_needed_make_tuple_op::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<MakeTupleOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_overflow_checked_binop(
        &self,
        args: V<Word32>,
        args_2: V<Word32>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let new_idx = ReduceOverflowCheckedBinopContinuationEmitProjectionReducer::new(self.p().cast())
            .reduce(args, args_2, args_3, args_4);
        let op = self.asm().output_graph().get_mut(new_idx);
        self.wrap_in_tuple_if_needed_overflow_checked_binop_op::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<OverflowCheckedBinopOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_parameter(
        &self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: Ptr<i8>,
    ) -> OpIndex {
        let new_idx =
            ReduceParameterContinuationEmitProjectionReducer::new(self.p().cast()).reduce(args, args_2, args_3);
        let op = self.asm().output_graph().get_mut(new_idx);
        self.wrap_in_tuple_if_needed_parameter_op::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<ParameterOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_pending_loop_phi(&self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        let new_idx = ReducePendingLoopPhiContinuationEmitProjectionReducer::new(self.p().cast()).reduce(args, args_2);
        let op = self.asm().output_graph().get_mut(new_idx);
        self.wrap_in_tuple_if_needed_pending_loop_phi_op::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<PendingLoopPhiOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_phi(&self, args: Vector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        let new_idx = ReducePhiContinuationEmitProjectionReducer::new(self.p().cast()).reduce(args, args_2);
        let op = self.asm().output_graph().get_mut(new_idx);
        self.wrap_in_tuple_if_needed_phi_op::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<PhiOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_projection(
        &self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        let new_idx =
            ReduceProjectionContinuationEmitProjectionReducer::new(self.p().cast()).reduce(args, args_2, args_3);
        let op = self.asm().output_graph().get_mut(new_idx);
        self.wrap_in_tuple_if_needed_projection_op::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<ProjectionOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_rtt_canon(&self, args: V<FixedArray>, args_2: ModuleTypeIndex) -> OpIndex {
        let new_idx = ReduceRttCanonContinuationEmitProjectionReducer::new(self.p().cast()).reduce(args, args_2);
        let op = self.asm().output_graph().get_mut(new_idx);
        self.wrap_in_tuple_if_needed_rtt_canon_op::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<RttCanonOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_store(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional_2<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        let new_idx = ReduceStoreContinuationEmitProjectionReducer::new(self.p().cast())
            .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11);
        let op = self.asm().output_graph().get_mut(new_idx);
        self.wrap_in_tuple_if_needed_store_op::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<StoreOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_tagged_bitcast(
        &self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        let new_idx = ReduceTaggedBitcastContinuationEmitProjectionReducer::new(self.p().cast())
            .reduce(args, args_2, args_3, args_4);
        let op = self.asm().output_graph().get_mut(new_idx);
        self.wrap_in_tuple_if_needed_tagged_bitcast_op::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<TaggedBitcastOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_tail_call(
        &self,
        args: V<CallTarget>,
        args_2: Vector<OpIndex>,
        args_3: Ptr<TSCallDescriptor>,
    ) -> OpIndex {
        let new_idx =
            ReduceTailCallContinuationNumberBuiltinsReducer::new(self.p().cast()).reduce(args, args_2, args_3);
        let op = self.asm().output_graph().get_mut(new_idx);
        self.wrap_in_tuple_if_needed_tail_call_op::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<TailCallOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_unreachable(&self) -> OpIndex {
        let new_idx = ReduceUnreachableContinuationEmitProjectionReducer::new(self.p().cast()).reduce();
        let op = self.asm().output_graph().get_mut(new_idx);
        self.wrap_in_tuple_if_needed_unreachable_op::<AssemblerBytecodeHandlerReducer, List1_2>(
            (*op).cast::<UnreachableOp>(),
            V::from_op_index(new_idx),
        )
        .base
    }
}

impl GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>> {
    /// By default, source positions are copied from the origin operation, but
    /// reducers can override this method to provide custom source position
    /// mapping.
    #[inline]
    pub unsafe fn get_source_position_for(&self, index: OpIndex) -> SourcePosition {
        let origin = *self.asm().output_graph().operation_origins().index_mut(index);
        if origin.valid() {
            *self.asm().input_graph().source_positions().index(origin)
        } else {
            SourcePosition::unknown()
        }
    }

    #[inline]
    pub unsafe fn emit_variable_reducer_number_builtins_reducer(
        &self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        // DCHECK_NOT_NULL(Asm().current_block());
        let result = self.asm().output_graph().next_operation_index();
        (*self.asm().output_graph()).add_load_op(args, args_2, args_3, args_4, args_5, args_6, args_7);
        *self.asm().output_graph().operation_origins().index_mut(result).m() =
            self.asm().current_operation_origin().base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !self.asm().input_graph().source_positions().empty() {
            *self.asm().output_graph().source_positions_mut().index_mut(result).m() =
                rt::base_after!(self.asm(), AssemblerData, Self).get_source_position_for(result);
        }
        if OperationT::<LoadOp>::is_block_terminator::<{ OperationT::<LoadOp>::OPCODE as u8 }>() {
            self.asm().finalize_block();
        }
        result
    }

    #[inline]
    pub unsafe fn emit_bytecode_handler_reducer(
        &self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: ShadowyOpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional_2<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        // DCHECK_NOT_NULL(Asm().current_block());
        let result = self.asm().output_graph().next_operation_index();
        (*self.asm().output_graph())
            .add_store_op(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11);
        *self.asm().output_graph().operation_origins().index_mut(result).m() =
            self.asm().current_operation_origin().base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !self.asm().input_graph().source_positions().empty() {
            *self.asm().output_graph().source_positions_mut().index_mut(result).m() =
                rt::base_after!(self.asm(), AssemblerData, Self).get_source_position_for(result);
        }
        if OperationT::<StoreOp>::is_block_terminator::<{ OperationT::<StoreOp>::OPCODE as u8 }>() {
            self.asm().finalize_block();
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_allocate(
        &self,
        args: V<Word64>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        self.emit_with_3_args::<AllocateOp, _, _, _, { OperationT::<AllocateOp>::OPCODE as u8 }>(
            make_shadowy_v(args),
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_branch(
        &self,
        args: V<Word32>,
        args_2: Ptr<Block>,
        args_3: Ptr<Block>,
        args_4: BranchHint,
    ) -> OpIndex {
        self.emit_shadowy_op_index::<BranchOp, _, _, _, 1, { OperationT::<BranchOp>::OPCODE as u8 }>(
            make_shadowy_v(args),
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_call(
        &self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: Ptr<TSCallDescriptor>,
        args_5: OpEffects,
    ) -> OpIndex {
        self.emit_2::<CallOp, _, _, _, _, { OperationT::<CallOp>::OPCODE as u8 }>(
            make_shadowy_v(args),
            args_2,
            make_shadowy_vector(args_3),
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_catch_block_begin(&self) -> OpIndex {
        self.emit::<CatchBlockBeginOp, { OperationT::<CatchBlockBeginOp>::OPCODE as u8 }>()
    }

    #[inline]
    pub unsafe fn reduce_check_exception(
        &self,
        args: V<Any>,
        args_2: Ptr<Block>,
        args_3: Ptr<Block>,
        args_4: Vector<EffectHandler>,
    ) -> OpIndex {
        self.emit_shadowy_op_index::<CheckExceptionOp, _, _, _, 1, { OperationT::<CheckExceptionOp>::OPCODE as u8 }>(
            make_shadowy_v(args),
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_comment(&self, args: Ptr<i8>) -> OpIndex {
        self.emit_with_arg::<CommentOp, _, { OperationT::<CommentOp>::OPCODE as u8 }>(args)
    }

    #[inline]
    pub unsafe fn reduce_comparison_op_index(
        &self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOpKind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        self.emit_shadowy_op_index::<ComparisonOp, _, _, _, 2, { OperationT::<ComparisonOp>::OPCODE as u8 }>(
            make_shadowy(args),
            make_shadowy(args_2),
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_didnt_throw(
        &self,
        args: V<Any>,
        args_2: bool,
        args_3: Ptr<Vector<RegisterRepresentation>>,
        args_4: OpEffects,
    ) -> OpIndex {
        self.emit_shadowy_op_index::<DidntThrowOp, _, _, _, 1, { OperationT::<DidntThrowOp>::OPCODE as u8 }>(
            make_shadowy_v(args),
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_float_unary(
        &self,
        args: V<Float>,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        self.emit_with_3_args::<FloatUnaryOp, _, _, _, { OperationT::<FloatUnaryOp>::OPCODE as u8 }>(
            make_shadowy_v(args),
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_frame_constant(&self, args: FrameConstantOpKind) -> OpIndex {
        self.emit_with_arg::<FrameConstantOp, _, { OperationT::<FrameConstantOp>::OPCODE as u8 }>(args)
    }

    #[inline]
    pub unsafe fn reduce_frame_state(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        self.emit_with_3_args::<FrameStateOp, _, _, _, { OperationT::<FrameStateOp>::OPCODE as u8 }>(
            make_shadowy_vector(args),
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_goto(&self, args: Ptr<Block>, args_2: bool) -> OpIndex {
        self.emit_with_2_args::<GotoOp, _, _, { OperationT::<GotoOp>::OPCODE as u8 }>(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_load(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        self.emit_variable_reducer_number_builtins_reducer(
            make_shadowy(args),
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
    }

    #[inline]
    pub unsafe fn reduce_load_external_pointer(&self, args: V<Word32>, args_2: ExternalPointerTag) -> OpIndex {
        self.emit_with_2_args::<LoadExternalPointerOp, _, _, { OperationT::<LoadExternalPointerOp>::OPCODE as u8 }>(
            make_shadowy_v(args),
            args_2,
        )
    }

    #[inline]
    pub unsafe fn reduce_load_root_register(&self) -> OpIndex {
        self.emit::<LoadRootRegisterOp, { OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
    }

    #[inline]
    pub unsafe fn reduce_make_tuple(&self, args: Vector<V<Any>>) -> OpIndex {
        self.emit_with_arg::<MakeTupleOp, _, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(make_shadowy_any(args))
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop(
        &self,
        args: V<Word32>,
        args_2: V<Word32>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        self.emit_shadowy_op_index::<OverflowCheckedBinopOp, _, _, _, 2, { OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 }>(make_shadowy_v(args), make_shadowy_v(args_2), args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_parameter(&self, args: i32, args_2: RegisterRepresentation, args_3: Ptr<i8>) -> OpIndex {
        self.emit_with_3_args::<ParameterOp, _, _, _, { OperationT::<ParameterOp>::OPCODE as u8 }>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_pending_loop_phi(&self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        self.emit_with_2_args::<PendingLoopPhiOp, _, _, { OperationT::<PendingLoopPhiOp>::OPCODE as u8 }>(
            make_shadowy(args),
            args_2,
        )
    }

    #[inline]
    pub unsafe fn reduce_phi(&self, args: Vector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        self.emit_with_2_args::<PhiOp, _, _, { OperationT::<PhiOp>::OPCODE as u8 }>(make_shadowy_vector(args), args_2)
    }

    #[inline]
    pub unsafe fn reduce_projection(&self, args: V<Any>, args_2: u16, args_3: RegisterRepresentation) -> OpIndex {
        self.emit_with_3_args::<ProjectionOp, _, _, _, { OperationT::<ProjectionOp>::OPCODE as u8 }>(
            make_shadowy_v(args),
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_rtt_canon(&self, args: V<FixedArray>, args_2: ModuleTypeIndex) -> OpIndex {
        self.emit_with_2_args::<RttCanonOp, _, _, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
            make_shadowy_v(args),
            args_2,
        )
    }

    #[inline]
    pub unsafe fn reduce_store(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional_2<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        self.emit_bytecode_handler_reducer(
            make_shadowy(args),
            args_2,
            make_shadowy(args_3),
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        )
    }

    #[inline]
    pub unsafe fn reduce_tagged_bitcast(
        &self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        self.emit_shadowy_op_index::<TaggedBitcastOp, _, _, _, 1, { OperationT::<TaggedBitcastOp>::OPCODE as u8 }>(
            make_shadowy(args),
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_tail_call(
        &self,
        args: V<CallTarget>,
        args_2: Vector<OpIndex>,
        args_3: Ptr<TSCallDescriptor>,
    ) -> OpIndex {
        self.emit_with_3_args::<TailCallOp, _, _, _, { OperationT::<TailCallOp>::OPCODE as u8 }>(
            make_shadowy_v(args),
            make_shadowy_vector(args_2),
            args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_unreachable(&self) -> OpIndex {
        self.emit::<UnreachableOp, { OperationT::<UnreachableOp>::OPCODE as u8 }>()
    }
}

impl ReducerBase<GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>> {
    #[inline]
    // DCHECK(Asm().current_block()->is_merge() && inputs.size() == Asm().current_block()->predecessors().size());
    pub unsafe fn reduce_phi(&self, inputs: Vector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_phi(self, inputs, rep)
    }

    #[inline]
    // DCHECK(Asm().current_block()->is_loop());
    pub unsafe fn reduce_pending_loop_phi(&self, first: OpIndex, rep: RegisterRepresentation) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_pending_loop_phi(self, first, rep)
    }

    #[inline]
    pub unsafe fn reduce_goto(&self, destination: Ptr<Block>, is_backedge: bool) -> V<None_> {
        // Calling Next::Goto will call Emit<Goto>, which will call finalize_block,
        // which will reset {current_block}. We thus save {current_block} before
        // calling Next::Goto, as we'll need it for add_predecessor. Note also that
        // add_predecessor might introduce some new blocks/operations if it needs to
        // split an edge, which means that it has to run after Next::Goto
        // (otherwise, the current Goto could be inserted in the wrong block).
        let saved_current_block = self.asm().current_block();
        let new_opindex = V::<None_>::from_op_index(GraphEmitter::<
            StackBottom<AssemblerBytecodeHandlerReducer, List1_2>,
        >::reduce_goto(self, destination, is_backedge));
        self.asm().add_predecessor(saved_current_block, destination, false);
        new_opindex
    }

    #[inline]
    pub unsafe fn reduce_branch(
        &self,
        condition: V<Word32>,
        if_true: Ptr<Block>,
        if_false: Ptr<Block>,
        hint: BranchHint,
    ) -> V<None_> {
        // There should never be a good reason to generate a Branch where both the
        // {if_true} and {if_false} are the same Block. If we ever decide to lift
        // this condition, then add_predecessor and split_edge should be updated
        // accordingly.
        // DCHECK_NE(if_true, if_false);
        let saved_current_block = self.asm().current_block();
        let new_opindex = V::<None_>::from_op_index(GraphEmitter::<
            StackBottom<AssemblerBytecodeHandlerReducer, List1_2>,
        >::reduce_branch(self, condition, if_true, if_false, hint));
        self.asm().add_predecessor(saved_current_block, if_true, true);
        self.asm().add_predecessor(saved_current_block, if_false, true);
        new_opindex
    }

    #[inline]
    pub unsafe fn reduce_catch_block_begin(&self) -> V<Object> {
        let current_block = self.asm().current_block();
        if current_block.is_branch_target() {
            // DCHECK_EQ(current_block->predecessor_count(), 1);
            // DCHECK(check_op.catch_block == current_block || std::count_if(check_op.effect_handlers.begin(),
            //     check_op.effect_handlers.end(), [current_block](EffectHandler& handler) { return handler.block ==
            //     current_block; }));
            return V::from_op_index(
                GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_catch_block_begin(self),
            );
        }
        // We are trying to emit a catch_block_begin into a block that used to be the
        // catch_block successor but got edge-splitted into a merge. Therefore, we
        // need to emit a phi now and can rely on the predecessors all having a
        // ReduceCatchBlockBegin and nothing else.
        // DCHECK(current_block->is_merge());
        rt::object!(SmallVector<OpIndex, 8>, phi_inputs = <SmallVector<OpIndex, 8>>::construct());
        {
            rt::object!(SmallVector<Ptr<Block>, 8>, mut range = current_block.predecessors());
            for predecessor in rt::values(range.begin_mut(), range.end_mut()) {
                let catch_begin = V::<Object>::from_op_index(predecessor.begin());
                // DCHECK(Asm().Get(catch_begin).template Is<CatchBlockBeginOp>());
                phi_inputs.push_back(catch_begin.base);
            }
        }
        V::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).phi_op_index(
                vector_of::<_, OpIndex, SmallVector<OpIndex, 8>>(phi_inputs).to_vector(),
                RegisterRepresentation::tagged(),
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_call(
        &self,
        callee: V<CallTarget>,
        frame_state: OptionalV<LazyFrameState>,
        arguments: Vector<OpIndex>,
        descriptor: Ptr<TSCallDescriptor>,
        mut effects: OpEffects,
    ) -> V<Any> {
        let raw_call = V::<Any>::from_op_index(
            GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_call(
                self,
                callee,
                frame_state,
                arguments,
                descriptor,
                effects,
            ),
        );
        let mut has_catch_block = false;
        if *descriptor.can_throw.to_ref() || !self.asm().effect_handlers_for_next_call().empty() {
            // TODO(nicohartmann@): Unfortunately, we have many descriptors where
            // effects are not set consistently with {can_throw}. We should fix those
            // and reenable this DCHECK.
            // DCHECK(effects.is_required_when_unused());
            effects = effects.required_when_unused();
            has_catch_block = self.catch_if_in_catch_scope(raw_call.base);
        }
        V::from_op_index(self.reduce_didnt_throw(raw_call, has_catch_block, descriptor.out_reps.p(), effects))
    }

    #[inline]
    pub unsafe fn reduce_check_exception(
        &self,
        throwing_operation: V<Any>,
        successor: Ptr<Block>,
        catch_block: Ptr<Block>,
        effect_handlers: Vector<EffectHandler>,
    ) -> V<None_> {
        // {successor} and {catch_block} should never be the same.  add_predecessor
        // and split_edge rely on this.
        // DCHECK_NE(successor, catch_block);
        let saved_current_block = self.asm().current_block();
        let new_opindex = V::<None_>::from_op_index(GraphEmitter::<
            StackBottom<AssemblerBytecodeHandlerReducer, List1_2>,
        >::reduce_check_exception(
            self,
            throwing_operation,
            successor,
            catch_block,
            effect_handlers,
        ));
        self.asm().add_predecessor(saved_current_block, successor, true);
        // DCHECK(catch_block || !effect_handlers.empty());
        if !catch_block.is_null() {
            self.asm().add_predecessor(saved_current_block, catch_block, true);
        }
        for effect_handler in rt::each(effect_handlers.begin(), effect_handlers.end()) {
            if !effect_handler.is_switch() {
                self.asm().add_predecessor(saved_current_block, effect_handler.block, true);
            }
        }
        new_opindex
    }

    #[inline]
    pub unsafe fn catch_if_in_catch_scope(&self, throwing_operation: OpIndex) -> bool {
        if !self.asm().current_catch_block().is_null() || !self.asm().effect_handlers_for_next_call().empty() {
            let successor = self.asm().new_block();
            self.reduce_check_exception(
                V::from_op_index(throwing_operation),
                successor,
                self.asm().current_catch_block(),
                self.asm().effect_handlers_for_next_call(),
            );
            self.asm().bind_reachable(successor);
            return true;
        }
        false
    }
}

impl AssemblerOpInterfaceBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        self.cached_parameters.construct();
        rt::construct_array(
            self.cached_centry_stub_constants.p().cast::<MaybeHandle<Code>>(),
            rt::len(self.cached_centry_stub_constants.p()),
            |e_1| *e_1.m() = MaybeHandle::<Code>::new(),
        );
        self.m().in_object_initialization = false;
        self.m().matcher = OperationMatcher::new(self.asm().output_graph());
    }

    #[inline]
    pub unsafe fn word32_bitwise_not(&self, input: ConstOrV<Word32, u32>) -> V<Word32> {
        self.word32_bitwise_xor(input, <ConstOrV<Word32, u32>>::new(u32::MAX))
    }

    #[inline]
    pub unsafe fn bitcast_smi_to_word32(&self, input: V<Smi>) -> V<Word32> {
        V::from_op_index(self.tagged_bitcast(
            input.base,
            V::<Smi>::REP,
            V::<Word32>::REP.base,
            TaggedBitcastOpKind::Smi,
        ))
    }

    #[inline]
    pub unsafe fn bitcast_smi_to_word_ptr(&self, input: V<Smi>) -> V<Word64> {
        V::from_op_index(self.tagged_bitcast(
            input.base,
            V::<Smi>::REP,
            V::<Word64>::REP.base,
            TaggedBitcastOpKind::Smi,
        ))
    }

    #[inline]
    pub unsafe fn bitcast_word_ptr_to_smi(&self, input: V<Word64>) -> V<Smi> {
        V::from_op_index(self.tagged_bitcast(
            input.base,
            V::<Word64>::REP.base,
            V::<Smi>::REP,
            TaggedBitcastOpKind::Smi,
        ))
    }

    #[inline]
    pub unsafe fn truncate_float64_to_int32_overflow_undefined(&self, input: ConstOrV<Float64, f64>) -> V<Word32> {
        V::from_op_index(self.reduce_if_reachable_change(
            self.resolve_float64(input.p()),
            ChangeOpKind::SignedFloatTruncateOverflowToMin,
            ChangeOpAssumption::NoOverflow,
            V::<Float64>::REP,
            V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn untag_smi_assembler(&self, input: V<Smi>) -> V<Word32> {
        let smi_shift_bits = SMI_SHIFT_SIZE + SMI_TAG_SIZE;
        self.word32_shift_right_arithmetic_shift_out_zeros(
            ConstOrV::from_v(self.bitcast_smi_to_word32(input)),
            <ConstOrV<Word32, u32>>::new(smi_shift_bits as u32),
        )
    }

    #[inline]
    pub unsafe fn parameter_word64(&self, index: i32, debug_name: Ptr<i8>) -> V<Word64> {
        V::from_op_index(self.parameter_register_representation(index, V::<Word64>::REP.base, debug_name))
    }

    #[inline]
    pub unsafe fn call_builtin_lazy_frame_state_context(
        &self,
        frame_state: OptionalV<LazyFrameState>,
        context: V<Context>,
        args: Ptr<NonNumberToNumericArguments>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V<Numeric> {
        if self.asm().generating_unreachable_operations() {
            return V::invalid();
        }
        // DCHECK(context.valid());
        let compiling_builtins = matches!(self.asm().data().pipeline_kind(), TurboshaftPipelineKind::TSABuiltin);
        // DCHECK_IMPLIES(!compiling_builtins, frame_state.valid());
        rt::object!(SmallVector<OpIndex, 8>, mut arguments = CallDescriptorBuilder::arguments_to_vector_non_number_to_numeric_arguments(args));
        arguments.push_back(context.base);
        let isolate = self.asm().data().isolate();
        // DCHECK_NOT_NULL(isolate);
        V::cast_if_needed(self.call_builtin_impl(
            isolate,
            NonNumberToNumeric::FUNCTION,
            frame_state,
            vector_of::<_, OpIndex, SmallVector<OpIndex, 8>>(arguments.p()).to_vector(),
            BuiltinDescriptor::<NonNumberToNumeric>::create::<
                { NonNumberToNumeric::FUNCTION },
                { NonNumberToNumeric::CAN_TRIGGER_LAZY_DEOPT },
            >(
                StubCallMode::CallCodeObject,
                self.asm().output_graph().graph_zone(),
                lazy_deopt_on_throw,
                !compiling_builtins,
            ),
            NonNumberToNumeric::EFFECTS,
        ))
    }

    #[inline]
    pub unsafe fn phi_builtins_reducer_float64(&self, inputs: Ptr<Vector<V<Float64>>>) -> V<Float64> {
        if self.asm().generating_unreachable_operations() {
            return V::from_op_index(OpIndex::invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = inputs.data().cast::<OpIndex>();
        V::from_op_index(self.phi_op_index(
            vector_of_with_size(inputs_begin, inputs.length() as usize).to_vector(),
            V::<Float64>::REP.base,
        ))
    }

    #[inline]
    pub unsafe fn phi_builtins_reducer_word32(&self, inputs: Ptr<Vector<V<Word32>>>) -> V<Word32> {
        if self.asm().generating_unreachable_operations() {
            return V::from_op_index(OpIndex::invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = inputs.data().cast::<OpIndex>();
        V::from_op_index(self.phi_op_index(
            vector_of_with_size(inputs_begin, inputs.length() as usize).to_vector(),
            V::<Word32>::REP.base,
        ))
    }

    /// Return `true` if the control flow after the conditional jump is reachable.
    #[inline]
    pub unsafe fn goto_if_word32(
        &self,
        condition: V<Word32>,
        if_true: Ptr<Block>,
        hint: BranchHint,
    ) -> ConditionalGotoStatus {
        if self.asm().generating_unreachable_operations() {
            // What we return here should not matter.
            return BRANCH;
        }
        let if_false = self.asm().new_block();
        self.branch_and_bind(condition, if_true, if_false, hint, if_false)
    }

    /// Return `true` if the control flow after the conditional jump is reachable.
    #[inline]
    pub unsafe fn goto_if_not_word32(
        &self,
        condition: V<Word32>,
        if_false: Ptr<Block>,
        hint: BranchHint,
    ) -> ConditionalGotoStatus {
        if self.asm().generating_unreachable_operations() {
            // What we return here should not matter.
            return BRANCH;
        }
        let if_true = self.asm().new_block();
        self.branch_and_bind(condition, if_true, if_false, hint, if_true)
    }

    #[inline]
    pub unsafe fn comment_string(&self, message: Ptr<string>) {
        let length = message.length().wrapping_add(1);
        let zone_buffer = self.asm().data().compilation_zone().arrow().allocate_array::<i8>(length);
        mem_copy(zone_buffer.cast(), message.c_str().cast(), length);
        self.comment(zone_buffer);
    }

    #[inline]
    pub unsafe fn heap_number_map_constant(&self) -> V<Map> {
        self.load_root::<{ RootIndex::HeapNumberMap as u16 }, Map>()
    }

    #[inline]
    pub unsafe fn seq_two_byte_string_map_constant(&self) -> V<Map> {
        self.load_root::<{ RootIndex::SeqTwoByteStringMap as u16 }, Map>()
    }

    #[inline]
    pub unsafe fn undefined_constant(&self) -> V<Undefined> {
        self.load_root::<{ RootIndex::UndefinedValue as u16 }, Undefined>()
    }

    #[inline]
    pub unsafe fn is_heap_number_map(&self, value: V<Object>) -> V<Word32> {
        self.tagged_equal(V::from_v_object(value), V::from_v_map(self.heap_number_map_constant()))
    }

    #[inline]
    pub unsafe fn is_undefined(&self, value: V<Object>) -> V<Word32> {
        self.tagged_equal(V::from_v_object(value), V::from_v_undefined(self.undefined_constant()))
    }

    #[inline]
    pub unsafe fn canonicalize_embedded_builtins_constant_if_needed(&self, object: Handle_2<HeapObject>) {
        let isolate = self.asm().data().isolate();
        if isolate.is_null() {
            return;
        }
        if !isolate.is_generating_embedded_builtins() {
            return;
        }
        canonicalize_embedded_builtins_constant_if_needed_impl(isolate, object);
    }

    #[inline]
    pub unsafe fn control_flow_helper_bind_if(
        &self,
        condition: ConditionWithHint,
        state: Ptr<ControlFlowHelperIfStateBytecodeHandlerReducer>,
    ) -> bool {
        let then_block = self.asm().new_block();
        state.m().else_block = self.asm().new_block();
        state.m().end_block = self.asm().new_block();
        rt::base_after!(self.asm(), AssemblerData, Self).branch(condition, then_block, state.else_block);
        self.asm().bind(then_block)
    }

    #[inline]
    pub unsafe fn control_flow_helper_bind_if_not(
        &self,
        condition: ConditionWithHint,
        state: Ptr<ControlFlowHelperIfStateBytecodeHandlerReducer>,
    ) -> bool {
        let then_block = self.asm().new_block();
        state.m().else_block = self.asm().new_block();
        state.m().end_block = self.asm().new_block();
        rt::base_after!(self.asm(), AssemblerData, Self).branch(condition, state.else_block, then_block);
        self.asm().bind(then_block)
    }

    #[inline]
    pub unsafe fn control_flow_helper_bind_else(
        &self,
        state: Ptr<ControlFlowHelperIfStateBytecodeHandlerReducer>,
    ) -> bool {
        let else_block = state.else_block;
        state.m().else_block = Ptr::null();
        self.asm().bind(else_block)
    }

    #[inline]
    pub unsafe fn control_flow_helper_finish_if_block(
        &self,
        state: Ptr<ControlFlowHelperIfStateBytecodeHandlerReducer>,
    ) {
        if self.asm().current_block().is_null() {
            return;
        }
        rt::base_after!(self.asm(), AssemblerData, Self).goto(state.end_block);
    }

    #[inline]
    pub unsafe fn control_flow_helper_end_if(&self, state: Ptr<ControlFlowHelperIfStateBytecodeHandlerReducer>) {
        if !state.else_block.is_null() {
            if self.asm().bind(state.else_block) {
                rt::base_after!(self.asm(), AssemblerData, Self).goto(state.end_block);
            }
        }
        self.asm().bind(state.end_block);
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_allocate(
        &self,
        args: V<Word64>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, UniformReducerAdapter<Self>)
            .reduce_allocate_word64(args, args_2, args_3)
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_branch(
        &self,
        args: V<Word32>,
        args_2: Ptr<Block>,
        args_3: Ptr<Block>,
        args_4: BranchHint,
    ) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, UniformReducerAdapter<Self>)
            .reduce_branch_word32_3(args, args_2, args_3, args_4)
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_call(
        &self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: Ptr<TSCallDescriptor>,
        args_5: OpEffects,
    ) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, UniformReducerAdapter<Self>)
            .reduce_call_5(args, args_2, args_3, args_4, args_5)
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_catch_block_begin(&self) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, EmitProjectionReducer<Self>).reduce_catch_block_begin().base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_comment(&self, args: Ptr<i8>) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, UniformReducerAdapter<Self>).reduce_comment_3(args)
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_convert_untagged_to_js_primitive(
        &self,
        args: V<Untagged>,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, MachineLoweringReducer<VariableReducer<EmitProjectionReducer<Self>>>)
            .reduce_convert_untagged_to_js_primitive(args, args_2, args_3, args_4, args_5)
            .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_float_is(
        &self,
        args: V<Float>,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, MachineLoweringReducer<VariableReducer<EmitProjectionReducer<Self>>>)
            .reduce_float_is(args, args_2, args_3)
            .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_float_unary(
        &self,
        args: V<Float64>,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, MachineLoweringReducer<VariableReducer<EmitProjectionReducer<Self>>>)
            .reduce_float_unary(V::from_v_float64(args), args_2, args_3)
            .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_frame_constant(&self, args: FrameConstantOpKind) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, UniformReducerAdapter<Self>).reduce_frame_constant_3(args)
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_frame_state(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, UniformReducerAdapter<Self>)
            .reduce_frame_state_5(args, args_2, args_3)
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_goto(&self, args: Ptr<Block>, args_2: bool) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, VariableReducer<EmitProjectionReducer<Self>>)
            .reduce_goto(args, args_2)
            .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_load(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, UniformReducerAdapter<Self>)
            .reduce_load_3(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_load_external_pointer(
        &self,
        args: V<Word32>,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, UniformReducerAdapter<Self>)
            .reduce_load_external_pointer_word32(args, args_2)
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_load_root_register(&self) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, UniformReducerAdapter<Self>).reduce_load_root_register_5()
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_make_tuple(&self, args: Vector<V<Any>>) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, UniformReducerAdapter<Self>).reduce_make_tuple_any(args)
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_overflow_checked_binop(
        &self,
        args: V<Word32>,
        args_2: V<Word32>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, UniformReducerAdapter<Self>)
            .reduce_overflow_checked_binop_word32(args, args_2, args_3, args_4)
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_parameter(
        &self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: Ptr<i8>,
    ) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, UniformReducerAdapter<Self>).reduce_parameter_3(args, args_2, args_3)
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_pending_loop_phi(
        &self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, UniformReducerAdapter<Self>).reduce_pending_loop_phi_3(args, args_2)
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_phi(&self, args: Vector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, RequiredOptimizationReducer<EmitProjectionReducer<Self>>)
            .reduce_phi(args, args_2)
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_projection(
        &self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        self.asm().reduce_projection(args, args_2, args_3).base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_store(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional_2<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, UniformReducerAdapter<Self>)
            .reduce_store_3(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11)
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_tagged_bitcast(
        &self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, UniformReducerAdapter<Self>)
            .reduce_tagged_bitcast_op_index_3(args, args_2, args_3, args_4)
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_tail_call(
        &self,
        args: V<CallTarget>,
        args_2: Vector<OpIndex>,
        args_3: Ptr<TSCallDescriptor>,
    ) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, UniformReducerAdapter<Self>)
            .reduce_tail_call_call_target(args, args_2, args_3)
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_unreachable(&self) -> OpIndex {
        if self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        rt::base_after!(self.asm(), AssemblerData, UniformReducerAdapter<Self>).reduce_unreachable_5()
    }

    /// branch_and_bind should be called from GotoIf/GotoIfNot. It will insert a
    /// Branch, bind {to_bind} (which should correspond to the implicit new block
    /// following the GotoIf/GotoIfNot) and return a ConditionalGotoStatus
    /// representing whether the destinations of the Branch are reachable or not.
    #[inline]
    pub unsafe fn branch_and_bind(
        &self,
        condition: V<Word32>,
        if_true: Ptr<Block>,
        if_false: Ptr<Block>,
        hint: BranchHint,
        to_bind: Ptr<Block>,
    ) -> ConditionalGotoStatus {
        // DCHECK_EQ(to_bind, any_of(if_true, if_false));
        let other: Ptr<Block> = if to_bind == if_true { if_false } else { if_true };
        let to_bind_last_pred = to_bind.last_predecessor();
        let other_last_pred = other.last_predecessor();
        rt::base_after!(self.asm(), AssemblerData, Self).branch_word32(condition, if_true, if_false, hint);
        let to_bind_reachable = to_bind_last_pred != to_bind.last_predecessor();
        let other_reachable = other_last_pred != other.last_predecessor();
        let status = other_reachable as ConditionalGotoStatus | ((to_bind_reachable as ConditionalGotoStatus) << 1);
        self.asm().bind(to_bind);
        // DCHECK_EQ(bind_status, to_bind_reachable);
        status
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerBytecodeHandlerReducer {
    pub base_assembler_data: AssemblerData,
    pub base_reducer_stack: NumberBuiltinsReducer,
    pub current_block: Ptr<Block>,
    pub current_catch_block: Ptr<Block>,
    /// `current_block` is nullptr after emitting a block terminator and before
    /// Binding the next block. During this time, emitting an operation doesn't do
    /// anything (because in which block would it be emitted?). However, we also
    /// want to prevent silently skipping operations because of a missing Bind.
    /// Consider for instance a lowering that would do:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B)
    ///     __ Add(i, j)
    ///
    /// The 2nd Add is unreachable, but this has to be a mistake, since we exitted
    /// the current block before emitting it, and forgot to Bind a new block.
    /// On the other hand, consider this:
    ///
    ///     __ Add(x, y)
    ///     __ Goto(B1)
    ///     __ Bind(B2)
    ///     __ Add(i, j)
    ///
    /// It's possible that B2 is not reachable, in which case `Bind(B2)` will set
    /// the current_block to nullptr.
    /// Similarly, consider:
    ///
    ///    __ Add(x, y)
    ///    __ DeoptimizeIf(cond)
    ///    __ Add(i, j)
    ///
    /// It's possible that a reducer lowers the `DeoptimizeIf` to an unconditional
    /// `deoptimize`.
    ///
    /// The 1st case should produce an error (because a Bind was forgotten), but
    /// the 2nd and 3rd case should not.
    ///
    /// The way we achieve this is with the following `conceptually_in_a_block`
    /// boolean:
    ///   - when Binding a block (successfully or not), we set
    ///   `conceptually_in_a_block` to true.
    ///   - when exiting a block (= emitting a block terminator), we set
    ///   `conceptually_in_a_block` to false.
    ///   - after the AssemblerOpInterface lowers a non-block-terminator which
    ///   makes the current_block become nullptr (= the last operation of its
    ///   lowering became a block terminator), we set `conceptually_in_a_block` to
    ///   true (overriding the "false" that was set when emitting the block
    ///   terminator).
    ///
    /// Note that there is one category of errors that this doesn't prevent: if a
    /// lowering of a non-block terminator creates new control flow and forgets a
    /// final Bind, we'll set `conceptually_in_a_block` to true and assume that
    /// this lowering unconditionally exits the control flow. However, it's hard to
    /// distinguish between lowerings that voluntarily end with block terminators,
    /// and those who forgot a Bind.
    pub conceptually_in_a_block: bool,
    /// TODO(dmercadier,tebbi): remove {current_operation_origin} and pass instead
    /// additional parameters to ReduceXXX methods.
    pub current_operation_origin: V<AnyOrNone>,
    pub effect_handlers_for_next_call: Vector<EffectHandler>,
}

rt::derives!(AssemblerBytecodeHandlerReducer, base_assembler_data: AssemblerData);

impl AssemblerBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn destroy(&self) { rt::base_after!(self.p(), AssemblerData, NumberBuiltinsReducer).destroy(); }

    #[inline]
    pub unsafe fn construct(
        &self,
        data: Ptr<PipelineData>,
        input_graph: Ptr<Graph>,
        output_graph: Ptr<Graph>,
        phase_zone: Ptr<Zone>,
    ) {
        *self.p().cast::<AssemblerData>().m() = AssemblerData::new(data, input_graph, output_graph, phase_zone);
        *rt::base_after!(self.p(), AssemblerData, NumberBuiltinsReducer).m() = rt::zeroed!(NumberBuiltinsReducer);
        rt::base_after!(self.p(), AssemblerData, NumberBuiltinsReducer).construct();
        self.m().current_block = Ptr::null();
        self.m().current_catch_block = Ptr::null();
        self.m().conceptually_in_a_block = false;
        self.m().current_operation_origin = V::<AnyOrNone>::invalid();
        self.m().effect_handlers_for_next_call = Vector::<EffectHandler>::new();
        SupportedOperations::initialize();
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<PipelineData> { self.data }

    #[inline]
    pub unsafe fn phase_zone(&self) -> Ptr<Zone> { self.phase_zone }

    #[inline]
    pub unsafe fn input_graph(&self) -> Ptr<Graph> { self.input_graph }

    #[inline]
    pub unsafe fn output_graph(&self) -> Ptr<Graph> { self.output_graph }

    #[inline]
    pub unsafe fn new_loop_header(&self) -> Ptr<Block> { self.output_graph().new_loop_header(Ptr::null()) }

    #[inline]
    pub unsafe fn new_block(&self) -> Ptr<Block> { self.output_graph().new_block(Ptr::null()) }

    // This condition is true for any compiler except GCC.

    #[inline(always)]
    pub unsafe fn bind(&self, block: Ptr<Block>) -> bool {
        if block.is_loop() && !block.single_loop_predecessor().is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            self.bind_reachable(block.single_loop_predecessor());
            // We need to go through a raw Emit because calling this->Goto would go
            // through add_predecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            rt::base_after!(self.p(), AssemblerData, GraphEmitter<StackBottom<Self, List1_2>>)
                .emit_with_2_args::<GotoOp, _, _, { OperationT::<GotoOp>::OPCODE as u8 }>(
                    block, /* is_backedge */ false,
                );
        }
        if !(*self.output_graph()).add_with_block(block) {
            return false;
        }
        // DCHECK_NULL(current_block);
        self.m().current_block = block;
        rt::base_after!(
            self.p(),
            AssemblerData,
            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>
        )
        .bind(block);
        true
    }

    /// TODO(nicohartmann@): Remove this.
    #[inline(always)]
    pub unsafe fn bind_reachable(&self, block: Ptr<Block>) {
        self.bind(block);
        // DCHECK(bound);
    }

    /// Every loop should be finalized once, after it is certain that no backedge
    /// can be added anymore.
    #[inline]
    pub unsafe fn finalize_loop(&self, loop_header: Ptr<Block>) {
        if loop_header.is_loop() && loop_header.predecessor_count() == 1 {
            self.output_graph().turn_loop_into_merge(loop_header);
        }
    }

    #[inline]
    pub unsafe fn current_block(&self) -> Ptr<Block> { self.current_block }

    #[inline]
    pub unsafe fn generating_unreachable_operations(&self) -> bool { self.current_block().is_null() }

    #[inline]
    pub unsafe fn current_operation_origin(&self) -> V<AnyOrNone> { self.current_operation_origin }

    #[inline]
    pub unsafe fn get(&self, op_idx: OpIndex) -> Ptr<Operation> { self.output_graph().get_mut(op_idx) }

    #[inline]
    pub unsafe fn current_catch_block(&self) -> Ptr<Block> { self.current_catch_block }

    #[inline]
    pub unsafe fn effect_handlers_for_next_call(&self) -> Vector<EffectHandler> { self.effect_handlers_for_next_call }

    /// ReduceProjection eliminates projections to tuples and returns the
    /// corresponding tuple input instead. We do this at the top of the stack to
    /// avoid passing this Projection around needlessly. This is in particular
    /// important to ValueNumberingReducer, which assumes that it's at the bottom
    /// of the stack, and that the BaseReducer will actually emit an Operation. If
    /// we put this projection-to-tuple-simplification in the BaseReducer, then
    /// this assumption of the ValueNumberingReducer will break.
    #[inline]
    pub unsafe fn reduce_projection(&self, tuple: V<Any>, index: u16, rep: RegisterRepresentation) -> V<Any> {
        let tuple_op = rt::base_after!(
            rt::base_after!(self.p(), AssemblerData, NumberBuiltinsReducer).asm(),
            AssemblerData,
            AssemblerOpInterfaceBytecodeHandlerReducer
        )
        .matcher()
        .try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(tuple));
        if !tuple_op.is_null() {
            return tuple_op.input(index as usize);
        }
        V::from_op_index(
            rt::base_after!(self.p(), AssemblerData, UniformReducerAdapter<AssemblerOpInterfaceBytecodeHandlerReducer>)
                .reduce_projection_any_3(tuple, index, rep),
        )
    }

    /// Adds {source} to the predecessors of {destination}.
    #[inline]
    pub unsafe fn add_predecessor(&self, source: Ptr<Block>, destination: Ptr<Block>, branch: bool) {
        // DCHECK_IMPLIES(branch, source->EndsWithBranchingOp(this->output_graph()));
        if destination.last_predecessor().is_null() {
            // {destination} has currently no predecessors.
            // DCHECK(destination->IsLoopOrMerge());
            if branch && destination.is_loop() {
                // We always split Branch edges that go to loop headers.
                self.split_edge(source, destination);
            } else {
                destination.add_predecessor(source);
                if branch {
                    // DCHECK(!destination->is_loop());
                    destination.set_kind(BlockKind::BranchTarget);
                }
            }
            return;
        } else if destination.is_branch_target() {
            // {destination} used to be a BranchTarget, but branch targets can only
            // have one predecessor. We'll thus split its (single) incoming edge, and
            // change its type to Merge.
            // DCHECK_EQ(destination->predecessor_count(), 1);
            let pred = destination.last_predecessor();
            destination.reset_last_predecessor();
            destination.set_kind(BlockKind::Merge);
            // We have to split `pred` first to preserve order of predecessors.
            self.split_edge(pred, destination);
            if branch {
                // A branch always goes to a BranchTarget. We thus split the edge: we'll
                // insert a new Block, to which {source} will branch, and which will
                // "Goto" to {destination}.
                self.split_edge(source, destination);
            } else {
                // {destination} is a Merge, and {source} just does a Goto; nothing
                // special to do.
                destination.add_predecessor(source);
            }
            return;
        }
        // DCHECK(destination->IsLoopOrMerge());
        if destination.is_loop() && !destination.is_bound() {
            // DCHECK(!branch);
            // DCHECK_EQ(destination->predecessor_count(), 1);
            // We are trying to add an additional forward edge to this loop, which is
            // not allowed (all loops in Turboshaft should have exactly one incoming
            // forward edge). Instead, we'll create a new predecessor for the loop,
            // where all previous and future forward predecessors will be routed to.
            let single_predecessor: Ptr<Block> = if !destination.single_loop_predecessor().is_null() {
                destination.single_loop_predecessor()
            } else {
                self.create_single_predecessor_for_loop(destination)
            };
            self.add_loop_predecessor(single_predecessor, source);
            return;
        }
        if branch {
            // A branch always goes to a BranchTarget. We thus split the edge: we'll
            // insert a new Block, to which {source} will branch, and which will
            // "Goto" to {destination}.
            self.split_edge(source, destination);
        } else {
            // {destination} is a Merge, and {source} just does a Goto; nothing
            // special to do.
            destination.add_predecessor(source);
        }
    }

    #[inline]
    pub unsafe fn finalize_block(&self) {
        self.output_graph().finalize(self.current_block);
        self.m().current_block = Ptr::null();
    }

    #[inline]
    pub unsafe fn create_single_predecessor_for_loop(&self, loop_header: Ptr<Block>) -> Ptr<Block> {
        // DCHECK(loop_header->is_loop());
        // DCHECK(!loop_header->is_bound());
        // DCHECK_EQ(loop_header->predecessor_count(), 1);
        let old_predecessor = loop_header.last_predecessor();
        // Because we always split edges going to loop headers, we know that
        // {predecessor} ends with a Goto.
        let old_predecessor_goto = (*old_predecessor.last_operation_mut(self.output_graph())).cast_mut::<GotoOp>();
        let single_loop_predecessor = self.new_block();
        single_loop_predecessor.set_kind(BlockKind::Merge);
        single_loop_predecessor.set_origin(loop_header.origin_for_loop_header());
        // Re-routing the final Goto of {old_predecessor} to go to
        // {single_predecessor} instead of {loop_header}.
        single_loop_predecessor.add_predecessor(old_predecessor);
        old_predecessor_goto.m().destination = single_loop_predecessor;
        // Resetting the predecessors of {loop_header}: it will now have a single
        // predecessor, {old_predecessor}, which isn't bound yet. (and which will be
        // bound automatically in Bind)
        loop_header.reset_all_predecessors();
        loop_header.add_predecessor(single_loop_predecessor);
        loop_header.set_single_loop_predecessor(single_loop_predecessor);
        single_loop_predecessor
    }

    #[inline]
    pub unsafe fn add_loop_predecessor(&self, single_predecessor: Ptr<Block>, new_predecessor: Ptr<Block>) {
        let new_predecessor_goto = (*new_predecessor.last_operation_mut(self.output_graph())).cast_mut::<GotoOp>();
        new_predecessor_goto.m().destination = single_predecessor;
        single_predecessor.add_predecessor(new_predecessor);
    }

    /// Insert a new Block between {source} and {destination}, in order to maintain
    /// the split-edge form.
    #[inline]
    pub unsafe fn split_edge(&self, source: Ptr<Block>, destination: Ptr<Block>) {
        // DCHECK(source->EndsWithBranchingOp(this->output_graph()));
        // Creating the new intermediate block
        let intermediate_block = self.new_block();
        intermediate_block.set_kind(BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        intermediate_block.add_predecessor(source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = self.output_graph().get_mut(self.output_graph().previous_index(source.end()));
        match op.opcode {
            Opcode::Branch => {
                let branch = (*op).cast_mut::<BranchOp>();
                if branch.if_true == destination {
                    branch.m().if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                    // DCHECK_NE(branch.if_false, destination);
                } else {
                    // DCHECK_EQ(branch.if_false, destination);
                    branch.m().if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = (*op).cast_mut::<CheckExceptionOp>();
                if catch_exception_op.didnt_throw_block == destination {
                    catch_exception_op.m().didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                    // DCHECK_NE(catch_exception_op.catch_block, destination);
                } else if catch_exception_op.catch_block == destination {
                    catch_exception_op.m().catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    self.bind_reachable(intermediate_block);
                    intermediate_block.set_origin(source.origin_for_block_end());
                    rt::base_after!(self.p(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .catch_block_begin();
                    rt::base_after!(self.p(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .goto(destination);
                    return;
                } else {
                    let handler = find_if(
                        catch_exception_op.effect_handlers.begin(),
                        catch_exception_op.effect_handlers.end(),
                        move |handler: Ptr<EffectHandler>| handler.block == destination,
                    );
                    // DCHECK_NE(handler, catch_exception_op.effect_handlers.end());
                    handler.m().block = intermediate_block;
                    self.bind_reachable(intermediate_block);
                    intermediate_block.set_origin(source.origin_for_block_end());
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    rt::base_after!(self.p(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .catch_block_begin();
                    rt::base_after!(self.p(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .goto(destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = (*op).cast_mut::<SwitchOp>();
                let mut found = false;
                for case_block in rt::each(switch_op.cases.begin(), switch_op.cases.end()) {
                    if case_block.destination == destination {
                        case_block.m().destination = intermediate_block;
                        // DCHECK(!found);
                        found = true;
                        break;
                    }
                }
                // DCHECK_IMPLIES(found, switch_op.default_case != destination);
                if !found {
                    // DCHECK_EQ(switch_op.default_case, destination);
                    switch_op.m().default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        self.bind_reachable(intermediate_block);
        intermediate_block.set_origin(source.origin_for_block_end());
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call add_predecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        rt::base_after!(self.p(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).goto(destination);
    }
}

impl CatchScopeImpl<AssemblerBytecodeHandlerReducer> {
    #[inline]
    pub unsafe fn new(assembler: Ptr<AssemblerBytecodeHandlerReducer>, catch_block: Ptr<Block>) -> Self {
        let this = Self { assembler, previous_catch_block: assembler.current_catch_block };
        this.assembler.m().current_catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // DCHECK_EQ(assembler.current_catch_block, catch_block);
        self.assembler.m().current_catch_block = self.previous_catch_block;
    }
}

impl rt::Destroy for CatchScopeImpl<AssemblerBytecodeHandlerReducer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CatchScopeImpl<AssemblerBytecodeHandlerReducer>) {
        CatchScopeImpl::<AssemblerBytecodeHandlerReducer>::destroy(&*this)
    }
}
