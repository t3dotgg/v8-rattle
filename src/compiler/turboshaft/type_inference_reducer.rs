// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-inference-reducer.h

use std::ptr;
use crate::lib::algorithm::reverse;
use crate::lib::functional::{
    ConstructAvailableCollationsClosure, ConstructAvailableNumberingSystemsClosure,
    ConstructPrintTurboshaftGraphForTurbolizerClosure, __policy_func, __policy_func_4, __policy_storage, function_3,
    function_5, function_8,
};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::ostream::ostream;
use crate::lib::string::string;
use crate::lib::type_traits::{CallWithSeed, CallWithStream};
use crate::src::base::contextual::ContextualVariable;
use crate::src::base::logging::v8_fatal;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::LazyDeoptOnThrow;
use crate::src::base::template_meta_programming::list::List1;
use crate::src::base::vector::{ConstVector, vector_of};
use crate::src::baseline::baseline_compiler::Call;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::NameRef;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerAssertTypesReducer, AssemblerData, AssemblerOpInterfaceAssertTypesReducer,
    AssemblerOpInterfaceTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, EmitProjectionReducer,
    GraphEmitter, InputGraph, New, OutputGraph, OutputsRep, Reduce, ReducePhi, ReduceWith2Args, ReduceWith3Args,
    ReduceWith4Args, ReduceWith4ArgsWord32, ReduceWith5Args, ReduceWith6Args, ReduceWith7Args, ReduceWith8Args,
    ReduceWith9Args, ReduceWithArgs, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::assert_types_reducer::{AssertTypesReducer, ReduceInputGraph};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy, PhaseZone};
use crate::src::compiler::turboshaft::copying_phase::{Analyze, GraphZone, ModifiableInputGraph};
use crate::src::compiler::turboshaft::graph::{Block, Graph, PredecessorIterator};
use crate::src::compiler::turboshaft::index::{Any, Float, OpIndex, OptionalOpIndex, V, Word, Word32};
use crate::src::compiler::turboshaft::loop_unrolling_reducer::Bind;
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AllocateOp, AnyConvertExternOp, ArgumentsLengthOp, ArrayAtomicRMWOp, ArrayGetOp, ArrayLengthOp,
    ArraySetOp, AssertNotNullOp, AssumeMapOp, AtomicRMWOp, AtomicWord32PairOp, BigIntBinopOp, BigIntComparisonOp,
    BigIntUnaryOp, BitcastWord32PairToFloat64Op, BranchOp, ChangeOp, ChangeOrDeoptOp, CheckEqualsInternalizedStringOp,
    CheckHomomorphicOp, CheckMaglevTypeOp, CheckMapsOp, CheckTurboshaftTypeOfOp, CheckedClosureOp, CommentOp,
    CompareMapsOp, ComparisonOp, ComparisonOpKind, ConstantOp, ConstantOpKind, ConstantOpStorage,
    ConvertJSPrimitiveToObjectOp, ConvertJSPrimitiveToUntaggedOp, ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertOp,
    ConvertUntaggedToJSPrimitiveOp, ConvertWordToSmiOrDeoptOp, DeadOp, DebugBreakOp, DebugPrintOp, DeoptimizeIfOp,
    DeoptimizeOp, DoubleArrayMinMaxOp, EnsureWritableFastElementsOp, ExternConvertAnyOp, FindOrderedHashEntryOp,
    Float64SameValueOp, FloatBinopOp, FloatBinopOpKind, FloatIsOp, FloatUnaryOp, FrameConstantOp, FrameStateOp,
    GenericBinopOpKind, GetContinuationPreservedEmbedderDataOp, GlobalGetOp, GlobalSetOp, GotoOp, IsNullOp,
    IsRootConstantOp, JSStackCheckOp, LoadDataViewElementOp, LoadExternalPointerOp, LoadFieldByIndexOp, LoadMessageOp,
    LoadOp, LoadOpKind, LoadRootRegisterOp, LoadStackArgumentOp, LoadStackPointerOp, LoadTrustedPointerOp,
    LoadTypedElementOp, MajorGCForCompilerTestingOp, MakeTupleOp, MaybeGrowFastElementsOp, MemoryBarrierOp,
    MemoryCopyOp, MemoryFillOp, NewArgumentsElementsOp, NewArrayOp, NewConsStringOp, NullOp, ObjectIsNumericValueOp,
    ObjectIsOp, Operation, OperationT, OsrValueOp, OverflowCheckedBinopOp, OverflowCheckedBinopOpKind,
    OverflowCheckedUnaryOp, ParameterOp, PauseOp, PendingLoopPhiOp, PhiOp, PrepareForLoopOp, ProcessWasmArgumentOp,
    ProjectionOp, RetainOp, ReturnOp, RootConstantOp, RttCanonOp, RuntimeAbortOp, SameValueOp, SelectOp,
    SetContinuationPreservedEmbedderDataOp, SetStackPointerOp, ShiftOp, Simd128BinopOp, Simd128ConstantOp,
    Simd128ExtractLaneOp, Simd128LaneMemoryOp, Simd128LoadPairDeinterleaveOp, Simd128LoadTransformOp,
    Simd128MoveLaneOp, Simd128ReduceOp, Simd128ReplaceLaneOp, Simd128ShiftOp, Simd128ShuffleOp, Simd128SplatOp,
    Simd128TernaryOp, Simd128TestOp, Simd128UnaryOp, Simd256BinopOp, Simd256ConstantOp, Simd256Extract128LaneOp,
    Simd256LoadTransformOp, Simd256ShiftOp, Simd256ShufdOp, Simd256ShufpsOp, Simd256SplatOp, Simd256TernaryOp,
    Simd256UnaryOp, Simd256UnpackOp, SimdPack128To256Op, StackPointerGreaterThanOp, StackSlotOp, StaticAssertOp,
    StoreDataViewElementOp, StoreMessageOp, StoreOp, StoreTypedElementOp, StringAsWtf16Op, StringAtOp,
    StringComparisonOp, StringConcatOp, StringFromCodePointAtOp, StringIndexOfOp, StringLengthOp,
    StringOrOddballStrictEqualOp, StringPrepareForGetCodeUnitOp, StringSliceOp, StringSubstringOp, StructAtomicRMWOp,
    StructGetOp, StructSetOp, StructSetOpKind, SwitchOp, TaggedBitcastOp, TailCallOp, TransitionAndStoreArrayElementOp,
    TransitionElementsKindOp, TransitionElementsKindOrCheckMapOp, TrapIfOp, TruncateJSPrimitiveToUntaggedOp,
    TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TypedArrayLengthOp, UnreachableOp, WasmAllocateArrayOp,
    WasmAllocateStructOp, WasmFXArgBufferOp, WasmIncCoverageCounterOp, WasmRefFuncOp, WasmStackCheckOp, WasmTrapOp,
    WasmTypeAnnotationOp, WasmTypeCastOp, WasmTypeCheckOp, WeakCollectionGetOp, Word32PairBinopOp, Word64Add3Op,
    Word64AddSub128BinopOp, Word64MulWideOp, WordBinopDeoptOnOverflowOp, WordBinopOp, WordBinopOpKind, WordUnaryOp,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::{GrowingBlockSidetable, GrowingOpIndexSidetable, GrowingSidetable};
use crate::src::compiler::turboshaft::snapshot_table::{
    NoChangeCallback, NoKeyData, SnapshotTable, SnapshotTableKey, SnapshotTableSnapshot,
};
use crate::src::compiler::turboshaft::tracing::Tracing;
use crate::src::compiler::turboshaft::type_inference_analysis::TypeInferenceAnalysis;
use crate::src::compiler::turboshaft::typer::{BranchRefinements, Typer};
use crate::src::compiler::turboshaft::types::{TupleType, Type};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceAbortCSADcheckContinuation, ReduceAllocateContinuation, ReduceAnyConvertExternContinuation,
    ReduceArgumentsLengthContinuation, ReduceArrayAtomicRMWContinuation, ReduceArrayGetContinuation,
    ReduceArrayLengthContinuation, ReduceArraySetContinuation, ReduceAssertNotNullContinuation,
    ReduceAssumeMapContinuation, ReduceAtomicRMWContinuation, ReduceAtomicWord32PairContinuation,
    ReduceBigIntBinopContinuation, ReduceBigIntComparisonContinuation, ReduceBigIntUnaryContinuation,
    ReduceBitcastWord32PairToFloat64Continuation, ReduceBranchContinuation, ReduceCatchBlockBeginContinuation,
    ReduceChangeContinuation, ReduceChangeOrDeoptContinuation, ReduceCheckEqualsInternalizedStringContinuation,
    ReduceCheckHomomorphicContinuation, ReduceCheckMaglevTypeContinuation, ReduceCheckMapsContinuation,
    ReduceCheckTurboshaftTypeOfContinuation, ReduceCheckedClosureContinuation, ReduceCommentContinuation,
    ReduceCompareMapsContinuation, ReduceComparisonContinuation, ReduceConstantContinuation, ReduceConvertContinuation,
    ReduceConvertJSPrimitiveToObjectContinuation, ReduceConvertJSPrimitiveToUntaggedContinuation,
    ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation, ReduceConvertUntaggedToJSPrimitiveContinuation,
    ReduceConvertWordToSmiOrDeoptContinuation, ReduceDeadContinuation, ReduceDebugBreakContinuation,
    ReduceDebugPrintContinuation, ReduceDeoptimizeContinuation, ReduceDeoptimizeIfContinuation,
    ReduceDoubleArrayMinMaxContinuation, ReduceEnsureWritableFastElementsContinuation,
    ReduceExternConvertAnyContinuation, ReduceFindOrderedHashEntryContinuation, ReduceFloat64SameValueContinuation,
    ReduceFloatBinopContinuation, ReduceFloatIsContinuation, ReduceFloatUnaryContinuation,
    ReduceFrameConstantContinuation, ReduceFrameStateContinuation, ReduceGenericBinopContinuation,
    ReduceGetContinuationPreservedEmbedderDataContinuation, ReduceGlobalGetContinuation, ReduceGlobalSetContinuation,
    ReduceGotoContinuation, ReduceInputGraphOperation, ReduceIsNullContinuation, ReduceIsRootConstantContinuation,
    ReduceJSStackCheckContinuation, ReduceLoadContinuation, ReduceLoadDataViewElementContinuation,
    ReduceLoadDictionaryFieldContinuation, ReduceLoadExternalPointerContinuation, ReduceLoadFieldByIndexContinuation,
    ReduceLoadMessageContinuation, ReduceLoadRootRegisterContinuation, ReduceLoadStackArgumentContinuation,
    ReduceLoadStackPointerContinuation, ReduceLoadTrustedPointerContinuation, ReduceLoadTypedElementContinuation,
    ReduceMajorGCForCompilerTestingContinuation, ReduceMakeTupleContinuation, ReduceMaybeGrowFastElementsContinuation,
    ReduceMemoryBarrierContinuation, ReduceMemoryCopyContinuation, ReduceMemoryFillContinuation,
    ReduceNewArgumentsElementsContinuation, ReduceNewArrayContinuation, ReduceNewConsStringContinuation,
    ReduceNullContinuation, ReduceObjectIsContinuation, ReduceObjectIsNumericValueContinuation, ReduceOperation,
    ReduceOperationWith10Args, ReduceOperationWith11Args, ReduceOperationWith2Args, ReduceOperationWith3Args,
    ReduceOperationWith4Args, ReduceOperationWith5Args, ReduceOperationWith6Args, ReduceOperationWith7Args,
    ReduceOperationWith8Args, ReduceOperationWith9Args, ReduceOperationWithArgs, ReduceOperation_2,
    ReduceOsrValueContinuation, ReduceOverflowCheckedBinopContinuation, ReduceOverflowCheckedUnaryContinuation,
    ReduceParameterContinuation, ReducePauseContinuation, ReducePrepareForLoopContinuation,
    ReduceProcessWasmArgumentContinuation, ReduceRetainContinuation, ReduceReturnContinuation,
    ReduceRootConstantContinuation, ReduceRttCanonContinuation, ReduceRuntimeAbortContinuation,
    ReduceSameValueContinuation, ReduceSelectContinuation, ReduceSetContinuationPreservedEmbedderDataContinuation,
    ReduceSetStackPointerContinuation, ReduceShiftContinuation, ReduceSimd128BinopContinuation,
    ReduceSimd128ConstantContinuation, ReduceSimd128ExtractLaneContinuation, ReduceSimd128LaneMemoryContinuation,
    ReduceSimd128LoadPairDeinterleaveContinuation, ReduceSimd128LoadTransformContinuation,
    ReduceSimd128MoveLaneContinuation, ReduceSimd128ReduceContinuation, ReduceSimd128ReplaceLaneContinuation,
    ReduceSimd128ShiftContinuation, ReduceSimd128ShuffleContinuation, ReduceSimd128SplatContinuation,
    ReduceSimd128TernaryContinuation, ReduceSimd128TestContinuation, ReduceSimd128UnaryContinuation,
    ReduceSimd256BinopContinuation, ReduceSimd256ConstantContinuation, ReduceSimd256Extract128LaneContinuation,
    ReduceSimd256LoadTransformContinuation, ReduceSimd256ShiftContinuation, ReduceSimd256ShufdContinuation,
    ReduceSimd256ShufpsContinuation, ReduceSimd256SplatContinuation, ReduceSimd256TernaryContinuation,
    ReduceSimd256UnaryContinuation, ReduceSimd256UnpackContinuation, ReduceSimdPack128To256Continuation,
    ReduceStackPointerGreaterThanContinuation, ReduceStackSlotContinuation, ReduceStaticAssertContinuation,
    ReduceStore, ReduceStoreContinuation, ReduceStoreDataViewElementContinuation, ReduceStoreMessageContinuation,
    ReduceStoreTypedElementContinuation, ReduceStringAsWtf16Continuation, ReduceStringAtContinuation,
    ReduceStringComparisonContinuation, ReduceStringConcatContinuation, ReduceStringFromCodePointAtContinuation,
    ReduceStringIndexOfContinuation, ReduceStringLengthContinuation, ReduceStringLocaleCompareIntlContinuation,
    ReduceStringOrOddballStrictEqualContinuation, ReduceStringPrepareForGetCodeUnitContinuation,
    ReduceStringSliceContinuation, ReduceStringSubstringContinuation, ReduceStructAtomicRMWContinuation,
    ReduceStructGetContinuation, ReduceStructSet, ReduceStructSetContinuation, ReduceSwitchContinuation,
    ReduceTaggedBitcastContinuation, ReduceTailCallContinuation, ReduceTransitionAndStoreArrayElementContinuation,
    ReduceTransitionElementsKindContinuation, ReduceTransitionElementsKindOrCheckMapContinuation,
    ReduceTrapIfContinuation, ReduceTruncateJSPrimitiveToUntaggedContinuation,
    ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation, ReduceTryChangeContinuation,
    ReduceTypedArrayLengthContinuation, ReduceUnreachableContinuation, ReduceWasmAllocateArrayContinuation,
    ReduceWasmAllocateStructContinuation, ReduceWasmFXArgBufferContinuation, ReduceWasmIncCoverageCounterContinuation,
    ReduceWasmRefFuncContinuation, ReduceWasmStackCheckContinuation, ReduceWasmTrapContinuation,
    ReduceWasmTypeAnnotationContinuation, ReduceWasmTypeCastContinuation, ReduceWasmTypeCheckContinuation,
    ReduceWeakCollectionGetContinuation, ReduceWord32PairBinopContinuation, ReduceWord64Add3Continuation,
    ReduceWord64AddSub128BinopContinuation, ReduceWord64MulWideContinuation, ReduceWordBinopContinuation,
    ReduceWordBinopDeoptOnOverflowContinuation, ReduceWordUnaryContinuation, UniformReducerAdapter,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::{ReducePendingLoopPhi, RemoveLast, ValueNumberingReducer};
use crate::src::compiler::wasm_compiler_definitions::CheckForNull;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::objects::objects::Object;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::wasm::struct_types::StructType;
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::zone::zone_containers::ZoneVector;

#[inline(always)]
pub unsafe fn can_be_typed<Op: Copy>(operation: *const Op) -> bool
where
    Op: OutputsRep,
{
    <Op as OutputsRep>::outputs_rep(operation).size() > 0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInferenceReducerArgs {
    pub input_graph_typing: InputGraphTyping,
    pub output_graph_typing: OutputGraphTyping,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InputGraphTyping {
    /// Do not compute types for the input graph.
    None,
    /// Run a complete fixpoint analysis on the input graph.
    Precise,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OutputGraphTyping {
    /// Do not compute types for the output graph.
    None,
    /// Reuse types of the input graph where
    /// possible.
    PreserveFromInputGraph,
    /// Reuse types of the input graph and compute types
    /// for new nodes and more precise types where
    /// possible.
    RefineFromInputGraph,
}

impl TypeInferenceReducerArgs {
    #[inline]
    pub unsafe fn new(input_graph_typing: InputGraphTyping, output_graph_typing: OutputGraphTyping) -> Self {
        Self { input_graph_typing, output_graph_typing }
    }
}

/// TypeInferenceReducer is the central component to infer types for Turboshaft
/// graphs. It comes with different options for how the input and output graph
/// should be typed:
///
/// - InputGraphTyping::kNone: No types are computed for the input graph.
/// - InputGraphTyping::Precise: We run a full fixpoint analysis on the input
/// graph to infer the most precise types possible (see TypeInferenceAnalysis).
///
/// - OutputGraphTyping::kNone: No types will be set for the output graph.
/// - OutputGraphTyping::PreserveFromInputGraph: Types from the input graph will
/// be preserved for the output graph. Where this is not possible (e.g. new
/// operations introduced during lowering), the output operation will be untyped.
/// - OutputGraphTyping::RefineFromInputGraph: Types from the input graph will
/// be used where they provide additional precision (e.g loop phis). For new
/// operations, the reducer reruns the typer to make sure that the output graph
/// is fully typed.
///
/// NOTE: The TypeInferenceReducer has to be the last reducer in the stack!
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInferenceReducer<Next> {
    pub base: UniformReducerAdapter<Next>,
    pub args: TypeInferenceReducerArgs,
    pub input_graph_types: GrowingOpIndexSidetable<Type>,
    pub output_graph_types: *mut GrowingOpIndexSidetable<Type>,
    pub table: SnapshotTable<Type>,
    pub current_block: *const Block,
    pub op_to_key_mapping: GrowingOpIndexSidetable<optional<SnapshotTableKey<Type, NoKeyData>>>,
    pub block_to_snapshot_mapping: GrowingBlockSidetable<optional<SnapshotTableSnapshot<Type>>>,
    /// {predecessors} is used during merging, but we use an instance variable for
    /// it, in order to save memory and not reallocate it for each merge.
    pub predecessors: ZoneVector<SnapshotTableSnapshot<Type>>,
    pub analyzer: TypeInferenceAnalysis,
}

impl<Next: Copy> TypeInferenceReducer<Next> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: Destroy,
    {
        TypeInferenceAnalysis::destroy(&raw mut (*this).analyzer);
        SnapshotTable::destroy::<16, 16>(&raw mut (*this).table);
        UniformReducerAdapter::<Next>::destroy(this as *mut UniformReducerAdapter<Next>);
    }

    #[inline]
    pub unsafe fn construct<T: Copy>(this: *mut Self)
    where
        Next: Construct<(), (), (), (), (), (), (), (), (), ()>,
        T: GraphZone + InputGraph + OutputGraph + PhaseZone + ModifiableInputGraph,
        Self: Asm<T>,
    {
        UniformReducerAdapter::<Next>::construct::<(), (), (), (), (), (), ()>(
            this as *mut UniformReducerAdapter<Next>,
        );
        (*this).args = *ContextualVariable::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::get();
        (*this).input_graph_types = GrowingOpIndexSidetable::new(
            <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            <T as InputGraph>::input_graph(<Self as Asm<T>>::asm(this)),
        );
        (*this).output_graph_types =
            Graph::operation_types_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        SnapshotTable::construct(&raw mut (*this).table, <T as PhaseZone>::phase_zone(<Self as Asm<T>>::asm(this)));
        (*this).current_block = ptr::null();
        (*this).op_to_key_mapping = GrowingOpIndexSidetable::new(
            <T as PhaseZone>::phase_zone(<Self as Asm<T>>::asm(this)),
            <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
        );
        (*this).block_to_snapshot_mapping = GrowingBlockSidetable::with_size(
            Graph::block_count(<T as InputGraph>::input_graph(<Self as Asm<T>>::asm(this))) as usize,
            optional::<SnapshotTableSnapshot<Type>>::from_nullopt_t(NULLOPT),
            <T as PhaseZone>::phase_zone(<Self as Asm<T>>::asm(this)),
        );
        (*this).predecessors = ZoneVector::new(<T as PhaseZone>::phase_zone(<Self as Asm<T>>::asm(this)));
        TypeInferenceAnalysis::construct(
            &raw mut (*this).analyzer,
            <T as ModifiableInputGraph>::modifiable_input_graph(<Self as Asm<T>>::asm(this)),
            <T as PhaseZone>::phase_zone(<Self as Asm<T>>::asm(this)),
        );
        // It is not reasonable to try to reuse input graph types if there are none.
        // DCHECK_IMPLIES(args.output_graph_typing == Args::OutputGraphTyping::PreserveFromInputGraph,
        //     args.input_graph_typing != Args::InputGraphTyping::kNone);
    }

    #[inline]
    pub unsafe fn analyze<T: Copy>(this: *mut Self)
    where
        T: InputGraph,
        Self: Asm<T>,
        __policy_func_4: ConstructPrintTurboshaftGraphForTurbolizerClosure<AnalyzeClosure<Next>>,
    {
        if matches!((*this).args.input_graph_typing, InputGraphTyping::Precise) {
            {
                let mut t = rt::room!(GrowingOpIndexSidetable<Type>);
                TypeInferenceAnalysis::run(&raw mut t, &raw mut (*this).analyzer);
                GrowingOpIndexSidetable::<Type>::assign_move(&raw mut (*this).input_graph_types, &raw mut t);
            }
            {
                rt::temp!(t, function_8<*mut ostream, *const Graph, *mut OpIndex>);
                Tracing::print_per_operation_data(
                    ContextualVariable::<Tracing, Tracing>::get(),
                    c"Types".as_ptr(),
                    <T as InputGraph>::input_graph(<Self as Asm<T>>::asm(this)),
                    {
                        <function_8<*mut ostream, *const Graph, *mut OpIndex>>::construct::<AnalyzeClosure<Next>>(
                            t.p(),
                            AnalyzeClosure::<Next> { this_: this },
                        );
                        t.live()
                    },
                );
            }
        }
    }

    #[inline]
    pub unsafe fn get_input_graph_type(this: *mut Self, ig_index: OpIndex) -> Type {
        *GrowingOpIndexSidetable::index_mut(&raw mut (*this).input_graph_types, ig_index)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_arg<Continuation: Copy, Ts0: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: Ts0,
    ) -> OpIndex
    where
        Continuation: New<Next> + ReduceWithArgs<Ts0, OpIndex, U, V, (), (), (), ()>,
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
    {
        let index = <Continuation as ReduceWithArgs<Ts0, OpIndex, U, V, (), (), (), ()>>::reduce(
            <Continuation as New<Next>>::new(this as *mut Next),
            args,
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_with_3_args<
        Continuation: Copy,
        Ts0: Copy,
        Ts1: Copy,
        Ts2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
    >(
        this: *mut Self,
        args: Ts0,
        args_2: Ts1,
        args_3: Ts2,
    ) -> OpIndex
    where
        Continuation: New<Next> + ReduceWith3Args<Ts0, Ts1, Ts2, OpIndex, T, U, (), X, (), ()>,
        W: OutputGraph + GraphZone,
        Self: Asm<W>,
    {
        let index = <Continuation as ReduceWith3Args<Ts0, Ts1, Ts2, OpIndex, T, U, (), X, (), ()>>::reduce(
            <Continuation as New<Next>>::new(this as *mut Next),
            args,
            args_2,
            args_3,
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<W as OutputGraph>::output_graph(<Self as Asm<W>>::asm(this)), index) as *const Operation;
        if can_be_typed(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <W as OutputGraph>::output_graph(<Self as Asm<W>>::asm(this)),
                    index,
                )),
                <W as GraphZone>::graph_zone(<Self as Asm<W>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args<Continuation: Copy, Ts0: Copy, Ts1: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: Ts0,
        args_2: Ts1,
    ) -> OpIndex
    where
        Continuation: New<Next> + ReduceWith2Args<Ts0, Ts1, OpIndex, T, U, (), (), (), ()>,
        V: OutputGraph + GraphZone,
        Self: Asm<V>,
    {
        let index = <Continuation as ReduceWith2Args<Ts0, Ts1, OpIndex, T, U, (), (), (), ()>>::reduce(
            <Continuation as New<Next>>::new(this as *mut Next),
            args,
            args_2,
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<V as OutputGraph>::output_graph(<Self as Asm<V>>::asm(this)), index) as *const Operation;
        if can_be_typed(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <V as OutputGraph>::output_graph(<Self as Asm<V>>::asm(this)),
                    index,
                )),
                <V as GraphZone>::graph_zone(<Self as Asm<V>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_op_index<
        Continuation: Copy,
        Ts1: Copy,
        Ts2: Copy,
        Ts3: Copy,
        Ts4: Copy,
        Ts5: Copy,
        Ts6: Copy,
        Ts7: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
    >(
        this: *mut Self,
        args: OpIndex,
        args_2: Ts1,
        args_3: Ts2,
        args_4: Ts3,
        args_5: Ts4,
        args_6: Ts5,
        args_7: Ts6,
        args_8: Ts7,
    ) -> OpIndex
    where
        Continuation: New<Next> + ReduceWith8Args<OpIndex, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, U, V, (), (), (), ()>,
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
    {
        let index = <Continuation as ReduceWith8Args<
            OpIndex,
            Ts1,
            Ts2,
            Ts3,
            Ts4,
            Ts5,
            Ts6,
            Ts7,
            U,
            V,
            (),
            (),
            (),
            (),
        >>::reduce(
            <Continuation as New<Next>>::new(this as *mut Next),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_4<
        Continuation: Copy,
        Ts0: Copy,
        Ts2: Copy,
        Ts3: Copy,
        Ts4: Copy,
        Ts5: Copy,
        T: Copy,
        U: Copy,
    >(
        this: *mut Self,
        args: Ts0,
        args_2: OpIndex,
        args_3: Ts2,
        args_4: Ts3,
        args_5: Ts4,
        args_6: Ts5,
    ) -> OpIndex
    where
        Continuation: New<Next> + ReduceWith6Args<Ts0, OpIndex, Ts2, Ts3, Ts4, Ts5, OpIndex, U, (), (), (), (), ()>,
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
    {
        let index = <Continuation as ReduceWith6Args<
            Ts0,
            OpIndex,
            Ts2,
            Ts3,
            Ts4,
            Ts5,
            OpIndex,
            U,
            (),
            (),
            (),
            (),
            (),
        >>::reduce(
            <Continuation as New<Next>>::new(this as *mut Next), args, args_2, args_3, args_4, args_5, args_6
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_with_4_args<
        Continuation: Copy,
        Ts0: Copy,
        Ts1: Copy,
        Ts2: Copy,
        Ts3: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
    >(
        this: *mut Self,
        args: Ts0,
        args_2: Ts1,
        args_3: Ts2,
        args_4: Ts3,
    ) -> OpIndex
    where
        Continuation: New<Next> + ReduceWith4Args<Ts0, Ts1, Ts2, Ts3, OpIndex, U, V, (), (), (), 0, ()>,
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
    {
        let index = <Continuation as ReduceWith4Args<Ts0, Ts1, Ts2, Ts3, OpIndex, U, V, (), (), (), 0, ()>>::reduce(
            <Continuation as New<Next>>::new(this as *mut Next),
            args,
            args_2,
            args_3,
            args_4,
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_2<
        Continuation: Copy,
        Ts2: Copy,
        Ts3: Copy,
        Ts4: Copy,
        Ts5: Copy,
        Ts6: Copy,
        Ts7: Copy,
        Ts8: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Ts2,
        args_4: Ts3,
        args_5: Ts4,
        args_6: Ts5,
        args_7: Ts6,
        args_8: Ts7,
        args_9: Ts8,
    ) -> OpIndex
    where
        Continuation: New<Next>
            + ReduceWith9Args<OpIndex, OpIndex, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8, T, U, (), (), (), W, X, Y, Y, ()>,
        V: OutputGraph + GraphZone,
        Self: Asm<V>,
    {
        let index = <Continuation as ReduceWith9Args<
            OpIndex,
            OpIndex,
            Ts2,
            Ts3,
            Ts4,
            Ts5,
            Ts6,
            Ts7,
            Ts8,
            T,
            U,
            (),
            (),
            (),
            W,
            X,
            Y,
            Y,
            (),
        >>::reduce(
            <Continuation as New<Next>>::new(this as *mut Next),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<V as OutputGraph>::output_graph(<Self as Asm<V>>::asm(this)), index) as *const Operation;
        if can_be_typed(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <V as OutputGraph>::output_graph(<Self as Asm<V>>::asm(this)),
                    index,
                )),
                <V as GraphZone>::graph_zone(<Self as Asm<V>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_catch_block_begin<T: Copy>(this: *mut Self) -> OpIndex
    where
        ReduceCatchBlockBeginContinuation<Next>: Reduce<V<Object>, (), (), (), (), ()>,
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
    {
        let index = <ReduceCatchBlockBeginContinuation<Next> as Reduce<V<Object>, (), (), (), (), ()>>::reduce(
            ReduceCatchBlockBeginContinuation::new(this as *mut Next),
        )
        .base;
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_with_5_args_2<
        Continuation: Copy,
        Ts0: Copy,
        Ts1: Copy,
        Ts2: Copy,
        Ts3: Copy,
        Ts4: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
    >(
        this: *mut Self,
        args: Ts0,
        args_2: Ts1,
        args_3: Ts2,
        args_4: Ts3,
        args_5: Ts4,
    ) -> OpIndex
    where
        Continuation: New<Next> + ReduceWith5Args<Ts0, Ts1, Ts2, Ts3, Ts4, OpIndex, T, U, (), W, (), ()>,
        V: OutputGraph + GraphZone,
        Self: Asm<V>,
    {
        let index = <Continuation as ReduceWith5Args<Ts0, Ts1, Ts2, Ts3, Ts4, OpIndex, T, U, (), W, (), ()>>::reduce(
            <Continuation as New<Next>>::new(this as *mut Next),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<V as OutputGraph>::output_graph(<Self as Asm<V>>::asm(this)), index) as *const Operation;
        if can_be_typed(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <V as OutputGraph>::output_graph(<Self as Asm<V>>::asm(this)),
                    index,
                )),
                <V as GraphZone>::graph_zone(<Self as Asm<V>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_3<
        Continuation: Copy,
        Ts1: Copy,
        Ts2: Copy,
        Ts3: Copy,
        Ts4: Copy,
        Ts5: Copy,
        Ts6: Copy,
        T: Copy,
        U: Copy,
    >(
        this: *mut Self,
        args: OpIndex,
        args_2: Ts1,
        args_3: Ts2,
        args_4: Ts3,
        args_5: Ts4,
        args_6: Ts5,
        args_7: Ts6,
    ) -> OpIndex
    where
        Continuation: New<Next> + ReduceWith7Args<OpIndex, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, OpIndex, (), (), (), T, ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = <Continuation as ReduceWith7Args<
            OpIndex,
            Ts1,
            Ts2,
            Ts3,
            Ts4,
            Ts5,
            Ts6,
            OpIndex,
            (),
            (),
            (),
            T,
            (),
        >>::reduce(
            <Continuation as New<Next>>::new(this as *mut Next),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation<Continuation: Copy, T: Copy, U: Copy, V: Copy>(this: *mut Self) -> OpIndex
    where
        Continuation: New<Next> + Reduce<OpIndex, T, (), V, (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = <Continuation as Reduce<OpIndex, T, (), V, (), ()>>::reduce(<Continuation as New<Next>>::new(
            this as *mut Next,
        ));
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_atomic_memory_order<T: Copy, U: Copy, V: Copy, W: Copy>(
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
    ) -> OpIndex
    where
        T: ReduceStore<U, W, (), (), (), (), (), (), (), (), ()>,
        V: OutputGraph + GraphZone,
        Self: Asm<V>,
    {
        let index = ReduceStoreContinuation::new(this as *mut Next).reduce::<T, U, W, (), (), (), (), (), (), (), ()>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<V as OutputGraph>::output_graph(<Self as Asm<V>>::asm(this)), index) as *const Operation;
        if can_be_typed(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <V as OutputGraph>::output_graph(<Self as Asm<V>>::asm(this)),
                    index,
                )),
                <V as GraphZone>::graph_zone(<Self as Asm<V>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_check_for_null<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: *const StructType,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: optional<u8>,
        args_9: WriteBarrierKind,
        args_10: StructSetOpKind,
    ) -> OpIndex
    where
        T: ReduceStructSet<OpIndex, OpIndex, OptionalOpIndex, U, (), (), (), (), (), (), W, ()>,
        V: OutputGraph + GraphZone,
        Self: Asm<V>,
    {
        let index = ReduceStructSetContinuation::new(this as *mut Next)
            .reduce::<_, _, _, T, U, (), (), (), (), (), (), W, ()>(
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
            );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<V as OutputGraph>::output_graph(<Self as Asm<V>>::asm(this)), index) as *const Operation;
        if can_be_typed(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <V as OutputGraph>::output_graph(<Self as Asm<V>>::asm(this)),
                    index,
                )),
                <V as GraphZone>::graph_zone(<Self as Asm<V>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation<
        Op: Copy,
        Continuation: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Op,
    ) -> OpIndex
    where
        Continuation: ReduceInputGraph<Op, T, T2_2, V, W, X, Y, Z, T2> + New<Next>,
        Op: OutputsRep,
        Self: GetType + RefineTypeFromInputGraph,
    {
        let og_index = <Continuation as ReduceInputGraph<Op, T, T2_2, V, W, X, Y, Z, T2>>::reduce_input_graph(
            &mut <Continuation as New<Next>>::new(this as *mut Next),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = <Self as GetType>::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                <Self as RefineTypeFromInputGraph>::refine_type_from_input_graph(
                    this,
                    og_index,
                    &raw const og_type,
                    &raw const ig_type,
                );
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn bind<T: Copy>(this: *mut Self, new_block: *mut Block)
    where
        T: GraphZone + OutputGraph,
        Self: Asm<T>,
        __policy_func<unsafe fn(*const __policy_storage, *mut OpIndex) -> Type>:
            ConstructAvailableNumberingSystemsClosure<TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next>>,
        __policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)>:
            ConstructAvailableCollationsClosure<TypeInferenceReducerRefineTypesAfterBranchClosure<Next>>,
    {
        // Seal the current block first.
        // DCHECK_NULL(current_block);
        if !SnapshotTable::is_sealed(&raw mut (*this).table) {
            // If we bind a new block while the previous one is still unsealed, we
            // finalize it.
            // DCHECK_NOT_NULL(current_block);
            // DCHECK(current_block->index().valid());
            let a = <SnapshotTable<Type>>::seal(&raw mut (*this).table);
            optional::assign_value(
                GrowingSidetable::index(
                    &raw mut (*this).block_to_snapshot_mapping.base,
                    Block::index((*this).current_block),
                ),
                a,
            );
            (*this).current_block = ptr::null();
        }
        // Collect the snapshots of all predecessors.
        ZoneVector::clear(&raw mut (*this).predecessors);
        let range = Block::predecessors_iterable(new_block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot =
                *GrowingSidetable::index(&raw mut (*this).block_to_snapshot_mapping.base, Block::index(pred));
            // DCHECK(pred_snapshot.has_value());
            ZoneVector::push_back_copy(&raw mut (*this).predecessors, optional::value_mut(&raw mut pred_snapshot));
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse(
            ZoneVector::begin_mut(&raw mut (*this).predecessors),
            ZoneVector::end_mut(&raw mut (*this).predecessors),
        );
        // Start a new snapshot for this block by merging information from
        // predecessors.
        {
            let merge_types = move |_: SnapshotTableKey<Type, NoKeyData>, predecessors: ConstVector<Type>| -> Type {
                // DCHECK_GT(predecessors.size(), 0);
                let mut result_type = *predecessors.index(0);
                for i in 1..predecessors.size() {
                    result_type = Type::least_upper_bound(
                        &raw const result_type,
                        predecessors.index(i),
                        <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
                    );
                }
                result_type
            };
            SnapshotTable::start_new_snapshot_closure_no_change_callback(
                &raw mut (*this).table,
                vector_of(&raw mut (*this).predecessors).to_vector(),
                merge_types,
                &NoChangeCallback { _empty: 0 },
            );
        }
        // Check if the predecessor is a branch that allows us to refine a few
        // types.
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::RefineFromInputGraph) {
            if Block::predecessor_count(new_block) == 1 {
                let predecessor = Block::last_predecessor(new_block);
                let terminator = Block::last_operation_mut(
                    predecessor,
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                ) as *const Operation;
                let branch = Operation::try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>(terminator);
                if !branch.is_null() {
                    // DCHECK(branch->if_true == new_block || branch->if_false == new_block);
                    Self::refine_types_after_branch::<T>(this, branch, new_block, (*branch).if_true == new_block);
                }
            }
        }
        (*this).current_block = new_block;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn refine_types_after_branch<T: Copy>(
        this: *mut Self,
        branch: *const BranchOp,
        mut new_block: *mut Block,
        mut then_branch: bool,
    ) where
        __policy_func<unsafe fn(*const __policy_storage, *mut OpIndex) -> Type>:
            ConstructAvailableNumberingSystemsClosure<TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next>>,
        __policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)>:
            ConstructAvailableCollationsClosure<TypeInferenceReducerRefineTypesAfterBranchClosure<Next>>,
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
    {
        rt::local!(refinements, BranchRefinements);
        {
            rt::temp!(t, function_3<*mut OpIndex, Type>);
            rt::temp!(t_2, function_5<*const __policy_storage, *mut OpIndex, *const Type>);
            function_3::<*mut OpIndex, Type>::construct_2::<TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next>>(
                t.p(),
                TypeInferenceReducerRefineTypesAfterBranchClosure_2::<Next> { this_: this },
            );
            BranchRefinements::construct(refinements, t.live(), {
                function_5::<*const __policy_storage, *mut OpIndex, *const Type>::construct::<
                    TypeInferenceReducerRefineTypesAfterBranchClosure<Next>,
                >(
                    t_2.p(),
                    TypeInferenceReducerRefineTypesAfterBranchClosure::<Next> {
                        this_: this,
                        new_block: &raw mut new_block,
                        then_branch: &raw mut then_branch,
                    },
                );
                t_2.live()
            });
        }
        let _refinements = rt::guard(refinements);
        // Inspect branch condition.
        let condition = Graph::get_mut(
            <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
            BranchOp::condition(branch).base,
        ) as *const Operation;
        BranchRefinements::refine_types(
            refinements,
            condition,
            then_branch,
            <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
        );
    }

    #[inline]
    pub unsafe fn refine_operation_type(
        this: *mut Self,
        new_block: *mut Block,
        op: OpIndex,
        type_: *const Type,
        case_for_tracing: i8,
    ) {
        // DCHECK(op.valid());
        // DCHECK(!type.is_invalid());
        let mut key_opt = *GrowingOpIndexSidetable::index_mut(&raw mut (*this).op_to_key_mapping, op);
        // We might not have a key for this value, because we are running in a mode
        // where we don't type all operations.
        if key_opt.base.base.base.base.base.has_value() {
            <SnapshotTable<Type>>::set_type(&raw mut (*this).table, *optional::deref_mut(&raw mut key_opt), *type_);
            // TODO(nicohartmann@): One could push the refined type deeper into the
            // operations.
        }
    }

    #[inline]
    pub unsafe fn get_type_or_invalid(this: *mut Self, index: OpIndex) -> Type {
        let mut key = *GrowingOpIndexSidetable::index_mut(&raw mut (*this).op_to_key_mapping, index);
        if key.to_bool() {
            return *<SnapshotTable<Type>>::get(&raw const (*this).table, *optional::deref_mut(&raw mut key));
        }
        Type::invalid()
    }

    #[inline]
    pub unsafe fn get_tuple_type<T: Copy>(this: *mut Self, tuple: *const MakeTupleOp) -> Type
    where
        Self: GetType + Asm<T>,
        T: GraphZone,
    {
        rt::object!(SmallVector<Type, 4>, tuple_types = <SmallVector<Type, 4>>::construct::<{ INLINE_SIZE_4 }>());
        let range = OperationT::inputs(tuple as *const OperationT<MakeTupleOp>);
        for input in rt::values(range.begin(), range.end()) {
            SmallVector::push_back(tuple_types, <Self as GetType>::get_type(this, input));
        }
        TupleType::tuple(vector_of(tuple_types), <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this))).base
    }

    #[inline]
    pub unsafe fn set_type(
        this: *mut Self,
        index: OpIndex,
        result_type: *const Type,
        is_fallback_for_unsupported_operation: bool,
    ) {
        // DCHECK(!result_type.is_invalid());
        let mut key_opt = *GrowingOpIndexSidetable::index_mut(&raw mut (*this).op_to_key_mapping, index);
        if key_opt.to_bool() {
            <SnapshotTable<Type>>::set_type(
                &raw mut (*this).table,
                *optional::deref_mut(&raw mut key_opt),
                *result_type,
            );
            // DCHECK(result_type.IsSubtypeOf(output_graph_types[index]));
            let to = GrowingOpIndexSidetable::index_mut((*this).output_graph_types, index);
            *to = *result_type;
        // DCHECK(!output_graph_types[index].is_invalid());
        } else {
            let key = SnapshotTable::new_key_2::<16>(&raw mut (*this).table, Type::none());
            optional::assign_value(GrowingOpIndexSidetable::index_mut(&raw mut (*this).op_to_key_mapping, index), key);
            <SnapshotTable<Type>>::set_type(&raw mut (*this).table, key, *result_type);
            let to = GrowingOpIndexSidetable::index_mut((*this).output_graph_types, index);
            *to = *result_type;
        }
        if is_fallback_for_unsupported_operation {
            // TODO(nicohartmann@): Remove the fallback case once all operations are
            // supported.
        }
    }

    #[inline]
    pub unsafe fn needs_typing(this: *const Self, index: OpIndex) -> bool {
        index.valid() && matches!((*this).args.output_graph_typing, OutputGraphTyping::RefineFromInputGraph)
    }
}

impl<Next: Copy> Destroy for TypeInferenceReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TypeInferenceReducer::<Next>::destroy(this) }
}

impl TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerAssertTypesReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerAssertTypesReducer
    }

    #[inline]
    pub unsafe fn reduce_operation_assembler_stack_bottom(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOpKind,
        args_6: LazyDeoptOnThrow,
    ) -> OpIndex {
        let index = ReduceGenericBinopContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer).reduce::<V<Any>, ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, _>(args, args_2, args_3, args_4, args_5, args_6).base;
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), index) as *const Operation;
        if can_be_typed(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerAssertTypesReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_assembler(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        let index = ReduceGotoContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer).reduce::<ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, _, _>(args, args_2).base;
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), index) as *const Operation;
        if can_be_typed(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerAssertTypesReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_feedback_source(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: LazyDeoptOnThrow,
    ) -> OpIndex {
        let index = ReduceLoadDictionaryFieldContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer).reduce::<_, _, _, _, V<Any>, ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, _, _, _>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9).base;
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), index) as *const Operation;
        if can_be_typed(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerAssertTypesReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_lazy_deopt_on_throw(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: LazyDeoptOnThrow,
    ) -> OpIndex {
        let index = ReduceStringLocaleCompareIntlContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer).reduce::<_, _, _, _, _, V<Any>, ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, _, _, _, _>(args, args_2, args_3, args_4, args_5, args_6, args_7).base;
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), index) as *const Operation;
        if can_be_typed(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerAssertTypesReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_abort_csa_dcheck_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AbortCSADcheckOp,
    ) -> OpIndex {
        let og_index =
            ReduceAbortCSADcheckContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceAbortCSADcheckContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_allocate_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AllocateOp,
    ) -> OpIndex {
        let og_index =
            ReduceAllocateContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceAllocateContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_any_convert_extern_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AnyConvertExternOp,
    ) -> OpIndex {
        let og_index =
            ReduceAnyConvertExternContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceAnyConvertExternContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_arguments_length_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArgumentsLengthOp,
    ) -> OpIndex {
        let og_index = ReduceArgumentsLengthContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_arguments_length_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceArgumentsLengthContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_atomic_rmw_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayAtomicRMWOp,
    ) -> OpIndex {
        let og_index =
            ReduceArrayAtomicRMWContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceArrayAtomicRMWContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_get_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayGetOp,
    ) -> OpIndex {
        let og_index =
            ReduceArrayGetContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceArrayGetContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_length_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayLengthOp,
    ) -> OpIndex {
        let og_index =
            ReduceArrayLengthContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceArrayLengthContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_set_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArraySetOp,
    ) -> OpIndex {
        let og_index =
            ReduceArraySetContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceArraySetContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assert_not_null_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AssertNotNullOp,
    ) -> OpIndex {
        let og_index =
            ReduceAssertNotNullContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceAssertNotNullContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assume_map_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AssumeMapOp,
    ) -> OpIndex {
        let og_index =
            ReduceAssumeMapContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceAssumeMapContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_atomic_rmw_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AtomicRMWOp,
    ) -> OpIndex {
        let og_index = ReduceAtomicRMWContinuation::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            AssemblerAssertTypesReducer,
        >(
            &mut ReduceAtomicRMWContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_atomic_word32_pair_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AtomicWord32PairOp,
    ) -> OpIndex {
        let og_index = ReduceAtomicWord32PairContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_atomic_word32_pair_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceAtomicWord32PairContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bigint_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntBinopOp,
    ) -> OpIndex {
        let og_index =
            ReduceBigIntBinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_bigint_binop_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceBigIntBinopContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bigint_comparison_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntComparisonOp,
    ) -> OpIndex {
        let og_index = ReduceBigIntComparisonContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_bigint_comparison_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceBigIntComparisonContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bigint_unary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntUnaryOp,
    ) -> OpIndex {
        let og_index =
            ReduceBigIntUnaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_bigint_unary_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceBigIntUnaryContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bitcast_word32_pair_to_float64_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BitcastWord32PairToFloat64Op,
    ) -> OpIndex {
        let og_index = ReduceBitcastWord32PairToFloat64Continuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, AssemblerAssertTypesReducer>(&mut ReduceBitcastWord32PairToFloat64Continuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_branch_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BranchOp,
    ) -> OpIndex {
        let og_index = ReduceBranchContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            (),
        >(
            &mut ReduceBranchContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_change_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex {
        let og_index = ReduceChangeContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            (),
            (),
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            AssemblerAssertTypesReducer,
        >(
            &mut ReduceChangeContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_change_or_deopt_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOrDeoptOp,
    ) -> OpIndex {
        let og_index =
            ReduceChangeOrDeoptContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceChangeOrDeoptContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_equals_internalized_string_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckEqualsInternalizedStringOp,
    ) -> OpIndex {
        let og_index = ReduceCheckEqualsInternalizedStringContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_check_equals_internalized_string_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceCheckEqualsInternalizedStringContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_homomorphic_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckHomomorphicOp,
    ) -> OpIndex {
        let og_index = ReduceCheckHomomorphicContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_check_homomorphic_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer>(&mut ReduceCheckHomomorphicContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_maglev_type_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckMaglevTypeOp,
    ) -> OpIndex {
        let og_index = ReduceCheckMaglevTypeContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_check_maglev_type_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceCheckMaglevTypeContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_maps_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckMapsOp,
    ) -> OpIndex {
        let og_index =
            ReduceCheckMapsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_check_maps_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceCheckMapsContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_turboshaft_type_of_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckTurboshaftTypeOfOp,
    ) -> OpIndex {
        let og_index = ReduceCheckTurboshaftTypeOfContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, ()>(&mut ReduceCheckTurboshaftTypeOfContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_checked_closure_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckedClosureOp,
    ) -> OpIndex {
        let og_index = ReduceCheckedClosureContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_checked_closure_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceCheckedClosureContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_comment_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CommentOp,
    ) -> OpIndex {
        let og_index = ReduceCommentContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(
            &mut ReduceCommentContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_compare_maps_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CompareMapsOp,
    ) -> OpIndex {
        let og_index =
            ReduceCompareMapsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_compare_maps_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceCompareMapsContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_comparison_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ComparisonOp,
    ) -> OpIndex {
        let og_index =
            ReduceComparisonContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index_2::<
                AssertTypesReducer,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            >(
                &mut ReduceComparisonContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_constant_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConstantOp,
    ) -> OpIndex {
        let og_index =
            ReduceConstantContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                (),
                (),
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceConstantContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_js_primitive_to_object_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToObjectOp,
    ) -> OpIndex {
        let og_index = ReduceConvertJSPrimitiveToObjectContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_convert_js_primitive_to_object_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceConvertJSPrimitiveToObjectContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_js_primitive_to_untagged_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        let og_index = ReduceConvertJSPrimitiveToUntaggedContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_convert_js_primitive_to_untagged_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceConvertJSPrimitiveToUntaggedContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_js_primitive_to_untagged_or_deopt_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToUntaggedOrDeoptOp,
    ) -> OpIndex {
        let og_index = ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_convert_js_primitive_to_untagged_or_deopt_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertOp,
    ) -> OpIndex {
        let og_index = ReduceConvertContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            (),
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(
            &mut ReduceConvertContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_untagged_to_js_primitive_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertUntaggedToJSPrimitiveOp,
    ) -> OpIndex {
        let og_index = ReduceConvertUntaggedToJSPrimitiveContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_convert_untagged_to_js_primitive_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceConvertUntaggedToJSPrimitiveContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_word_to_smi_or_deopt_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertWordToSmiOrDeoptOp,
    ) -> OpIndex {
        let og_index = ReduceConvertWordToSmiOrDeoptContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_convert_word_to_smi_or_deopt_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceConvertWordToSmiOrDeoptContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_dead_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeadOp,
    ) -> OpIndex {
        let og_index = ReduceDeadContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            (),
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(
            &mut ReduceDeadContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_debug_break_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DebugBreakOp,
    ) -> OpIndex {
        let og_index =
            ReduceDebugBreakContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceDebugBreakContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_debug_print_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DebugPrintOp,
    ) -> OpIndex {
        let og_index =
            ReduceDebugPrintContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceDebugPrintContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_deoptimize_if_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeoptimizeIfOp,
    ) -> OpIndex {
        let og_index =
            ReduceDeoptimizeIfContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceDeoptimizeIfContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_deoptimize_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeoptimizeOp,
    ) -> OpIndex {
        let og_index =
            ReduceDeoptimizeContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceDeoptimizeContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_double_array_min_max_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DoubleArrayMinMaxOp,
    ) -> OpIndex {
        let og_index = ReduceDoubleArrayMinMaxContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_double_array_min_max_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceDoubleArrayMinMaxContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_ensure_writable_fast_elements_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const EnsureWritableFastElementsOp,
    ) -> OpIndex {
        let og_index = ReduceEnsureWritableFastElementsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_ensure_writable_fast_elements_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceEnsureWritableFastElementsContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_extern_convert_any_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ExternConvertAnyOp,
    ) -> OpIndex {
        let og_index =
            ReduceExternConvertAnyContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceExternConvertAnyContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_find_ordered_hash_entry_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FindOrderedHashEntryOp,
    ) -> OpIndex {
        let og_index = ReduceFindOrderedHashEntryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_find_ordered_hash_entry_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceFindOrderedHashEntryContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float64_same_value_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Float64SameValueOp,
    ) -> OpIndex {
        let og_index = ReduceFloat64SameValueContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_float64_same_value_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceFloat64SameValueContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatBinopOp,
    ) -> OpIndex {
        let og_index =
            ReduceFloatBinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_float_binop_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                (),
            >(
                &mut ReduceFloatBinopContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float_is_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatIsOp,
    ) -> OpIndex {
        let og_index =
            ReduceFloatIsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_float_is_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceFloatIsContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float_unary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatUnaryOp,
    ) -> OpIndex {
        let og_index =
            ReduceFloatUnaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceFloatUnaryContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_frame_constant_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FrameConstantOp,
    ) -> OpIndex {
        let og_index =
            ReduceFrameConstantContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceFrameConstantContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_frame_state_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FrameStateOp,
    ) -> OpIndex {
        let og_index =
            ReduceFrameStateContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceFrameStateContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_get_continuation_preserved_embedder_data_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        let og_index = ReduceGetContinuationPreservedEmbedderDataContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_get_continuation_preserved_embedder_data_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceGetContinuationPreservedEmbedderDataContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_global_get_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GlobalGetOp,
    ) -> OpIndex {
        let og_index =
            ReduceGlobalGetContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceGlobalGetContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_global_set_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GlobalSetOp,
    ) -> OpIndex {
        let og_index =
            ReduceGlobalSetContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceGlobalSetContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_goto_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        let og_index = ReduceGotoContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            (),
        >(
            &mut ReduceGotoContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_is_null_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const IsNullOp,
    ) -> OpIndex {
        let og_index = ReduceIsNullContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(
            &mut ReduceIsNullContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_is_root_constant_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const IsRootConstantOp,
    ) -> OpIndex {
        let og_index =
            ReduceIsRootConstantContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceIsRootConstantContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_js_stack_check_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const JSStackCheckOp,
    ) -> OpIndex {
        let og_index =
            ReduceJSStackCheckContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceJSStackCheckContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_data_view_element_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadDataViewElementOp,
    ) -> OpIndex {
        let og_index = ReduceLoadDataViewElementContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_load_data_view_element_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceLoadDataViewElementContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_external_pointer_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadExternalPointerOp,
    ) -> OpIndex {
        let og_index = ReduceLoadExternalPointerContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceLoadExternalPointerContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_field_by_index_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadFieldByIndexOp,
    ) -> OpIndex {
        let og_index = ReduceLoadFieldByIndexContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_load_field_by_index_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceLoadFieldByIndexContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_message_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadMessageOp,
    ) -> OpIndex {
        let og_index =
            ReduceLoadMessageContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_load_message_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceLoadMessageContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        let og_index = ReduceLoadContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            AssemblerAssertTypesReducer,
        >(
            &mut ReduceLoadContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_root_register_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadRootRegisterOp,
    ) -> OpIndex {
        let og_index =
            ReduceLoadRootRegisterContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceLoadRootRegisterContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_stack_argument_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadStackArgumentOp,
    ) -> OpIndex {
        let og_index = ReduceLoadStackArgumentContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_load_stack_argument_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceLoadStackArgumentContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_stack_pointer_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadStackPointerOp,
    ) -> OpIndex {
        let og_index =
            ReduceLoadStackPointerContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceLoadStackPointerContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_trusted_pointer_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadTrustedPointerOp,
    ) -> OpIndex {
        let og_index =
            ReduceLoadTrustedPointerContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceLoadTrustedPointerContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_typed_element_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadTypedElementOp,
    ) -> OpIndex {
        let og_index = ReduceLoadTypedElementContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_load_typed_element_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceLoadTypedElementContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_major_gc_for_compiler_testing_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex {
        let og_index = ReduceMajorGCForCompilerTestingContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceMajorGCForCompilerTestingContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_make_tuple_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MakeTupleOp,
    ) -> OpIndex {
        let og_index =
            ReduceMakeTupleContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceMakeTupleContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_maybe_grow_fast_elements_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MaybeGrowFastElementsOp,
    ) -> OpIndex {
        let og_index = ReduceMaybeGrowFastElementsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_maybe_grow_fast_elements_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer>(&mut ReduceMaybeGrowFastElementsContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_memory_barrier_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryBarrierOp,
    ) -> OpIndex {
        let og_index =
            ReduceMemoryBarrierContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceMemoryBarrierContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_memory_copy_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryCopyOp,
    ) -> OpIndex {
        let og_index =
            ReduceMemoryCopyContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceMemoryCopyContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_memory_fill_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryFillOp,
    ) -> OpIndex {
        let og_index =
            ReduceMemoryFillContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceMemoryFillContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_new_arguments_elements_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewArgumentsElementsOp,
    ) -> OpIndex {
        let og_index = ReduceNewArgumentsElementsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_new_arguments_elements_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceNewArgumentsElementsContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_new_array_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewArrayOp,
    ) -> OpIndex {
        let og_index =
            ReduceNewArrayContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_new_array_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceNewArrayContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_new_cons_string_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewConsStringOp,
    ) -> OpIndex {
        let og_index = ReduceNewConsStringContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_new_cons_string_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceNewConsStringContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_null_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NullOp,
    ) -> OpIndex {
        let og_index = ReduceNullContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(
            &mut ReduceNullContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_object_is_numeric_value_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ObjectIsNumericValueOp,
    ) -> OpIndex {
        let og_index = ReduceObjectIsNumericValueContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_object_is_numeric_value_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceObjectIsNumericValueContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_object_is_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ObjectIsOp,
    ) -> OpIndex {
        let og_index = ReduceObjectIsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_2::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            (),
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(
            &mut ReduceObjectIsContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_osr_value_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OsrValueOp,
    ) -> OpIndex {
        let og_index =
            ReduceOsrValueContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceOsrValueContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_overflow_checked_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OverflowCheckedBinopOp,
    ) -> OpIndex {
        let og_index = ReduceOverflowCheckedBinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, ()>(&mut ReduceOverflowCheckedBinopContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_overflow_checked_unary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OverflowCheckedUnaryOp,
    ) -> OpIndex {
        let og_index = ReduceOverflowCheckedUnaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceOverflowCheckedUnaryContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_parameter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        let og_index =
            ReduceParameterContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_parameter_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                (),
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceParameterContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_pause_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PauseOp,
    ) -> OpIndex {
        let og_index = ReducePauseContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            (),
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(
            &mut ReducePauseContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_prepare_for_loop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PrepareForLoopOp,
    ) -> OpIndex {
        let og_index =
            ReducePrepareForLoopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReducePrepareForLoopContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_process_wasm_argument_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ProcessWasmArgumentOp,
    ) -> OpIndex {
        let og_index = ReduceProcessWasmArgumentContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_process_wasm_argument_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceProcessWasmArgumentContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_retain_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RetainOp,
    ) -> OpIndex {
        let og_index = ReduceRetainContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(
            &mut ReduceRetainContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_return_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ReturnOp,
    ) -> OpIndex {
        let og_index = ReduceReturnContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(
            &mut ReduceReturnContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_root_constant_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RootConstantOp,
    ) -> OpIndex {
        let og_index =
            ReduceRootConstantContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceRootConstantContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_rtt_canon_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RttCanonOp,
    ) -> OpIndex {
        let og_index =
            ReduceRttCanonContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceRttCanonContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_runtime_abort_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RuntimeAbortOp,
    ) -> OpIndex {
        let og_index = ReduceRuntimeAbortContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_runtime_abort_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceRuntimeAbortContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_same_value_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SameValueOp,
    ) -> OpIndex {
        let og_index =
            ReduceSameValueContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_same_value_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceSameValueContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_select_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SelectOp,
    ) -> OpIndex {
        let og_index = ReduceSelectContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(
            &mut ReduceSelectContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_set_continuation_preserved_embedder_data_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        let og_index = ReduceSetContinuationPreservedEmbedderDataContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_set_continuation_preserved_embedder_data_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceSetContinuationPreservedEmbedderDataContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_set_stack_pointer_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SetStackPointerOp,
    ) -> OpIndex {
        let og_index =
            ReduceSetStackPointerContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSetStackPointerContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_shift_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ShiftOp,
    ) -> OpIndex {
        let og_index = ReduceShiftContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(
            &mut ReduceShiftContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128BinopOp,
    ) -> OpIndex {
        let og_index = ReduceSimd128BinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_simd128_binop_op::<AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, AssemblerAssertTypesReducer>(&mut ReduceSimd128BinopContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_constant_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ConstantOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128ConstantContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceSimd128ConstantContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_extract_lane_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ExtractLaneOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128ExtractLaneContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceSimd128ExtractLaneContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_lane_memory_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LaneMemoryOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128LaneMemoryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd128LaneMemoryContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_load_pair_deinterleave_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadPairDeinterleaveOp,
    ) -> OpIndex {
        let og_index = ReduceSimd128LoadPairDeinterleaveContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceSimd128LoadPairDeinterleaveContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        let og_index = ReduceSimd128LoadTransformContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, AssemblerAssertTypesReducer>(&mut ReduceSimd128LoadTransformContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_move_lane_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128MoveLaneOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128MoveLaneContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceSimd128MoveLaneContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_reduce_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ReduceOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128ReduceContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceSimd128ReduceContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_replace_lane_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ReplaceLaneOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128ReplaceLaneContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd128ReplaceLaneContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_shift_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ShiftOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128ShiftContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceSimd128ShiftContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_shuffle_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ShuffleOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128ShuffleContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd128ShuffleContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_splat_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128SplatOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128SplatContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceSimd128SplatContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_ternary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128TernaryOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128TernaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd128TernaryContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_test_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128TestOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128TestContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceSimd128TestContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_unary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128UnaryOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128UnaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceSimd128UnaryContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256BinopOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd256BinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceSimd256BinopContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_constant_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ConstantOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd256ConstantContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd256ConstantContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_extract128_lane_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256Extract128LaneOp,
    ) -> OpIndex {
        let og_index = ReduceSimd256Extract128LaneContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, AssemblerAssertTypesReducer>(&mut ReduceSimd256Extract128LaneContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        let og_index = ReduceSimd256LoadTransformContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, AssemblerAssertTypesReducer>(&mut ReduceSimd256LoadTransformContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_shift_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShiftOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd256ShiftContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceSimd256ShiftContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_shufd_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShufdOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd256ShufdContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceSimd256ShufdContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_shufps_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShufpsOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd256ShufpsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceSimd256ShufpsContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_splat_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256SplatOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd256SplatContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceSimd256SplatContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_ternary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256TernaryOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd256TernaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd256TernaryContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_unary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256UnaryOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd256UnaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceSimd256UnaryContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_unpack_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256UnpackOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd256UnpackContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceSimd256UnpackContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd_pack128_to256_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SimdPack128To256Op,
    ) -> OpIndex {
        let og_index =
            ReduceSimdPack128To256Continuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceSimdPack128To256Continuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_stack_pointer_greater_than_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StackPointerGreaterThanOp,
    ) -> OpIndex {
        let og_index = ReduceStackPointerGreaterThanContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, AssemblerAssertTypesReducer>(&mut ReduceStackPointerGreaterThanContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_stack_slot_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StackSlotOp,
    ) -> OpIndex {
        let og_index =
            ReduceStackSlotContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceStackSlotContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_static_assert_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StaticAssertOp,
    ) -> OpIndex {
        let og_index =
            ReduceStaticAssertContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceStaticAssertContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_data_view_element_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreDataViewElementOp,
    ) -> OpIndex {
        let og_index = ReduceStoreDataViewElementContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_store_data_view_element_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceStoreDataViewElementContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_message_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreMessageOp,
    ) -> OpIndex {
        let og_index = ReduceStoreMessageContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_store_message_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceStoreMessageContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex {
        let og_index = ReduceStoreContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_store_op::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
        >(
            &mut ReduceStoreContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_typed_element_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreTypedElementOp,
    ) -> OpIndex {
        let og_index = ReduceStoreTypedElementContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_store_typed_element_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceStoreTypedElementContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_as_wtf16_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringAsWtf16Op,
    ) -> OpIndex {
        let og_index =
            ReduceStringAsWtf16Continuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceStringAsWtf16Continuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_at_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringAtOp,
    ) -> OpIndex {
        let og_index =
            ReduceStringAtContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_string_at_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceStringAtContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_comparison_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringComparisonOp,
    ) -> OpIndex {
        let og_index = ReduceStringComparisonContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_string_comparison_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceStringComparisonContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_concat_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringConcatOp,
    ) -> OpIndex {
        let og_index = ReduceStringConcatContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_string_concat_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceStringConcatContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_from_code_point_at_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringFromCodePointAtOp,
    ) -> OpIndex {
        let og_index = ReduceStringFromCodePointAtContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_string_from_code_point_at_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceStringFromCodePointAtContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_index_of_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringIndexOfOp,
    ) -> OpIndex {
        let og_index = ReduceStringIndexOfContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_string_index_of_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceStringIndexOfContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_length_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringLengthOp,
    ) -> OpIndex {
        let og_index = ReduceStringLengthContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_string_length_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceStringLengthContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_or_oddball_strict_equal_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringOrOddballStrictEqualOp,
    ) -> OpIndex {
        let og_index = ReduceStringOrOddballStrictEqualContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_string_or_oddball_strict_equal_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceStringOrOddballStrictEqualContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_prepare_for_get_code_unit_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringPrepareForGetCodeUnitOp,
    ) -> OpIndex {
        let og_index = ReduceStringPrepareForGetCodeUnitContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceStringPrepareForGetCodeUnitContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_slice_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringSliceOp,
    ) -> OpIndex {
        let og_index =
            ReduceStringSliceContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_string_slice_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceStringSliceContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_substring_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringSubstringOp,
    ) -> OpIndex {
        let og_index = ReduceStringSubstringContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_string_substring_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceStringSubstringContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_struct_atomic_rmw_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructAtomicRMWOp,
    ) -> OpIndex {
        let og_index = ReduceStructAtomicRMWContinuation::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            AssemblerAssertTypesReducer,
        >(
            &mut ReduceStructAtomicRMWContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_struct_get_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructGetOp,
    ) -> OpIndex {
        let og_index =
            ReduceStructGetContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceStructGetContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_struct_set_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructSetOp,
    ) -> OpIndex {
        let og_index = ReduceStructSetContinuation::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            AssemblerAssertTypesReducer,
            AssemblerAssertTypesReducer,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
        >(
            &mut ReduceStructSetContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_switch_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SwitchOp,
    ) -> OpIndex {
        let og_index = ReduceSwitchContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            (),
        >(
            &mut ReduceSwitchContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_tagged_bitcast_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TaggedBitcastOp,
    ) -> OpIndex {
        let og_index =
            ReduceTaggedBitcastContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceTaggedBitcastContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_tail_call_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TailCallOp,
    ) -> OpIndex {
        let og_index =
            ReduceTailCallContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceTailCallContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_transition_and_store_array_element_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionAndStoreArrayElementOp,
    ) -> OpIndex {
        let og_index = ReduceTransitionAndStoreArrayElementContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_transition_and_store_array_element_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceTransitionAndStoreArrayElementContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_transition_elements_kind_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionElementsKindOp,
    ) -> OpIndex {
        let og_index = ReduceTransitionElementsKindContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_transition_elements_kind_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceTransitionElementsKindContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_transition_elements_kind_or_check_map_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionElementsKindOrCheckMapOp,
    ) -> OpIndex {
        let og_index = ReduceTransitionElementsKindOrCheckMapContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_transition_elements_kind_or_check_map_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceTransitionElementsKindOrCheckMapContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_trap_if_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TrapIfOp,
    ) -> OpIndex {
        let og_index =
            ReduceTrapIfContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_trap_if_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceTrapIfContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_truncate_js_primitive_to_untagged_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TruncateJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        let og_index = ReduceTruncateJSPrimitiveToUntaggedContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceTruncateJSPrimitiveToUntaggedContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_truncate_js_primitive_to_word32_or_deopt_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TruncateJSPrimitiveToWord32OrDeoptOp,
    ) -> OpIndex {
        let og_index = ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_try_change_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TryChangeOp,
    ) -> OpIndex {
        let og_index =
            ReduceTryChangeContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceTryChangeContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_typed_array_length_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TypedArrayLengthOp,
    ) -> OpIndex {
        let og_index = ReduceTypedArrayLengthContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_typed_array_length_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceTypedArrayLengthContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_unreachable_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const UnreachableOp,
    ) -> OpIndex {
        let og_index =
            ReduceUnreachableContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                (),
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceUnreachableContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_allocate_array_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmAllocateArrayOp,
    ) -> OpIndex {
        let og_index =
            ReduceWasmAllocateArrayContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceWasmAllocateArrayContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_allocate_struct_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmAllocateStructOp,
    ) -> OpIndex {
        let og_index =
            ReduceWasmAllocateStructContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceWasmAllocateStructContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_fx_arg_buffer_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmFXArgBufferOp,
    ) -> OpIndex {
        let og_index =
            ReduceWasmFXArgBufferContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceWasmFXArgBufferContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_inc_coverage_counter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmIncCoverageCounterOp,
    ) -> OpIndex {
        let og_index = ReduceWasmIncCoverageCounterContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_wasm_inc_coverage_counter_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceWasmIncCoverageCounterContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_ref_func_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmRefFuncOp,
    ) -> OpIndex {
        let og_index =
            ReduceWasmRefFuncContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceWasmRefFuncContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_stack_check_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmStackCheckOp,
    ) -> OpIndex {
        let og_index =
            ReduceWasmStackCheckContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceWasmStackCheckContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_trap_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTrapOp,
    ) -> OpIndex {
        let og_index =
            ReduceWasmTrapContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_wasm_trap_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceWasmTrapContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_type_annotation_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeAnnotationOp,
    ) -> OpIndex {
        let og_index =
            ReduceWasmTypeAnnotationContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceWasmTypeAnnotationContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_type_cast_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeCastOp,
    ) -> OpIndex {
        let og_index =
            ReduceWasmTypeCastContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceWasmTypeCastContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_type_check_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeCheckOp,
    ) -> OpIndex {
        let og_index =
            ReduceWasmTypeCheckContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceWasmTypeCheckContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_weak_collection_get_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WeakCollectionGetOp,
    ) -> OpIndex {
        let og_index = ReduceWeakCollectionGetContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_weak_collection_get_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceWeakCollectionGetContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word32_pair_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word32PairBinopOp,
    ) -> OpIndex {
        let og_index =
            ReduceWord32PairBinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceWord32PairBinopContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        let og_index =
            ReduceWord64Add3Continuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceWord64Add3Continuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add_sub128_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        let og_index = ReduceWord64AddSub128BinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, (), AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, AssemblerAssertTypesReducer>(&mut ReduceWord64AddSub128BinopContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_mul_wide_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64MulWideOp,
    ) -> OpIndex {
        let og_index =
            ReduceWord64MulWideContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceWord64MulWideContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_binop_deopt_on_overflow_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopDeoptOnOverflowOp,
    ) -> OpIndex {
        let og_index = ReduceWordBinopDeoptOnOverflowContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer>(&mut ReduceWordBinopDeoptOnOverflowContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex {
        let og_index =
            ReduceWordBinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index_2::<
                AssertTypesReducer,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            >(
                &mut ReduceWordBinopContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_unary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordUnaryOp,
    ) -> OpIndex {
        let og_index =
            ReduceWordUnaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                (),
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceWordUnaryContinuation::new(this as *mut AssemblerOpInterfaceAssertTypesReducer),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        // DCHECK_IMPLIES(args.input_graph_typing != Args::InputGraphTyping::kNone, !ig_type.is_invalid());
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_pending_loop_phi(this: *mut Self, first: OpIndex, rep: RegisterRepresentation) -> OpIndex {
        let index =
            ReducerBase::reduce_pending_loop_phi_2::<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(
                this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>,
                first,
                rep,
            );
        if !Self::needs_typing(this, index) {
            return index;
        }
        // There is not much we can do for pending loop phis, because we don't know
        // the type of the backedge yet, so we have to assume maximal type. If we
        // run with a typed input graph, we can refine this type using the input
        // graph's type (see ReduceInputGraphOperation).
        Self::set_type(this, index, &Typer::type_for_representation(rep), false);
        index
    }

    #[inline]
    pub unsafe fn reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        let index = ReducerBase::reduce_phi_2::<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(
            this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>,
            inputs,
            rep,
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let mut type_ = Type::none();
        for input in rt::values(inputs.begin(), inputs.end()) {
            type_ = Type::least_upper_bound(
                &raw const type_,
                &Self::get_type(this, input),
                AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
            );
        }
        Self::set_type(this, index, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_constant(this: *mut Self, kind: ConstantOpKind, value: ConstantOpStorage) -> OpIndex {
        let index = GraphEmitter::reduce_constant_2::<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(
            this as *mut GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            kind,
            value,
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let type_ = Typer::type_constant(kind, value);
        Self::set_type(this, index, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_comparison(
        this: *mut Self,
        left: V<Any>,
        right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<Word32> {
        let index =
            GraphEmitter::reduce_comparison_2::<_, _, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(
                this as *mut GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                left,
                right,
                kind,
                rep,
            );
        if !Self::needs_typing(this, index) {
            return V::from_op_index(index);
        }
        let type_ = Typer::type_comparison(
            &Self::get_type(this, left.base),
            &Self::get_type(this, right.base),
            rep,
            kind,
            AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
        );
        Self::set_type(this, index, &raw const type_, false);
        V::from_op_index(index)
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, input: V<Any>, idx: u16, rep: RegisterRepresentation) -> V<Any> {
        let index = V::<Any>::from_op_index(GraphEmitter::reduce_projection_args::<
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
        >(
            this as *mut GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            input,
            idx,
            rep,
        ));
        if !Self::needs_typing(this, index.base) {
            return index;
        }
        let type_ = Typer::type_projection(&Self::get_type(this, input.base), idx);
        Self::set_type(this, index.base, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        this: *mut Self,
        left: V<Word>,
        right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        let index = V::<Word>::from_op_index(GraphEmitter::reduce_word_binop_args::<
            _,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
        >(
            this as *mut GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            left,
            right,
            kind,
            rep,
        ));
        if !Self::needs_typing(this, index.base) {
            return index;
        }
        let type_ = Typer::type_word_binop(
            Self::get_type(this, left.base),
            Self::get_type(this, right.base),
            kind,
            rep,
            AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
        );
        Self::set_type(this, index.base, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop(
        this: *mut Self,
        left: V<Word>,
        right: V<Word>,
        kind: OverflowCheckedBinopOpKind,
        rep: WordRepresentation,
    ) -> OpIndex {
        let index =
            GraphEmitter::reduce_overflow_checked_binop_args::<
                _,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                this as *mut GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, left, right, kind, rep
            );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let type_ = Typer::type_overflow_checked_binop(
            &Self::get_type(this, left.base),
            &Self::get_type(this, right.base),
            kind,
            rep,
            AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
        );
        Self::set_type(this, index, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_float_binop(
        this: *mut Self,
        left: V<Float>,
        right: V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        let index = V::<Float>::from_op_index(GraphEmitter::reduce_float_binop_args::<
            _,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
        >(
            this as *mut GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            left,
            right,
            kind,
            rep,
        ));
        if !Self::needs_typing(this, index.base) {
            return index;
        }
        let type_ = Typer::type_float_binop(
            Self::get_type(this, left.base),
            Self::get_type(this, right.base),
            kind,
            rep,
            AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
        );
        Self::set_type(this, index.base, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_check_turboshaft_type_of(
        this: *mut Self,
        input: OpIndex,
        rep: RegisterRepresentation,
        type_: Type,
        successful: bool,
    ) -> OpIndex {
        let input_type = Self::get_type(this, input);
        if Type::is_subtype_of(&raw const input_type, &raw const type_) {
            let index =
                GraphEmitter::reduce_check_turboshaft_type_of::<
                    GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                >(
                    this as *mut GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, input, rep, type_, true
                );
            return index;
        }
        if successful {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                v8_fatal(
                    c"Checking type %s of operation %d:%s failed after it passed in a previous phase".as_ptr(),
                    rt::va!(
                        string::c_str_i8({
                            Type::to_string(t.p(), &raw const type_);
                            t.live()
                        }),
                        input.id(),
                        string::c_str_i8({
                            Operation::to_string(
                                t_2.p(),
                                Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), input),
                            );
                            t_2.live()
                        })
                    ),
                )
            }
        }
        let index = GraphEmitter::reduce_check_turboshaft_type_of::<
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
        >(
            this as *mut GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            input,
            rep,
            type_,
            successful,
        );
        index
    }

    #[inline]
    pub unsafe fn remove_last(this: *mut Self, index_of_last_operation: OpIndex) {
        if (*GrowingOpIndexSidetable::index_mut(&raw mut (*this).op_to_key_mapping, index_of_last_operation)).to_bool()
        {
            let a = NULLOPT;
            optional::assign(
                GrowingOpIndexSidetable::index_mut(&raw mut (*this).op_to_key_mapping, index_of_last_operation),
                a,
            );
            *GrowingOpIndexSidetable::index_mut((*this).output_graph_types, index_of_last_operation) = Type::invalid();
        }
        ReducerBase::remove_last(
            this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>,
            index_of_last_operation,
        );
    }

    #[inline]
    pub unsafe fn refine_type_from_input_graph(
        this: *mut Self,
        index: OpIndex,
        og_type: *const Type,
        ig_type: *const Type,
    ) {
        // Refinement should happen when we just lowered the corresponding
        // operation, so we should be at the point where the operation is defined
        // (e.g. not in a refinement after a branch). So the current block must
        // contain the operation.
        // DCHECK(!ig_type.is_invalid());
        Self::refine_operation_type(
            this,
            AssemblerAssertTypesReducer::current_block(Self::asm(this)),
            index,
            ig_type,
            b'I' as i8,
        );
    }

    #[inline]
    pub unsafe fn get_type(this: *mut Self, index: OpIndex) -> Type {
        let type_ = Self::get_type_or_invalid(this, index);
        if Type::is_invalid(&raw const type_) {
            let op =
                Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), index) as *const Operation;
            if Operation::is::<{ OperationT::<MakeTupleOp>::OPCODE as u8 }>(op) {
                return Self::get_tuple_type::<AssemblerAssertTypesReducer>(this, Operation::cast::<MakeTupleOp>(op));
            } else {
                return Typer::type_for_representation_vector(
                    Operation::outputs_rep(op),
                    AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
                );
            }
        }
        type_
    }
}

impl TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerTypedOptimizationsReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerTypedOptimizationsReducer
    }

    #[inline]
    pub unsafe fn reduce_pending_loop_phi(this: *mut Self, first: OpIndex, rep: RegisterRepresentation) -> OpIndex {
        let index =
            UniformReducerAdapter::reduce_pending_loop_phi::<
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                AssemblerTypedOptimizationsReducer,
                PendingLoopPhiOp,
                (),
                (),
                (),
            >(this as *mut UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, first, rep);
        if !Self::needs_typing(this, index) {
            return index;
        }
        // There is not much we can do for pending loop phis, because we don't know
        // the type of the backedge yet, so we have to assume maximal type. If we
        // run with a typed input graph, we can refine this type using the input
        // graph's type (see ReduceInputGraphOperation).
        Self::set_type(this, index, &Typer::type_for_representation(rep), false);
        index
    }

    #[inline]
    pub unsafe fn reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        let index = UniformReducerAdapter::reduce_phi::<
            EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            AssemblerTypedOptimizationsReducer,
            PhiOp,
            (),
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, inputs, rep
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let mut type_ = Type::none();
        for input in rt::values(inputs.begin(), inputs.end()) {
            type_ = Type::least_upper_bound(
                &raw const type_,
                &Self::get_type(this, input),
                AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
            );
        }
        Self::set_type(this, index, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_constant(this: *mut Self, kind: ConstantOpKind, value: ConstantOpStorage) -> OpIndex {
        let index = UniformReducerAdapter::reduce_constant::<
            _,
            EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            AssemblerTypedOptimizationsReducer,
            ConstantOp,
            (),
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, kind, value
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let type_ = Typer::type_constant(kind, value);
        Self::set_type(this, index, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_comparison(
        this: *mut Self,
        left: V<Any>,
        right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<Word32> {
        let index = UniformReducerAdapter::reduce_comparison::<
            _,
            _,
            EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            AssemblerTypedOptimizationsReducer,
            ComparisonOp,
            (),
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>,
            left,
            right,
            kind,
            rep,
        );
        if !Self::needs_typing(this, index) {
            return V::from_op_index(index);
        }
        let type_ = Typer::type_comparison(
            &Self::get_type(this, left.base),
            &Self::get_type(this, right.base),
            rep,
            kind,
            AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
        );
        Self::set_type(this, index, &raw const type_, false);
        V::from_op_index(index)
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, input: V<Any>, idx: u16, rep: RegisterRepresentation) -> V<Any> {
        let index = V::<Any>::from_op_index(UniformReducerAdapter::reduce_projection::<
            _,
            EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            AssemblerTypedOptimizationsReducer,
            ProjectionOp,
            (),
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>,
            input,
            idx,
            rep,
        ));
        if !Self::needs_typing(this, index.base) {
            return index;
        }
        let type_ = Typer::type_projection(&Self::get_type(this, input.base), idx);
        Self::set_type(this, index.base, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        this: *mut Self,
        left: V<Word>,
        right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        let index = V::<Word>::from_op_index(UniformReducerAdapter::reduce_word_binop::<
            _,
            EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            AssemblerTypedOptimizationsReducer,
            WordBinopOp,
            (),
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>,
            left,
            right,
            kind,
            rep,
        ));
        if !Self::needs_typing(this, index.base) {
            return index;
        }
        let type_ = Typer::type_word_binop(
            Self::get_type(this, left.base),
            Self::get_type(this, right.base),
            kind,
            rep,
            AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
        );
        Self::set_type(this, index.base, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop(
        this: *mut Self,
        left: V<Word>,
        right: V<Word>,
        kind: OverflowCheckedBinopOpKind,
        rep: WordRepresentation,
    ) -> OpIndex {
        let index = UniformReducerAdapter::reduce_overflow_checked_binop::<
            _,
            EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            AssemblerTypedOptimizationsReducer,
            OverflowCheckedBinopOp,
            (),
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>,
            left,
            right,
            kind,
            rep,
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let type_ = Typer::type_overflow_checked_binop(
            &Self::get_type(this, left.base),
            &Self::get_type(this, right.base),
            kind,
            rep,
            AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
        );
        Self::set_type(this, index, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_float_binop(
        this: *mut Self,
        left: V<Float>,
        right: V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        let index = V::<Float>::from_op_index(UniformReducerAdapter::reduce_float_binop::<
            _,
            EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            AssemblerTypedOptimizationsReducer,
            FloatBinopOp,
            (),
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>,
            left,
            right,
            kind,
            rep,
        ));
        if !Self::needs_typing(this, index.base) {
            return index;
        }
        let type_ = Typer::type_float_binop(
            Self::get_type(this, left.base),
            Self::get_type(this, right.base),
            kind,
            rep,
            AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
        );
        Self::set_type(this, index.base, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_check_turboshaft_type_of(
        this: *mut Self,
        input: OpIndex,
        rep: RegisterRepresentation,
        type_: Type,
        successful: bool,
    ) -> OpIndex {
        let input_type = Self::get_type(this, input);
        if Type::is_subtype_of(&raw const input_type, &raw const type_) {
            let index = UniformReducerAdapter::reduce_check_turboshaft_type_of::<
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                AssemblerTypedOptimizationsReducer,
                CheckTurboshaftTypeOfOp,
                (),
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>,
                input,
                rep,
                type_,
                true,
            );
            return index;
        }
        if successful {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                v8_fatal(
                    c"Checking type %s of operation %d:%s failed after it passed in a previous phase".as_ptr(),
                    rt::va!(
                        string::c_str_i8({
                            Type::to_string(t.p(), &raw const type_);
                            t.live()
                        }),
                        input.id(),
                        string::c_str_i8({
                            Operation::to_string(
                                t_2.p(),
                                Graph::get_mut(
                                    AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)),
                                    input,
                                ),
                            );
                            t_2.live()
                        })
                    ),
                )
            }
        }
        let index = UniformReducerAdapter::reduce_check_turboshaft_type_of::<
            EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            AssemblerTypedOptimizationsReducer,
            CheckTurboshaftTypeOfOp,
            (),
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>,
            input,
            rep,
            type_,
            successful,
        );
        index
    }

    #[inline]
    pub unsafe fn refine_type_from_input_graph(
        this: *mut Self,
        index: OpIndex,
        og_type: *const Type,
        ig_type: *const Type,
    ) {
        // Refinement should happen when we just lowered the corresponding
        // operation, so we should be at the point where the operation is defined
        // (e.g. not in a refinement after a branch). So the current block must
        // contain the operation.
        // DCHECK(!ig_type.is_invalid());
        Self::refine_operation_type(
            this,
            AssemblerTypedOptimizationsReducer::current_block(Self::asm(this)),
            index,
            ig_type,
            b'I' as i8,
        );
    }

    #[inline]
    pub unsafe fn get_type(this: *mut Self, index: OpIndex) -> Type {
        let type_ = Self::get_type_or_invalid(this, index);
        if Type::is_invalid(&raw const type_) {
            let op = Graph::get_mut(AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)), index)
                as *const Operation;
            if Operation::is::<{ OperationT::<MakeTupleOp>::OPCODE as u8 }>(op) {
                return Self::get_tuple_type::<AssemblerTypedOptimizationsReducer>(
                    this,
                    Operation::cast::<MakeTupleOp>(op),
                );
            } else {
                return Typer::type_for_representation_vector(
                    Operation::outputs_rep(op),
                    AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
                );
            }
        }
        type_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnalyzeClosure<Next> {
    pub this_: *mut TypeInferenceReducer<Next>,
}

impl<Next: Copy> AnalyzeClosure<Next> {
    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut ostream, graph: *const Graph, index: OpIndex) -> bool {
        let type_ = *GrowingOpIndexSidetable::index_mut(&raw mut (*(*this).this_).input_graph_types, index);
        if !Type::is_invalid(&raw const type_) && !Type::is_none(&raw const type_) {
            Type::print_to(&raw const type_, stream);
            return true;
        }
        false
    }
}

impl TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> {
    #[inline]
    pub unsafe fn reduce_operation_block<Continuation: Copy, Ts1: Copy>(
        this: *mut Self,
        args: V<Word32>,
        args_2: Ts1,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex
    where
        Continuation: New<AssemblerOpInterfaceAssertTypesReducer> + ReduceWith4ArgsWord32<V<Word32>, Ts1>,
    {
        let index = <Continuation as ReduceWith4ArgsWord32<V<Word32>, Ts1>>::reduce(
            <Continuation as New<AssemblerOpInterfaceAssertTypesReducer>>::new(
                this as *mut AssemblerOpInterfaceAssertTypesReducer,
            ),
            args,
            args_2,
            args_3,
            args_4,
        )
        .base;
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(
            AssemblerAssertTypesReducer::output_graph(
                TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::asm(this),
            ),
            index,
        ) as *const Operation;
        if can_be_typed(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerAssertTypesReducer::output_graph(TypeInferenceReducer::<
                        AssemblerOpInterfaceAssertTypesReducer,
                    >::asm(this)),
                    index,
                )),
                AssemblerAssertTypesReducer::graph_zone(
                    TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::asm(this),
                ),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_with_5_args<
        Continuation: Copy,
        Ts0: Copy,
        Ts1: Copy,
        Ts2: Copy,
        Ts3: Copy,
        Ts4: Copy,
    >(
        this: *mut Self,
        args: Ts0,
        args_2: Ts1,
        args_3: Ts2,
        args_4: Ts3,
        args_5: Ts4,
    ) -> OpIndex
    where
        Continuation: New<AssemblerOpInterfaceAssertTypesReducer>
            + ReduceWith5Args<Ts0, Ts1, Ts2, Ts3, Ts4, V<Any>, (), (), (), (), (), ()>,
    {
        let index = <Continuation as ReduceWith5Args<Ts0, Ts1, Ts2, Ts3, Ts4, V<Any>, (), (), (), (), (), ()>>::reduce(
            <Continuation as New<AssemblerOpInterfaceAssertTypesReducer>>::new(
                this as *mut AssemblerOpInterfaceAssertTypesReducer,
            ),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .base;
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(
            AssemblerAssertTypesReducer::output_graph(
                TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::asm(this),
            ),
            index,
        ) as *const Operation;
        if can_be_typed(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerAssertTypesReducer::output_graph(TypeInferenceReducer::<
                        AssemblerOpInterfaceAssertTypesReducer,
                    >::asm(this)),
                    index,
                )),
                AssemblerAssertTypesReducer::graph_zone(
                    TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::asm(this),
                ),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next> {
    pub this_: *mut TypeInferenceReducer<Next>,
}

impl<Next: Copy> TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next> {
    #[inline]
    pub unsafe fn call(this: *const Self, index: OpIndex) -> Type
    where
        TypeInferenceReducer<Next>: GetType,
    {
        <TypeInferenceReducer<Next> as GetType>::get_type((*this).this_, index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInferenceReducerRefineTypesAfterBranchClosure<Next> {
    pub this_: *mut TypeInferenceReducer<Next>,
    pub new_block: *mut *mut Block,
    pub then_branch: *mut bool,
}

impl<Next: Copy> TypeInferenceReducerRefineTypesAfterBranchClosure<Next> {
    #[inline]
    pub unsafe fn call(this: *const Self, index: OpIndex, refined_type: *const Type) {
        TypeInferenceReducer::refine_operation_type(
            (*this).this_,
            *(*this).new_block,
            index,
            refined_type,
            if *(*this).then_branch { b'T' as i8 } else { b'F' as i8 },
        );
    }
}

rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as Asm<AssemblerAssertTypesReducer>: asm(this: *mut Self) -> *mut AssemblerAssertTypesReducer = Self::asm);
rt::forward!(TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as Asm<AssemblerTypedOptimizationsReducer>: asm(this: *mut Self) -> *mut AssemblerTypedOptimizationsReducer = Self::asm);

pub trait Asm<T>: Sized {
    unsafe fn asm(this: *mut Self) -> *mut T;
}

impl<Next: Copy, T: Copy> Construct<T, (), (), (), (), (), (), (), (), ()> for TypeInferenceReducer<Next>
where
    Next: Construct<(), (), (), (), (), (), (), (), (), ()>,
    T: GraphZone + InputGraph + OutputGraph + PhaseZone + ModifiableInputGraph,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { TypeInferenceReducer::<Next>::construct::<T>(this) }
}

impl<Next: Copy, T: Copy> Analyze<T> for TypeInferenceReducer<Next>
where
    T: InputGraph,
    Self: Asm<T>,
    __policy_func_4: ConstructPrintTurboshaftGraphForTurbolizerClosure<AnalyzeClosure<Next>>,
{
    #[inline(always)]
    unsafe fn analyze(this: *mut Self) { TypeInferenceReducer::<Next>::analyze::<T>(this) }
}

impl<Next: Copy> CallWithStream<*mut ostream, *const Graph, OpIndex, bool> for AnalyzeClosure<Next> {
    #[inline(always)]
    unsafe fn call(this: *const Self, stream: *mut ostream, graph: *const Graph, index: OpIndex) -> bool {
        AnalyzeClosure::<Next>::call(this, stream, graph, index)
    }
}

impl<Ts0: Copy, const N: u8, Continuation: Copy, Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWithArgs<Ts0, N, Continuation, T, U, V, (), (), (), (), (), ()> for TypeInferenceReducer<Next>
where
    Continuation: New<Next> + ReduceWithArgs<Ts0, OpIndex, U, V, (), (), (), ()>,
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Ts0) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_with_arg::<Continuation, Ts0, T, U, V>(this, args)
    }
}

impl<
    Ts0: Copy,
    Ts1: Copy,
    Ts2: Copy,
    const N: u8,
    Continuation: Copy,
    Next: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
> ReduceOperationWith3Args<Ts0, Ts1, Ts2, N, Continuation, T, U, V, W, X, (), (), (), (), (), (), (), ()>
    for TypeInferenceReducer<Next>
where
    Continuation: New<Next> + ReduceWith3Args<Ts0, Ts1, Ts2, OpIndex, T, U, (), X, (), ()>,
    W: OutputGraph + GraphZone,
    Self: Asm<W>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Ts0, args_2: Ts1, args_3: Ts2) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_with_3_args::<Continuation, Ts0, Ts1, Ts2, T, U, V, W, X>(
            this, args, args_2, args_3,
        )
    }
}

impl<Ts0: Copy, Ts1: Copy, const N: u8, Continuation: Copy, Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2Args<Ts0, Ts1, N, Continuation, T, U, V, (), (), (), (), (), ()> for TypeInferenceReducer<Next>
where
    Continuation: New<Next> + ReduceWith2Args<Ts0, Ts1, OpIndex, T, U, (), (), (), ()>,
    V: OutputGraph + GraphZone,
    Self: Asm<V>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Ts0, args_2: Ts1) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_with_2_args::<Continuation, Ts0, Ts1, T, U, V>(
            this, args, args_2,
        )
    }
}

impl<
    Ts1: Copy,
    Ts2: Copy,
    Ts3: Copy,
    Ts4: Copy,
    Ts5: Copy,
    Ts6: Copy,
    Ts7: Copy,
    const N: u8,
    Continuation: Copy,
    Next: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
> ReduceOperationWith8Args<OpIndex, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, N, Continuation, T, U, V, (), (), (), (), ()>
    for TypeInferenceReducer<Next>
where
    Continuation: New<Next> + ReduceWith8Args<OpIndex, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, U, V, (), (), (), ()>,
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: Ts1,
        args_3: Ts2,
        args_4: Ts3,
        args_5: Ts4,
        args_6: Ts5,
        args_7: Ts6,
        args_8: Ts7,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_op_index::<
            Continuation,
            Ts1,
            Ts2,
            Ts3,
            Ts4,
            Ts5,
            Ts6,
            Ts7,
            T,
            U,
            V,
        >(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

impl<
    Ts0: Copy,
    Ts2: Copy,
    Ts3: Copy,
    Ts4: Copy,
    Ts5: Copy,
    const N: u8,
    Continuation: Copy,
    Next: Copy,
    T: Copy,
    U: Copy,
> ReduceOperationWith6Args<Ts0, OpIndex, Ts2, Ts3, Ts4, Ts5, N, Continuation, T, U, (), (), (), (), ()>
    for TypeInferenceReducer<Next>
where
    Continuation: New<Next> + ReduceWith6Args<Ts0, OpIndex, Ts2, Ts3, Ts4, Ts5, OpIndex, U, (), (), (), (), ()>,
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: Ts0,
        args_2: OpIndex,
        args_3: Ts2,
        args_4: Ts3,
        args_5: Ts4,
        args_6: Ts5,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_4::<Continuation, Ts0, Ts2, Ts3, Ts4, Ts5, T, U>(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl<Ts0: Copy, Ts1: Copy, Ts2: Copy, Ts3: Copy, const N: u8, Continuation: Copy, Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith4Args<Ts0, Ts1, Ts2, Ts3, N, Continuation, T, U, V, (), (), (), (), 0, ()>
    for TypeInferenceReducer<Next>
where
    Continuation: New<Next> + ReduceWith4Args<Ts0, Ts1, Ts2, Ts3, OpIndex, U, V, (), (), (), 0, ()>,
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Ts0, args_2: Ts1, args_3: Ts2, args_4: Ts3) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_with_4_args::<Continuation, Ts0, Ts1, Ts2, Ts3, T, U, V>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl<
    Ts2: Copy,
    Ts3: Copy,
    Ts4: Copy,
    Ts5: Copy,
    Ts6: Copy,
    Ts7: Copy,
    Ts8: Copy,
    const N: u8,
    Continuation: Copy,
    Next: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
> ReduceOperationWith9Args<OpIndex, OpIndex, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8, N, Continuation, T, U, V, W, X, Y>
    for TypeInferenceReducer<Next>
where
    Continuation: New<Next>
        + ReduceWith9Args<OpIndex, OpIndex, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8, T, U, (), (), (), W, X, Y, Y, ()>,
    V: OutputGraph + GraphZone,
    Self: Asm<V>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Ts2,
        args_4: Ts3,
        args_5: Ts4,
        args_6: Ts5,
        args_7: Ts6,
        args_8: Ts7,
        args_9: Ts8,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_2::<
            Continuation,
            Ts2,
            Ts3,
            Ts4,
            Ts5,
            Ts6,
            Ts7,
            Ts8,
            T,
            U,
            V,
            W,
            X,
            Y,
        >(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl<Next: Copy, T: Copy> ReduceOperation_2<ReduceCatchBlockBeginContinuation<Next>, T> for TypeInferenceReducer<Next>
where
    ReduceCatchBlockBeginContinuation<Next>: Reduce<V<Object>, (), (), (), (), ()>,
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_catch_block_begin::<T>(this)
    }
}

impl<
    Ts0: Copy,
    Ts1: Copy,
    Ts2: Copy,
    Ts3: Copy,
    Ts4: Copy,
    const N: u8,
    Continuation: Copy,
    Next: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
> ReduceOperationWith5Args<Ts0, Ts1, Ts2, Ts3, Ts4, N, Continuation, T, U, V, W, (), (), (), (), (), ()>
    for TypeInferenceReducer<Next>
where
    Continuation: New<Next> + ReduceWith5Args<Ts0, Ts1, Ts2, Ts3, Ts4, OpIndex, T, U, (), W, (), ()>,
    V: OutputGraph + GraphZone,
    Self: Asm<V>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: Ts0,
        args_2: Ts1,
        args_3: Ts2,
        args_4: Ts3,
        args_5: Ts4,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_with_5_args_2::<Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, T, U, V, W>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<
    Ts1: Copy,
    Ts2: Copy,
    Ts3: Copy,
    Ts4: Copy,
    Ts5: Copy,
    Ts6: Copy,
    const N: u8,
    Continuation: Copy,
    Next: Copy,
    T: Copy,
    U: Copy,
> ReduceOperationWith7Args<OpIndex, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, N, Continuation, T, U, (), (), (), (), ()>
    for TypeInferenceReducer<Next>
where
    Continuation: New<Next> + ReduceWith7Args<OpIndex, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, OpIndex, (), (), (), T, ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: Ts1,
        args_3: Ts2,
        args_4: Ts3,
        args_5: Ts4,
        args_6: Ts5,
        args_7: Ts6,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_3::<Continuation, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, T, U>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl<const N: u8, Continuation: Copy, Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation<N, Continuation, T, U, V, (), (), (), (), (), ()> for TypeInferenceReducer<Next>
where
    Continuation: New<Next> + Reduce<OpIndex, T, (), V, (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation::<Continuation, T, U, V>(this)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith11Args<ReduceStoreContinuation<Next>, T, U, V, W, (), (), ()> for TypeInferenceReducer<Next>
where
    T: ReduceStore<U, W, (), (), (), (), (), (), (), (), ()>,
    V: OutputGraph + GraphZone,
    Self: Asm<V>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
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
        TypeInferenceReducer::<Next>::reduce_operation_atomic_memory_order::<T, U, V, W>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith10Args<OpIndex, OpIndex, OptionalOpIndex, ReduceStructSetContinuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceStructSet<OpIndex, OpIndex, OptionalOpIndex, U, (), (), (), (), (), (), W, ()>,
    V: OutputGraph + GraphZone,
    Self: Asm<V>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: *const StructType,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: optional<u8>,
        args_9: WriteBarrierKind,
        args_10: StructSetOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_check_for_null::<T, U, V, W>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }
}

pub trait RefineTypeFromInputGraph: Sized {
    unsafe fn refine_type_from_input_graph(this: *mut Self, index: OpIndex, og_type: *const Type, ig_type: *const Type);
}

pub trait GetType: Sized {
    unsafe fn get_type(this: *mut Self, index: OpIndex) -> Type;
}

impl<
    Op: Copy,
    Continuation: Copy,
    Next: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
>
    ReduceInputGraphOperation<
        Op,
        Continuation,
        T,
        U,
        V,
        W,
        X,
        Y,
        Z,
        T2,
        0,
        T2_2,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    Continuation: ReduceInputGraph<Op, T, T2_2, V, W, X, Y, Z, T2> + New<Next>,
    Op: OutputsRep,
    Self: GetType + RefineTypeFromInputGraph,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_operation(this: *mut Self, ig_index: OpIndex, operation: *const Op) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_input_graph_operation::<Op, Continuation, T, U, V, W, X, Y, Z, T2, T2_2>(
            this, ig_index, operation,
        )
    }
}

impl<Next: Copy, T: Copy> Bind<T, (), (), (), (), (), (), (), (), (), ()> for TypeInferenceReducer<Next>
where
    T: GraphZone + OutputGraph,
    Self: Asm<T>,
    __policy_func<unsafe fn(*const __policy_storage, *mut OpIndex) -> Type>:
        ConstructAvailableNumberingSystemsClosure<TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next>>,
    __policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)>:
        ConstructAvailableCollationsClosure<TypeInferenceReducerRefineTypesAfterBranchClosure<Next>>,
{
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) { TypeInferenceReducer::<Next>::bind::<T>(this, new_block) }
}

impl<Next: Copy> CallWithSeed<OpIndex, Type, 0, 0> for TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next>
where
    TypeInferenceReducer<Next>: GetType,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, index: OpIndex) -> Type {
        TypeInferenceReducerRefineTypesAfterBranchClosure_2::<Next>::call(this, index)
    }
}

impl<Next: Copy> Call<OpIndex, *const Type> for TypeInferenceReducerRefineTypesAfterBranchClosure<Next> {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: OpIndex, refined_type: *const Type) {
        TypeInferenceReducerRefineTypesAfterBranchClosure::<Next>::call(this, index, refined_type)
    }
}

rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as ReducePendingLoopPhi<()>: reduce_pending_loop_phi(this: *mut Self, first: OpIndex, rep: RegisterRepresentation) -> OpIndex = Self::reduce_pending_loop_phi);
rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi);
rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as RemoveLast: remove_last(this: *mut Self, index_of_last_operation: OpIndex) = Self::remove_last);
rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as RefineTypeFromInputGraph: refine_type_from_input_graph(this: *mut Self, index: OpIndex, og_type: *const Type, ig_type: *const Type) = Self::refine_type_from_input_graph);
rt::forward!(TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as RefineTypeFromInputGraph: refine_type_from_input_graph(this: *mut Self, index: OpIndex, og_type: *const Type, ig_type: *const Type) = Self::refine_type_from_input_graph);
rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as GetType: get_type(this: *mut Self, index: OpIndex) -> Type = Self::get_type);
rt::forward!(TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as GetType: get_type(this: *mut Self, index: OpIndex) -> Type = Self::get_type);

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/type_inference_reducer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
