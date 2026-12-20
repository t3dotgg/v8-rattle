// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/assembler.h

use crate::include::v8_internal::{ExternalPointerTag, SMI_SHIFT_SIZE, SMI_TAG_SIZE};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::find_if;
use crate::lib::optional::optional;
use crate::lib::tuple::{get, tuple_5};
use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::logging::unreachable;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, Vector, vector_of};
use crate::src::builtins::copies::number_builtins_reducer::NumberBuiltinsReducer;
use crate::src::builtins::copies::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapterReduceAllocateContinuationBytecodeHandlerReducer,
    UniformReducerAdapterReduceBranchContinuationBytecodeHandlerReducer,
    UniformReducerAdapterReduceCallContinuationBytecodeHandlerReducer,
    UniformReducerAdapterReduceCommentContinuationBytecodeHandlerReducer,
    UniformReducerAdapterReduceFloatUnaryContinuationBytecodeHandlerReducer,
    UniformReducerAdapterReduceFrameConstantContinuationBytecodeHandlerReducer,
    UniformReducerAdapterReduceFrameStateContinuationBytecodeHandlerReducer,
    UniformReducerAdapterReduceGotoContinuationBytecodeHandlerReducer,
    UniformReducerAdapterReduceLoadContinuationBytecodeHandlerReducer,
    UniformReducerAdapterReduceLoadExternalPointerContinuationBytecodeHandlerReducer,
    UniformReducerAdapterReduceLoadRootRegisterContinuationBytecodeHandlerReducer,
    UniformReducerAdapterReduceMakeTupleContinuationBytecodeHandlerReducer,
    UniformReducerAdapterReduceOverflowCheckedBinopContinuationBytecodeHandlerReducer,
    UniformReducerAdapterReduceParameterContinuationBytecodeHandlerReducer,
    UniformReducerAdapterReducePendingLoopPhiContinuationBytecodeHandlerReducer,
    UniformReducerAdapterReducePhiContinuationBytecodeHandlerReducer,
    UniformReducerAdapterReduceProjectionContinuationBytecodeHandlerReducer,
    UniformReducerAdapterReduceRttCanonContinuationBytecodeHandlerReducer,
    UniformReducerAdapterReduceStoreContinuationBytecodeHandlerReducer,
    UniformReducerAdapterReduceTaggedBitcastContinuationBytecodeHandlerReducer,
    UniformReducerAdapterReduceTailCallContinuationBytecodeHandlerReducer,
    UniformReducerAdapterReduceUnreachableContinuationBytecodeHandlerReducer,
};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::turboshaft_builtins_assembler::BuiltinsReducer;
use crate::src::common::globals::{AllocationAlignment, AllocationType, BranchHint, StubCallMode};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::globals::CheckForMinusZeroMode;
use crate::src::compiler::turboshaft::access_builder::AccessBuilderTS;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, CatchScopeImpl, ConditionWithHint, ConditionalGotoStatus,
    ControlFlowHelperIfState, EmitProjectionReducerBytecodeHandlerReducer, GOTO_DESTINATION,
    GraphEmitterBytecodeHandlerReducer, LabelBaseLikelyness, LabelBase_2, LoopLabel, ReducerBase, ScopedVar,
    SplitEdgeClosure_5, Var, VarBytecodeHandlerReducer, make_shadowy, make_shadowy_any, make_shadowy_v,
    make_shadowy_vector,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    BuiltinDescriptor, NonNumberToNumeric, NonNumberToNumericArguments,
};
use crate::src::compiler::turboshaft::call_descriptors_util::CallDescriptorBuilder;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::{Block, BlockKind, Graph};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrVFloat64, ConstOrVWord32, ConstOrVWord64, FloatWithBits, LazyFrameState, None_, OpIndex,
    OptionalOpIndex, OptionalV, REP_WORD64_STATIC, ShadowyOpIndex, ShadowyOpIndexVectorWrapper, UntaggedUnionFloat32,
    UntaggedUnionWord64, V, VAnyOrNone, VUntagged, WordWithBits,
};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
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
use crate::src::compiler::turboshaft::sidetable::{GrowingOpIndexSidetable, GrowingSidetable};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapterBytecodeHandlerReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::interpreter::interpreter_generator_tsa::BytecodeHandlerReducer;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::{UnionHeapNumberBigInt_4, UnionHeapObject};
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::zone::zone::Zone;

impl LabelBase_2<false> {
    #[inline]
    pub unsafe fn goto_if(
        this: *mut Self,
        assembler: *mut AssemblerBytecodeHandlerReducer,
        condition: OpIndex,
        mut hint: BranchHint,
        values: *const tuple_5,
    ) {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump = true;
        let current_block = AssemblerBytecodeHandlerReducer::current_block(assembler);
        // We give the block likelyness a preference here.
        if matches!((*this).data.likelyness, LabelBaseLikelyness::Likely) {
            hint = BranchHint::True;
        }
        if matches!((*this).data.likelyness, LabelBaseLikelyness::Unlikely) {
            hint = BranchHint::False;
        }
        if (AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::goto_if_word32(
            &raw mut (*assembler).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            V::<WordWithBits<32>>::from_op_index(condition),
            (*this).data.block,
            hint,
        ) & GOTO_DESTINATION) as i32
            != 0
        {
            Self::record_values(current_block, &raw mut (*this).data, *values);
        }
    }

    #[inline]
    pub unsafe fn goto_if_not(
        this: *mut Self,
        assembler: *mut AssemblerBytecodeHandlerReducer,
        condition: OpIndex,
        mut hint: BranchHint,
        values: *const tuple_5,
    ) {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(assembler) {
            return;
        }
        (*this).has_incoming_jump = true;
        let current_block = AssemblerBytecodeHandlerReducer::current_block(assembler);
        // We give the block likelyness a preference here.
        if matches!((*this).data.likelyness, LabelBaseLikelyness::Likely) {
            hint = BranchHint::False;
        }
        if matches!((*this).data.likelyness, LabelBaseLikelyness::Unlikely) {
            hint = BranchHint::True;
        }
        if (AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::goto_if_not_word32(
            &raw mut (*assembler).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            V::<WordWithBits<32>>::from_op_index(condition),
            (*this).data.block,
            hint,
        ) & GOTO_DESTINATION) as i32
            != 0
        {
            Self::record_values(current_block, &raw mut (*this).data, *values);
        }
    }
}

impl LoopLabel {
    #[inline]
    pub unsafe fn goto(this: *mut Self, assembler: *mut AssemblerBytecodeHandlerReducer, values: *const tuple_5) {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(assembler) {
            return;
        }
        if !Block::is_bound((*this).loop_header_data.block) {
            // If the loop header is not bound yet, we have the forward edge to the
            // loop.
            let current_block = AssemblerBytecodeHandlerReducer::current_block(assembler);
            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::goto(
                &raw mut (*assembler).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                (*this).loop_header_data.block,
            );
            LabelBase_2::<true>::record_values(current_block, &raw mut (*this).loop_header_data, *values);
        } else {
            // We have a jump back to the loop header and wire it to the single
            // backedge block.
            LabelBase_2::<true>::goto(this as *mut LabelBase_2<true>, assembler, values);
        }
    }

    #[inline]
    pub unsafe fn end_loop(this: *mut Self, assembler: *mut AssemblerBytecodeHandlerReducer) {
        // First, we need to bind the backedge block.
        let mut bind_result = LabelBase_2::<true>::bind::<AssemblerBytecodeHandlerReducer>(
            this as *mut LabelBase_2<true>,
            assembler,
            SourceLocation::current_if_debug(),
        );
        // `Bind` returns a tuple with a `bool` as first entry that indicates
        // whether the block was bound. The rest of the tuple contains the phi
        // values. Check if this block was bound (aka is reachable).
        if *get::<bool>(&raw mut bind_result) {
            // The block is bound.
            // Now we build a jump from this block to the loop header.
            // Remove the "bound"-flag from the beginning of the tuple.
            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::goto(
                &raw mut (*assembler).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                (*this).loop_header_data.block,
            );
            // Finalize Phis in the loop header.
        }
        AssemblerBytecodeHandlerReducer::finalize_loop(assembler, (*this).loop_header_data.block);
    }
}

impl VarBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn from_assembler_op_interface(reducer: *mut BytecodeHandlerReducer) -> Self {
        Self::from_assembler_bytecode_handler_reducer(BytecodeHandlerReducer::asm(reducer))
    }

    #[inline]
    pub unsafe fn from_assembler_bytecode_handler_reducer(assembler: *mut AssemblerBytecodeHandlerReducer) -> Self {
        Self {
            base: VariableReducer::<EmitProjectionReducerBytecodeHandlerReducer>::new_variable(
                &raw mut (*assembler).base_reducer_stack
                    as *mut VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>,
                (*REP_WORD64_STATIC.p()).base.base,
            ),
            assembler,
            _of: std::marker::PhantomData,
        }
    }
}

impl Var<HeapObject, AssemblerBytecodeHandlerReducer> {
    #[inline]
    pub unsafe fn construct_reducer_base(this: *mut Self, reducer: *mut BuiltinsReducer, initial_value: V<HeapObject>) {
        *this = Self::new::<BuiltinsReducer>(reducer);
        VariableReducer::<EmitProjectionReducerBytecodeHandlerReducer>::set_variable::<AssemblerBytecodeHandlerReducer>(
            &raw mut (*(*this).assembler).base_reducer_stack
                as *mut VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>,
            (*this).base,
            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::resolve::<HeapObject>(
                &raw mut (*(*this).assembler).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                initial_value,
            )
            .base,
        );
    }
}

impl Var<Smi, AssemblerBytecodeHandlerReducer> {
    #[inline]
    pub unsafe fn to_smi_v(this: *const Self) -> V<Smi> { Self::get(this) }
}

impl ScopedVar<HeapObject, AssemblerBytecodeHandlerReducer> {
    #[inline]
    pub unsafe fn destroy_heap_object(this: *mut Self) {
        // Explicitly mark the variable as invalid to avoid the creation of
        // unnecessary loop phis.
        VariableReducer::<EmitProjectionReducerBytecodeHandlerReducer>::set_variable::<AssemblerBytecodeHandlerReducer>(
            &raw mut (*(*this).base.assembler).base_reducer_stack
                as *mut VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>,
            (*this).base.base,
            OpIndex::invalid(),
        );
    }
}

impl rt::Destroy for ScopedVar<HeapObject, AssemblerBytecodeHandlerReducer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedVar<HeapObject, AssemblerBytecodeHandlerReducer>) {
        ScopedVar::<HeapObject, AssemblerBytecodeHandlerReducer>::destroy_heap_object(this)
    }
}

impl EmitProjectionReducerBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerBytecodeHandlerReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerBytecodeHandlerReducer
    }

    #[inline]
    pub unsafe fn reduce_operation_allocate_word64(
        this: *mut Self,
        args: V<WordWithBits<64>>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapterReduceAllocateContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<AllocateOp>(
            this,
            Operation::cast_const::<AllocateOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_branch_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapterReduceBranchContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce(args, args_2, args_3, args_4)
        .base;
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<BranchOp>(
            this,
            Operation::cast_const::<BranchOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(
        this: *mut Self,
        args: V<UntaggedUnionWord64>,
        args_2: OptionalV<LazyFrameState>,
        args_3: ConstVector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapterReduceCallContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce(args, args_2, args_3, args_4, args_5)
        .base;
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        // Operations that can throw are lowered to an Op+DidntThrow, and what we
        // get from Next::reduce is the DidntThrow.
        Self::wrap_in_tuple_if_needed::<DidntThrowOp>(
            this,
            Operation::cast_const::<DidntThrowOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_comment_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(
        this: *mut Self,
        args: *const i8,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapterReduceCommentContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce(args);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<CommentOp>(
            this,
            Operation::cast_const::<CommentOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_float_unary_float(
        this: *mut Self,
        args: V<UntaggedUnionFloat32>,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapterReduceFloatUnaryContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<FloatUnaryOp>(
            this,
            Operation::cast_const::<FloatUnaryOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_constant_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(
        this: *mut Self,
        args: FrameConstantOpKind,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapterReduceFrameConstantContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce(args);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<FrameConstantOp>(
            this,
            Operation::cast_const::<FrameConstantOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_state_assembler(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapterReduceFrameStateContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<FrameStateOp>(
            this,
            Operation::cast_const::<FrameStateOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_goto_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(
        this: *mut Self,
        args: *mut Block,
        args_2: bool,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapterReduceGotoContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce(args, args_2)
        .base;
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<GotoOp>(
            this,
            Operation::cast_const::<GotoOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapterReduceLoadContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<LoadOp>(
            this,
            Operation::cast_const::<LoadOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load_external_pointer_word32(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapterReduceLoadExternalPointerContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<LoadExternalPointerOp>(
            this,
            Operation::cast_const::<LoadExternalPointerOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load_root_register_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(
        this: *mut Self,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapterReduceLoadRootRegisterContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce();
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<LoadRootRegisterOp>(
            this,
            Operation::cast_const::<LoadRootRegisterOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_make_tuple_any(this: *mut Self, args: ConstVector<V<Any>>) -> OpIndex {
        let new_idx = UniformReducerAdapterReduceMakeTupleContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce(args);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<MakeTupleOp>(
            this,
            Operation::cast_const::<MakeTupleOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_overflow_checked_binop_word32(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<WordWithBits<32>>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapterReduceOverflowCheckedBinopContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<OverflowCheckedBinopOp>(
            this,
            Operation::cast_const::<OverflowCheckedBinopOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_parameter_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapterReduceParameterContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ParameterOp>(
            this,
            Operation::cast_const::<ParameterOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_pending_loop_phi_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapterReducePendingLoopPhiContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<PendingLoopPhiOp>(
            this,
            Operation::cast_const::<PendingLoopPhiOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_phi_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapterReducePhiContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<PhiOp>(
            this,
            Operation::cast_const::<PhiOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_projection_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(
        this: *mut Self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapterReduceProjectionContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<ProjectionOp>(
            this,
            Operation::cast_const::<ProjectionOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_rtt_canon_fixed_array(
        this: *mut Self,
        args: V<FixedArray>,
        args_2: ModuleTypeIndex,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapterReduceRttCanonContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<RttCanonOp>(
            this,
            Operation::cast_const::<RttCanonOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_store_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapterReduceStoreContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<StoreOp>(
            this,
            Operation::cast_const::<StoreOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_tagged_bitcast_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapterReduceTaggedBitcastContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<TaggedBitcastOp>(
            this,
            Operation::cast_const::<TaggedBitcastOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_tail_call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(
        this: *mut Self,
        args: V<UntaggedUnionWord64>,
        args_2: ConstVector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapterReduceTailCallContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<TailCallOp>(
            this,
            Operation::cast_const::<TailCallOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_unreachable_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(
        this: *mut Self,
    ) -> OpIndex {
        let new_idx = UniformReducerAdapterReduceUnreachableContinuationBytecodeHandlerReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        )
        .reduce();
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed::<UnreachableOp>(
            this,
            Operation::cast_const::<UnreachableOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }
}

impl GraphEmitterBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn emit_variable_reducer_number_builtins_reducer(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        let result = Graph::next_operation_index(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)));
        Graph::add_load_op(
            AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        *GrowingOpIndexSidetable::<OpIndex>::index(
            Graph::operation_origins(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this))),
            result,
        ) = AssemblerBytecodeHandlerReducer::current_operation_origin(Self::asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions(
            AssemblerBytecodeHandlerReducer::input_graph(Self::asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::index(
                Graph::source_positions_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this))),
                result,
            ) = Self::get_source_position_for(&raw mut (*Self::asm(this)).base_reducer_stack as *mut Self, result);
        }
        if OperationT::<LoadOp>::is_block_terminator::<{ OperationT::<LoadOp>::OPCODE as u8 }>() {
            AssemblerBytecodeHandlerReducer::finalize_block(Self::asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn emit_bytecode_handler_reducer(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: ShadowyOpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        let result = Graph::next_operation_index(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)));
        Graph::add_store_op(
            AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        );
        *GrowingOpIndexSidetable::<OpIndex>::index(
            Graph::operation_origins(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this))),
            result,
        ) = AssemblerBytecodeHandlerReducer::current_operation_origin(Self::asm(this)).base;
        // During graph building, the input graph's source positions are empty
        // and the origin might not be a valid OpIndex. So we only track source
        // positions if the input graph already has them.
        if !GrowingSidetable::<SourcePosition, OpIndex>::empty(Graph::source_positions(
            AssemblerBytecodeHandlerReducer::input_graph(Self::asm(this)),
        )
            as *const GrowingSidetable<SourcePosition, OpIndex>)
        {
            *GrowingOpIndexSidetable::<SourcePosition>::index(
                Graph::source_positions_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this))),
                result,
            ) = Self::get_source_position_for(&raw mut (*Self::asm(this)).base_reducer_stack as *mut Self, result);
        }
        if OperationT::<StoreOp>::is_block_terminator::<{ OperationT::<StoreOp>::OPCODE as u8 }>() {
            AssemblerBytecodeHandlerReducer::finalize_block(Self::asm(this));
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_allocate(
        this: *mut Self,
        args: V<WordWithBits<64>>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        Self::emit_3::<
            ShadowyOpIndex,
            AllocationType,
            AllocationAlignment,
            AllocateOp,
            { OperationT::<AllocateOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<WordWithBits<64>>(args), args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_branch(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        Self::emit_shadowy_op_index::<
            *mut Block,
            *mut Block,
            BranchHint,
            BranchOp,
            { OperationT::<BranchOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<WordWithBits<32>>(args), args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_call(
        this: *mut Self,
        args: V<UntaggedUnionWord64>,
        args_2: OptionalV<LazyFrameState>,
        args_3: ConstVector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        Self::emit_9::<
            OptionalV<LazyFrameState>,
            ShadowyOpIndexVectorWrapper,
            *const TSCallDescriptor,
            OpEffects,
            CallOp,
            { OperationT::<CallOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<UntaggedUnionWord64>(args), args_2, make_shadowy_vector(args_3), args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_catch_block_begin(this: *mut Self) -> OpIndex {
        Self::emit::<CatchBlockBeginOp, { OperationT::<CatchBlockBeginOp>::OPCODE as u8 }>(this)
    }

    #[inline]
    pub unsafe fn reduce_check_exception(
        this: *mut Self,
        args: V<Any>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: Vector<EffectHandler>,
    ) -> OpIndex {
        Self::emit_shadowy_op_index::<
            *mut Block,
            *mut Block,
            Vector<EffectHandler>,
            CheckExceptionOp,
            { OperationT::<CheckExceptionOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Any>(args), args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_comment(this: *mut Self, args: *const i8) -> OpIndex {
        Self::emit_7::<*const i8, CommentOp, { OperationT::<CommentOp>::OPCODE as u8 }>(this, args)
    }

    #[inline]
    pub unsafe fn reduce_comparison_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOpKind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        Self::emit_shadowy_op_index::<
            ShadowyOpIndex,
            ComparisonOpKind,
            RegisterRepresentation,
            ComparisonOp,
            { OperationT::<ComparisonOp>::OPCODE as u8 },
        >(this, make_shadowy(args), make_shadowy(args_2), args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_didnt_throw(
        this: *mut Self,
        args: V<Any>,
        args_2: bool,
        args_3: *const ConstVector<RegisterRepresentation>,
        args_4: OpEffects,
    ) -> OpIndex {
        Self::emit_shadowy_op_index::<
            bool,
            *const ConstVector<RegisterRepresentation>,
            OpEffects,
            DidntThrowOp,
            { OperationT::<DidntThrowOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Any>(args), args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_float_unary(
        this: *mut Self,
        args: V<UntaggedUnionFloat32>,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        Self::emit_3::<
            ShadowyOpIndex,
            FloatUnaryOpKind,
            FloatRepresentation,
            FloatUnaryOp,
            { OperationT::<FloatUnaryOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<UntaggedUnionFloat32>(args), args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_frame_constant(this: *mut Self, args: FrameConstantOpKind) -> OpIndex {
        Self::emit_7::<FrameConstantOpKind, FrameConstantOp, { OperationT::<FrameConstantOp>::OPCODE as u8 }>(
            this, args,
        )
    }

    #[inline]
    pub unsafe fn reduce_frame_state(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        Self::emit_3::<
            ShadowyOpIndexVectorWrapper,
            bool,
            *const FrameStateData,
            FrameStateOp,
            { OperationT::<FrameStateOp>::OPCODE as u8 },
        >(this, make_shadowy_vector(args), args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        Self::emit_4::<*mut Block, bool, GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>(this, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_load(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        Self::emit_variable_reducer_number_builtins_reducer(
            this,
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
    pub unsafe fn reduce_load_external_pointer(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        Self::emit_4::<
            ShadowyOpIndex,
            ExternalPointerTag,
            LoadExternalPointerOp,
            { OperationT::<LoadExternalPointerOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<WordWithBits<32>>(args), args_2)
    }

    #[inline]
    pub unsafe fn reduce_load_root_register(this: *mut Self) -> OpIndex {
        Self::emit::<LoadRootRegisterOp, { OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(this)
    }

    #[inline]
    pub unsafe fn reduce_make_tuple(this: *mut Self, args: ConstVector<V<Any>>) -> OpIndex {
        Self::emit_7::<ShadowyOpIndexVectorWrapper, MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(
            this,
            make_shadowy_any(args),
        )
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<WordWithBits<32>>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        Self::emit_shadowy_op_index::<
            ShadowyOpIndex,
            OverflowCheckedBinopOpKind,
            WordRepresentation,
            OverflowCheckedBinopOp,
            { OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 },
        >(
            this, make_shadowy_v::<WordWithBits<32>>(args), make_shadowy_v::<WordWithBits<32>>(args_2), args_3, args_4
        )
    }

    #[inline]
    pub unsafe fn reduce_parameter(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        Self::emit_3::<i32, RegisterRepresentation, *const i8, ParameterOp, { OperationT::<ParameterOp>::OPCODE as u8 }>(
            this, args, args_2, args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_pending_loop_phi(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        Self::emit_4::<
            ShadowyOpIndex,
            RegisterRepresentation,
            PendingLoopPhiOp,
            { OperationT::<PendingLoopPhiOp>::OPCODE as u8 },
        >(this, make_shadowy(args), args_2)
    }

    #[inline]
    pub unsafe fn reduce_phi(this: *mut Self, args: ConstVector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        Self::emit_4::<ShadowyOpIndexVectorWrapper, RegisterRepresentation, PhiOp, { OperationT::<PhiOp>::OPCODE as u8 }>(
            this,
            make_shadowy_vector(args),
            args_2,
        )
    }

    #[inline]
    pub unsafe fn reduce_projection(
        this: *mut Self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        Self::emit_3::<
            ShadowyOpIndex,
            u16,
            RegisterRepresentation,
            ProjectionOp,
            { OperationT::<ProjectionOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Any>(args), args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_rtt_canon(this: *mut Self, args: V<FixedArray>, args_2: ModuleTypeIndex) -> OpIndex {
        Self::emit_4::<ShadowyOpIndex, ModuleTypeIndex, RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
            this,
            make_shadowy_v::<FixedArray>(args),
            args_2,
        )
    }

    #[inline]
    pub unsafe fn reduce_store(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        Self::emit_bytecode_handler_reducer(
            this,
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
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        Self::emit_shadowy_op_index::<
            RegisterRepresentation,
            RegisterRepresentation,
            TaggedBitcastOpKind,
            TaggedBitcastOp,
            { OperationT::<TaggedBitcastOp>::OPCODE as u8 },
        >(this, make_shadowy(args), args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_tail_call(
        this: *mut Self,
        args: V<UntaggedUnionWord64>,
        args_2: ConstVector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        Self::emit_3::<
            ShadowyOpIndex,
            ShadowyOpIndexVectorWrapper,
            *const TSCallDescriptor,
            TailCallOp,
            { OperationT::<TailCallOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<UntaggedUnionWord64>(args), make_shadowy_vector(args_2), args_3)
    }

    #[inline]
    pub unsafe fn reduce_unreachable(this: *mut Self) -> OpIndex {
        Self::emit::<UnreachableOp, { OperationT::<UnreachableOp>::OPCODE as u8 }>(this)
    }
}

impl ReducerBase<GraphEmitterBytecodeHandlerReducer> {
    #[inline]
    pub unsafe fn reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        GraphEmitterBytecodeHandlerReducer::reduce_phi(this as *mut GraphEmitterBytecodeHandlerReducer, inputs, rep)
    }

    #[inline]
    pub unsafe fn reduce_pending_loop_phi(this: *mut Self, first: OpIndex, rep: RegisterRepresentation) -> OpIndex {
        GraphEmitterBytecodeHandlerReducer::reduce_pending_loop_phi(
            this as *mut GraphEmitterBytecodeHandlerReducer,
            first,
            rep,
        )
    }

    #[inline]
    pub unsafe fn reduce_goto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V<None_> {
        // Calling Next::Goto will call Emit<Goto>, which will call finalize_block,
        // which will reset {current_block}. We thus save {current_block} before
        // calling Next::Goto, as we'll need it for AddPredecessor. Note also that
        // AddPredecessor might introduce some new blocks/operations if it needs to
        // split an edge, which means that it has to run after Next::Goto
        // (otherwise, the current Goto could be inserted in the wrong block).
        let saved_current_block = AssemblerBytecodeHandlerReducer::current_block(Self::asm(this));
        let new_opindex = V::<None_>::from_op_index(GraphEmitterBytecodeHandlerReducer::reduce_goto(
            this as *mut GraphEmitterBytecodeHandlerReducer,
            destination,
            is_backedge,
        ));
        AssemblerBytecodeHandlerReducer::add_predecessor(Self::asm(this), saved_current_block, destination, false);
        new_opindex
    }

    #[inline]
    pub unsafe fn reduce_branch(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) -> V<None_> {
        // There should never be a good reason to generate a Branch where both the
        // {if_true} and {if_false} are the same Block. If we ever decide to lift
        // this condition, then AddPredecessor and split_edge should be updated
        // accordingly.
        let saved_current_block = AssemblerBytecodeHandlerReducer::current_block(Self::asm(this));
        let new_opindex = V::<None_>::from_op_index(GraphEmitterBytecodeHandlerReducer::reduce_branch(
            this as *mut GraphEmitterBytecodeHandlerReducer,
            condition,
            if_true,
            if_false,
            hint,
        ));
        AssemblerBytecodeHandlerReducer::add_predecessor(Self::asm(this), saved_current_block, if_true, true);
        AssemblerBytecodeHandlerReducer::add_predecessor(Self::asm(this), saved_current_block, if_false, true);
        new_opindex
    }

    #[inline]
    pub unsafe fn reduce_catch_block_begin(this: *mut Self) -> V<Object> {
        let current_block = AssemblerBytecodeHandlerReducer::current_block(Self::asm(this));
        if Block::is_branch_target(current_block) {
            return V::from_op_index(GraphEmitterBytecodeHandlerReducer::reduce_catch_block_begin(
                this as *mut GraphEmitterBytecodeHandlerReducer,
            ));
        }
        // We are trying to emit a CatchBlockBegin into a block that used to be the
        // catch_block successor but got edge-splitted into a merge. Therefore, we
        // need to emit a phi now and can rely on the predecessors all having a
        // ReduceCatchBlockBegin and nothing else.
        rt::object!(SmallVector<OpIndex, 8>, phi_inputs = <SmallVector<OpIndex, 8>>::construct_3());
        {
            let mut range = rt::room!(SmallVector<*mut Block, 8>);
            Block::predecessors(&raw mut range, current_block);
            let _range = rt::guard(&raw mut range);
            for predecessor in rt::values(
                <SmallVector<*mut Block, 8>>::begin(&raw mut range),
                <SmallVector<*mut Block, 8>>::end(&raw mut range),
            ) {
                let catch_begin = V::<Object>::from_op_index(Block::begin(predecessor));
                <SmallVector<OpIndex, 8>>::push_back(phi_inputs, catch_begin.base);
            }
        }
        V::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::phi_op_index(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            vector_of::<SmallVector<OpIndex, 8>, OpIndex>(phi_inputs).to_op_index_vector(),
            RegisterRepresentation::tagged(),
        ))
    }

    #[inline]
    pub unsafe fn reduce_call(
        this: *mut Self,
        callee: V<UntaggedUnionWord64>,
        frame_state: OptionalV<LazyFrameState>,
        arguments: ConstVector<OpIndex>,
        descriptor: *const TSCallDescriptor,
        mut effects: OpEffects,
    ) -> V<Any> {
        let raw_call = V::<Any>::from_op_index(GraphEmitterBytecodeHandlerReducer::reduce_call(
            this as *mut GraphEmitterBytecodeHandlerReducer,
            callee,
            frame_state,
            arguments,
            descriptor,
            effects,
        ));
        let mut has_catch_block = false;
        if *StrongAlias::<CanThrowTag, bool>::to_bool(&raw const (*descriptor).can_throw)
            || !AssemblerBytecodeHandlerReducer::effect_handlers_for_next_call(Self::asm(this)).empty()
        {
            // TODO(nicohartmann@): Unfortunately, we have many descriptors where
            // effects are not set consistently with {can_throw}. We should fix those
            // and reenable this DCHECK.
            // DCHECK(effects.is_required_when_unused());
            effects = effects.required_when_unused();
            has_catch_block = Self::catch_if_in_catch_scope_assembler(this, raw_call.base);
        }
        V::from_op_index(GraphEmitterBytecodeHandlerReducer::reduce_didnt_throw(
            this as *mut GraphEmitterBytecodeHandlerReducer,
            raw_call,
            has_catch_block,
            &raw const (*descriptor).out_reps,
            effects,
        ))
    }

    #[inline]
    pub unsafe fn reduce_check_exception(
        this: *mut Self,
        throwing_operation: V<Any>,
        successor: *mut Block,
        catch_block: *mut Block,
        effect_handlers: Vector<EffectHandler>,
    ) -> V<None_> {
        // {successor} and {catch_block} should never be the same.  AddPredecessor
        // and split_edge rely on this.
        let saved_current_block = AssemblerBytecodeHandlerReducer::current_block(Self::asm(this));
        let new_opindex = V::<None_>::from_op_index(GraphEmitterBytecodeHandlerReducer::reduce_check_exception(
            this as *mut GraphEmitterBytecodeHandlerReducer,
            throwing_operation,
            successor,
            catch_block,
            effect_handlers,
        ));
        AssemblerBytecodeHandlerReducer::add_predecessor(Self::asm(this), saved_current_block, successor, true);
        if !catch_block.is_null() {
            AssemblerBytecodeHandlerReducer::add_predecessor(Self::asm(this), saved_current_block, catch_block, true);
        }
        for effect_handler in rt::each(effect_handlers.begin(), effect_handlers.end()) {
            if !EffectHandler::is_switch(effect_handler) {
                AssemblerBytecodeHandlerReducer::add_predecessor(
                    Self::asm(this),
                    saved_current_block,
                    (*effect_handler).block,
                    true,
                );
            }
        }
        new_opindex
    }

    #[inline]
    pub unsafe fn catch_if_in_catch_scope_assembler(this: *mut Self, throwing_operation: OpIndex) -> bool {
        if !AssemblerBytecodeHandlerReducer::current_catch_block(Self::asm(this)).is_null()
            || !AssemblerBytecodeHandlerReducer::effect_handlers_for_next_call(Self::asm(this)).empty()
        {
            let successor = AssemblerBytecodeHandlerReducer::new_block(Self::asm(this));
            Self::reduce_check_exception(
                this,
                V::<Any>::from_op_index(throwing_operation),
                successor,
                AssemblerBytecodeHandlerReducer::current_catch_block(Self::asm(this)),
                AssemblerBytecodeHandlerReducer::effect_handlers_for_next_call(Self::asm(this)),
            );
            AssemblerBytecodeHandlerReducer::bind_reachable(Self::asm(this), successor);
            return true;
        }
        false
    }
}

impl AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>> {
    #[inline]
    pub unsafe fn word32_bitwise_not(this: *mut Self, input: ConstOrVWord32) -> V<WordWithBits<32>> {
        Self::word32_bitwise_xor(this, input, ConstOrVWord32::new(u32::MAX))
    }

    #[inline]
    pub unsafe fn bitcast_smi_to_word32(this: *mut Self, input: V<Smi>) -> V<WordWithBits<32>> {
        V::<WordWithBits<32>>::from_op_index(Self::tagged_bitcast(
            this,
            input.base,
            V::<Smi>::REP,
            V::<WordWithBits<32>>::REP.base,
            TaggedBitcastOpKind::Smi,
        ))
    }

    #[inline]
    pub unsafe fn bitcast_smi_to_word_ptr(this: *mut Self, input: V<Smi>) -> V<WordWithBits<64>> {
        V::<WordWithBits<64>>::from_op_index(Self::tagged_bitcast(
            this,
            input.base,
            V::<Smi>::REP,
            V::<WordWithBits<64>>::REP.base,
            TaggedBitcastOpKind::Smi,
        ))
    }

    #[inline]
    pub unsafe fn bitcast_word_ptr_to_smi(this: *mut Self, input: V<WordWithBits<64>>) -> V<Smi> {
        V::<Smi>::from_op_index(Self::tagged_bitcast(
            this,
            input.base,
            V::<WordWithBits<64>>::REP.base,
            V::<Smi>::REP,
            TaggedBitcastOpKind::Smi,
        ))
    }

    #[inline]
    pub unsafe fn bitcast_word32_to_smi_assembler(this: *mut Self, input: V<WordWithBits<32>>) -> V<Smi> {
        Self::bitcast_word_ptr_to_smi(this, Self::change_uint32_to_uint_ptr(this, input))
    }

    #[inline]
    pub unsafe fn truncate_float64_to_int32_overflow_undefined(
        this: *mut Self,
        input: ConstOrVFloat64,
    ) -> V<WordWithBits<32>> {
        V::from_op_index(
            Self::reduce_if_reachable_change::<FloatWithBits<64>, FloatRepresentation, WordRepresentation>(
                this,
                Self::resolve_float64(this, &raw const input),
                ChangeOpKind::SignedFloatTruncateOverflowToMin,
                ChangeOpAssumption::NoOverflow,
                V::<FloatWithBits<64>>::REP,
                V::<WordWithBits<32>>::REP,
            ),
        )
    }

    #[inline]
    pub unsafe fn tag_smi_assembler(this: *mut Self, input: ConstOrVWord32) -> V<Smi> {
        let smi_shift_bits = SMI_SHIFT_SIZE + SMI_TAG_SIZE;
        // Do shift on 32bit values if Smis are stored in the lower word.
        let shifted = Self::word32_shift_left(
            this,
            ConstOrVWord32::from_v(Self::resolve_word32(this, &raw const input)),
            ConstOrVWord32::new(smi_shift_bits as u32),
        );
        Self::bitcast_word32_to_smi_assembler(this, shifted)
    }

    #[inline]
    pub unsafe fn untag_smi_number_builtins_reducer(this: *mut Self, input: V<Smi>) -> V<WordWithBits<32>> {
        let smi_shift_bits = SMI_SHIFT_SIZE + SMI_TAG_SIZE;
        Self::word32_shift_right_arithmetic_shift_out_zeros(
            this,
            ConstOrVWord32::from_v(Self::bitcast_smi_to_word32(this, input)),
            ConstOrVWord32::new(smi_shift_bits as u32),
        )
    }

    #[inline]
    pub unsafe fn load_heap_number_value(this: *mut Self, heap_number: V<HeapNumber>) -> V<FloatWithBits<64>> {
        Self::load_field_object::<HeapNumber, HeapNumber>(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut Self,
            heap_number,
            &AccessBuilderTS::for_heap_number_value(),
        )
    }

    #[inline]
    pub unsafe fn allocate_heap_number_with_value(
        this: *mut Self,
        value: V<FloatWithBits<64>>,
        factory: *mut Factory,
    ) -> V<HeapNumber> {
        let mut result = Self::allocate::<HeapNumber>(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut Self,
            ConstOrVWord64::from_v(Self::int_ptr_constant(
                &raw mut (*Self::asm(this)).base_reducer_stack as *mut Self,
                size_of::<HeapNumber>() as isize,
            )),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        Self::initialize_field_field_access::<HeapNumber>(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut Self,
            &raw mut result,
            &AccessBuilder::for_map(
                WriteBarrierKind::MapWriteBarrier,
                StrongAlias::<SharedFlagTag, bool>::from_move(false),
            ),
            V::<Any>::from_v_map(Self::heap_constant::<Map, (), (), ()>(
                &raw mut (*Self::asm(this)).base_reducer_stack as *mut Self,
                FactoryBase::<Factory>::heap_number_map(factory as *mut FactoryBase<Factory>),
            )),
        );
        Self::initialize_field_field_access::<HeapNumber>(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut Self,
            &raw mut result,
            &AccessBuilder::for_heap_number_value(),
            V::<Any>::from_v_float64(value),
        );
        Self::finish_initialization::<HeapNumber>(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut Self,
            &raw mut result,
        )
    }

    #[inline]
    pub unsafe fn parameter_bytecode_array(this: *mut Self, index: i32, debug_name: *const i8) -> V<BytecodeArray> {
        V::<BytecodeArray>::from_op_index(Self::parameter_register_representation(
            this,
            index,
            V::<BytecodeArray>::REP,
            debug_name,
        ))
    }

    #[inline]
    pub unsafe fn parameter_object(this: *mut Self, index: i32, debug_name: *const i8) -> V<Object> {
        V::<Object>::from_op_index(Self::parameter_register_representation(this, index, V::<Object>::REP, debug_name))
    }

    #[inline]
    pub unsafe fn parameter_word64(this: *mut Self, index: i32, debug_name: *const i8) -> V<WordWithBits<64>> {
        V::<WordWithBits<64>>::from_op_index(Self::parameter_register_representation(
            this,
            index,
            V::<WordWithBits<64>>::REP.base,
            debug_name,
        ))
    }

    #[inline]
    pub unsafe fn call_builtin_lazy_frame_state_context_non_number_to_numeric(
        this: *mut Self,
        frame_state: OptionalV<LazyFrameState>,
        context: V<Context>,
        args: *const NonNumberToNumericArguments,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> V<UnionHeapNumberBigInt_4> {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return V::invalid();
        }
        let compiling_builtins = matches!(
            PipelineData::pipeline_kind(AssemblerBytecodeHandlerReducer::data(Self::asm(this))),
            TurboshaftPipelineKind::TSABuiltin
        );
        let mut arguments = rt::room!(SmallVector<OpIndex, 8>);
        CallDescriptorBuilder::arguments_to_vector::<NonNumberToNumericArguments>(&raw mut arguments, args);
        let _arguments = rt::guard(&raw mut arguments);
        <SmallVector<OpIndex, 8>>::push_back(&raw mut arguments, context.base);
        let isolate = PipelineData::isolate(AssemblerBytecodeHandlerReducer::data(Self::asm(this)));
        V::cast_if_needed::<Any>(Self::call_builtin_impl(
            this,
            isolate,
            NonNumberToNumeric::FUNCTION,
            frame_state,
            vector_of::<SmallVector<OpIndex, 8>, OpIndex>(&raw mut arguments).to_op_index_vector(),
            BuiltinDescriptor::<NonNumberToNumeric>::create_non_number_to_numeric(
                StubCallMode::CallCodeObject,
                Graph::graph_zone(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this))),
                lazy_deopt_on_throw,
                !compiling_builtins,
            ),
            NonNumberToNumeric::EFFECTS,
        ))
    }

    #[inline]
    pub unsafe fn projection_any_assembler(
        this: *mut Self,
        tuple: V<Any>,
        index: u16,
        rep: RegisterRepresentation,
    ) -> V<Any> {
        V::<Any>::from_op_index(Self::reduce_if_reachable_projection(this, tuple, index, rep))
    }

    #[inline]
    pub unsafe fn heap_number_map_constant(this: *mut Self) -> V<Map> {
        Self::load_root::<Map, { RootIndex::HeapNumberMap as u16 }>(this)
    }

    #[inline]
    pub unsafe fn seq_two_byte_string_map_constant(this: *mut Self) -> V<Map> {
        Self::load_root::<Map, { RootIndex::SeqTwoByteStringMap as u16 }>(this)
    }

    #[inline]
    pub unsafe fn undefined_constant(this: *mut Self) -> V<Undefined> {
        Self::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(this)
    }

    #[inline]
    pub unsafe fn is_heap_number_map(this: *mut Self, value: V<Object>) -> V<WordWithBits<32>> {
        Self::tagged_equal(
            this,
            V::<UnionHeapObject>::from_v_object(value),
            V::<UnionHeapObject>::from_v_map(Self::heap_number_map_constant(this)),
        )
    }

    #[inline]
    pub unsafe fn is_undefined(this: *mut Self, value: V<Object>) -> V<WordWithBits<32>> {
        Self::tagged_equal(
            this,
            V::<UnionHeapObject>::from_v_object(value),
            V::<UnionHeapObject>::from_v_undefined(Self::undefined_constant(this)),
        )
    }

    #[inline]
    pub unsafe fn control_flow_helper_bind_if(
        this: *mut Self,
        condition: ConditionWithHint,
        state: *mut ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
    ) -> bool {
        let then_block = AssemblerBytecodeHandlerReducer::new_block(Self::asm(this));
        (*state).else_block = AssemblerBytecodeHandlerReducer::new_block(Self::asm(this));
        (*state).end_block = AssemblerBytecodeHandlerReducer::new_block(Self::asm(this));
        Self::branch(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut Self,
            condition,
            then_block,
            (*state).else_block,
        );
        AssemblerBytecodeHandlerReducer::bind(Self::asm(this), then_block)
    }

    #[inline]
    pub unsafe fn control_flow_helper_bind_if_not(
        this: *mut Self,
        condition: ConditionWithHint,
        state: *mut ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
    ) -> bool {
        let then_block = AssemblerBytecodeHandlerReducer::new_block(Self::asm(this));
        (*state).else_block = AssemblerBytecodeHandlerReducer::new_block(Self::asm(this));
        (*state).end_block = AssemblerBytecodeHandlerReducer::new_block(Self::asm(this));
        Self::branch(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut Self,
            condition,
            (*state).else_block,
            then_block,
        );
        AssemblerBytecodeHandlerReducer::bind(Self::asm(this), then_block)
    }

    #[inline]
    pub unsafe fn control_flow_helper_finish_if_block_bytecode_handler_reducer(
        this: *mut Self,
        state: *mut ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
    ) {
        if AssemblerBytecodeHandlerReducer::current_block(Self::asm(this)).is_null() {
            return;
        }
        Self::goto(&raw mut (*Self::asm(this)).base_reducer_stack as *mut Self, (*state).end_block);
    }

    #[inline]
    pub unsafe fn control_flow_helper_end_if_bytecode_handler_reducer(
        this: *mut Self,
        state: *mut ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
    ) {
        if !(*state).else_block.is_null() {
            if AssemblerBytecodeHandlerReducer::bind(Self::asm(this), (*state).else_block) {
                Self::goto(&raw mut (*Self::asm(this)).base_reducer_stack as *mut Self, (*state).end_block);
            }
        }
        AssemblerBytecodeHandlerReducer::bind(Self::asm(this), (*state).end_block);
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_allocate(
        this: *mut Self,
        args: V<WordWithBits<64>>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapterBytecodeHandlerReducer::reduce_allocate_word64_2(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut UniformReducerAdapterBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_branch(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapterBytecodeHandlerReducer::reduce_branch_word32_2(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut UniformReducerAdapterBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_call(
        this: *mut Self,
        args: V<UntaggedUnionWord64>,
        args_2: OptionalV<LazyFrameState>,
        args_3: ConstVector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapterBytecodeHandlerReducer::reduce_call_4(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut UniformReducerAdapterBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_catch_block_begin(this: *mut Self) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        EmitProjectionReducerBytecodeHandlerReducer::reduce_catch_block_begin(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut EmitProjectionReducerBytecodeHandlerReducer,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_comment(this: *mut Self, args: *const i8) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapterBytecodeHandlerReducer::reduce_comment_4(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut UniformReducerAdapterBytecodeHandlerReducer,
            args,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_convert_untagged_to_js_primitive(
        this: *mut Self,
        args: VUntagged,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineLoweringReducer::<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>::reduce_convert_untagged_to_js_primitive(&raw mut (*Self::asm(this)).base_reducer_stack as *mut MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>, args, args_2, args_3, args_4, args_5).base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_float_is(
        this: *mut Self,
        args: V<UntaggedUnionFloat32>,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineLoweringReducer::<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>::reduce_float_is(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
            args,
            args_2,
            args_3,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_float_unary(
        this: *mut Self,
        args: V<FloatWithBits<64>>,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineLoweringReducer::<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>::reduce_float_unary(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
            V::<UntaggedUnionFloat32>::from_v_float64(args),
            args_2,
            args_3,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_frame_constant(this: *mut Self, args: FrameConstantOpKind) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapterBytecodeHandlerReducer::reduce_frame_constant_4(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut UniformReducerAdapterBytecodeHandlerReducer,
            args,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_frame_state(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapterBytecodeHandlerReducer::reduce_frame_state_4(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut UniformReducerAdapterBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        VariableReducer::<EmitProjectionReducerBytecodeHandlerReducer>::reduce_goto_6(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>,
            args,
            args_2,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_load(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapterBytecodeHandlerReducer::reduce_load_5(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut UniformReducerAdapterBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_load_external_pointer(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapterBytecodeHandlerReducer::reduce_load_external_pointer_word32_2(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut UniformReducerAdapterBytecodeHandlerReducer,
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_load_root_register(this: *mut Self) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapterBytecodeHandlerReducer::reduce_load_root_register_4(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut UniformReducerAdapterBytecodeHandlerReducer,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_make_tuple(this: *mut Self, args: ConstVector<V<Any>>) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapterBytecodeHandlerReducer::reduce_make_tuple_any(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut UniformReducerAdapterBytecodeHandlerReducer,
            args,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_overflow_checked_binop(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<WordWithBits<32>>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapterBytecodeHandlerReducer::reduce_overflow_checked_binop_word32(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut UniformReducerAdapterBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_parameter(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapterBytecodeHandlerReducer::reduce_parameter_4(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut UniformReducerAdapterBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_pending_loop_phi(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapterBytecodeHandlerReducer::reduce_pending_loop_phi_3(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut UniformReducerAdapterBytecodeHandlerReducer,
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_phi(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        RequiredOptimizationReducer::<EmitProjectionReducerBytecodeHandlerReducer>::reduce_phi_2(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut RequiredOptimizationReducer<EmitProjectionReducerBytecodeHandlerReducer>,
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_projection(
        this: *mut Self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        AssemblerBytecodeHandlerReducer::reduce_projection(Self::asm(this), args, args_2, args_3).base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_store(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapterBytecodeHandlerReducer::reduce_store_5(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut UniformReducerAdapterBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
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

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_tagged_bitcast(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapterBytecodeHandlerReducer::reduce_tagged_bitcast_op_index_2(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut UniformReducerAdapterBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_tail_call(
        this: *mut Self,
        args: V<UntaggedUnionWord64>,
        args_2: ConstVector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapterBytecodeHandlerReducer::reduce_tail_call_call_target(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut UniformReducerAdapterBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_unreachable(this: *mut Self) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapterBytecodeHandlerReducer::reduce_unreachable_4(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut UniformReducerAdapterBytecodeHandlerReducer,
        )
    }

    /// BranchAndBind should be called from GotoIf/GotoIfNot. It will insert a
    /// Branch, bind {to_bind} (which should correspond to the implicit new block
    /// following the GotoIf/GotoIfNot) and return a ConditionalGotoStatus
    /// representing whether the destinations of the Branch are reachable or not.
    #[inline]
    pub unsafe fn branch_and_bind(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
        to_bind: *mut Block,
    ) -> ConditionalGotoStatus {
        let other: *mut Block = if to_bind == if_true { if_false } else { if_true };
        let to_bind_last_pred = Block::last_predecessor(to_bind);
        let other_last_pred = Block::last_predecessor(other);
        Self::branch_word32(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut Self,
            condition,
            if_true,
            if_false,
            hint,
        );
        let to_bind_reachable = to_bind_last_pred != Block::last_predecessor(to_bind);
        let other_reachable = other_last_pred != Block::last_predecessor(other);
        let status = other_reachable as ConditionalGotoStatus | ((to_bind_reachable as ConditionalGotoStatus) << 1);
        AssemblerBytecodeHandlerReducer::bind(Self::asm(this), to_bind);
        status
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerBytecodeHandlerReducer {
    pub base_assembler_data: AssemblerData,
    pub base_reducer_stack: NumberBuiltinsReducer,
    pub current_block: *mut Block,
    pub current_catch_block: *mut Block,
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
    ///    __ deoptimize_if(cond)
    ///    __ Add(i, j)
    ///
    /// It's possible that a reducer lowers the `deoptimize_if` to an unconditional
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
    pub current_operation_origin: VAnyOrNone,
    pub effect_handlers_for_next_call: Vector<EffectHandler>,
}

impl AssemblerBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NumberBuiltinsReducer::destroy(&raw mut (*this).base_reducer_stack); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        *(this as *mut AssemblerData) = AssemblerData::new(data, input_graph, output_graph, phase_zone);
        (*this).base_reducer_stack = rt::zeroed!(NumberBuiltinsReducer);
        NumberBuiltinsReducer::construct(&raw mut (*this).base_reducer_stack);
        (*this).current_block = std::ptr::null_mut::<Block>();
        (*this).current_catch_block = std::ptr::null_mut::<Block>();
        (*this).conceptually_in_a_block = false;
        (*this).current_operation_origin = VAnyOrNone::invalid();
        (*this).effect_handlers_for_next_call = Vector::<EffectHandler>::new();
        SupportedOperations::initialize();
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut PipelineData { (*this).base_assembler_data.data }

    #[inline]
    pub unsafe fn phase_zone(this: *mut Self) -> *mut Zone { (*this).base_assembler_data.phase_zone }

    #[inline]
    pub unsafe fn input_graph(this: *const Self) -> *const Graph { (*this).base_assembler_data.input_graph }

    #[inline]
    pub unsafe fn output_graph(this: *const Self) -> *mut Graph { (*this).base_assembler_data.output_graph }

    #[inline]
    pub unsafe fn new_loop_header(this: *mut Self) -> *mut Block {
        Graph::new_loop_header(Self::output_graph(this), std::ptr::null::<Block>())
    }

    #[inline]
    pub unsafe fn new_block(this: *mut Self) -> *mut Block {
        Graph::new_block(Self::output_graph(this), std::ptr::null::<Block>())
    }

    // This condition is true for any compiler except GCC.

    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitterBytecodeHandlerReducer::emit_4::<
                *mut Block,
                bool,
                GotoOp,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(
                &raw mut (*this).base_reducer_stack as *mut GraphEmitterBytecodeHandlerReducer,
                block,
                /* is_backedge */ false,
            );
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        VariableReducer::<EmitProjectionReducerBytecodeHandlerReducer>::bind_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(&raw mut (*this).base_reducer_stack as *mut VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>, block);
        true
    }

    /// TODO(nicohartmann@): Remove this.
    #[inline(always)]
    pub unsafe fn bind_reachable(this: *mut Self, block: *mut Block) { Self::bind(this, block); }

    /// Every loop should be finalized once, after it is certain that no backedge
    /// can be added anymore.
    #[inline]
    pub unsafe fn finalize_loop(this: *mut Self, loop_header: *mut Block) {
        if Block::is_loop(loop_header) && Block::predecessor_count(loop_header) == 1 {
            Graph::turn_loop_into_merge(Self::output_graph(this), loop_header);
        }
    }

    #[inline]
    pub unsafe fn current_block(this: *const Self) -> *mut Block { (*this).current_block }

    #[inline]
    pub unsafe fn generating_unreachable_operations(this: *const Self) -> bool { Self::current_block(this).is_null() }

    #[inline]
    pub unsafe fn current_operation_origin(this: *const Self) -> VAnyOrNone { (*this).current_operation_origin }

    #[inline]
    pub unsafe fn get(this: *const Self, op_idx: OpIndex) -> *const Operation {
        Graph::get_mut(Self::output_graph(this), op_idx)
    }

    #[inline]
    pub unsafe fn current_catch_block(this: *const Self) -> *mut Block { (*this).current_catch_block }

    #[inline]
    pub unsafe fn effect_handlers_for_next_call(this: *const Self) -> Vector<EffectHandler> {
        (*this).effect_handlers_for_next_call
    }

    /// ReduceProjection eliminates projections to tuples and returns the
    /// corresponding tuple input instead. We do this at the top of the stack to
    /// avoid passing this Projection around needlessly. This is in particular
    /// important to ValueNumberingReducer, which assumes that it's at the bottom
    /// of the stack, and that the BaseReducer will actually emit an Operation. If
    /// we put this projection-to-tuple-simplification in the BaseReducer, then
    /// this assumption of the ValueNumberingReducer will break.
    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, tuple: V<Any>, index: u16, rep: RegisterRepresentation) -> V<Any> {
        let tuple_op = (*AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::matcher(
            &raw mut (*NumberBuiltinsReducer::asm(&raw mut (*this).base_reducer_stack)).base_reducer_stack
                as *const AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        ))
        .try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(VAnyOrNone::from_v_any(tuple));
        if !tuple_op.is_null() {
            return OperationT::<MakeTupleOp>::input_const_usize_2(
                tuple_op as *const OperationT<MakeTupleOp>,
                index as usize,
            );
        }
        V::from_op_index(UniformReducerAdapterBytecodeHandlerReducer::reduce_projection_any_3(
            &raw mut (*this).base_reducer_stack as *mut UniformReducerAdapterBytecodeHandlerReducer,
            tuple,
            index,
            rep,
        ))
    }

    /// Adds {source} to the predecessors of {destination}.
    #[inline]
    pub unsafe fn add_predecessor(this: *mut Self, source: *mut Block, destination: *mut Block, branch: bool) {
        if Block::last_predecessor(destination).is_null() {
            // {destination} has currently no predecessors.
            if branch && Block::is_loop(destination) {
                // We always split Branch edges that go to loop headers.
                Self::split_edge(this, source, destination);
            } else {
                Block::add_predecessor(destination, source);
                if branch {
                    Block::set_kind(destination, BlockKind::BranchTarget);
                }
            }
            return;
        } else if Block::is_branch_target(destination) {
            // {destination} used to be a BranchTarget, but branch targets can only
            // have one predecessor. We'll thus split its (single) incoming edge, and
            // change its type to Merge.
            let pred = Block::last_predecessor(destination);
            Block::reset_last_predecessor(destination);
            Block::set_kind(destination, BlockKind::Merge);
            // We have to split `pred` first to preserve order of predecessors.
            Self::split_edge(this, pred, destination);
            if branch {
                // A branch always goes to a BranchTarget. We thus split the edge: we'll
                // insert a new Block, to which {source} will branch, and which will
                // "Goto" to {destination}.
                Self::split_edge(this, source, destination);
            } else {
                // {destination} is a Merge, and {source} just does a Goto; nothing
                // special to do.
                Block::add_predecessor(destination, source);
            }
            return;
        }
        if Block::is_loop(destination) && !Block::is_bound(destination) {
            // We are trying to add an additional forward edge to this loop, which is
            // not allowed (all loops in Turboshaft should have exactly one incoming
            // forward edge). Instead, we'll create a new predecessor for the loop,
            // where all previous and future forward predecessors will be routed to.
            let single_predecessor: *mut Block = if !Block::single_loop_predecessor(destination).is_null() {
                Block::single_loop_predecessor(destination)
            } else {
                Self::create_single_predecessor_for_loop(this, destination)
            };
            Self::add_loop_predecessor(this, single_predecessor, source);
            return;
        }
        if branch {
            // A branch always goes to a BranchTarget. We thus split the edge: we'll
            // insert a new Block, to which {source} will branch, and which will
            // "Goto" to {destination}.
            Self::split_edge(this, source, destination);
        } else {
            // {destination} is a Merge, and {source} just does a Goto; nothing
            // special to do.
            Block::add_predecessor(destination, source);
        }
    }

    #[inline]
    pub unsafe fn finalize_block(this: *mut Self) {
        Graph::finalize(Self::output_graph(this), (*this).current_block);
        (*this).current_block = std::ptr::null_mut::<Block>();
    }

    #[inline]
    pub unsafe fn create_single_predecessor_for_loop(this: *mut Self, loop_header: *mut Block) -> *mut Block {
        let old_predecessor = Block::last_predecessor(loop_header);
        // Because we always split edges going to loop headers, we know that
        // {predecessor} ends with a Goto.
        let old_predecessor_goto =
            Operation::cast::<GotoOp>(Block::last_operation_ref(old_predecessor, Self::output_graph(this)));
        let single_loop_predecessor = Self::new_block(this);
        Block::set_kind(single_loop_predecessor, BlockKind::Merge);
        Block::set_origin(single_loop_predecessor, Block::origin_for_loop_header(loop_header));
        // Re-routing the final Goto of {old_predecessor} to go to
        // {single_predecessor} instead of {loop_header}.
        Block::add_predecessor(single_loop_predecessor, old_predecessor);
        (*old_predecessor_goto).destination = single_loop_predecessor;
        // Resetting the predecessors of {loop_header}: it will now have a single
        // predecessor, {old_predecessor}, which isn't bound yet. (and which will be
        // bound automatically in Bind)
        Block::reset_all_predecessors(loop_header);
        Block::add_predecessor(loop_header, single_loop_predecessor);
        Block::set_single_loop_predecessor(loop_header, single_loop_predecessor);
        single_loop_predecessor
    }

    #[inline]
    pub unsafe fn add_loop_predecessor(this: *mut Self, single_predecessor: *mut Block, new_predecessor: *mut Block) {
        let new_predecessor_goto =
            Operation::cast::<GotoOp>(Block::last_operation_ref(new_predecessor, Self::output_graph(this)));
        (*new_predecessor_goto).destination = single_predecessor;
        Block::add_predecessor(single_predecessor, new_predecessor);
    }

    /// Insert a new Block between {source} and {destination}, in order to maintain
    /// the split-edge form.
    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::catch_block_begin(
                        &raw mut (*this).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::goto(
                        &raw mut (*this).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        destination,
                    );
                    return;
                } else {
                    let handler = find_if::<*mut EffectHandler, SplitEdgeClosure_5, 0>(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        SplitEdgeClosure_5 { destination },
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::catch_block_begin(
                        &raw mut (*this).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::goto(
                        &raw mut (*this).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        destination,
                    );
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::goto(
            &raw mut (*this).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            destination,
        );
    }
}

impl CatchScopeImpl<AssemblerBytecodeHandlerReducer> {
    #[inline]
    pub unsafe fn new_bytecode_handler_reducer(
        assembler: *mut AssemblerBytecodeHandlerReducer,
        catch_block: *mut Block,
    ) -> Self {
        let this = Self { assembler, previous_catch_block: (*assembler).current_catch_block };
        (*this.assembler).current_catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn destroy_bytecode_handler_reducer(this: *mut Self) {
        (*(*this).assembler).current_catch_block = (*this).previous_catch_block;
    }
}

impl rt::Destroy for CatchScopeImpl<AssemblerBytecodeHandlerReducer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CatchScopeImpl<AssemblerBytecodeHandlerReducer>) {
        CatchScopeImpl::<AssemblerBytecodeHandlerReducer>::destroy_bytecode_handler_reducer(this)
    }
}
