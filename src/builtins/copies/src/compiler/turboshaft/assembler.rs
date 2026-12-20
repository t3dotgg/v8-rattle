// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/assembler.h

use crate::include::v8_internal::{ExternalPointerTag, SMI_SHIFT_SIZE, SMI_TAG_SIZE};
use crate::lib::algorithm::find_if;
use crate::lib::math::{isnan, isnan_f64};
use crate::lib::optional::{NULLOPT, optional};
use crate::src::base::logging::unreachable;
use crate::src::base::macros::bit_cast;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow};
use crate::src::base::template_meta_programming::list::List1_2;
use crate::src::base::vector::{ConstVector, Vector, vector_of};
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
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::common::globals::{AllocationAlignment, AllocationType, BranchHint, MIN_PARAMETER_INDEX, StubCallMode};
use crate::src::compiler::globals::CheckForMinusZeroMode;
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::turboshaft::index;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer, CatchScopeImpl, ConditionWithHint,
    ConditionalGotoStatus, EmitProjectionReducer, GraphEmitter, ReducerBase, ScopedVar, StackBottom, Var, make_shadowy,
    make_shadowy_any, make_shadowy_v, make_shadowy_vector,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    BuiltinDescriptor, NonNumberToNumeric, NonNumberToNumericArguments,
};
use crate::src::compiler::turboshaft::call_descriptors_util::CallDescriptorBuilder;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::{Block, BlockKind, Graph};
use crate::src::compiler::turboshaft::index::{
    Any, AnyFrameState, AnyOrNone, CallTarget, ConstOrV, Float, LazyFrameState, None_, OpIndex, OptionalOpIndex,
    OptionalV, ShadowyOpIndex, ShadowyOpIndexVectorWrapper, Untagged, V, Word, Word32, Word64,
};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::operations::{
    AllocateOp, BranchOp, CallOp, CatchBlockBeginOp, ChangeOpAssumption, ChangeOpKind, CheckExceptionOp, CommentOp,
    ComparisonOp, ComparisonOpKind, ConstantOpKind, ConvertUntaggedToJSPrimitiveOpInputInterpretation,
    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, DidntThrowOp, EffectHandler, FloatUnaryOp, FloatUnaryOpKind,
    FrameConstantOp, FrameConstantOpKind, FrameStateOp, GotoOp, LoadExternalPointerOp, LoadOp, LoadOpKind,
    LoadRootRegisterOp, MakeTupleOp, NumericKind, OpEffects, Opcode, Operation, OperationT, OverflowCheckedBinopOp,
    OverflowCheckedBinopOpKind, ParameterOp, PendingLoopPhiOp, PhiOp, ProjectionOp, RttCanonOp, StoreOp,
    SupportedOperations, SwitchOp, TSCallDescriptor, TaggedBitcastOp, TaggedBitcastOpKind, TailCallOp, UnreachableOp,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation, WordRepresentationEnum,
};
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::SeqTwoByteString;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::objects::union::{MaybeObject, Numeric};
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::{TRUSTED_POINTER_NULL_TAG, TrustedPointerTag};
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::zone::zone::Zone;

impl Var<Smi, AssemblerBytecodeHandlerReducer> {
    #[inline]
    pub unsafe fn to_smi_v(this: *const Self) -> V<Smi> {
        Self::get::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>(this)
    }
}

impl rt::Destroy for ScopedVar<HeapObject, AssemblerBytecodeHandlerReducer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedVar<HeapObject, AssemblerBytecodeHandlerReducer>) {
        ScopedVar::<HeapObject, AssemblerBytecodeHandlerReducer>::destroy::<
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
        >(this)
    }
}

impl EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerBytecodeHandlerReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerBytecodeHandlerReducer
    }

    #[inline]
    pub unsafe fn reduce_catch_block_begin_assembler(this: *mut Self) -> V<Object> {
        // catch_block_begin have a single output, so they never have projections,
        // but additionally split-edge can transform CatchBlockBeginOp into PhiOp,
        // which means that there is no guarantee here that Next::catch_block_begin is
        // indeed a catch_block_begin (which means that the .Cast<> of the generic
        // ReduceOperation could fail on catch_block_begin).
        ReducerBase::<GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>>::reduce_catch_block_begin(
            this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>>,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_allocate_assembler(
        this: *mut Self,
        args: V<Word64>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        let new_idx = ReduceAllocateContinuationEmitProjectionReducer::new(
            this as *mut AssemblerOpInterfaceBytecodeHandlerReducer,
        )
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed_3::<AllocateOp>(
            this,
            Operation::cast::<AllocateOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_branch_assembler(
        this: *mut Self,
        args: V<Word32>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let new_idx =
            ReduceBranchContinuationEmitProjectionReducer::new(this as *mut AssemblerOpInterfaceBytecodeHandlerReducer)
                .reduce(args, args_2, args_3, args_4)
                .base;
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed_3::<BranchOp>(
            this,
            Operation::cast::<BranchOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_call_assembler(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: ConstVector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        let new_idx =
            ReduceCallContinuationEmitProjectionReducer::new(this as *mut AssemblerOpInterfaceBytecodeHandlerReducer)
                .reduce(args, args_2, args_3, args_4, args_5)
                .base;
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        // Operations that can throw are lowered to an Op+DidntThrow, and what we
        // get from Next::reduce is the DidntThrow.
        Self::wrap_in_tuple_if_needed_3::<DidntThrowOp>(
            this,
            Operation::cast::<DidntThrowOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_comment_assembler(this: *mut Self, args: *const i8) -> OpIndex {
        let new_idx = ReduceCommentContinuationNumberBuiltinsReducer::new(
            this as *mut AssemblerOpInterfaceBytecodeHandlerReducer,
        )
        .reduce(args);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed_3::<CommentOp>(
            this,
            Operation::cast::<CommentOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_float_unary_assembler(
        this: *mut Self,
        args: V<Float>,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        let new_idx = ReduceFloatUnaryContinuationNumberBuiltinsReducer::new(
            this as *mut AssemblerOpInterfaceBytecodeHandlerReducer,
        )
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed_3::<FloatUnaryOp>(
            this,
            Operation::cast::<FloatUnaryOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_constant_assembler(this: *mut Self, args: FrameConstantOpKind) -> OpIndex {
        let new_idx = ReduceFrameConstantContinuationNumberBuiltinsReducer::new(
            this as *mut AssemblerOpInterfaceBytecodeHandlerReducer,
        )
        .reduce(args);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed_3::<FrameConstantOp>(
            this,
            Operation::cast::<FrameConstantOp>(op),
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
        let new_idx = ReduceFrameStateContinuationEmitProjectionReducer::new(
            this as *mut AssemblerOpInterfaceBytecodeHandlerReducer,
        )
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed_3::<FrameStateOp>(
            this,
            Operation::cast::<FrameStateOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_goto_assembler(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        let new_idx =
            ReduceGotoContinuationEmitProjectionReducer::new(this as *mut AssemblerOpInterfaceBytecodeHandlerReducer)
                .reduce(args, args_2)
                .base;
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed_3::<GotoOp>(this, Operation::cast::<GotoOp>(op), V::<Any>::from_op_index(new_idx))
            .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        let new_idx =
            ReduceLoadContinuationEmitProjectionReducer::new(this as *mut AssemblerOpInterfaceBytecodeHandlerReducer)
                .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed_3::<LoadOp>(this, Operation::cast::<LoadOp>(op), V::<Any>::from_op_index(new_idx))
            .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load_external_pointer_assembler(
        this: *mut Self,
        args: V<Word32>,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        let new_idx = ReduceLoadExternalPointerContinuationEmitProjectionReducer::new(
            this as *mut AssemblerOpInterfaceBytecodeHandlerReducer,
        )
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed_3::<LoadExternalPointerOp>(
            this,
            Operation::cast::<LoadExternalPointerOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load_root_register_assembler(this: *mut Self) -> OpIndex {
        let new_idx = ReduceLoadRootRegisterContinuationEmitProjectionReducer::new(
            this as *mut AssemblerOpInterfaceBytecodeHandlerReducer,
        )
        .reduce();
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed_3::<LoadRootRegisterOp>(
            this,
            Operation::cast::<LoadRootRegisterOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_make_tuple_assembler(this: *mut Self, args: ConstVector<V<Any>>) -> OpIndex {
        let new_idx = ReduceMakeTupleContinuationEmitProjectionReducer::new(
            this as *mut AssemblerOpInterfaceBytecodeHandlerReducer,
        )
        .reduce(args);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed_3::<MakeTupleOp>(
            this,
            Operation::cast::<MakeTupleOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_overflow_checked_binop_assembler(
        this: *mut Self,
        args: V<Word32>,
        args_2: V<Word32>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let new_idx = ReduceOverflowCheckedBinopContinuationEmitProjectionReducer::new(
            this as *mut AssemblerOpInterfaceBytecodeHandlerReducer,
        )
        .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed_3::<OverflowCheckedBinopOp>(
            this,
            Operation::cast::<OverflowCheckedBinopOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_parameter_assembler(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        let new_idx = ReduceParameterContinuationEmitProjectionReducer::new(
            this as *mut AssemblerOpInterfaceBytecodeHandlerReducer,
        )
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed_3::<ParameterOp>(
            this,
            Operation::cast::<ParameterOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_pending_loop_phi_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        let new_idx = ReducePendingLoopPhiContinuationEmitProjectionReducer::new(
            this as *mut AssemblerOpInterfaceBytecodeHandlerReducer,
        )
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed_3::<PendingLoopPhiOp>(
            this,
            Operation::cast::<PendingLoopPhiOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_phi_assembler(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        let new_idx =
            ReducePhiContinuationEmitProjectionReducer::new(this as *mut AssemblerOpInterfaceBytecodeHandlerReducer)
                .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed_3::<PhiOp>(this, Operation::cast::<PhiOp>(op), V::<Any>::from_op_index(new_idx))
            .base
    }

    #[inline]
    pub unsafe fn reduce_operation_projection_assembler(
        this: *mut Self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        let new_idx = ReduceProjectionContinuationEmitProjectionReducer::new(
            this as *mut AssemblerOpInterfaceBytecodeHandlerReducer,
        )
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed_3::<ProjectionOp>(
            this,
            Operation::cast::<ProjectionOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_rtt_canon_assembler(
        this: *mut Self,
        args: V<FixedArray>,
        args_2: ModuleTypeIndex,
    ) -> OpIndex {
        let new_idx = ReduceRttCanonContinuationEmitProjectionReducer::new(
            this as *mut AssemblerOpInterfaceBytecodeHandlerReducer,
        )
        .reduce(args, args_2);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed_3::<RttCanonOp>(
            this,
            Operation::cast::<RttCanonOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_store_assembler(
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
        let new_idx =
            ReduceStoreContinuationEmitProjectionReducer::new(this as *mut AssemblerOpInterfaceBytecodeHandlerReducer)
                .reduce(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed_3::<StoreOp>(
            this,
            Operation::cast::<StoreOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_tagged_bitcast_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        let new_idx = ReduceTaggedBitcastContinuationEmitProjectionReducer::new(
            this as *mut AssemblerOpInterfaceBytecodeHandlerReducer,
        )
        .reduce(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed_3::<TaggedBitcastOp>(
            this,
            Operation::cast::<TaggedBitcastOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_tail_call_assembler(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: ConstVector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        let new_idx = ReduceTailCallContinuationNumberBuiltinsReducer::new(
            this as *mut AssemblerOpInterfaceBytecodeHandlerReducer,
        )
        .reduce(args, args_2, args_3);
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed_3::<TailCallOp>(
            this,
            Operation::cast::<TailCallOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_unreachable_assembler(this: *mut Self) -> OpIndex {
        let new_idx = ReduceUnreachableContinuationEmitProjectionReducer::new(
            this as *mut AssemblerOpInterfaceBytecodeHandlerReducer,
        )
        .reduce();
        let op =
            Graph::get_mut(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this)), new_idx) as *const Operation;
        Self::wrap_in_tuple_if_needed_3::<UnreachableOp>(
            this,
            Operation::cast::<UnreachableOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }
}

impl GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>> {
    #[inline]
    pub unsafe fn reduce_allocate(
        this: *mut Self,
        args: V<Word64>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        Self::emit_5::<
            ShadowyOpIndex,
            AllocationType,
            AllocationAlignment,
            AllocateOp,
            0,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<AllocateOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Word64>(args), args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_branch(
        this: *mut Self,
        args: V<Word32>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        Self::emit_shadowy_op_index_2::<
            *mut Block,
            *mut Block,
            BranchHint,
            BranchOp,
            0,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<BranchOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Word32>(args), args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_call(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: ConstVector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        Self::emit_4::<
            OptionalV<LazyFrameState>,
            ShadowyOpIndexVectorWrapper,
            *const TSCallDescriptor,
            OpEffects,
            CallOp,
            0,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<CallOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<CallTarget>(args), args_2, make_shadowy_vector(args_3), args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_catch_block_begin(this: *mut Self) -> OpIndex {
        Self::emit_2::<
            CatchBlockBeginOp,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<CatchBlockBeginOp>::OPCODE as u8 },
        >(this)
    }

    #[inline]
    pub unsafe fn reduce_check_exception(
        this: *mut Self,
        args: V<Any>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: Vector<EffectHandler>,
    ) -> OpIndex {
        Self::emit_shadowy_op_index_2::<
            *mut Block,
            *mut Block,
            Vector<EffectHandler>,
            CheckExceptionOp,
            0,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<CheckExceptionOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Any>(args), args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_comment(this: *mut Self, args: *const i8) -> OpIndex {
        Self::emit_6::<
            *const i8,
            CommentOp,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<CommentOp>::OPCODE as u8 },
        >(this, args)
    }

    #[inline]
    pub unsafe fn reduce_comparison_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOpKind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        Self::emit_shadowy_op_index_2::<
            ShadowyOpIndex,
            ComparisonOpKind,
            RegisterRepresentation,
            ComparisonOp,
            2,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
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
        Self::emit_shadowy_op_index_2::<
            bool,
            *const ConstVector<RegisterRepresentation>,
            OpEffects,
            DidntThrowOp,
            0,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<DidntThrowOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Any>(args), args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_float_unary(
        this: *mut Self,
        args: V<Float>,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        Self::emit_5::<
            ShadowyOpIndex,
            FloatUnaryOpKind,
            FloatRepresentation,
            FloatUnaryOp,
            0,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<FloatUnaryOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Float>(args), args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_frame_constant(this: *mut Self, args: FrameConstantOpKind) -> OpIndex {
        Self::emit_6::<
            FrameConstantOpKind,
            FrameConstantOp,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<FrameConstantOp>::OPCODE as u8 },
        >(this, args)
    }

    #[inline]
    pub unsafe fn reduce_frame_state(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        Self::emit_5::<
            ShadowyOpIndexVectorWrapper,
            bool,
            *const FrameStateData,
            FrameStateOp,
            0,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<FrameStateOp>::OPCODE as u8 },
        >(this, make_shadowy_vector(args), args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        Self::emit::<
            *mut Block,
            bool,
            GotoOp,
            0,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<GotoOp>::OPCODE as u8 },
        >(this, args, args_2)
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
        Self::emit_shadowy_op_index::<
            OptionalOpIndex,
            LoadOpKind,
            MemoryRepresentation,
            RegisterRepresentation,
            i32,
            u8,
            LoadOp,
            0,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<LoadOp>::OPCODE as u8 },
        >(this, make_shadowy(args), args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_load_external_pointer(
        this: *mut Self,
        args: V<Word32>,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        Self::emit::<
            ShadowyOpIndex,
            ExternalPointerTag,
            LoadExternalPointerOp,
            1,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<LoadExternalPointerOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Word32>(args), args_2)
    }

    #[inline]
    pub unsafe fn reduce_load_root_register(this: *mut Self) -> OpIndex {
        Self::emit_2::<
            LoadRootRegisterOp,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<LoadRootRegisterOp>::OPCODE as u8 },
        >(this)
    }

    #[inline]
    pub unsafe fn reduce_make_tuple(this: *mut Self, args: ConstVector<V<Any>>) -> OpIndex {
        Self::emit_shadowy_op_index_vector_wrapper_make_tuple_op::<
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
        >(this, make_shadowy_any(args))
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop(
        this: *mut Self,
        args: V<Word32>,
        args_2: V<Word32>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        Self::emit_shadowy_op_index_2::<
            ShadowyOpIndex,
            OverflowCheckedBinopOpKind,
            WordRepresentation,
            OverflowCheckedBinopOp,
            2,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Word32>(args), make_shadowy_v::<Word32>(args_2), args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_parameter(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        Self::emit_5::<
            i32,
            RegisterRepresentation,
            *const i8,
            ParameterOp,
            0,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<ParameterOp>::OPCODE as u8 },
        >(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_pending_loop_phi(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        Self::emit::<
            ShadowyOpIndex,
            RegisterRepresentation,
            PendingLoopPhiOp,
            1,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<PendingLoopPhiOp>::OPCODE as u8 },
        >(this, make_shadowy(args), args_2)
    }

    #[inline]
    pub unsafe fn reduce_phi(this: *mut Self, args: ConstVector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        Self::emit_register_representation::<GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>>(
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
        Self::emit_5::<
            ShadowyOpIndex,
            u16,
            RegisterRepresentation,
            ProjectionOp,
            0,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<ProjectionOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<Any>(args), args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_rtt_canon(this: *mut Self, args: V<FixedArray>, args_2: ModuleTypeIndex) -> OpIndex {
        Self::emit::<
            ShadowyOpIndex,
            ModuleTypeIndex,
            RttCanonOp,
            1,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<RttCanonOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<FixedArray>(args), args_2)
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
        Self::emit_optional_op_index::<GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>>(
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
        Self::emit_shadowy_op_index_2::<
            RegisterRepresentation,
            RegisterRepresentation,
            TaggedBitcastOpKind,
            TaggedBitcastOp,
            0,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<TaggedBitcastOp>::OPCODE as u8 },
        >(this, make_shadowy(args), args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_tail_call(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: ConstVector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        Self::emit_5::<
            ShadowyOpIndex,
            ShadowyOpIndexVectorWrapper,
            *const TSCallDescriptor,
            TailCallOp,
            0,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<TailCallOp>::OPCODE as u8 },
        >(this, make_shadowy_v::<CallTarget>(args), make_shadowy_vector(args_2), args_3)
    }

    #[inline]
    pub unsafe fn reduce_unreachable(this: *mut Self) -> OpIndex {
        Self::emit_2::<
            UnreachableOp,
            GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            { OperationT::<UnreachableOp>::OPCODE as u8 },
        >(this)
    }
}

impl ReducerBase<GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>> {
    #[inline]
    pub unsafe fn reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_phi(
            this as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            inputs,
            rep,
        )
    }

    #[inline]
    pub unsafe fn reduce_pending_loop_phi(this: *mut Self, first: OpIndex, rep: RegisterRepresentation) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_pending_loop_phi(
            this as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            first,
            rep,
        )
    }

    #[inline]
    pub unsafe fn reduce_goto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> V<None_> {
        // Calling Next::Goto will call Emit<Goto>, which will call FinalizeBlock,
        // which will reset {current_block}. We thus save {current_block} before
        // calling Next::Goto, as we'll need it for AddPredecessor. Note also that
        // AddPredecessor might introduce some new blocks/operations if it needs to
        // split an edge, which means that it has to run after Next::Goto
        // (otherwise, the current Goto could be inserted in the wrong block).
        let saved_current_block = AssemblerBytecodeHandlerReducer::current_block(Self::asm(this));
        let new_opindex = V::<None_>::from_op_index(GraphEmitter::<
            StackBottom<AssemblerBytecodeHandlerReducer, List1_2>,
        >::reduce_goto(
            this as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            destination,
            is_backedge,
        ));
        AssemblerBytecodeHandlerReducer::add_predecessor(Self::asm(this), saved_current_block, destination, false);
        new_opindex
    }

    #[inline]
    pub unsafe fn reduce_branch(
        this: *mut Self,
        condition: V<Word32>,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) -> V<None_> {
        // There should never be a good reason to generate a Branch where both the
        // {if_true} and {if_false} are the same Block. If we ever decide to lift
        // this condition, then AddPredecessor and split_edge should be updated
        // accordingly.
        let saved_current_block = AssemblerBytecodeHandlerReducer::current_block(Self::asm(this));
        let new_opindex = V::<None_>::from_op_index(GraphEmitter::<
            StackBottom<AssemblerBytecodeHandlerReducer, List1_2>,
        >::reduce_branch(
            this as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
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
            return V::from_op_index(
                GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_catch_block_begin(
                    this as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
                ),
            );
        }
        // We are trying to emit a catch_block_begin into a block that used to be the
        // catch_block successor but got edge-splitted into a merge. Therefore, we
        // need to emit a phi now and can rely on the predecessors all having a
        // ReduceCatchBlockBegin and nothing else.
        rt::object!(SmallVector<OpIndex, 8>, phi_inputs = <SmallVector<OpIndex, 8>>::construct::<{ INLINE_SIZE_8 }>());
        {
            let mut range = rt::room!(SmallVector<*mut Block, 8>);
            Block::predecessors(&raw mut range, current_block);
            let _range = rt::guard(&raw mut range);
            for predecessor in rt::values(
                <SmallVector<*mut Block, 8>>::begin_mut(&raw mut range),
                <SmallVector<*mut Block, 8>>::end_mut(&raw mut range),
            ) {
                let catch_begin = V::<Object>::from_op_index(Block::begin(predecessor));
                <SmallVector<OpIndex, 8>>::push_back(phi_inputs, catch_begin.base);
            }
        }
        V::from_op_index(AssemblerOpInterfaceBytecodeHandlerReducer::phi_op_index_number_builtins_reducer(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            vector_of::<SmallVector<OpIndex, 8>, OpIndex>(phi_inputs).to_op_index_vector(),
            RegisterRepresentation::tagged(),
        ))
    }

    #[inline]
    pub unsafe fn reduce_call(
        this: *mut Self,
        callee: V<CallTarget>,
        frame_state: OptionalV<LazyFrameState>,
        arguments: ConstVector<OpIndex>,
        descriptor: *const TSCallDescriptor,
        mut effects: OpEffects,
    ) -> V<Any> {
        let raw_call = V::<Any>::from_op_index(
            GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_call(
                this as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
                callee,
                frame_state,
                arguments,
                descriptor,
                effects,
            ),
        );
        let mut has_catch_block = false;
        if *CanThrow::to_bool(&raw const (*descriptor).can_throw)
            || !AssemblerBytecodeHandlerReducer::effect_handlers_for_next_call(Self::asm(this)).empty()
        {
            // TODO(nicohartmann@): Unfortunately, we have many descriptors where
            // effects are not set consistently with {can_throw}. We should fix those
            // and reenable this DCHECK.
            // DCHECK(effects.is_required_when_unused());
            effects = effects.required_when_unused();
            has_catch_block = Self::catch_if_in_catch_scope_assembler(this, raw_call.base);
        }
        V::from_op_index(GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_didnt_throw(
            this as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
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
        let new_opindex = V::<None_>::from_op_index(GraphEmitter::<
            StackBottom<AssemblerBytecodeHandlerReducer, List1_2>,
        >::reduce_check_exception(
            this as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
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

impl AssemblerOpInterfaceBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn word32_bitwise_not(this: *mut Self, input: ConstOrV<Word32, u32>) -> V<Word32> {
        Self::word32_bitwise_xor(this, input, ConstOrV::<Word32, u32>::new(u32::MAX))
    }

    #[inline]
    pub unsafe fn tagged_bitcast_assembler(
        this: *mut Self,
        input: OpIndex,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
        kind: TaggedBitcastOpKind,
    ) -> OpIndex {
        Self::reduce_if_reachable_tagged_bitcast(this, input, from, to, kind)
    }

    #[inline]
    pub unsafe fn bitcast_smi_to_word32(this: *mut Self, input: V<Smi>) -> V<Word32> {
        V::<Word32>::from_op_index(Self::tagged_bitcast_assembler(
            this,
            input.base,
            V::<Smi>::REP,
            V::<Word32>::REP.base,
            TaggedBitcastOpKind::Smi,
        ))
    }

    #[inline]
    pub unsafe fn bitcast_smi_to_word_ptr(this: *mut Self, input: V<Smi>) -> V<Word64> {
        V::<Word64>::from_op_index(Self::tagged_bitcast_assembler(
            this,
            input.base,
            V::<Smi>::REP,
            V::<Word64>::REP.base,
            TaggedBitcastOpKind::Smi,
        ))
    }

    #[inline]
    pub unsafe fn bitcast_word_ptr_to_smi(this: *mut Self, input: V<Word64>) -> V<Smi> {
        V::<Smi>::from_op_index(Self::tagged_bitcast_assembler(
            this,
            input.base,
            V::<Word64>::REP.base,
            V::<Smi>::REP,
            TaggedBitcastOpKind::Smi,
        ))
    }

    #[inline]
    pub unsafe fn bitcast_word32_to_smi_assembler(this: *mut Self, input: V<Word32>) -> V<Smi> {
        Self::bitcast_word_ptr_to_smi(this, Self::change_uint32_to_uint_ptr(this, input))
    }

    #[inline]
    pub unsafe fn float_is_bytecode_handler_reducer(
        this: *mut Self,
        input: V<Float>,
        kind: NumericKind,
        rep: FloatRepresentation,
    ) -> V<Word32> {
        V::<Word32>::from_op_index(Self::reduce_if_reachable_float_is(this, input, kind, rep))
    }

    #[inline]
    pub unsafe fn word32_constant_number_builtins_reducer(this: *mut Self, value: u32) -> V<Word32> {
        V::<Word32>::from_op_index(Self::reduce_if_reachable_constant::<usize>(
            this,
            ConstantOpKind::Word32,
            value as usize,
        ))
    }

    #[inline]
    pub unsafe fn word32_constant_i32_number_builtins_reducer(this: *mut Self, value: i32) -> V<Word32> {
        Self::word32_constant_number_builtins_reducer(this, value as u32)
    }

    #[inline]
    pub unsafe fn word64_constant_number_builtins_reducer(this: *mut Self, value: usize) -> V<Word64> {
        V::<Word64>::from_op_index(Self::reduce_if_reachable_constant::<usize>(this, ConstantOpKind::Word64, value))
    }

    #[inline]
    pub unsafe fn word_constant_assembler(this: *mut Self, value: usize, rep: WordRepresentation) -> V<Word> {
        match rep.value() {
            WordRepresentationEnum::Word32 => {
                V::<Word>::from_v::<Word32>(Self::word32_constant_number_builtins_reducer(this, value as u32))
            }
            WordRepresentationEnum::Word64 => {
                V::<Word>::from_v::<Word64>(Self::word64_constant_number_builtins_reducer(this, value))
            }
        }
    }

    #[inline]
    pub unsafe fn smi_constant_number_builtins_reducer(this: *mut Self, value: TaggedSmi) -> V<Smi> {
        V::<Smi>::cast_op_index(Self::reduce_if_reachable_constant::<TaggedSmi>(this, ConstantOpKind::Smi, value))
    }

    #[inline]
    pub unsafe fn float32_constant_number_builtins_reducer(this: *mut Self, value: Float32) -> V<index::Float32> {
        V::<index::Float32>::from_op_index(Self::reduce_if_reachable_constant::<Float32>(
            this,
            ConstantOpKind::Float32,
            value,
        ))
    }

    #[inline]
    pub unsafe fn float32_constant_f32_number_builtins_reducer(this: *mut Self, value: f32) -> V<index::Float32> {
        // Passing the NaN Hole as input is allowed, but there is no guarantee that
        // it will remain a hole (it will remain NaN though).
        if isnan(value) {
            Self::float32_constant_number_builtins_reducer(
                this,
                Float32::from_bits(bit_cast::<f32, u32>(&raw const value)),
            )
        } else {
            Self::float32_constant_number_builtins_reducer(this, Float32::with_value(value))
        }
    }

    #[inline]
    pub unsafe fn float64_constant_number_builtins_reducer(this: *mut Self, value: Float64) -> V<index::Float64> {
        V::<index::Float64>::from_op_index(Self::reduce_if_reachable_constant::<Float64>(
            this,
            ConstantOpKind::Float64,
            value,
        ))
    }

    #[inline]
    pub unsafe fn float64_constant_f64_number_builtins_reducer(this: *mut Self, value: f64) -> V<index::Float64> {
        // Passing the NaN Hole as input is allowed, but there is no guarantee that
        // it will remain a hole (it will remain NaN though).
        if isnan_f64(value) {
            Self::float64_constant_number_builtins_reducer(
                this,
                Float64::from_bits(bit_cast::<f64, usize>(&raw const value)),
            )
        } else {
            Self::float64_constant_number_builtins_reducer(this, Float64::with_value(value))
        }
    }

    #[inline]
    pub unsafe fn external_constant_assembler(this: *mut Self, value: ExternalReference) -> OpIndex {
        Self::reduce_if_reachable_constant::<ExternalReference>(this, ConstantOpKind::External, value)
    }

    #[inline]
    pub unsafe fn no_context_constant_assembler(this: *mut Self) -> V<Context> {
        V::<Context>::cast::<Smi>(Self::smi_constant_number_builtins_reducer(this, Smi::from_int(Context::NO_CONTEXT)))
    }

    #[inline]
    pub unsafe fn truncate_float64_to_int32_overflow_undefined(
        this: *mut Self,
        input: ConstOrV<index::Float64, f64>,
    ) -> V<Word32> {
        V::from_op_index(Self::reduce_if_reachable_change::<index::Float64, FloatRepresentation, WordRepresentation>(
            this,
            Self::resolve_float64_assembler(this, &raw const input),
            ChangeOpKind::SignedFloatTruncateOverflowToMin,
            ChangeOpAssumption::NoOverflow,
            V::<index::Float64>::REP,
            V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn untag_smi_assembler(this: *mut Self, input: V<Smi>) -> V<Word32> {
        let smi_shift_bits = SMI_SHIFT_SIZE + SMI_TAG_SIZE;
        Self::word32_shift_right_arithmetic_shift_out_zeros(
            this,
            ConstOrV::<Word32, u32>::from_v(Self::bitcast_smi_to_word32(this, input)),
            ConstOrV::<Word32, u32>::new(smi_shift_bits as u32),
        )
    }

    #[inline]
    pub unsafe fn load_optional_op_index_register_representation_number_builtins_reducer(
        this: *mut Self,
        base: OpIndex,
        index: OptionalOpIndex,
        kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        offset: i32,
        element_size_log2: u8,
    ) -> OpIndex {
        Self::reduce_if_reachable_load(this, base, index, kind, loaded_rep, result_rep, offset, element_size_log2)
    }

    #[inline]
    pub unsafe fn load_optional_op_index_number_builtins_reducer(
        this: *mut Self,
        base: OpIndex,
        index: OptionalOpIndex,
        kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        offset: i32,
        element_size_log2: u8,
    ) -> OpIndex {
        Self::load_optional_op_index_register_representation_number_builtins_reducer(
            this,
            base,
            index,
            kind,
            loaded_rep,
            loaded_rep.to_register_representation(),
            offset,
            element_size_log2,
        )
    }

    #[inline]
    pub unsafe fn store_optional_op_index_atomic_memory_order_number_builtins_reducer(
        this: *mut Self,
        base: OpIndex,
        index: OptionalOpIndex,
        value: OpIndex,
        kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional<u8>,
        offset: i32,
        element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) {
        Self::reduce_if_reachable_store(
            this,
            base,
            index,
            value,
            kind,
            stored_rep,
            write_barrier,
            memory_order,
            offset,
            element_size_log2,
            maybe_initializing_or_transitioning,
            maybe_trusted_pointer_tag,
        );
    }

    #[inline]
    pub unsafe fn store_optional_op_index_assembler(
        this: *mut Self,
        base: OpIndex,
        index: OptionalOpIndex,
        value: OpIndex,
        kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        offset: i32,
        element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) {
        Self::store_optional_op_index_atomic_memory_order_number_builtins_reducer(
            this,
            base,
            index,
            value,
            kind,
            stored_rep,
            write_barrier,
            optional::<u8>::from_nullopt_t_nullopt_t(NULLOPT),
            offset,
            element_size_log2,
            maybe_initializing_or_transitioning,
            maybe_trusted_pointer_tag,
        );
    }

    #[inline]
    pub unsafe fn store_number_builtins_reducer(
        this: *mut Self,
        base: OpIndex,
        value: OpIndex,
        kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        offset: i32,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) {
        Self::store_optional_op_index_assembler(
            this,
            base,
            OptionalOpIndex::from_op_index(OpIndex::invalid()),
            value,
            kind,
            stored_rep,
            write_barrier,
            offset,
            0,
            maybe_initializing_or_transitioning,
            maybe_trusted_pointer_tag,
        );
    }

    #[inline]
    pub unsafe fn load_external_pointer_assembler(
        this: *mut Self,
        handle: V<Word32>,
        tag: ExternalPointerTag,
    ) -> V<Word64> {
        V::<Word64>::from_op_index(Self::reduce_if_reachable_load_external_pointer(this, handle, tag))
    }

    #[inline]
    pub unsafe fn parent_frame_pointer(this: *mut Self) -> V<Word64> {
        V::<Word64>::from_op_index(Self::reduce_if_reachable_frame_constant(
            this,
            FrameConstantOpKind::ParentFramePointer,
        ))
    }

    #[inline]
    pub unsafe fn load_root_register_number_builtins_reducer(this: *mut Self) -> OpIndex {
        Self::reduce_if_reachable_load_root_register(this)
    }

    #[inline]
    pub unsafe fn unreachable_bytecode_handler_reducer(this: *mut Self) -> V<None_> {
        Self::reduce_if_reachable_unreachable(this);
        V::invalid()
    }

    #[inline]
    pub unsafe fn parameter_register_representation_number_builtins_reducer(
        this: *mut Self,
        index: i32,
        rep: RegisterRepresentation,
        debug_name: *const i8,
    ) -> OpIndex {
        // Parameter indices might be negative.
        let cache_location = index.wrapping_sub(MIN_PARAMETER_INDEX);
        if cache_location as usize >= <SmallVector<OpIndex, 16>>::size(&raw const (*this).cached_parameters) {
            <SmallVector<OpIndex, 16>>::resize_with_initial_value(
                &raw mut (*this).cached_parameters,
                cache_location.wrapping_add(1) as usize,
                &OpIndex::new(),
            );
        }
        let cached_param =
            <SmallVector<OpIndex, 16>>::index_mut(&raw mut (*this).cached_parameters, cache_location as usize);
        if !(*cached_param).valid() {
            // Note: When in unreachable code, this will return OpIndex::invalid, so
            // the cached state is unchanged.
            *cached_param = Self::reduce_if_reachable_parameter(this, index, rep, debug_name);
        }
        *cached_param
    }

    #[inline]
    pub unsafe fn parameter_bytecode_array(this: *mut Self, index: i32, debug_name: *const i8) -> V<BytecodeArray> {
        V::<BytecodeArray>::from_op_index(Self::parameter_register_representation_number_builtins_reducer(
            this,
            index,
            V::<BytecodeArray>::REP,
            debug_name,
        ))
    }

    #[inline]
    pub unsafe fn parameter_object(this: *mut Self, index: i32, debug_name: *const i8) -> V<Object> {
        V::<Object>::from_op_index(Self::parameter_register_representation_number_builtins_reducer(
            this,
            index,
            V::<Object>::REP,
            debug_name,
        ))
    }

    #[inline]
    pub unsafe fn parameter_word64(this: *mut Self, index: i32, debug_name: *const i8) -> V<Word64> {
        V::<Word64>::from_op_index(Self::parameter_register_representation_number_builtins_reducer(
            this,
            index,
            V::<Word64>::REP.base,
            debug_name,
        ))
    }

    #[inline]
    pub unsafe fn call_lazy_frame_state_number_builtins_reducer(
        this: *mut Self,
        callee: V<CallTarget>,
        frame_state: OptionalV<LazyFrameState>,
        arguments: ConstVector<OpIndex>,
        descriptor: *const TSCallDescriptor,
        effects: OpEffects,
    ) -> V<AnyOrNone> {
        V::from_op_index(Self::reduce_if_reachable_call(this, callee, frame_state, arguments, descriptor, effects))
    }

    #[inline]
    pub unsafe fn call_builtin_lazy_frame_state_context(
        this: *mut Self,
        frame_state: OptionalV<LazyFrameState>,
        context: V<Context>,
        args: *const NonNumberToNumericArguments,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V<Numeric> {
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
            BuiltinDescriptor::<NonNumberToNumeric>::create(
                StubCallMode::CallCodeObject,
                Graph::graph_zone(AssemblerBytecodeHandlerReducer::output_graph(Self::asm(this))),
                lazy_deopt_on_throw,
                !compiling_builtins,
            ),
            NonNumberToNumeric::EFFECTS,
        ))
    }

    #[inline]
    pub unsafe fn tail_call_assembler(
        this: *mut Self,
        callee: V<CallTarget>,
        arguments: ConstVector<OpIndex>,
        descriptor: *const TSCallDescriptor,
    ) {
        Self::reduce_if_reachable_tail_call(this, callee, arguments, descriptor);
    }

    #[inline]
    pub unsafe fn frame_state_number_builtins_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        inlined: bool,
        data: *const FrameStateData,
    ) -> V<AnyFrameState> {
        V::<AnyFrameState>::cast_op_index(Self::reduce_if_reachable_frame_state(this, inputs, inlined, data))
    }

    #[inline]
    pub unsafe fn phi_op_index_number_builtins_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        Self::reduce_if_reachable_phi(this, inputs, rep)
    }

    #[inline]
    pub unsafe fn pending_loop_phi_op_index_number_builtins_reducer(
        this: *mut Self,
        first: OpIndex,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        Self::reduce_if_reachable_pending_loop_phi(this, first, rep)
    }

    #[inline]
    pub unsafe fn make_tuple_number_builtins_reducer(this: *mut Self, indices: ConstVector<V<Any>>) -> V<Any> {
        V::<Any>::from_op_index(Self::reduce_if_reachable_make_tuple(this, indices))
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

    /// catch_block_begin should always be the 1st operation of a catch handler, and
    /// returns the value of the exception that was caught. Because of split-edge
    /// form, catch handlers cannot have multiple predecessors (since their
    /// predecessors always end with CheckException, which has 2 successors). As
    /// such, when multiple CheckException go to the same catch handler,
    /// Assembler::AddPredecessor and Assembler::split_edge take care of introducing
    /// additional intermediate catch handlers, which are then wired to the
    /// original catch handler. When calling `__ catch_block_begin` at the begining
    /// of the original catch handler, a Phi of the catch_block_begin of the
    /// predecessors is emitted instead. Here is an example:
    ///
    /// Initial graph:
    ///
    ///                   + B1 ----------------+
    ///                   | ...                |
    ///                   | 1: CallOp(...)     |
    ///                   | 2: CheckException  |
    ///                   +--------------------+
    ///                     /              \
    ///                    /                \
    ///                   /                  \
    ///     + B2 ----------------+        + B3 ----------------+
    ///     | 3: DidntThrow(1)   |        | 4: catch_block_begin |
    ///     |  ...               |        | 5: SomeOp(4)       |
    ///     |  ...               |        | ...                |
    ///     +--------------------+        +--------------------+
    ///                   \                  /
    ///                    \                /
    ///                     \              /
    ///                   + B4 ----------------+
    ///                   | 6: Phi(3, 4)       |
    ///                   |  ...               |
    ///                   +--------------------+
    ///
    ///
    /// Let's say that we lower the CallOp to 2 throwing calls. We'll thus get:
    ///
    ///
    ///                             + B1 ----------------+
    ///                             | ...                |
    ///                             | 1: CallOp(...)     |
    ///                             | 2: CheckException  |
    ///                             +--------------------+
    ///                               /              \
    ///                              /                \
    ///                             /                  \
    ///               + B2 ----------------+        + B4 ----------------+
    ///               | 3: DidntThrow(1)   |        | 7: catch_block_begin |
    ///               | 4: CallOp(...)     |        | 8: Goto(B6)        |
    ///               | 5: CheckException  |        +--------------------+
    ///               +--------------------+                        \
    ///                   /              \                           \
    ///                  /                \                           \
    ///                 /                  \                           \
    ///     + B3 ----------------+        + B5 ----------------+       |
    ///     | 6: DidntThrow(4)   |        | 9: catch_block_begin |       |
    ///     |  ...               |        | 10: Goto(B6)       |       |
    ///     |  ...               |        +--------------------+       |
    ///     +--------------------+                   \                 |
    ///                    \                          \                |
    ///                     \                          \               |
    ///                      \                      + B6 ----------------+
    ///                       \                     | 11: Phi(7, 9)      |
    ///                        \                    | 12: SomeOp(11)     |
    ///                         \                   | ...                |
    ///                          \                  +--------------------+
    ///                           \                     /
    ///                            \                   /
    ///                             \                 /
    ///                           + B7 ----------------+
    ///                           | 6: Phi(6, 11)      |
    ///                           |  ...               |
    ///                           +--------------------+
    ///
    /// Note B6 in the output graph corresponds to B3 in the input graph and that
    /// `11: Phi(7, 9)` was emitted when calling `catch_block_begin` in order to map
    /// `4: catch_block_begin` from the input graph.
    ///
    /// Besides AddPredecessor and split_edge in Assembler, most of the machinery to
    /// make this work is in ReducerBase (in particular,
    /// `REDUCE(catch_block_begin)`, `REDUCE(Call)`, `REDUCE(CheckException)` and
    /// `catch_if_in_catch_scope`).
    #[inline]
    pub unsafe fn catch_block_begin_bytecode_handler_reducer(this: *mut Self) -> V<Object> {
        V::<Object>::from_op_index(Self::reduce_if_reachable_catch_block_begin(this))
    }

    #[inline]
    pub unsafe fn goto_builtins_reducer(this: *mut Self, destination: *mut Block) {
        let is_backedge = Block::is_bound(destination);
        Self::goto_with_is_backedge_builtins_reducer(this, destination, is_backedge);
    }

    #[inline]
    pub unsafe fn goto_with_is_backedge_builtins_reducer(this: *mut Self, destination: *mut Block, is_backedge: bool) {
        Self::reduce_if_reachable_goto(this, destination, is_backedge);
    }

    #[inline]
    pub unsafe fn branch_word32_bytecode_handler_reducer(
        this: *mut Self,
        condition: V<Word32>,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) {
        Self::reduce_if_reachable_branch(this, condition, if_true, if_false, hint);
    }

    #[inline]
    pub unsafe fn branch_bytecode_handler_reducer(
        this: *mut Self,
        condition: ConditionWithHint,
        if_true: *mut Block,
        if_false: *mut Block,
    ) {
        Self::branch_word32_bytecode_handler_reducer(this, condition.condition(), if_true, if_false, condition.hint());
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
    pub unsafe fn is_heap_number_map(this: *mut Self, value: V<Object>) -> V<Word32> {
        Self::tagged_equal(
            this,
            V::<MaybeObject>::from_v::<Object>(value),
            V::<MaybeObject>::from_v::<Map>(Self::heap_number_map_constant(this)),
        )
    }

    #[inline]
    pub unsafe fn is_undefined(this: *mut Self, value: V<Object>) -> V<Word32> {
        Self::tagged_equal(
            this,
            V::<MaybeObject>::from_v::<Object>(value),
            V::<MaybeObject>::from_v::<Undefined>(Self::undefined_constant(this)),
        )
    }

    #[inline]
    pub unsafe fn resolve_word32_assembler(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32> {
        if (*v).is_constant_2() {
            Self::word32_constant_number_builtins_reducer(this, ConstOrV::<Word32, u32>::constant_value(v))
        } else {
            (*v).value_2()
        }
    }

    #[inline]
    pub unsafe fn resolve_word64_assembler(this: *mut Self, v: *const ConstOrV<Word64, usize>) -> V<Word64> {
        if ConstOrV::<Word64, usize>::is_constant(v) {
            Self::word64_constant_number_builtins_reducer(this, ConstOrV::<Word64, usize>::constant_value(v))
        } else {
            ConstOrV::<Word64, usize>::value(v)
        }
    }

    #[inline]
    pub unsafe fn resolve_float32_assembler(
        this: *mut Self,
        v: *const ConstOrV<index::Float32, f32>,
    ) -> V<index::Float32> {
        if (*v).is_constant_2() {
            Self::float32_constant_f32_number_builtins_reducer(this, ConstOrV::<index::Float32, f32>::constant_value(v))
        } else {
            (*v).value_2()
        }
    }

    #[inline]
    pub unsafe fn resolve_float64_assembler(
        this: *mut Self,
        v: *const ConstOrV<index::Float64, f64>,
    ) -> V<index::Float64> {
        if ConstOrV::<index::Float64, f64>::is_constant(v) {
            Self::float64_constant_f64_number_builtins_reducer(this, ConstOrV::<index::Float64, f64>::constant_value(v))
        } else {
            ConstOrV::<index::Float64, f64>::value(v)
        }
    }

    #[inline]
    pub unsafe fn resolve_smi_assembler(this: *mut Self, v: *const ConstOrV<Smi, TaggedSmi>) -> V<Smi> {
        if ConstOrV::<Smi, TaggedSmi>::is_constant(v) {
            Self::smi_constant_number_builtins_reducer(this, ConstOrV::<Smi, TaggedSmi>::constant_value(v))
        } else {
            ConstOrV::<Smi, TaggedSmi>::value(v)
        }
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_allocate(
        this: *mut Self,
        args: V<Word64>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_allocate_word64(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_branch(
        this: *mut Self,
        args: V<Word32>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_branch_word32_2(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_call(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: ConstVector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_call_4(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
        EmitProjectionReducer::<Self>::reduce_catch_block_begin_assembler(rt::base_after::<AssemblerData, _, _>(
            Self::asm(this),
        ))
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_comment(this: *mut Self, args: *const i8) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_comment_4(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), args)
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_convert_untagged_to_js_primitive(
        this: *mut Self,
        args: V<Untagged>,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineLoweringReducer::<VariableReducer<EmitProjectionReducer<Self>>>::reduce_convert_untagged_to_js_primitive(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_float_is(
        this: *mut Self,
        args: V<Float>,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineLoweringReducer::<VariableReducer<EmitProjectionReducer<Self>>>::reduce_float_is(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_float_unary(
        this: *mut Self,
        args: V<index::Float64>,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineLoweringReducer::<VariableReducer<EmitProjectionReducer<Self>>>::reduce_float_unary(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Float>::from_v::<index::Float64>(args),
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
        UniformReducerAdapter::<Self>::reduce_frame_constant_4(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
        UniformReducerAdapter::<Self>::reduce_frame_state_4(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
        VariableReducer::<EmitProjectionReducer<Self>>::reduce_goto_5(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
        UniformReducerAdapter::<Self>::reduce_load_3(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
        args: V<Word32>,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_load_external_pointer_word32(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_load_root_register(this: *mut Self) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_load_root_register_4(rt::base_after::<AssemblerData, _, _>(Self::asm(
            this,
        )))
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_make_tuple(this: *mut Self, args: ConstVector<V<Any>>) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_make_tuple_any(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_overflow_checked_binop(
        this: *mut Self,
        args: V<Word32>,
        args_2: V<Word32>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_overflow_checked_binop_word32(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
        UniformReducerAdapter::<Self>::reduce_parameter_4(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
        UniformReducerAdapter::<Self>::reduce_pending_loop_phi_3(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
        RequiredOptimizationReducer::<EmitProjectionReducer<Self>>::reduce_phi_3(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
        UniformReducerAdapter::<Self>::reduce_store_3(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
        UniformReducerAdapter::<Self>::reduce_tagged_bitcast_op_index_2(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_tail_call(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: ConstVector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_tail_call_call_target(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
        UniformReducerAdapter::<Self>::reduce_unreachable_4(rt::base_after::<AssemblerData, _, _>(Self::asm(this)))
    }

    /// store_array_buffer_element and store_non_array_buffer_element should be called
    /// instead of StoreElement.
    #[inline]
    pub unsafe fn store_element(
        this: *mut Self,
        object: V<SeqTwoByteString>,
        access: *const ElementAccess,
        index: ConstOrV<Word64, usize>,
        value: V<Any>,
        is_array_buffer: bool,
        maybe_initializing_or_transitioning: bool,
    ) {
        let mut kind = LoadOpKind::aligned((*access).base_is_tagged);
        if is_array_buffer {
            kind = LoadOpKind::not_load_eliminable(&raw mut kind);
        }
        let rep = MemoryRepresentation::from_machine_type((*access).machine_type);
        Self::store_optional_op_index_assembler(
            this,
            object.base,
            OptionalOpIndex::from_op_index(Self::resolve_word64_assembler(this, &raw const index).base),
            value.base,
            kind,
            rep,
            (*access).write_barrier_kind,
            (*access).header_size,
            rep.size_in_bytes_log2(),
            maybe_initializing_or_transitioning,
            TRUSTED_POINTER_NULL_TAG,
        );
    }

    /// BranchAndBind should be called from GotoIf/GotoIfNot. It will insert a
    /// Branch, bind {to_bind} (which should correspond to the implicit new block
    /// following the GotoIf/GotoIfNot) and return a ConditionalGotoStatus
    /// representing whether the destinations of the Branch are reachable or not.
    #[inline]
    pub unsafe fn branch_and_bind_assembler(
        this: *mut Self,
        condition: V<Word32>,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
        to_bind: *mut Block,
    ) -> ConditionalGotoStatus {
        let other: *mut Block = if to_bind == if_true { if_false } else { if_true };
        let to_bind_last_pred = Block::last_predecessor(to_bind);
        let other_last_pred = Block::last_predecessor(other);
        Self::branch_word32_bytecode_handler_reducer(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
    pub current_operation_origin: V<AnyOrNone>,
    pub effect_handlers_for_next_call: Vector<EffectHandler>,
}

impl AssemblerBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        NumberBuiltinsReducer::destroy(rt::base_after::<AssemblerData, _, _>(this));
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        *(this as *mut AssemblerData) = AssemblerData::new(data, input_graph, output_graph, phase_zone);
        *rt::base_after::<AssemblerData, _, NumberBuiltinsReducer>(this) = rt::zeroed!(NumberBuiltinsReducer);
        NumberBuiltinsReducer::construct(rt::base_after::<AssemblerData, _, _>(this));
        (*this).current_block = std::ptr::null_mut::<Block>();
        (*this).current_catch_block = std::ptr::null_mut::<Block>();
        (*this).conceptually_in_a_block = false;
        (*this).current_operation_origin = V::<AnyOrNone>::invalid();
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
            GraphEmitter::<StackBottom<Self, List1_2>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1_2>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>::bind::<Self, List1_2>(
            rt::base_after::<AssemblerData, _, NumberBuiltinsReducer>(this)
                as *mut VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
            block,
        );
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
    pub unsafe fn current_operation_origin(this: *const Self) -> V<AnyOrNone> { (*this).current_operation_origin }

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
        let tuple_op = (*AssemblerOpInterfaceBytecodeHandlerReducer::matcher(
            (NumberBuiltinsReducer::asm(rt::base_after::<AssemblerData, _, _>(this)) as *const u8)
                .add(size_of::<AssemblerData>()) as *const AssemblerOpInterfaceBytecodeHandlerReducer,
        ))
        .try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(tuple));
        if !tuple_op.is_null() {
            return OperationT::<MakeTupleOp>::input_usize_4(
                tuple_op as *const OperationT<MakeTupleOp>,
                index as usize,
            );
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBytecodeHandlerReducer>::reduce_projection_any_3(
            rt::base_after::<AssemblerData, _, NumberBuiltinsReducer>(this)
                as *mut UniformReducerAdapter<AssemblerOpInterfaceBytecodeHandlerReducer>,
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
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(old_predecessor, Self::output_graph(this)));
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
            Operation::cast_mut::<GotoOp>(Block::last_operation_mut(new_predecessor, Self::output_graph(this)));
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
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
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
                    AssemblerOpInterfaceBytecodeHandlerReducer::catch_block_begin_bytecode_handler_reducer(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceBytecodeHandlerReducer::goto_builtins_reducer(
                        rt::base_after::<AssemblerData, _, _>(this),
                        destination,
                    );
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceBytecodeHandlerReducer::catch_block_begin_bytecode_handler_reducer(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceBytecodeHandlerReducer::goto_builtins_reducer(
                        rt::base_after::<AssemblerData, _, _>(this),
                        destination,
                    );
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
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
        AssemblerOpInterfaceBytecodeHandlerReducer::goto_builtins_reducer(
            rt::base_after::<AssemblerData, _, _>(this),
            destination,
        );
    }
}

impl CatchScopeImpl<AssemblerBytecodeHandlerReducer> {
    #[inline]
    pub unsafe fn new(assembler: *mut AssemblerBytecodeHandlerReducer, catch_block: *mut Block) -> Self {
        let this = Self { assembler, previous_catch_block: (*assembler).current_catch_block };
        (*this.assembler).current_catch_block = catch_block;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).assembler).current_catch_block = (*this).previous_catch_block; }
}

impl rt::Destroy for CatchScopeImpl<AssemblerBytecodeHandlerReducer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CatchScopeImpl<AssemblerBytecodeHandlerReducer>) {
        CatchScopeImpl::<AssemblerBytecodeHandlerReducer>::destroy(this)
    }
}
