// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/explicit-truncation-reducer.h

use std::marker::PhantomData;
use crate::include::v8_internal::{CppHeapPointerTagRange, ExternalPointerTag};
use crate::lib::optional::optional;
use crate::lib::tuple::{tuple_1, tuple_1_3, tuple_1_5, tuple_1_6};
use crate::lib::utility::{
    integer_sequence, integer_sequence_0, integer_sequence_1, integer_sequence_2, integer_sequence_4,
    integer_sequence_5,
};
use crate::src::base::flags::CheckMapsFlags;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::LazyDeoptOnThrow;
use crate::src::base::template_meta_programming::list::List1;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, ConvertReceiverMode, CreateArgumentsType, ExternalArrayType,
};
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, MemoryAccessKind, StackCheckKind};
use crate::src::compiler::heap_refs::{MapRef, NameRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::simplified_operator::{
    ElementsTransition, ElementsTransitionWithMultipleSources, GrowFastElementsMode,
};
use crate::src::compiler::turboshaft::{assembler, index};
use crate::src::compiler::turboshaft::assembler::{
    AddChangeOpKind, AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer,
    AssemblerSimplifiedOptimizationReducer, EmitProjectionReducer, GraphEmitter, New, ReduceWith2Args, ReduceWith3Args,
    ReduceWith4Args, ReduceWith5Args, ReduceWith6Args, ReduceWith7Args, ReduceWithArgs, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{
    Any, CallTarget, EagerFrameState, Float, Float32, Float64, FloatWithBits, LazyFrameState, OpIndex, OptionalOpIndex,
    OptionalV, Simd128, Untagged, V, Word, Word32, Word64, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AllocateOp, ArgumentsLengthOp, ArgumentsLengthOpKind, AtomicRMWOp, AtomicRMWOpBinOp,
    AtomicWord32PairOp, AtomicWord32PairOpKind, BigIntBinopOp, BigIntBinopOpKind, BigIntComparisonOp,
    BigIntComparisonOpKind, BigIntUnaryOp, BigIntUnaryOpKind, BitcastWord32PairToFloat64Op, BranchOp, Call, CallOp,
    CallWith11Args, CallWith2Args, CallWith3Args, CallWith4Args, CallWith5Args, CallWith6Args, CallWith7Args,
    CallWith7ArgsOpIndex, CallWith8ArgsOptionalOpIndex, CallWith9Args, CallWith9ArgsOptionalOpIndex, CallWithArgs,
    CatchBlockBeginOp, ChangeOp, ChangeOpAssumption, ChangeOpKind, ChangeOrDeoptOp, ChangeOrDeoptOpKind,
    CheckEqualsInternalizedStringOp, CheckHomomorphicOp, CheckTurboshaftTypeOfOp, CheckedClosureOp, CommentOp,
    ComparisonOp, ComparisonOpKind, ConstantOp, ConstantOpKind, ConstantOpStorage, ConvertJSPrimitiveToObjectOp,
    ConvertJSPrimitiveToUntaggedOp, ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOrDeoptOp,
    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, ConvertOp,
    ConvertOpKind, ConvertUntaggedToJSPrimitiveOp, ConvertUntaggedToJSPrimitiveOpInputInterpretation,
    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, ConvertWordToSmiOrDeoptOp,
    ConvertWordToSmiOrDeoptOpInputInterpretation, DebugBreakOp, DeoptimizeIfOp, DeoptimizeOp, DidntThrowOp,
    DoubleArrayMinMaxOp, DoubleArrayMinMaxOpKind, EnsureWritableFastElementsOp, FastApiCallParameters,
    FindOrderedHashEntryOp, FindOrderedHashEntryOpKind, FixedArityOperationT, Float64SameValueOp, FloatBinopOp,
    FloatBinopOpKind, FloatIsOp, FloatUnaryOp, FloatUnaryOpKind, FrameConstantOp, FrameConstantOpKind,
    GetContinuationPreservedEmbedderDataOp, GotoOp, IdentityMapper, JSStackCheckOpKind, LoadDataViewElementOp,
    LoadDictionaryFieldOp, LoadExternalPointerOp, LoadFieldByIndexOp, LoadMessageOp, LoadOp, LoadOpKind,
    LoadRootRegisterOp, LoadStackArgumentOp, LoadStackPointerOp, LoadTrustedPointerOp, LoadTypedElementOp,
    MajorGCForCompilerTestingOp, MakeTupleOp, MaybeGrowFastElementsOp, MemoryBarrierOp, NewArgumentsElementsOp,
    NewArrayOp, NewArrayOpKind, NewConsStringOp, NumericKind, ObjectIsNumericValueOp, ObjectIsOp,
    ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects, Opcode, Operation, OperationT, OsrValueOp,
    OverflowCheckedBinopOp, OverflowCheckedBinopOpKind, OverflowCheckedUnaryOp, OverflowCheckedUnaryOpKind,
    ParameterOp, PendingLoopPhiOp, PrepareForLoopOp, ProjectionOp, RetainOp, RttCanonOp, RuntimeAbortOp, SameValueOp,
    SameValueOpMode, SelectOp, SelectOpImplementation, SetContinuationPreservedEmbedderDataOp, SetStackPointerOp,
    ShiftOp, ShiftOpKind, Simd128BinopOp, Simd128BinopOpKind, Simd128ExtractLaneOp, Simd128ExtractLaneOpKind,
    Simd128ReplaceLaneOp, Simd128ReplaceLaneOpKind, Simd128ShiftOp, Simd128ShiftOpKind, Simd128SplatOp,
    Simd128SplatOpKind, Simd128TernaryOp, Simd128TernaryOpKind, Simd128TestOp, Simd128TestOpKind, Simd128UnaryOp,
    Simd128UnaryOpKind, StackPointerGreaterThanOp, StackSlotOp, StaticAssertOp, StoreDataViewElementOp, StoreMessageOp,
    StoreOp, StoreTypedElementOp, StringAtOp, StringAtOpKind, StringComparisonOp, StringComparisonOpKind,
    StringConcatOp, StringFromCodePointAtOp, StringIndexOfOp, StringLengthOp, StringLocaleCompareIntlOp,
    StringOrOddballStrictEqualOp, StringSubstringOp, StringToCaseIntlOp, StringToCaseIntlOpKind, SwitchOp,
    SwitchOpCase, TSCallDescriptor, TaggedBitcastOp, TaggedBitcastOpKind, TransitionAndStoreArrayElementOp,
    TransitionAndStoreArrayElementOpKind, TransitionElementsKindOp, TransitionElementsKindOrCheckMapOp, TrapIfOp,
    TruncateJSPrimitiveToUntaggedOp, TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    TruncateJSPrimitiveToUntaggedOpUntaggedKind, TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TryChangeOpKind,
    TypedArrayLengthOp, UnreachableOp, WeakCollectionGetOp, Word32PairBinopOp, Word32PairBinopOpKind,
    WordBinopDeoptOnOverflowOp, WordBinopDeoptOnOverflowOpKind, WordBinopOp, WordBinopOpKind, WordUnaryOp,
    WordUnaryOpKind, create_operation, create_operation_2, create_operation_3, create_operation_4,
    create_operation_arguments_length_op, create_operation_atomic_rmw_op, create_operation_atomic_word32_pair_op,
    create_operation_branch_op, create_operation_call_op, create_operation_change_or_deopt_op,
    create_operation_check_homomorphic_op, create_operation_checked_closure_op, create_operation_comment_op,
    create_operation_convert_js_primitive_to_untagged_or_deopt_op,
    create_operation_convert_untagged_to_js_primitive_op, create_operation_convert_word_to_smi_or_deopt_op,
    create_operation_deoptimize_if_op, create_operation_find_ordered_hash_entry_op, create_operation_float_binop_op,
    create_operation_float_representation, create_operation_float_unary_op, create_operation_goto_op,
    create_operation_load_data_view_element_op, create_operation_load_dictionary_field_op,
    create_operation_load_external_pointer_op, create_operation_load_op, create_operation_load_trusted_pointer_op,
    create_operation_load_typed_element_op, create_operation_make_tuple_op,
    create_operation_maybe_grow_fast_elements_op, create_operation_parameter_op, create_operation_projection_op,
    create_operation_register_representation, create_operation_set_stack_pointer_op,
    create_operation_simd128_replace_lane_op, create_operation_stack_slot_op,
    create_operation_store_data_view_element_op, create_operation_store_op, create_operation_store_typed_element_op,
    create_operation_string_locale_compare_intl_op, create_operation_string_or_oddball_strict_equal_op,
    create_operation_string_to_case_intl_op, create_operation_switch_op,
    create_operation_transition_and_store_array_element_op, create_operation_transition_elements_kind_op,
    create_operation_transition_elements_kind_or_check_map_op, create_operation_trap_if_op,
    create_operation_truncate_js_primitive_to_word32_or_deopt_op, create_operation_try_change_op,
    create_operation_usize, create_operation_usize_object, create_operation_usize_v, create_operation_usize_v_2,
    create_operation_v, create_operation_v_2, create_operation_v_3, create_operation_with_2_args,
    create_operation_with_3_args, create_operation_with_arg, create_operation_word32_pair_binop_op,
    create_operation_word_binop_deopt_on_overflow_op, create_operation_word_representation,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MaybeRegisterRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
    eq,
};
use crate::src::compiler::turboshaft::simplified_optimization_reducer::SimplifiedOptimizationReducer;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceAbortCSADcheckContinuationVariableReducer, ReduceAllocateContinuationExplicitTruncationReducer,
    ReduceArgumentsLengthContinuationVariableReducer, ReduceAtomicRMWContinuationVariableReducer,
    ReduceAtomicWord32PairContinuationVariableReducer, ReduceBigIntBinopContinuationVariableReducer,
    ReduceBigIntComparisonContinuationExplicitTruncationReducer, ReduceBigIntUnaryContinuationVariableReducer,
    ReduceBitcastWord32PairToFloat64ContinuationVariableReducer, ReduceBranchContinuationExplicitTruncationReducer,
    ReduceCallContinuationExplicitTruncationReducer, ReduceCatchBlockBeginContinuationVariableReducer,
    ReduceChangeContinuationExplicitTruncationReducer, ReduceChangeOrDeoptContinuationVariableReducer,
    ReduceCheckEqualsInternalizedStringContinuationVariableReducer, ReduceCheckHomomorphicContinuationVariableReducer,
    ReduceCheckMapsContinuationVariableReducer, ReduceCheckTurboshaftTypeOfContinuationVariableReducer,
    ReduceCheckedClosureContinuationVariableReducer, ReduceCommentContinuationVariableReducer,
    ReduceCompareMapsContinuationVariableReducer, ReduceComparison,
    ReduceComparisonContinuationExplicitTruncationReducer, ReduceConstantContinuation,
    ReduceConstantContinuationExplicitTruncationReducer, ReduceConvertContinuationVariableReducer,
    ReduceConvertJSPrimitiveToObjectContinuationVariableReducer,
    ReduceConvertJSPrimitiveToUntaggedContinuationExplicitTruncationReducer,
    ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuationVariableReducer,
    ReduceConvertUntaggedToJSPrimitiveContinuationVariableReducer,
    ReduceConvertWordToSmiOrDeoptContinuationVariableReducer, ReduceDebugBreakContinuationVariableReducer,
    ReduceDeoptimizeContinuationVariableReducer, ReduceDeoptimizeIfContinuationVariableReducer,
    ReduceDoubleArrayMinMaxContinuationVariableReducer, ReduceEnsureWritableFastElementsContinuationVariableReducer,
    ReduceFastApiCallContinuationVariableReducer, ReduceFindOrderedHashEntryContinuationExplicitTruncationReducer,
    ReduceFloat64SameValueContinuationVariableReducer, ReduceFloatBinopContinuationExplicitTruncationReducer,
    ReduceFloatIsContinuationVariableReducer, ReduceFloatUnaryContinuationVariableReducer,
    ReduceFrameConstantContinuationVariableReducer, ReduceFrameStateContinuationExplicitTruncationReducer,
    ReduceGetContinuationPreservedEmbedderDataContinuationVariableReducer,
    ReduceGotoContinuationExplicitTruncationReducer, ReduceJSStackCheckContinuationExplicitTruncationReducer,
    ReduceLoadContinuationExplicitTruncationReducer, ReduceLoadDataViewElementContinuationVariableReducer,
    ReduceLoadDictionaryFieldContinuationVariableReducer,
    ReduceLoadExternalPointerContinuationExplicitTruncationReducer, ReduceLoadFieldByIndexContinuationVariableReducer,
    ReduceLoadMessageContinuationVariableReducer, ReduceLoadRootRegisterContinuationExplicitTruncationReducer,
    ReduceLoadStackArgumentContinuationVariableReducer, ReduceLoadStackPointerContinuationVariableReducer,
    ReduceLoadTrustedPointerContinuationVariableReducer, ReduceLoadTypedElementContinuationVariableReducer,
    ReduceMajorGCForCompilerTestingContinuationVariableReducer, ReduceMakeTupleContinuationExplicitTruncationReducer,
    ReduceMaybeGrowFastElementsContinuationVariableReducer, ReduceMemoryBarrierContinuationVariableReducer,
    ReduceNewArgumentsElementsContinuationVariableReducer, ReduceNewArrayContinuationVariableReducer,
    ReduceNewConsStringContinuationVariableReducer, ReduceObjectIsContinuationVariableReducer,
    ReduceObjectIsNumericValueContinuationVariableReducer, ReduceOperation, ReduceOperationWith11Args,
    ReduceOperationWith2Args, ReduceOperationWith3Args, ReduceOperationWith4Args, ReduceOperationWith5Args,
    ReduceOperationWith6Args, ReduceOperationWith7Args, ReduceOperationWith8Args, ReduceOperationWith9Args,
    ReduceOperationWithArgs, ReduceOperation_2, ReduceOsrValueContinuationVariableReducer,
    ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
    ReduceOverflowCheckedUnaryContinuationVariableReducer, ReduceParameterContinuationExplicitTruncationReducer,
    ReducePendingLoopPhiContinuationExplicitTruncationReducer, ReducePhiContinuationExplicitTruncationReducer,
    ReducePrepareForLoopContinuationVariableReducer, ReduceProjectionContinuationExplicitTruncationReducer,
    ReduceRetainContinuationVariableReducer, ReduceReturnContinuationExplicitTruncationReducer,
    ReduceRttCanonContinuationExplicitTruncationReducer, ReduceRuntimeAbortContinuationVariableReducer,
    ReduceSameValueContinuationVariableReducer, ReduceSelectContinuationExplicitTruncationReducer,
    ReduceSetContinuationPreservedEmbedderDataContinuationVariableReducer,
    ReduceSetStackPointerContinuationVariableReducer, ReduceShiftContinuationExplicitTruncationReducer,
    ReduceSimd128BinopContinuationExplicitTruncationReducer,
    ReduceSimd128ExtractLaneContinuationExplicitTruncationReducer, ReduceSimd128ReplaceLaneContinuationVariableReducer,
    ReduceSimd128ShiftContinuationExplicitTruncationReducer, ReduceSimd128SplatContinuationExplicitTruncationReducer,
    ReduceSimd128TernaryContinuationVariableReducer, ReduceSimd128TestContinuationVariableReducer,
    ReduceSimd128UnaryContinuationExplicitTruncationReducer, ReduceStackPointerGreaterThanContinuationVariableReducer,
    ReduceStackSlotContinuationVariableReducer, ReduceStaticAssertContinuationVariableReducer,
    ReduceStoreContinuationExplicitTruncationReducer, ReduceStoreDataViewElementContinuationVariableReducer,
    ReduceStoreMessageContinuationVariableReducer, ReduceStoreTypedElementContinuationVariableReducer,
    ReduceStringAtContinuationVariableReducer, ReduceStringComparisonContinuationVariableReducer,
    ReduceStringConcatContinuationVariableReducer, ReduceStringFromCodePointAtContinuationVariableReducer,
    ReduceStringIndexOfContinuationVariableReducer, ReduceStringLengthContinuationExplicitTruncationReducer,
    ReduceStringLocaleCompareIntlContinuationVariableReducer,
    ReduceStringOrOddballStrictEqualContinuationVariableReducer, ReduceStringSubstringContinuationVariableReducer,
    ReduceStringToCaseIntlContinuationVariableReducer, ReduceSwitchContinuationExplicitTruncationReducer,
    ReduceTaggedBitcastContinuationExplicitTruncationReducer, ReduceTailCallContinuationVariableReducer,
    ReduceTransitionAndStoreArrayElementContinuationVariableReducer,
    ReduceTransitionElementsKindContinuationVariableReducer,
    ReduceTransitionElementsKindOrCheckMapContinuationVariableReducer, ReduceTrapIfContinuationVariableReducer,
    ReduceTruncateJSPrimitiveToUntaggedContinuationVariableReducer,
    ReduceTruncateJSPrimitiveToWord32OrDeoptContinuationVariableReducer, ReduceTryChangeContinuationVariableReducer,
    ReduceTypedArrayLengthContinuationVariableReducer, ReduceUnreachableContinuationExplicitTruncationReducer,
    ReduceWeakCollectionGetContinuationVariableReducer, ReduceWord32PairBinopContinuationVariableReducer,
    ReduceWordBinopContinuationExplicitTruncationReducer, ReduceWordBinopDeoptOnOverflowContinuationVariableReducer,
    ReduceWordUnaryContinuationVariableReducer, UniformReducerAdapter, UniformReducerAdapterExplicitTruncationReducer,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::small_vector::INLINE_SIZE_32;
use crate::src::copies::lib::tuple::{
    TupleAbortReason, TupleArgumentsLengthOpKind, TupleBigIntUnaryOpKind, TupleConstantOpKind, TupleConvertOpKind,
    TupleDoubleArrayMinMaxOpKind, TupleElementsKind, TupleElementsTransition, TupleExternalPointerTagRange,
    TupleFeedbackSource, TupleFrameConstantOpKind, TupleModuleTypeIndex, TupleRegisterRepresentation,
    TupleSimd128SplatOpKind, TupleSimd128TestOpKind, TupleSimd128UnaryOpKind, TupleStackCheckKind,
    TupleStringToCaseIntlOpKind, TupleUntaggedKind_2, TupleWord32PairBinopOpKind,
};
use crate::src::copies::lib::utility::integer_sequence_6;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::js_collection::JSWeakCollection;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalProxy, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::union::{JSPrimitive, Union};
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::ZoneVector;

/// This reducer adds explicit int64 -> int32 truncation operations. This is
/// needed as Turbofan does not have an explicit truncation operation.
/// TODO(12783): Once the Turboshaft graph is not created from Turbofan, this
/// reducer can be removed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer {
    pub base: UniformReducerAdapterExplicitTruncationReducer,
    pub inputs_rep_storage: ZoneVector<MaybeRegisterRepresentation>,
    pub storage: SmallVector<usize, 32>,
}

impl ExplicitTruncationReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UniformReducerAdapterExplicitTruncationReducer::construct::<
            AssemblerSimplifiedOptimizationReducer,
            List1,
            AssemblerSimplifiedOptimizationReducer,
            List1,
            AssemblerSimplifiedOptimizationReducer,
            List1,
            AssemblerSimplifiedOptimizationReducer,
        >(this as *mut UniformReducerAdapterExplicitTruncationReducer);
        (*this).inputs_rep_storage =
            ZoneVector::new(AssemblerSimplifiedOptimizationReducer::phase_zone(Self::asm(this)));
        SmallVector::construct::<{ INLINE_SIZE_32 }>(&raw mut (*this).storage);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SmallVector::destroy(&raw mut (*this).storage);
        UniformReducerAdapterExplicitTruncationReducer::destroy(
            this as *mut UniformReducerAdapterExplicitTruncationReducer,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerSimplifiedOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerSimplifiedOptimizationReducer
    }

    #[inline]
    pub unsafe fn reduce_operation_abort_csa_dcheck(this: *mut Self, args: V<String>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_with_arg::<
            AbortCSADcheckOp,
            _,
            { OperationT::<AbortCSADcheckOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args);
        let reps = AbortCSADcheckOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceAbortCSADcheckContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, AbortCSADcheckOp, AbortCSADcheckOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_3::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_1,
            integer_sequence_0<usize>,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, AbortCSADcheckOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::AbortCSADcheck as u8 },
                ReduceAbortCSADcheckContinuationVariableReducer,
                V<String>,
            > {
                this_: this,
                _of: PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_allocate(
        this: *mut Self,
        args: V<Word64>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_2::<AllocateOp, _, _, _, { OperationT::<AllocateOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
        );
        let reps = AllocateOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceAllocateContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, AllocateOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, AllocateOp>::explode_1_allocate_op_identity_mapper(
            operation as *const FixedArityOperationT<1, AllocateOp>,
            ReduceOperationClosureAllocate { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_arguments_length(
        this: *mut Self,
        args: ArgumentsLengthOpKind,
        args_2: i32,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_arguments_length_op(&raw mut (*this).storage, args, args_2);
        let reps = ArgumentsLengthOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_3(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceArgumentsLengthContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, ArgumentsLengthOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_0<usize>,
            integer_sequence_2<usize>,
            1,
            TupleArgumentsLengthOpKind,
            ArgumentsLengthOpKind,
            i32,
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
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, ArgumentsLengthOp>,
            ReduceOperationClosureGraphEmitter::<
                { Opcode::ArgumentsLength as u8 },
                ReduceArgumentsLengthContinuationVariableReducer,
                ArgumentsLengthOpKind,
                i32,
            > {
                this_: this,
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_atomic_rmw(
        this: *mut Self,
        args: V<Any>,
        args_2: V<Word64>,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_atomic_rmw_op(
            &raw mut (*this).storage,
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
        let reps = AtomicRMWOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_4(operation as *mut OperationT<AtomicRMWOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceAtomicRMWContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
        }
        let mut mapper = rt::room!(IdentityMapper);
        AtomicRMWOp::explode::<_, _, (), (), (), (), (), _, (), (), (), ()>(
            operation,
            ReduceOperationClosureAtomicRMW { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_atomic_word32_pair(
        this: *mut Self,
        args: V<Word64>,
        args_2: OptionalV<Word64>,
        args_3: OptionalV<Word32>,
        args_4: OptionalV<Word32>,
        args_5: OptionalV<Word32>,
        args_6: OptionalV<Word32>,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_atomic_word32_pair_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        let reps = AtomicWord32PairOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_4(operation as *mut OperationT<AtomicWord32PairOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceAtomicWord32PairContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, AtomicWord32PairOp, AtomicWord32PairOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, AssemblerSimplifiedOptimizationReducer, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
        }
        let mut mapper = rt::room!(IdentityMapper);
        AtomicWord32PairOp::explode(operation, ReduceOperationClosureAtomicWord32Pair { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_binop(
        this: *mut Self,
        args: V<BigInt>,
        args_2: V<BigInt>,
        args_3: V<EagerFrameState>,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_3::<BigIntBinopOp, _, _, _, _, { OperationT::<BigIntBinopOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
        );
        let reps = BigIntBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceBigIntBinopContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, BigIntBinopOp, BigIntBinopOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, BigIntBinopOp>::explode_3_identity_mapper(
            operation as *const FixedArityOperationT<3, BigIntBinopOp>,
            ReduceOperationClosureBigIntBinop { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_comparison(
        this: *mut Self,
        args: V<BigInt>,
        args_2: V<BigInt>,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v::<
            BigIntComparisonOp,
            _,
            _,
            _,
            { OperationT::<BigIntComparisonOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = BigIntComparisonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceBigIntComparisonContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, _, _, _, _, _, _, _>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, BigIntComparisonOp>::explode_2_reduce_operation_closure_bigint_comparison_op(
            operation as *const FixedArityOperationT<2, BigIntComparisonOp>,
            ReduceOperationClosureBigIntComparison { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_unary(
        this: *mut Self,
        args: V<BigInt>,
        args_2: BigIntUnaryOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<BigIntUnaryOp, _, _, { OperationT::<BigIntUnaryOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
            args_2,
        );
        let reps = BigIntUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceBigIntUnaryContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, BigIntUnaryOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_1,
            integer_sequence_1,
            0,
            TupleBigIntUnaryOpKind,
            BigIntUnaryOpKind,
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
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, BigIntUnaryOp>,
            ReduceOperationClosureBigIntUnary { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_bitcast_word32_pair_to_float64(
        this: *mut Self,
        args: V<Word32>,
        args_2: V<Word32>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_with_2_args::<
            BitcastWord32PairToFloat64Op,
            _,
            _,
            { OperationT::<BitcastWord32PairToFloat64Op>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = BitcastWord32PairToFloat64Op::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceBitcastWord32PairToFloat64ContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, BitcastWord32PairToFloat64Op, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            1,
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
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
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, BitcastWord32PairToFloat64Op>,
            ReduceOperationClosureBitcastWord32PairToFloat64 { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_branch(
        this: *mut Self,
        args: V<Word32>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_branch_op(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = BranchOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceBranchContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, BranchOp>::explode_1_branch_op(
            operation as *const FixedArityOperationT<1, BranchOp>,
            ReduceOperationClosureBranch { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_call(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: ConstVector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_call_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = CallOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_4(operation as *mut OperationT<CallOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceCallContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<ConstVector<OpIndex>, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        CallOp::explode(operation, ReduceOperationClosureCall { this_: this, _of: PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn reduce_operation_catch_block_begin(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation::<CatchBlockBeginOp, { OperationT::<CatchBlockBeginOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
        );
        let reps = CatchBlockBeginOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_3(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceCatchBlockBeginContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, List1, ()>().base;
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, CatchBlockBeginOp>::explode_0_catch_block_begin_op_identity_mapper(
            operation as *const FixedArityOperationT<0, CatchBlockBeginOp>,
            ReduceOperationClosureStackBottom::<
                { Opcode::CatchBlockBegin as u8 },
                ReduceCatchBlockBeginContinuationVariableReducer,
            > {
                this_: this,
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_change<Ts3: Copy, Ts4: Copy, T: Copy>(
        this: *mut Self,
        args: V<T>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: Ts3,
        args_5: Ts4,
    ) -> OpIndex
    where
        *mut SmallVector<usize, 32>: CreateOperationFloat32<T, Ts3, Ts4, V<T>>,
        Graph: AddChangeOpKind<ChangeOpKind, ChangeOpAssumption, Ts3, Ts4, ChangeOp, (), ()>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = <*mut SmallVector<usize, 32> as CreateOperationFloat32<T, Ts3, Ts4, V<T>>>::create_operation(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        let reps = ChangeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceChangeContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, ChangeOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_2::<
            _,
            _,
            _,
            integer_sequence_1,
            integer_sequence_4<usize>,
            0,
            1,
            2,
            3,
            ChangeOpKind,
            ChangeOpAssumption,
            RegisterRepresentation,
            RegisterRepresentation,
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
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, ChangeOp>,
            ReduceOperationClosure_3::<
                { Opcode::Change as u8 },
                ReduceChangeContinuationExplicitTruncationReducer,
                V<T>,
                ChangeOpKind,
                ChangeOpAssumption,
                Ts3,
                Ts4,
            > {
                this_: this,
                _of: PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_change_or_deopt(
        this: *mut Self,
        args: V<Untagged>,
        args_2: V<EagerFrameState>,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_change_or_deopt_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = ChangeOrDeoptOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceChangeOrDeoptContinuationVariableReducer::new(
                this as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            )
            .reduce_untagged(args, args_2, args_3, args_4, args_5)
            .base;
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, ChangeOrDeoptOp>::explode_2_reduce_operation_closure_change_or_deopt_op(
            operation as *const FixedArityOperationT<2, ChangeOrDeoptOp>,
            ReduceOperationClosureChangeOrDeopt { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_check_equals_internalized_string(
        this: *mut Self,
        args: V<Object>,
        args_2: V<Object>,
        args_3: V<EagerFrameState>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_with_3_args::<
            CheckEqualsInternalizedStringOp,
            _,
            _,
            _,
            { OperationT::<CheckEqualsInternalizedStringOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = CheckEqualsInternalizedStringOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceCheckEqualsInternalizedStringContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, CheckEqualsInternalizedStringOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, CheckEqualsInternalizedStringOp>::explode_3_identity_mapper(
            operation as *const FixedArityOperationT<3, CheckEqualsInternalizedStringOp>,
            ReduceOperationClosureCheckEqualsInternalizedString { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_check_homomorphic(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: V<EagerFrameState>,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_check_homomorphic_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        let reps = CheckHomomorphicOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceCheckHomomorphicContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, AssemblerSimplifiedOptimizationReducer, CheckHomomorphicOp, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_5::<
            _,
            _,
            _,
            integer_sequence_2<usize>,
            integer_sequence_5<usize>,
            0,
            1,
            2,
            3,
            4,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, CheckHomomorphicOp>,
            ReduceOperationClosureCheckHomomorphic { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_2<
        const OPCODE: u8,
        Continuation: Copy,
        Ts2: Copy,
        Ts3: Copy,
        Ts4: Copy,
        Ts5: Copy,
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
        args: index::V<T>,
        args_2: index::V<U>,
        args_3: Ts2,
        args_4: Ts3,
        args_5: Ts4,
        args_6: Ts5,
    ) -> OpIndex
    where
        *mut SmallVector<usize, 32>:
            CreateOperationHeapObjectEagerFrameState<T, U, Ts2, Ts3, Ts4, Ts5, V, index::V<T>, index::V<U>>,
        V: InputsRep_2
            + ExplodeAssembleOutputGraphCheckMapsClosure<
                ReduceOperationClosureV<OPCODE, Continuation, index::V<T>, index::V<U>, Ts2, Ts3, Ts4, Ts5>,
                IdentityMapper,
                OpIndex,
                (),
                (),
                (),
                (),
                (),
                X,
                Y,
                Z,
                T2,
                (),
                (),
                (),
                (),
                W,
                T2_2,
            >,
        Continuation: New<
                SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            > + ReduceWith6Args<index::V<T>, index::V<U>, Ts2, Ts3, Ts4, Ts5, OpIndex, (), (), (), W, (), ()>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            <*mut SmallVector<usize, 32> as CreateOperationHeapObjectEagerFrameState<
                T,
                U,
                Ts2,
                Ts3,
                Ts4,
                Ts5,
                V,
                index::V<T>,
                index::V<U>,
            >>::create_operation(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5, args_6);
        let reps = <V as InputsRep_2>::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_4(operation as *mut OperationT<V>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return <Continuation as ReduceWith6Args<
                index::V<T>,
                index::V<U>,
                Ts2,
                Ts3,
                Ts4,
                Ts5,
                OpIndex,
                (),
                (),
                (),
                W,
                (),
                (),
            >>::reduce(
                <Continuation as New<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                >>::new(
                    this as *mut SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                ),
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
            );
        }
        let mut mapper = rt::room!(IdentityMapper);
        <V as ExplodeAssembleOutputGraphCheckMapsClosure<
            ReduceOperationClosureV<OPCODE, Continuation, index::V<T>, index::V<U>, Ts2, Ts3, Ts4, Ts5>,
            IdentityMapper,
            OpIndex,
            (),
            (),
            (),
            (),
            (),
            X,
            Y,
            Z,
            T2,
            (),
            (),
            (),
            (),
            W,
            T2_2,
        >>::explode(
            operation,
            ReduceOperationClosureV::<OPCODE, Continuation, index::V<T>, index::V<U>, Ts2, Ts3, Ts4, Ts5> {
                this_: this,
                _of: PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_check_turboshaft_type_of(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_register_representation::<
            CheckTurboshaftTypeOfOp,
            _,
            _,
            { OperationT::<CheckTurboshaftTypeOfOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = CheckTurboshaftTypeOfOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceCheckTurboshaftTypeOfContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, CheckTurboshaftTypeOfOp, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, CheckTurboshaftTypeOfOp>::explode_1_check_turboshaft_type_of_op_identity_mapper(
            operation as *const FixedArityOperationT<1, CheckTurboshaftTypeOfOp>,
            ReduceOperationClosureCheckTurboshaftTypeOf { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_checked_closure(
        this: *mut Self,
        args: V<Object>,
        args_2: V<EagerFrameState>,
        args_3: Handle<FeedbackCell>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_checked_closure_op(&raw mut (*this).storage, args, args_2, args_3);
        let reps = CheckedClosureOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceCheckedClosureContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, CheckedClosureOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, CheckedClosureOp>::explode_2_reduce_operation_closure_checked_closure_op(
            operation as *const FixedArityOperationT<2, CheckedClosureOp>,
            ReduceOperationClosureCheckedClosure { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_comment(this: *mut Self, args: *const i8) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_comment_op(&raw mut (*this).storage, args);
        let reps = CommentOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_3(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceCommentContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, CommentOp, CommentOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ()>(args);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_3::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_0<usize>,
            integer_sequence_1,
            tuple_1<*const i8>,
            *const i8,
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
        >(
            operation as *const FixedArityOperationT<0, CommentOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::Comment as u8 },
                ReduceCommentContinuationVariableReducer,
                *const i8,
            > {
                this_: this,
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_graph_emitter<
        const OPCODE: u8,
        Continuation: Copy,
        Ts0: Copy,
        Ts1: Copy,
        Ts2: Copy,
        T: Copy,
        U: Copy,
    >(
        this: *mut Self,
        args: Ts0,
        args_2: Ts1,
        args_3: Ts2,
    ) -> OpIndex
    where
        *mut SmallVector<usize, 32>: CreateOperationHeapObject<Ts0, Ts1, Ts2, T>,
        T: InputsRep
            + ExplodeAssembleOutputGraphCompareMapsClosure<
                ReduceOperationClosure<OPCODE, Continuation, Ts0, Ts1, Ts2>,
                IdentityMapper,
                OpIndex,
                (),
                U,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
        Continuation: New<
                SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            > + ReduceWith3Args<Ts0, Ts1, Ts2, OpIndex, (), (), (), (), (), ()>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = <*mut SmallVector<usize, 32> as CreateOperationHeapObject<Ts0, Ts1, Ts2, T>>::create_operation(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
        );
        let reps = <T as InputsRep>::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_4(operation as *mut OperationT<T>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return <Continuation as ReduceWith3Args<Ts0, Ts1, Ts2, OpIndex, (), (), (), (), (), ()>>::reduce(
                <Continuation as New<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                >>::new(
                    this as *mut SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                ),
                args,
                args_2,
                args_3,
            );
        }
        let mut mapper = rt::room!(IdentityMapper);
        <T as ExplodeAssembleOutputGraphCompareMapsClosure<
            ReduceOperationClosure<OPCODE, Continuation, Ts0, Ts1, Ts2>,
            IdentityMapper,
            OpIndex,
            (),
            U,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::explode(
            operation,
            ReduceOperationClosure::<OPCODE, Continuation, Ts0, Ts1, Ts2> { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_comparison<Ts0: Copy, Ts3: Copy>(
        this: *mut Self,
        args: Ts0,
        args_2: Ts0,
        args_3: ComparisonOpKind,
        args_4: Ts3,
    ) -> OpIndex
    where
        *mut SmallVector<usize, 32>: CreateOperationWord<Ts0, Ts3>,
        FixedArityOperationT<2, ComparisonOp>: Explode<
                Ts0,
                Ts3,
                ReduceOperationClosure_2<
                    { Opcode::Comparison as u8 },
                    ReduceComparisonContinuationExplicitTruncationReducer,
                    Ts0,
                    Ts0,
                    ComparisonOpKind,
                    Ts3,
                >,
            >,
        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>:
            ReduceComparison<Ts0, Ts3, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = <*mut SmallVector<usize, 32> as CreateOperationWord<Ts0, Ts3>>::create_operation(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
        );
        let reps = ComparisonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceComparisonContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, ComparisonOp, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        <FixedArityOperationT<2, ComparisonOp> as Explode<
            Ts0,
            Ts3,
            ReduceOperationClosure_2<
                { Opcode::Comparison as u8 },
                ReduceComparisonContinuationExplicitTruncationReducer,
                Ts0,
                Ts0,
                ComparisonOpKind,
                Ts3,
            >,
        >>::explode(
            operation as *const FixedArityOperationT<2, ComparisonOp>,
            ReduceOperationClosure_2::<
                { Opcode::Comparison as u8 },
                ReduceComparisonContinuationExplicitTruncationReducer,
                Ts0,
                Ts0,
                ComparisonOpKind,
                Ts3,
            > {
                this_: this,
                _of: PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_constant<Ts1: Copy>(this: *mut Self, args: ConstantOpKind, args_2: Ts1) -> OpIndex
    where
        *mut SmallVector<usize, 32>: CreateOperation<Ts1>,
        ReduceConstantContinuation<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>:
            ReduceWith2Args<
                    ConstantOpKind,
                    Ts1,
                    OpIndex,
                    GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                    (),
                    (),
                    (),
                    (),
                    (),
                >,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = <*mut SmallVector<usize, 32> as CreateOperation<Ts1>>::create_operation(
            &raw mut (*this).storage,
            args,
            args_2,
        );
        let reps = ConstantOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_3(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceConstantContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_0<usize>,
            integer_sequence_2<usize>,
            1,
            TupleConstantOpKind,
            ConstantOpKind,
            ConstantOpStorage,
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
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, ConstantOp>,
            ReduceOperationClosureGraphEmitter::<
                { Opcode::Constant as u8 },
                ReduceConstantContinuationExplicitTruncationReducer,
                ConstantOpKind,
                Ts1,
            > {
                this_: this,
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_convert(
        this: *mut Self,
        args: V<Object>,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_2::<ConvertOp, _, _, _, { OperationT::<ConvertOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
        );
        let reps = ConvertOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceConvertContinuationVariableReducer::new(
                this as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            )
            .reduce_object(args, args_2, args_3)
            .base;
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_reduce_operation_closure::<_, _, _, _, _, TupleConvertOpKind, _>(
            operation as *const FixedArityOperationT<1, ConvertOp>,
            ReduceOperationClosureConvert { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_object(
        this: *mut Self,
        args: V<JSPrimitive>,
        args_2: V<Context>,
        args_3: V<JSGlobalProxy>,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_3::<
            ConvertJSPrimitiveToObjectOp,
            _,
            _,
            _,
            _,
            { OperationT::<ConvertJSPrimitiveToObjectOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = ConvertJSPrimitiveToObjectOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceConvertJSPrimitiveToObjectContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, ConvertJSPrimitiveToObjectOp, ConvertJSPrimitiveToObjectOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, ConvertJSPrimitiveToObjectOp>::explode_3_identity_mapper(
            operation as *const FixedArityOperationT<3, ConvertJSPrimitiveToObjectOp>,
            ReduceOperationClosureConvertJSPrimitiveToObject { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_untagged(
        this: *mut Self,
        args: V<JSPrimitive>,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_2::<
            ConvertJSPrimitiveToUntaggedOp,
            _,
            _,
            _,
            { OperationT::<ConvertJSPrimitiveToUntaggedOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = ConvertJSPrimitiveToUntaggedOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceConvertJSPrimitiveToUntaggedContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, _, _, _, _, _, _, _>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, ConvertJSPrimitiveToUntaggedOp>::explode_1_convert_js_primitive_to_untagged_op_identity_mapper(operation as *const FixedArityOperationT<1, ConvertJSPrimitiveToUntaggedOp>, ReduceOperationClosureConvertJSPrimitiveToUntagged { this_: this, _of: PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_untagged_or_deopt(
        this: *mut Self,
        args: V<Object>,
        args_2: V<EagerFrameState>,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_convert_js_primitive_to_untagged_or_deopt_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        let reps = ConvertJSPrimitiveToUntaggedOrDeoptOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertJSPrimitiveToUntaggedOrDeoptOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_4::<
            _,
            _,
            _,
            integer_sequence_2<usize>,
            integer_sequence_4<usize>,
            0,
            1,
            2,
            3,
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
            CheckForMinusZeroMode,
            FeedbackSource,
            (),
            (),
            CheckForMinusZeroMode,
            FeedbackSource,
            (),
            (),
            CheckForMinusZeroMode,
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
        >(
            operation as *const FixedArityOperationT<2, ConvertJSPrimitiveToUntaggedOrDeoptOp>,
            ReduceOperationClosureConvertJSPrimitiveToUntaggedOrDeopt { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_untagged_to_js_primitive(
        this: *mut Self,
        args: V<Untagged>,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_convert_untagged_to_js_primitive_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        let reps = ConvertUntaggedToJSPrimitiveOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceConvertUntaggedToJSPrimitiveContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, ConvertUntaggedToJSPrimitiveOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_2::<
            _,
            _,
            _,
            integer_sequence_1,
            integer_sequence_4<usize>,
            0,
            1,
            2,
            3,
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
            RegisterRepresentation,
            ConvertUntaggedToJSPrimitiveOpInputInterpretation,
            CheckForMinusZeroMode,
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
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, ConvertUntaggedToJSPrimitiveOp>,
            ReduceOperationClosureConvertUntaggedToJSPrimitive { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_word_to_smi_or_deopt(
        this: *mut Self,
        args: V<Word>,
        args_2: V<EagerFrameState>,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_convert_word_to_smi_or_deopt_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        let reps = ConvertWordToSmiOrDeoptOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceConvertWordToSmiOrDeoptContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, ConvertWordToSmiOrDeoptOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_2::<
            _,
            _,
            _,
            integer_sequence_2<usize>,
            integer_sequence<usize>,
            1,
            0,
            1,
            2,
            RegisterRepresentation,
            ConvertWordToSmiOrDeoptOpInputInterpretation,
            FeedbackSource,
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
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, ConvertWordToSmiOrDeoptOp>,
            ReduceOperationClosureConvertWordToSmiOrDeopt { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_debug_break(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation::<DebugBreakOp, { OperationT::<DebugBreakOp>::OPCODE as u8 }>(&raw mut (*this).storage);
        let reps = DebugBreakOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_3(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceDebugBreakContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, DebugBreakOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>();
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, DebugBreakOp>::explode_6::<_, _, _, (), (), (), (), ()>(
            operation as *const FixedArityOperationT<0, DebugBreakOp>,
            ReduceOperationClosureStackBottom::<
                { Opcode::DebugBreak as u8 },
                ReduceDebugBreakContinuationVariableReducer,
            > {
                this_: this,
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_deoptimize(
        this: *mut Self,
        args: V<EagerFrameState>,
        args_2: *const DeoptimizeParameters,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_2::<DeoptimizeOp, _, _, { OperationT::<DeoptimizeOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
            args_2,
        );
        let reps = DeoptimizeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceDeoptimizeContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, DeoptimizeOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_1,
            integer_sequence_1,
            0,
            tuple_1<*const DeoptimizeParameters>,
            *const DeoptimizeParameters,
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
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, DeoptimizeOp>,
            ReduceOperationClosureDeoptimize { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_deoptimize_if(
        this: *mut Self,
        args: V<Word32>,
        args_2: V<EagerFrameState>,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_deoptimize_if_op(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = DeoptimizeIfOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceDeoptimizeIfContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, DeoptimizeIfOp, DeoptimizeIfOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, DeoptimizeIfOp>::explode_2_reduce_operation_closure_deoptimize_if_op(
            operation as *const FixedArityOperationT<2, DeoptimizeIfOp>,
            ReduceOperationClosureDeoptimizeIf { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_double_array_min_max(
        this: *mut Self,
        args: V<JSArray>,
        args_2: DoubleArrayMinMaxOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<
            DoubleArrayMinMaxOp,
            _,
            _,
            { OperationT::<DoubleArrayMinMaxOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = DoubleArrayMinMaxOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceDoubleArrayMinMaxContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, DoubleArrayMinMaxOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_1,
            integer_sequence_1,
            0,
            TupleDoubleArrayMinMaxOpKind,
            DoubleArrayMinMaxOpKind,
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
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
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, DoubleArrayMinMaxOp>,
            ReduceOperationClosureDoubleArrayMinMax { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_ensure_writable_fast_elements(
        this: *mut Self,
        args: V<Object>,
        args_2: V<Object>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_object::<
            EnsureWritableFastElementsOp,
            _,
            { OperationT::<EnsureWritableFastElementsOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = EnsureWritableFastElementsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceEnsureWritableFastElementsContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, EnsureWritableFastElementsOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            1,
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
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, EnsureWritableFastElementsOp>,
            ReduceOperationClosureEnsureWritableFastElements { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_find_ordered_hash_entry(
        this: *mut Self,
        args: V<Object>,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_find_ordered_hash_entry_op(&raw mut (*this).storage, args, args_2, args_3);
        let reps = FindOrderedHashEntryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceFindOrderedHashEntryContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, _, _, _, _, _, _, _>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, FindOrderedHashEntryOp>::explode_2_reduce_operation_closure_find_ordered_hash_entry_op(
            operation as *const FixedArityOperationT<2, FindOrderedHashEntryOp>,
            ReduceOperationClosureFindOrderedHashEntry { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_float64_same_value(
        this: *mut Self,
        args: V<Float64>,
        args_2: V<Float64>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_with_2_args::<
            Float64SameValueOp,
            _,
            _,
            { OperationT::<Float64SameValueOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = Float64SameValueOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceFloat64SameValueContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, Float64SameValueOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            1,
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
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, Float64SameValueOp>,
            ReduceOperationClosureFloat64SameValue { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_float_binop<const N: usize>(
        this: *mut Self,
        args: V<FloatWithBits<N>>,
        args_2: V<FloatWithBits<N>>,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex
    where
        FixedArityOperationT<2, FloatBinopOp>: Explode_7<
                N,
                ReduceOperationClosure_2<
                    { Opcode::FloatBinop as u8 },
                    ReduceFloatBinopContinuationExplicitTruncationReducer,
                    V<FloatWithBits<N>>,
                    V<FloatWithBits<N>>,
                    FloatBinopOpKind,
                    FloatRepresentation,
                >,
            >,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_float_binop_op(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = FloatBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceFloatBinopContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, FloatBinopOp, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        <FixedArityOperationT<2, FloatBinopOp> as Explode_7<
            N,
            ReduceOperationClosure_2<
                { Opcode::FloatBinop as u8 },
                ReduceFloatBinopContinuationExplicitTruncationReducer,
                V<FloatWithBits<N>>,
                V<FloatWithBits<N>>,
                FloatBinopOpKind,
                FloatRepresentation,
            >,
        >>::explode(
            operation as *const FixedArityOperationT<2, FloatBinopOp>,
            ReduceOperationClosure_2::<
                { Opcode::FloatBinop as u8 },
                ReduceFloatBinopContinuationExplicitTruncationReducer,
                V<FloatWithBits<N>>,
                V<FloatWithBits<N>>,
                FloatBinopOpKind,
                FloatRepresentation,
            > {
                this_: this,
                _of: PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_float_is(
        this: *mut Self,
        args: V<Float>,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_float_representation::<FloatIsOp, _, { OperationT::<FloatIsOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
        );
        let reps = FloatIsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceFloatIsContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, FloatIsOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, FloatIsOp>::explode_1_float_is_op_identity_mapper(
            operation as *const FixedArityOperationT<1, FloatIsOp>,
            ReduceOperationClosureFloatIs { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_float_unary<const N: usize>(
        this: *mut Self,
        args: V<FloatWithBits<N>>,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex
    where
        FixedArityOperationT<1, FloatUnaryOp>: Explode_2<
                N,
                ReduceOperationClosure<
                    { Opcode::FloatUnary as u8 },
                    ReduceFloatUnaryContinuationVariableReducer,
                    V<FloatWithBits<N>>,
                    FloatUnaryOpKind,
                    FloatRepresentation,
                >,
            >,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_float_unary_op(&raw mut (*this).storage, args, args_2, args_3);
        let reps = FloatUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceFloatUnaryContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, FloatUnaryOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        <FixedArityOperationT<1, FloatUnaryOp> as Explode_2<
            N,
            ReduceOperationClosure<
                { Opcode::FloatUnary as u8 },
                ReduceFloatUnaryContinuationVariableReducer,
                V<FloatWithBits<N>>,
                FloatUnaryOpKind,
                FloatRepresentation,
            >,
        >>::explode(
            operation as *const FixedArityOperationT<1, FloatUnaryOp>,
            ReduceOperationClosure::<
                { Opcode::FloatUnary as u8 },
                ReduceFloatUnaryContinuationVariableReducer,
                V<FloatWithBits<N>>,
                FloatUnaryOpKind,
                FloatRepresentation,
            > {
                this_: this,
                _of: PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_constant(this: *mut Self, args: FrameConstantOpKind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_4::<FrameConstantOp, _, { OperationT::<FrameConstantOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
        );
        let reps = FrameConstantOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_3(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceFrameConstantContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, FrameConstantOp, FrameConstantOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_3::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_0<usize>,
            integer_sequence_1,
            TupleFrameConstantOpKind,
            FrameConstantOpKind,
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
        >(
            operation as *const FixedArityOperationT<0, FrameConstantOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::FrameConstant as u8 },
                ReduceFrameConstantContinuationVariableReducer,
                FrameConstantOpKind,
            > {
                this_: this,
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_get_continuation_preserved_embedder_data(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation::<
            GetContinuationPreservedEmbedderDataOp,
            { OperationT::<GetContinuationPreservedEmbedderDataOp>::OPCODE as u8 },
        >(&raw mut (*this).storage);
        let reps = GetContinuationPreservedEmbedderDataOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_3(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceGetContinuationPreservedEmbedderDataContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GetContinuationPreservedEmbedderDataOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>();
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, GetContinuationPreservedEmbedderDataOp>::explode_6::<_, _, _, (), (), (), (), ()>(
            operation as *const FixedArityOperationT<0, GetContinuationPreservedEmbedderDataOp>,
            ReduceOperationClosureStackBottom::<
                { Opcode::GetContinuationPreservedEmbedderData as u8 },
                ReduceGetContinuationPreservedEmbedderDataContinuationVariableReducer,
            > {
                this_: this,
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_goto_op(&raw mut (*this).storage, args, args_2);
        let reps = GotoOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_3(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceGotoContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2).base;
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, GotoOp>::explode_0_goto_op(
            operation as *const FixedArityOperationT<0, GotoOp>,
            ReduceOperationClosureGraphEmitter::<
                { Opcode::Goto as u8 },
                ReduceGotoContinuationExplicitTruncationReducer,
                *mut Block,
                bool,
            > {
                this_: this,
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_load_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5, args_6, args_7);
        let reps = LoadOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_4(operation as *mut OperationT<LoadOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, AssemblerSimplifiedOptimizationReducer, LoadOp, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7);
        }
        let mut mapper = rt::room!(IdentityMapper);
        LoadOp::explode::<_, _, _, ()>(
            operation,
            ReduceOperationClosureLoad { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_data_view_element(
        this: *mut Self,
        args: V<Object>,
        args_2: V<Word64>,
        args_3: V<Word64>,
        args_4: V<Word32>,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_load_data_view_element_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = LoadDataViewElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_6(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadDataViewElementContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, LoadDataViewElementOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_2::<
            _,
            _,
            _,
            integer_sequence_4<usize>,
            integer_sequence_1,
            1,
            2,
            3,
            0,
            tuple_1_5,
            ExternalArrayType,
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
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<4, LoadDataViewElementOp>,
            ReduceOperationClosureLoadDataViewElement { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_dictionary_field(
        this: *mut Self,
        args: V<JSReceiver>,
        args_2: V<Object>,
        args_3: V<Context>,
        args_4: V<LazyFrameState>,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_load_dictionary_field_op(
            &raw mut (*this).storage,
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
        let reps = LoadDictionaryFieldOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_6(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadDictionaryFieldContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, _, _, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, DidntThrowOp, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<4, LoadDictionaryFieldOp>::explode_6::<_, _, _, (), ()>(
            operation as *const FixedArityOperationT<4, LoadDictionaryFieldOp>,
            ReduceOperationClosureLoadDictionaryField { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_external_pointer(
        this: *mut Self,
        args: V<Word32>,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_load_external_pointer_op(&raw mut (*this).storage, args, args_2);
        let reps = LoadExternalPointerOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadExternalPointerContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, LoadExternalPointerOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_1,
            integer_sequence_1,
            0,
            TupleExternalPointerTagRange,
            CppHeapPointerTagRange,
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
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, LoadExternalPointerOp>,
            ReduceOperationClosureLoadExternalPointer { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_field_by_index(this: *mut Self, args: V<Object>, args_2: V<Word32>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_object::<
            LoadFieldByIndexOp,
            _,
            { OperationT::<LoadFieldByIndexOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = LoadFieldByIndexOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadFieldByIndexContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, LoadFieldByIndexOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            1,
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
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, LoadFieldByIndexOp>,
            ReduceOperationClosureLoadFieldByIndex { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_message(this: *mut Self, args: V<Word64>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_with_arg::<LoadMessageOp, _, { OperationT::<LoadMessageOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
        );
        let reps = LoadMessageOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadMessageContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, LoadMessageOp, LoadMessageOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_3::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_1,
            integer_sequence_0<usize>,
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
        >(
            operation as *const FixedArityOperationT<1, LoadMessageOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::LoadMessage as u8 },
                ReduceLoadMessageContinuationVariableReducer,
                V<Word64>,
            > {
                this_: this,
                _of: PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_root_register(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation::<LoadRootRegisterOp, { OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
        );
        let reps = LoadRootRegisterOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_3(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadRootRegisterContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, LoadRootRegisterOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>();
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, LoadRootRegisterOp>::explode_6::<_, _, _, (), (), (), (), ()>(
            operation as *const FixedArityOperationT<0, LoadRootRegisterOp>,
            ReduceOperationClosureStackBottom::<
                { Opcode::LoadRootRegister as u8 },
                ReduceLoadRootRegisterContinuationExplicitTruncationReducer,
            > {
                this_: this,
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_stack_argument(this: *mut Self, args: V<Object>, args_2: V<Word64>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_object::<
            LoadStackArgumentOp,
            _,
            { OperationT::<LoadStackArgumentOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = LoadStackArgumentOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadStackArgumentContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, LoadStackArgumentOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            1,
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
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
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, LoadStackArgumentOp>,
            ReduceOperationClosureLoadStackArgument { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_stack_pointer(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation::<LoadStackPointerOp, { OperationT::<LoadStackPointerOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
        );
        let reps = LoadStackPointerOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_3(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadStackPointerContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, LoadStackPointerOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>();
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, LoadStackPointerOp>::explode_6::<_, _, _, (), (), (), (), ()>(
            operation as *const FixedArityOperationT<0, LoadStackPointerOp>,
            ReduceOperationClosureStackBottom::<
                { Opcode::LoadStackPointer as u8 },
                ReduceLoadStackPointerContinuationVariableReducer,
            > {
                this_: this,
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_trusted_pointer(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: V<Word64>,
        args_3: LoadOpKind,
        args_4: CppHeapPointerTagRange,
        args_5: i32,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_load_trusted_pointer_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = LoadTrustedPointerOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadTrustedPointerContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, LoadTrustedPointerOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_2::<
            _,
            _,
            _,
            integer_sequence_2<usize>,
            integer_sequence<usize>,
            1,
            0,
            1,
            2,
            LoadOpKind,
            CppHeapPointerTagRange,
            i32,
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
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, LoadTrustedPointerOp>,
            ReduceOperationClosureLoadTrustedPointer { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_typed_element(
        this: *mut Self,
        args: OpIndex,
        args_2: V<Object>,
        args_3: V<Word64>,
        args_4: V<Word64>,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_load_typed_element_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = LoadTypedElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_6(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadTypedElementContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, LoadTypedElementOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_2::<
            _,
            _,
            _,
            integer_sequence_4<usize>,
            integer_sequence_1,
            1,
            2,
            3,
            0,
            tuple_1_5,
            ExternalArrayType,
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
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<4, LoadTypedElementOp>,
            ReduceOperationClosureLoadTypedElement { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_major_gc_for_compiler_testing(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation::<
            MajorGCForCompilerTestingOp,
            { OperationT::<MajorGCForCompilerTestingOp>::OPCODE as u8 },
        >(&raw mut (*this).storage);
        let reps = MajorGCForCompilerTestingOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_3(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceMajorGCForCompilerTestingContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, MajorGCForCompilerTestingOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>();
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, MajorGCForCompilerTestingOp>::explode_6::<_, _, _, (), (), (), (), ()>(
            operation as *const FixedArityOperationT<0, MajorGCForCompilerTestingOp>,
            ReduceOperationClosureStackBottom::<
                { Opcode::MajorGCForCompilerTesting as u8 },
                ReduceMajorGCForCompilerTestingContinuationVariableReducer,
            > {
                this_: this,
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_make_tuple(this: *mut Self, args: ConstVector<V<Any>>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_make_tuple_op(&raw mut (*this).storage, args);
        let reps = MakeTupleOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_4(operation as *mut OperationT<MakeTupleOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceMakeTupleContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, MakeTupleOp, MakeTupleOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        MakeTupleOp::explode::<_, _, _, (), (), (), (), (), (), (), ()>(
            operation,
            ReduceOperationClosureMakeTuple { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_maybe_grow_fast_elements(
        this: *mut Self,
        args: V<Object>,
        args_2: V<Object>,
        args_3: V<Word32>,
        args_4: V<Word32>,
        args_5: V<EagerFrameState>,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_maybe_grow_fast_elements_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        let reps = MaybeGrowFastElementsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_7(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceMaybeGrowFastElementsContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, AssemblerSimplifiedOptimizationReducer, MaybeGrowFastElementsOp, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_5::<
            _,
            _,
            _,
            integer_sequence_5<usize>,
            integer_sequence_2<usize>,
            2,
            3,
            4,
            0,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<5, MaybeGrowFastElementsOp>,
            ReduceOperationClosureMaybeGrowFastElements { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_memory_barrier(this: *mut Self, args: AtomicMemoryOrder) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_4::<MemoryBarrierOp, _, { OperationT::<MemoryBarrierOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
        );
        let reps = MemoryBarrierOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_3(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceMemoryBarrierContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, MemoryBarrierOp, MemoryBarrierOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_3::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_0<usize>,
            integer_sequence_1,
            tuple_1_6,
            AtomicMemoryOrder,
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
        >(
            operation as *const FixedArityOperationT<0, MemoryBarrierOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::MemoryBarrier as u8 },
                ReduceMemoryBarrierContinuationVariableReducer,
                AtomicMemoryOrder,
            > {
                this_: this,
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_new_arguments_elements(
        this: *mut Self,
        args: V<Smi>,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_3::<
            NewArgumentsElementsOp,
            _,
            _,
            _,
            { OperationT::<NewArgumentsElementsOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = NewArgumentsElementsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceNewArgumentsElementsContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, _, _, _, _, _, _, _>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, NewArgumentsElementsOp>::explode_1_new_arguments_elements_op_identity_mapper(
            operation as *const FixedArityOperationT<1, NewArgumentsElementsOp>,
            ReduceOperationClosureNewArgumentsElements { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_new_array(
        this: *mut Self,
        args: V<Word64>,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_3::<NewArrayOp, _, _, _, { OperationT::<NewArrayOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
        );
        let reps = NewArrayOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceNewArrayContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, _, _, _, _, _, _, _>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, NewArrayOp>::explode_1_new_array_op_identity_mapper(
            operation as *const FixedArityOperationT<1, NewArrayOp>,
            ReduceOperationClosureNewArray { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_new_cons_string(
        this: *mut Self,
        args: V<Word32>,
        args_2: V<String>,
        args_3: V<String>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_with_3_args::<
            NewConsStringOp,
            _,
            _,
            _,
            { OperationT::<NewConsStringOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = NewConsStringOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceNewConsStringContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, _, _, _, _, _, _, _>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, NewConsStringOp>::explode_3_identity_mapper(
            operation as *const FixedArityOperationT<3, NewConsStringOp>,
            ReduceOperationClosureNewConsString { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_object_is(
        this: *mut Self,
        args: V<Object>,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_2::<ObjectIsOp, _, _, _, { OperationT::<ObjectIsOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
        );
        let reps = ObjectIsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceObjectIsContinuationVariableReducer::new(
                this as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            )
            .reduce_object(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, ObjectIsOp>::explode_1_object_is_op_identity_mapper(
            operation as *const FixedArityOperationT<1, ObjectIsOp>,
            ReduceOperationClosureObjectIs { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_object_is_numeric_value(
        this: *mut Self,
        args: V<Object>,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_float_representation::<
            ObjectIsNumericValueOp,
            _,
            { OperationT::<ObjectIsNumericValueOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = ObjectIsNumericValueOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceObjectIsNumericValueContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, ObjectIsNumericValueOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, ObjectIsNumericValueOp>::explode_1_object_is_numeric_value_op_reduce_operation_closure(
            operation as *const FixedArityOperationT<1, ObjectIsNumericValueOp>,
            ReduceOperationClosureObjectIsNumericValue { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_osr_value(this: *mut Self, args: i32) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_4::<OsrValueOp, _, { OperationT::<OsrValueOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
        );
        let reps = OsrValueOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_3(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceOsrValueContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, OsrValueOp, OsrValueOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_3::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_0<usize>,
            integer_sequence_1,
            tuple_1_3,
            i32,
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
        >(
            operation as *const FixedArityOperationT<0, OsrValueOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::OsrValue as u8 },
                ReduceOsrValueContinuationVariableReducer,
                i32,
            > {
                this_: this,
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_overflow_checked_binop<const N: usize>(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: V<WordWithBits<N>>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        FixedArityOperationT<2, OverflowCheckedBinopOp>: Explode_8<
                N,
                ReduceOperationClosure_2<
                    { Opcode::OverflowCheckedBinop as u8 },
                    ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
                    V<WordWithBits<N>>,
                    V<WordWithBits<N>>,
                    OverflowCheckedBinopOpKind,
                    WordRepresentation,
                >,
            >,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_2::<
            OverflowCheckedBinopOp,
            _,
            _,
            { OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = OverflowCheckedBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, OverflowCheckedBinopOp, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        <FixedArityOperationT<2, OverflowCheckedBinopOp> as Explode_8<
            N,
            ReduceOperationClosure_2<
                { Opcode::OverflowCheckedBinop as u8 },
                ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
                V<WordWithBits<N>>,
                V<WordWithBits<N>>,
                OverflowCheckedBinopOpKind,
                WordRepresentation,
            >,
        >>::explode(
            operation as *const FixedArityOperationT<2, OverflowCheckedBinopOp>,
            ReduceOperationClosure_2::<
                { Opcode::OverflowCheckedBinop as u8 },
                ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
                V<WordWithBits<N>>,
                V<WordWithBits<N>>,
                OverflowCheckedBinopOpKind,
                WordRepresentation,
            > {
                this_: this,
                _of: PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_overflow_checked_unary<const N: usize>(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex
    where
        FixedArityOperationT<1, OverflowCheckedUnaryOp>: Explode_5<
                N,
                ReduceOperationClosure<
                    { Opcode::OverflowCheckedUnary as u8 },
                    ReduceOverflowCheckedUnaryContinuationVariableReducer,
                    V<WordWithBits<N>>,
                    OverflowCheckedUnaryOpKind,
                    WordRepresentation,
                >,
            >,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_word_representation::<
            OverflowCheckedUnaryOp,
            _,
            _,
            { OperationT::<OverflowCheckedUnaryOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = OverflowCheckedUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceOverflowCheckedUnaryContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, OverflowCheckedUnaryOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        <FixedArityOperationT<1, OverflowCheckedUnaryOp> as Explode_5<
            N,
            ReduceOperationClosure<
                { Opcode::OverflowCheckedUnary as u8 },
                ReduceOverflowCheckedUnaryContinuationVariableReducer,
                V<WordWithBits<N>>,
                OverflowCheckedUnaryOpKind,
                WordRepresentation,
            >,
        >>::explode(
            operation as *const FixedArityOperationT<1, OverflowCheckedUnaryOp>,
            ReduceOperationClosure::<
                { Opcode::OverflowCheckedUnary as u8 },
                ReduceOverflowCheckedUnaryContinuationVariableReducer,
                V<WordWithBits<N>>,
                OverflowCheckedUnaryOpKind,
                WordRepresentation,
            > {
                this_: this,
                _of: PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_parameter(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_parameter_op(&raw mut (*this).storage, args, args_2, args_3);
        let reps = ParameterOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_3(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceParameterContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, ParameterOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ()>(args, args_2, args_3);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, ParameterOp>::explode_0_parameter_op(
            operation as *const FixedArityOperationT<0, ParameterOp>,
            ReduceOperationClosureParameter { this_: this, _of: PhantomData },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_pending_loop_phi(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize::<PendingLoopPhiOp, _, { OperationT::<PendingLoopPhiOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
            args_2,
        );
        let reps = PendingLoopPhiOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReducePendingLoopPhiContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, AssemblerSimplifiedOptimizationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_1,
            integer_sequence_1,
            0,
            TupleRegisterRepresentation,
            RegisterRepresentation,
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
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, PendingLoopPhiOp>,
            ReduceOperationClosureGraphEmitter::<
                { Opcode::PendingLoopPhi as u8 },
                ReducePendingLoopPhiContinuationExplicitTruncationReducer,
                OpIndex,
                RegisterRepresentation,
            > {
                this_: this,
                _of: PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation<const OPCODE: u8, Continuation: Copy, Ts0: Copy, Ts1: Copy, T: Copy, const N: u8>(
        this: *mut Self,
        args: Ts0,
        args_2: Ts1,
    ) -> OpIndex
    where
        *mut SmallVector<usize, 32>: CreateOperationEagerFrameState<Ts0, Ts1, T, N>,
        T: InputsRep_3
            + ExplodeAssembleOutputGraphReturnClosure<
                ReduceOperationClosureGraphEmitter<OPCODE, Continuation, Ts0, Ts1>,
                IdentityMapper,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
        Continuation: New<
                SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            > + ReduceWith2Args<Ts0, Ts1, OpIndex, (), (), (), (), (), ()>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            <*mut SmallVector<usize, 32> as CreateOperationEagerFrameState<Ts0, Ts1, T, N>>::create_operation(
                &raw mut (*this).storage,
                args,
                args_2,
            );
        let reps = <T as InputsRep_3>::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_4(operation as *mut OperationT<T>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return <Continuation as ReduceWith2Args<Ts0, Ts1, OpIndex, (), (), (), (), (), ()>>::reduce(
                <Continuation as New<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                >>::new(
                    this as *mut SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                ),
                args,
                args_2,
            );
        }
        let mut mapper = rt::room!(IdentityMapper);
        <T as ExplodeAssembleOutputGraphReturnClosure<
            ReduceOperationClosureGraphEmitter<OPCODE, Continuation, Ts0, Ts1>,
            IdentityMapper,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::explode(
            operation,
            ReduceOperationClosureGraphEmitter::<OPCODE, Continuation, Ts0, Ts1> { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_prepare_for_loop(
        this: *mut Self,
        args: V<EagerFrameState>,
        args_2: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_2::<
            PrepareForLoopOp,
            _,
            _,
            { OperationT::<PrepareForLoopOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = PrepareForLoopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReducePrepareForLoopContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, PrepareForLoopOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_1,
            integer_sequence_1,
            0,
            TupleFeedbackSource,
            FeedbackSource,
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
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
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, PrepareForLoopOp>,
            ReduceOperationClosurePrepareForLoop { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_projection(
        this: *mut Self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_projection_op(&raw mut (*this).storage, args, args_2, args_3);
        let reps = ProjectionOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceProjectionContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, ProjectionOp, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, ProjectionOp>::explode_1_projection_op_identity_mapper(
            operation as *const FixedArityOperationT<1, ProjectionOp>,
            ReduceOperationClosureProjection { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_retain(this: *mut Self, args: V<Object>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_with_arg::<RetainOp, _, { OperationT::<RetainOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
        );
        let reps = RetainOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceRetainContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, RetainOp, RetainOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_3::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_1,
            integer_sequence_0<usize>,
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
        >(
            operation as *const FixedArityOperationT<1, RetainOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::Retain as u8 },
                ReduceRetainContinuationVariableReducer,
                V<Object>,
            > {
                this_: this,
                _of: PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_rtt_canon(this: *mut Self, args: V<FixedArray>, args_2: ModuleTypeIndex) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_2::<RttCanonOp, _, _, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
            args_2,
        );
        let reps = RttCanonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceRttCanonContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, RttCanonOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_1,
            integer_sequence_1,
            0,
            TupleModuleTypeIndex,
            ModuleTypeIndex,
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
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, RttCanonOp>,
            ReduceOperationClosureRttCanon { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_runtime_abort(this: *mut Self, args: AbortReason) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_4::<RuntimeAbortOp, _, { OperationT::<RuntimeAbortOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
        );
        let reps = RuntimeAbortOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_3(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceRuntimeAbortContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, RuntimeAbortOp, RuntimeAbortOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_3::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_0<usize>,
            integer_sequence_1,
            TupleAbortReason,
            AbortReason,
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
        >(
            operation as *const FixedArityOperationT<0, RuntimeAbortOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::RuntimeAbort as u8 },
                ReduceRuntimeAbortContinuationVariableReducer,
                AbortReason,
            > {
                this_: this,
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_same_value(
        this: *mut Self,
        args: V<Object>,
        args_2: V<Object>,
        args_3: SameValueOpMode,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v::<SameValueOp, _, _, _, { OperationT::<SameValueOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
        );
        let reps = SameValueOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSameValueContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, SameValueOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, SameValueOp>::explode_2_reduce_operation_closure_same_value_op(
            operation as *const FixedArityOperationT<2, SameValueOp>,
            ReduceOperationClosureSameValue { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_select<T: Copy, U: Copy>(
        this: *mut Self,
        args: V<Word32>,
        args_2: V<T>,
        args_3: V<U>,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex
    where
        *mut SmallVector<usize, 32>: CreateOperationWord32Undefined<T, U, V<T>, V<U>>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            <*mut SmallVector<usize, 32> as CreateOperationWord32Undefined<T, U, V<T>, V<U>>>::create_operation(
                &raw mut (*this).storage,
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
            );
        let reps = SelectOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSelectContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, SelectOp, SelectOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_4::<
            _,
            _,
            _,
            integer_sequence<usize>,
            integer_sequence<usize>,
            2,
            0,
            1,
            2,
            RegisterRepresentation,
            BranchHint,
            SelectOpImplementation,
            (),
            (),
            (),
            SelectOpImplementation,
            (),
            (),
            (),
            SelectOpImplementation,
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
        >(
            operation as *const FixedArityOperationT<3, SelectOp>,
            ReduceOperationClosureV::<
                { Opcode::Select as u8 },
                ReduceSelectContinuationExplicitTruncationReducer,
                V<Word32>,
                V<T>,
                V<U>,
                RegisterRepresentation,
                BranchHint,
                SelectOpImplementation,
            > {
                this_: this,
                _of: PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_set_continuation_preserved_embedder_data(
        this: *mut Self,
        args: V<Object>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_with_arg::<
            SetContinuationPreservedEmbedderDataOp,
            _,
            { OperationT::<SetContinuationPreservedEmbedderDataOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args);
        let reps = SetContinuationPreservedEmbedderDataOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSetContinuationPreservedEmbedderDataContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, SetContinuationPreservedEmbedderDataOp, SetContinuationPreservedEmbedderDataOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_3::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_1,
            integer_sequence_0<usize>,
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
        >(
            operation as *const FixedArityOperationT<1, SetContinuationPreservedEmbedderDataOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::SetContinuationPreservedEmbedderData as u8 },
                ReduceSetContinuationPreservedEmbedderDataContinuationVariableReducer,
                V<Object>,
            > {
                this_: this,
                _of: PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_set_stack_pointer(this: *mut Self, args: V<Word64>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_set_stack_pointer_op(&raw mut (*this).storage, args);
        let reps = SetStackPointerOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSetStackPointerContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, SetStackPointerOp, SetStackPointerOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, AssemblerSimplifiedOptimizationReducer, ()>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_3::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_1,
            integer_sequence_0<usize>,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, SetStackPointerOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::SetStackPointer as u8 },
                ReduceSetStackPointerContinuationVariableReducer,
                V<Word64>,
            > {
                this_: this,
                _of: PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_shift<T: Copy>(
        this: *mut Self,
        args: V<T>,
        args_2: V<Word32>,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        *mut SmallVector<usize, 32>: CreateOperationWord32<T, V<T>>,
        FixedArityOperationT<2, ShiftOp>: Explode_4<
                T,
                ReduceOperationClosure_2<
                    { Opcode::Shift as u8 },
                    ReduceShiftContinuationExplicitTruncationReducer,
                    V<T>,
                    V<Word32>,
                    ShiftOpKind,
                    WordRepresentation,
                >,
            >,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = <*mut SmallVector<usize, 32> as CreateOperationWord32<T, V<T>>>::create_operation(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
        );
        let reps = ShiftOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceShiftContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, ShiftOp, ShiftOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        <FixedArityOperationT<2, ShiftOp> as Explode_4<
            T,
            ReduceOperationClosure_2<
                { Opcode::Shift as u8 },
                ReduceShiftContinuationExplicitTruncationReducer,
                V<T>,
                V<Word32>,
                ShiftOpKind,
                WordRepresentation,
            >,
        >>::explode(
            operation as *const FixedArityOperationT<2, ShiftOp>,
            ReduceOperationClosure_2::<
                { Opcode::Shift as u8 },
                ReduceShiftContinuationExplicitTruncationReducer,
                V<T>,
                V<Word32>,
                ShiftOpKind,
                WordRepresentation,
            > {
                this_: this,
                _of: PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_binop(
        this: *mut Self,
        args: V<Simd128>,
        args_2: V<Simd128>,
        args_3: Simd128BinopOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v::<Simd128BinopOp, _, _, _, { OperationT::<Simd128BinopOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
        );
        let reps = Simd128BinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSimd128BinopContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, Simd128BinopOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, Simd128BinopOp>::explode_2_reduce_operation_closure_simd128_binop_op(
            operation as *const FixedArityOperationT<2, Simd128BinopOp>,
            ReduceOperationClosureSimd128Binop { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_extract_lane(
        this: *mut Self,
        args: V<Simd128>,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_2::<
            Simd128ExtractLaneOp,
            _,
            _,
            _,
            { OperationT::<Simd128ExtractLaneOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = Simd128ExtractLaneOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSimd128ExtractLaneContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, Simd128ExtractLaneOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, Simd128ExtractLaneOp>::explode_1_simd128_extract_lane_op_identity_mapper(
            operation as *const FixedArityOperationT<1, Simd128ExtractLaneOp>,
            ReduceOperationClosureSimd128ExtractLane { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_replace_lane(
        this: *mut Self,
        args: V<Simd128>,
        args_2: V<Any>,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_simd128_replace_lane_op(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = Simd128ReplaceLaneOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSimd128ReplaceLaneContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, Simd128ReplaceLaneOp, Simd128ReplaceLaneOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, AssemblerSimplifiedOptimizationReducer, ()>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, Simd128ReplaceLaneOp>::explode_2_reduce_operation_closure_simd128_replace_lane_op(
            operation as *const FixedArityOperationT<2, Simd128ReplaceLaneOp>,
            ReduceOperationClosureSimd128ReplaceLane { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_shift(
        this: *mut Self,
        args: V<Simd128>,
        args_2: V<Word32>,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v::<Simd128ShiftOp, _, _, _, { OperationT::<Simd128ShiftOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
        );
        let reps = Simd128ShiftOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSimd128ShiftContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, Simd128ShiftOp, (), (), (), (), ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, Simd128ShiftOp>::explode_2_reduce_operation_closure_simd128_shift_op(
            operation as *const FixedArityOperationT<2, Simd128ShiftOp>,
            ReduceOperationClosureSimd128Shift { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_splat(this: *mut Self, args: V<Any>, args_2: Simd128SplatOpKind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<Simd128SplatOp, _, _, { OperationT::<Simd128SplatOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
            args_2,
        );
        let reps = Simd128SplatOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSimd128SplatContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, Simd128SplatOp, (), (), (), (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_1,
            integer_sequence_1,
            0,
            TupleSimd128SplatOpKind,
            Simd128SplatOpKind,
            AssemblerSimplifiedOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
            (),
            (),
            (),
            (),
            (),
            (),
            ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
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
        >(
            operation as *const FixedArityOperationT<1, Simd128SplatOp>,
            ReduceOperationClosureSimd128Splat { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_ternary(
        this: *mut Self,
        args: V<Simd128>,
        args_2: V<Simd128>,
        args_3: V<Simd128>,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_3::<
            Simd128TernaryOp,
            _,
            _,
            _,
            _,
            { OperationT::<Simd128TernaryOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = Simd128TernaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSimd128TernaryContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, Simd128TernaryOp, Simd128TernaryOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, AssemblerSimplifiedOptimizationReducer, ()>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, Simd128TernaryOp>::explode_3_identity_mapper(
            operation as *const FixedArityOperationT<3, Simd128TernaryOp>,
            ReduceOperationClosureSimd128Ternary { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_test(
        this: *mut Self,
        args: V<Simd128>,
        args_2: Simd128TestOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<Simd128TestOp, _, _, { OperationT::<Simd128TestOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
            args_2,
        );
        let reps = Simd128TestOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSimd128TestContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, Simd128TestOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_1,
            integer_sequence_1,
            0,
            TupleSimd128TestOpKind,
            Simd128TestOpKind,
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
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
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, Simd128TestOp>,
            ReduceOperationClosureSimd128Test { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_unary(
        this: *mut Self,
        args: V<Simd128>,
        args_2: Simd128UnaryOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<Simd128UnaryOp, _, _, { OperationT::<Simd128UnaryOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
            args_2,
        );
        let reps = Simd128UnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSimd128UnaryContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, Simd128UnaryOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_1,
            integer_sequence_1,
            0,
            TupleSimd128UnaryOpKind,
            Simd128UnaryOpKind,
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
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
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, Simd128UnaryOp>,
            ReduceOperationClosureSimd128Unary { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_stack_pointer_greater_than(
        this: *mut Self,
        args: V<Word64>,
        args_2: StackCheckKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<
            StackPointerGreaterThanOp,
            _,
            _,
            { OperationT::<StackPointerGreaterThanOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = StackPointerGreaterThanOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStackPointerGreaterThanContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, StackPointerGreaterThanOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_1,
            integer_sequence_1,
            0,
            TupleStackCheckKind,
            StackCheckKind,
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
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
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, StackPointerGreaterThanOp>,
            ReduceOperationClosureStackPointerGreaterThan { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_stack_slot(this: *mut Self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_stack_slot_op(&raw mut (*this).storage, args, args_2, args_3);
        let reps = StackSlotOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_3(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStackSlotContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, StackSlotOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, StackSlotOp>::explode_0_stack_slot_op_identity_mapper(
            operation as *const FixedArityOperationT<0, StackSlotOp>,
            ReduceOperationClosureStackSlot { this_: this, _of: PhantomData },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_static_assert(this: *mut Self, args: V<Word32>, args_2: *const i8) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_2::<
            StaticAssertOp,
            _,
            _,
            { OperationT::<StaticAssertOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = StaticAssertOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStaticAssertContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, StaticAssertOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_1,
            integer_sequence_1,
            0,
            tuple_1<*const i8>,
            *const i8,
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
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, StaticAssertOp>,
            ReduceOperationClosureStaticAssert { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_store(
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
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_store_op(
            &raw mut (*this).storage,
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
        let reps = StoreOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_4(operation as *mut OperationT<StoreOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStoreContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, (), (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11);
        }
        let mut mapper = rt::room!(IdentityMapper);
        StoreOp::explode(operation, ReduceOperationClosureStore { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn reduce_operation_store_data_view_element(
        this: *mut Self,
        args: V<Object>,
        args_2: V<Word64>,
        args_3: V<Word64>,
        args_4: OpIndex,
        args_5: V<Word32>,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_store_data_view_element_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        let reps = StoreDataViewElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_7(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStoreDataViewElementContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, StoreDataViewElementOp, StoreDataViewElementOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_4::<
            _,
            _,
            _,
            integer_sequence_5<usize>,
            integer_sequence_1,
            2,
            3,
            4,
            0,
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
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<5, StoreDataViewElementOp>,
            ReduceOperationClosureStoreDataViewElement { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_store_message(this: *mut Self, args: V<Word64>, args_2: V<Object>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_with_2_args::<
            StoreMessageOp,
            _,
            _,
            { OperationT::<StoreMessageOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = StoreMessageOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStoreMessageContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, StoreMessageOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            1,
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
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, StoreMessageOp>,
            ReduceOperationClosureStoreMessage { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_store_typed_element(
        this: *mut Self,
        args: OpIndex,
        args_2: V<Object>,
        args_3: V<Word64>,
        args_4: V<Word64>,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_store_typed_element_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        let reps = StoreTypedElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_7(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStoreTypedElementContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, StoreTypedElementOp, StoreTypedElementOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_4::<
            _,
            _,
            _,
            integer_sequence_5<usize>,
            integer_sequence_1,
            2,
            3,
            4,
            0,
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
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<5, StoreTypedElementOp>,
            ReduceOperationClosureStoreTypedElement { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_at(
        this: *mut Self,
        args: V<String>,
        args_2: V<Word64>,
        args_3: StringAtOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v::<StringAtOp, _, _, _, { OperationT::<StringAtOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
        );
        let reps = StringAtOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringAtContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, _, _, _, _, _, _, _>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, StringAtOp>::explode_2_reduce_operation_closure_string_at_op(
            operation as *const FixedArityOperationT<2, StringAtOp>,
            ReduceOperationClosureStringAt { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_comparison(
        this: *mut Self,
        args: V<String>,
        args_2: V<String>,
        args_3: StringComparisonOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v::<
            StringComparisonOp,
            _,
            _,
            _,
            { OperationT::<StringComparisonOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = StringComparisonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringComparisonContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, _, _, _, _, _, _, _>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, StringComparisonOp>::explode_2_reduce_operation_closure_string_comparison_op(
            operation as *const FixedArityOperationT<2, StringComparisonOp>,
            ReduceOperationClosureStringComparison { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_concat(
        this: *mut Self,
        args: V<Smi>,
        args_2: V<String>,
        args_3: V<String>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_with_3_args::<
            StringConcatOp,
            _,
            _,
            _,
            { OperationT::<StringConcatOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = StringConcatOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringConcatContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, _, _, _, _, _, _, _>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, StringConcatOp>::explode_3_identity_mapper(
            operation as *const FixedArityOperationT<3, StringConcatOp>,
            ReduceOperationClosureStringConcat { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_from_code_point_at(
        this: *mut Self,
        args: V<String>,
        args_2: V<Word64>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_with_2_args::<
            StringFromCodePointAtOp,
            _,
            _,
            { OperationT::<StringFromCodePointAtOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = StringFromCodePointAtOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringFromCodePointAtContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, StringFromCodePointAtOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            1,
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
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
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, StringFromCodePointAtOp>,
            ReduceOperationClosureStringFromCodePointAt { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_index_of(
        this: *mut Self,
        args: V<String>,
        args_2: V<String>,
        args_3: V<Smi>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_with_3_args::<
            StringIndexOfOp,
            _,
            _,
            _,
            { OperationT::<StringIndexOfOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = StringIndexOfOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringIndexOfContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, _, _, _, _, _, _, _>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, StringIndexOfOp>::explode_3_identity_mapper(
            operation as *const FixedArityOperationT<3, StringIndexOfOp>,
            ReduceOperationClosureStringIndexOf { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_length(this: *mut Self, args: V<String>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_with_arg::<StringLengthOp, _, { OperationT::<StringLengthOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
        );
        let reps = StringLengthOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringLengthContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, StringLengthOp, StringLengthOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_3::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_1,
            integer_sequence_0<usize>,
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
        >(
            operation as *const FixedArityOperationT<1, StringLengthOp>,
            ReduceOperationClosureGraphEmitter_2::<
                { Opcode::StringLength as u8 },
                ReduceStringLengthContinuationExplicitTruncationReducer,
                V<String>,
            > {
                this_: this,
                _of: PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_locale_compare_intl(
        this: *mut Self,
        args: V<JSFunction>,
        args_2: V<Object>,
        args_3: V<Object>,
        args_4: V<Union<String, Undefined>>,
        args_5: V<LazyFrameState>,
        args_6: V<Context>,
        args_7: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_string_locale_compare_intl_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        let reps = StringLocaleCompareIntlOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StringLocaleCompareIntlOp>::inputs_mut_string_locale_compare_intl_op(
            &raw mut (*operation).base.base,
        );
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringLocaleCompareIntlContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, _, _, _, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), AssemblerSimplifiedOptimizationReducer, DidntThrowOp>(args, args_2, args_3, args_4, args_5, args_6, args_7);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_5::<
            _,
            _,
            _,
            integer_sequence_6,
            integer_sequence_1,
            2,
            3,
            4,
            5,
            0,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<6, StringLocaleCompareIntlOp>,
            ReduceOperationClosureStringLocaleCompareIntl { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_or_oddball_strict_equal(
        this: *mut Self,
        args: V<String>,
        args_2: V<String>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_string_or_oddball_strict_equal_op(&raw mut (*this).storage, args, args_2);
        let reps = StringOrOddballStrictEqualOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringOrOddballStrictEqualContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, StringOrOddballStrictEqualOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            1,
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
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, StringOrOddballStrictEqualOp>,
            ReduceOperationClosureStringOrOddballStrictEqual { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_substring(
        this: *mut Self,
        args: V<String>,
        args_2: V<Word32>,
        args_3: V<Word32>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_with_3_args::<
            StringSubstringOp,
            _,
            _,
            _,
            { OperationT::<StringSubstringOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = StringSubstringOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringSubstringContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, _, _, _, _, _, _, _>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, StringSubstringOp>::explode_3_identity_mapper(
            operation as *const FixedArityOperationT<3, StringSubstringOp>,
            ReduceOperationClosureStringSubstring { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_to_case_intl(
        this: *mut Self,
        args: V<String>,
        args_2: V<LazyFrameState>,
        args_3: V<Context>,
        args_4: StringToCaseIntlOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_string_to_case_intl_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = StringToCaseIntlOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringToCaseIntlContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, _, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, (), AssemblerSimplifiedOptimizationReducer, DidntThrowOp, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_2::<
            _,
            _,
            _,
            integer_sequence<usize>,
            integer_sequence_2<usize>,
            1,
            2,
            0,
            1,
            TupleStringToCaseIntlOpKind,
            StringToCaseIntlOpKind,
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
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
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, StringToCaseIntlOp>,
            ReduceOperationClosureStringToCaseIntl { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_switch(
        this: *mut Self,
        args: V<Word32>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_switch_op(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = SwitchOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSwitchContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, SwitchOp>::explode_1_switch_op(
            operation as *const FixedArityOperationT<1, SwitchOp>,
            ReduceOperationClosureSwitch { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_tagged_bitcast(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_register_representation::<
            TaggedBitcastOp,
            _,
            _,
            { OperationT::<TaggedBitcastOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = TaggedBitcastOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTaggedBitcastContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, TaggedBitcastOp, TaggedBitcastOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, TaggedBitcastOp>::explode_1_tagged_bitcast_op_identity_mapper(
            operation as *const FixedArityOperationT<1, TaggedBitcastOp>,
            ReduceOperationClosureTaggedBitcast { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_and_store_array_element(
        this: *mut Self,
        args: V<JSArray>,
        args_2: V<Word64>,
        args_3: V<Any>,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_transition_and_store_array_element_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        let reps = TransitionAndStoreArrayElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTransitionAndStoreArrayElementContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, TransitionAndStoreArrayElementOp, TransitionAndStoreArrayElementOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_4::<
            _,
            _,
            _,
            integer_sequence<usize>,
            integer_sequence<usize>,
            2,
            0,
            1,
            2,
            TransitionAndStoreArrayElementOpKind,
            MaybeHandle<Map>,
            MaybeHandle<Map>,
            (),
            (),
            (),
            MaybeHandle<Map>,
            (),
            (),
            (),
            MaybeHandle<Map>,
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
        >(
            operation as *const FixedArityOperationT<3, TransitionAndStoreArrayElementOp>,
            ReduceOperationClosureTransitionAndStoreArrayElement { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_elements_kind(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: ElementsTransition,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_transition_elements_kind_op(&raw mut (*this).storage, args, args_2);
        let reps = TransitionElementsKindOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTransitionElementsKindContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, TransitionElementsKindOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_1,
            integer_sequence_1,
            0,
            TupleElementsTransition,
            ElementsTransition,
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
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
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, TransitionElementsKindOp>,
            ReduceOperationClosureTransitionElementsKind { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_elements_kind_or_check_map(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: V<Map>,
        args_3: V<EagerFrameState>,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_transition_elements_kind_or_check_map_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
        );
        let reps = TransitionElementsKindOrCheckMapOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTransitionElementsKindOrCheckMapContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, TransitionElementsKindOrCheckMapOp, TransitionElementsKindOrCheckMapOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, TransitionElementsKindOrCheckMapOp>::explode_3_identity_mapper(
            operation as *const FixedArityOperationT<3, TransitionElementsKindOrCheckMapOp>,
            ReduceOperationClosureTransitionElementsKindOrCheckMap { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_trap_if(
        this: *mut Self,
        args: V<Word32>,
        args_2: OptionalV<EagerFrameState>,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_trap_if_op(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = TrapIfOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_4(operation as *mut OperationT<TrapIfOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTrapIfContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, TrapIfOp, TrapIfOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        TrapIfOp::explode::<_, _, _, ()>(
            operation,
            ReduceOperationClosureTrapIf { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_truncate_js_primitive_to_untagged(
        this: *mut Self,
        args: V<JSPrimitive>,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_2::<
            TruncateJSPrimitiveToUntaggedOp,
            _,
            _,
            _,
            { OperationT::<TruncateJSPrimitiveToUntaggedOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = TruncateJSPrimitiveToUntaggedOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTruncateJSPrimitiveToUntaggedContinuationVariableReducer::new(
                this as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            )
            .reduce_js_primitive(args, args_2, args_3)
            .base;
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_reduce_operation_closure::<_, _, _, _, _, TupleUntaggedKind_2, _>(
            operation as *const FixedArityOperationT<1, TruncateJSPrimitiveToUntaggedOp>,
            ReduceOperationClosureTruncateJSPrimitiveToUntagged { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_truncate_js_primitive_to_word32_or_deopt(
        this: *mut Self,
        args: V<JSPrimitive>,
        args_2: V<EagerFrameState>,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_truncate_js_primitive_to_word32_or_deopt_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
        );
        let reps = TruncateJSPrimitiveToWord32OrDeoptOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTruncateJSPrimitiveToWord32OrDeoptContinuationVariableReducer::new(
                this as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            )
            .reduce_js_primitive(args, args_2, args_3, args_4)
            .base;
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, TruncateJSPrimitiveToWord32OrDeoptOp>::explode_2_reduce_operation_closure_truncate_js_primitive_to_word32_or_deopt_op(operation as *const FixedArityOperationT<2, TruncateJSPrimitiveToWord32OrDeoptOp>, ReduceOperationClosureTruncateJSPrimitiveToWord32OrDeopt { this_: this, _of: PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn reduce_operation_try_change(
        this: *mut Self,
        args: V<Float>,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_try_change_op(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = TryChangeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTryChangeContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, TryChangeOp, TryChangeOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, AssemblerSimplifiedOptimizationReducer, ()>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, TryChangeOp>::explode_1_try_change_op_identity_mapper(
            operation as *const FixedArityOperationT<1, TryChangeOp>,
            ReduceOperationClosureTryChange { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_typed_array_length(
        this: *mut Self,
        args: V<JSTypedArray>,
        args_2: ElementsKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<
            TypedArrayLengthOp,
            _,
            _,
            { OperationT::<TypedArrayLengthOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = TypedArrayLengthOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTypedArrayLengthContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, TypedArrayLengthOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_1,
            integer_sequence_1,
            0,
            TupleElementsKind,
            ElementsKind,
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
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
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, TypedArrayLengthOp>,
            ReduceOperationClosureTypedArrayLength { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_unreachable(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation::<UnreachableOp, { OperationT::<UnreachableOp>::OPCODE as u8 }>(&raw mut (*this).storage);
        let reps = UnreachableOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_3(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceUnreachableContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, UnreachableOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ()>();
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, UnreachableOp>::explode_6::<_, _, _, (), (), (), (), ()>(
            operation as *const FixedArityOperationT<0, UnreachableOp>,
            ReduceOperationClosureStackBottom::<
                { Opcode::Unreachable as u8 },
                ReduceUnreachableContinuationExplicitTruncationReducer,
            > {
                this_: this,
                _of: PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_weak_collection_get(
        this: *mut Self,
        args: V<JSWeakCollection>,
        args_2: V<Object>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_with_2_args::<
            WeakCollectionGetOp,
            _,
            _,
            { OperationT::<WeakCollectionGetOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = WeakCollectionGetOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceWeakCollectionGetContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, WeakCollectionGetOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode::<
            _,
            IdentityMapper,
            _,
            _,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            1,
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
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, WeakCollectionGetOp>,
            ReduceOperationClosureWeakCollectionGet { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_word32_pair_binop(
        this: *mut Self,
        args: V<Word32>,
        args_2: V<Word32>,
        args_3: V<Word32>,
        args_4: V<Word32>,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_word32_pair_binop_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = Word32PairBinopOp::inputs_rep(operation, &raw const (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_6(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceWord32PairBinopContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, Word32PairBinopOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_2::<
            _,
            _,
            _,
            integer_sequence_4<usize>,
            integer_sequence_1,
            1,
            2,
            3,
            0,
            TupleWord32PairBinopOpKind,
            Word32PairBinopOpKind,
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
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
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<4, Word32PairBinopOp>,
            ReduceOperationClosureWord32PairBinop { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_word_binop<const N: usize>(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: V<WordWithBits<N>>,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        FixedArityOperationT<2, WordBinopOp>: Explode_6<
                N,
                ReduceOperationClosure_2<
                    { Opcode::WordBinop as u8 },
                    ReduceWordBinopContinuationExplicitTruncationReducer,
                    V<WordWithBits<N>>,
                    V<WordWithBits<N>>,
                    WordBinopOpKind,
                    WordRepresentation,
                >,
            >,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_v_2::<WordBinopOp, _, _, { OperationT::<WordBinopOp>::OPCODE as u8 }>(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
        );
        let reps = WordBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceWordBinopContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, WordBinopOp, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        <FixedArityOperationT<2, WordBinopOp> as Explode_6<
            N,
            ReduceOperationClosure_2<
                { Opcode::WordBinop as u8 },
                ReduceWordBinopContinuationExplicitTruncationReducer,
                V<WordWithBits<N>>,
                V<WordWithBits<N>>,
                WordBinopOpKind,
                WordRepresentation,
            >,
        >>::explode(
            operation as *const FixedArityOperationT<2, WordBinopOp>,
            ReduceOperationClosure_2::<
                { Opcode::WordBinop as u8 },
                ReduceWordBinopContinuationExplicitTruncationReducer,
                V<WordWithBits<N>>,
                V<WordWithBits<N>>,
                WordBinopOpKind,
                WordRepresentation,
            > {
                this_: this,
                _of: PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_word_binop_deopt_on_overflow(
        this: *mut Self,
        args: V<Word>,
        args_2: V<Word>,
        args_3: V<EagerFrameState>,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_word_binop_deopt_on_overflow_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        let reps = WordBinopDeoptOnOverflowOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceWordBinopDeoptOnOverflowContinuationVariableReducer::new(
                this as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            )
            .reduce_word(args, args_2, args_3, args_4, args_5, args_6, args_7)
            .base;
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::explode_5::<
            _,
            _,
            _,
            integer_sequence<usize>,
            integer_sequence_4<usize>,
            2,
            0,
            1,
            2,
            3,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, WordBinopDeoptOnOverflowOp>,
            ReduceOperationClosureWordBinopDeoptOnOverflow { this_: this, _of: PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_word_unary<const N: usize>(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex
    where
        FixedArityOperationT<1, WordUnaryOp>: Explode_3<
                N,
                ReduceOperationClosure<
                    { Opcode::WordUnary as u8 },
                    ReduceWordUnaryContinuationVariableReducer,
                    V<WordWithBits<N>>,
                    WordUnaryOpKind,
                    WordRepresentation,
                >,
            >,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_word_representation::<
            WordUnaryOp,
            _,
            _,
            { OperationT::<WordUnaryOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3);
        let reps = WordUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::reduce_change::<
                        _,
                        _,
                        _,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        ChangeOp,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceWordUnaryContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, WordUnaryOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        <FixedArityOperationT<1, WordUnaryOp> as Explode_3<
            N,
            ReduceOperationClosure<
                { Opcode::WordUnary as u8 },
                ReduceWordUnaryContinuationVariableReducer,
                V<WordWithBits<N>>,
                WordUnaryOpKind,
                WordRepresentation,
            >,
        >>::explode(
            operation as *const FixedArityOperationT<1, WordUnaryOp>,
            ReduceOperationClosure::<
                { Opcode::WordUnary as u8 },
                ReduceWordUnaryContinuationVariableReducer,
                V<WordWithBits<N>>,
                WordUnaryOpKind,
                WordRepresentation,
            > {
                this_: this,
                _of: PhantomData,
            },
            &raw mut mapper,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosure<const OPCODE: u8, Continuation, Ts0, Ts1, Ts2> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: PhantomData<(Continuation, Ts0, Ts1, Ts2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosureGraphEmitter<const OPCODE: u8, Continuation, Ts0, Ts1> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: PhantomData<(Continuation, Ts0, Ts1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosure_3<const OPCODE: u8, Continuation, Ts0, Ts1, Ts2, Ts3, Ts4> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3, Ts4)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosure_4<const OPCODE: u8, Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosureV<const OPCODE: u8, Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosure_2<const OPCODE: u8, Continuation, Ts0, Ts1, Ts2, Ts3> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosureGraphEmitter_2<const OPCODE: u8, Continuation, Ts0> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: PhantomData<(Continuation, Ts0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosureStackBottom<const OPCODE: u8, Continuation> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: PhantomData<Continuation>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosureStore {
    pub this_: *mut ExplicitTruncationReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosureVV<const OPCODE: u8, Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8> {
    pub this_: *mut ExplicitTruncationReducer,
    pub _of: PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOperationClosureAtomicWord32Pair {
    pub this_: *mut ExplicitTruncationReducer,
}

impl<const OPCODE: u8, Continuation: Copy> ReduceOperationClosureStackBottom<OPCODE, Continuation> {
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex
    where
        Continuation: New<
                SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            > + assembler::Reduce<OpIndex, (), (), (), (), ()>,
    {
        <Continuation as assembler::Reduce<OpIndex, (), (), (), (), ()>>::reduce(<Continuation as New<
            SimplifiedOptimizationReducer<
                VariableReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                >,
            >,
        >>::new(
            (*this).this_
                as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
        ))
    }
}

impl
    ReduceOperationClosureStackBottom<
        { Opcode::CatchBlockBegin as u8 },
        ReduceCatchBlockBeginContinuationVariableReducer,
    >
{
    #[inline]
    pub unsafe fn call_catch_block_begin(this: *const Self) -> OpIndex {
        ReduceCatchBlockBeginContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, List1, ()>().base
    }
}

impl<const OPCODE: u8, Continuation: Copy, Ts0: Copy> ReduceOperationClosureGraphEmitter_2<OPCODE, Continuation, Ts0> {
    #[inline]
    pub unsafe fn call<args_auto0: Copy, T: Copy>(this: *const Self, args: args_auto0) -> OpIndex
    where
        Continuation: New<
                SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            > + ReduceWithArgs<args_auto0, OpIndex, T, (), (), (), (), ()>,
    {
        <Continuation as ReduceWithArgs<args_auto0, OpIndex, T, (), (), (), (), ()>>::reduce(
            <Continuation as New<
                SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            >>::new(
                (*this).this_
                    as *mut SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
            ),
            args,
        )
    }
}

impl<const OPCODE: u8, Continuation: Copy, Ts0: Copy, Ts1: Copy, Ts2: Copy>
    ReduceOperationClosure<OPCODE, Continuation, Ts0, Ts1, Ts2>
{
    #[inline]
    pub unsafe fn call<
        args_auto0: Copy,
        args_auto1: Copy,
        args_auto2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
    >(
        this: *const Self,
        args: args_auto0,
        args_2: args_auto1,
        args_3: args_auto2,
    ) -> OpIndex
    where
        Continuation: New<
                SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            > + ReduceWith3Args<args_auto0, args_auto1, args_auto2, OpIndex, T, U, W, X, Y, Z>,
    {
        <Continuation as ReduceWith3Args<args_auto0, args_auto1, args_auto2, OpIndex, T, U, W, X, Y, Z>>::reduce(
            <Continuation as New<
                SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            >>::new(
                (*this).this_
                    as *mut SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
            ),
            args,
            args_2,
            args_3,
        )
    }
}

impl<const OPCODE: u8, Continuation: Copy, Ts0: Copy, Ts1: Copy>
    ReduceOperationClosureGraphEmitter<OPCODE, Continuation, Ts0, Ts1>
{
    #[inline]
    pub unsafe fn call<args_auto0: Copy, args_auto1: Copy, T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        args: args_auto0,
        args_2: args_auto1,
    ) -> OpIndex
    where
        Continuation: New<
                SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            > + ReduceWith2Args<args_auto0, args_auto1, OpIndex, T, U, V, (), (), ()>,
    {
        <Continuation as ReduceWith2Args<args_auto0, args_auto1, OpIndex, T, U, V, (), (), ()>>::reduce(
            <Continuation as New<
                SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            >>::new(
                (*this).this_
                    as *mut SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
            ),
            args,
            args_2,
        )
    }
}

impl
    ReduceOperationClosureGraphEmitter<
        { Opcode::Goto as u8 },
        ReduceGotoContinuationExplicitTruncationReducer,
        *mut Block,
        bool,
    >
{
    #[inline]
    pub unsafe fn call_block(this: *const Self, args: *mut Block, args_2: bool) -> OpIndex {
        ReduceGotoContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2).base
    }
}

impl<const OPCODE: u8, Continuation: Copy, Ts0: Copy, Ts1: Copy, Ts2: Copy, Ts3: Copy>
    ReduceOperationClosure_2<OPCODE, Continuation, Ts0, Ts1, Ts2, Ts3>
{
    #[inline]
    pub unsafe fn call<args_auto1: Copy, args_auto2: Copy, args_auto3: Copy, T: Copy>(
        this: *const Self,
        args: OpIndex,
        args_2: args_auto1,
        args_3: args_auto2,
        args_4: args_auto3,
    ) -> OpIndex
    where
        Continuation: New<
                SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            > + ReduceWith4Args<OpIndex, args_auto1, args_auto2, args_auto3, OpIndex, T, (), (), (), (), 0, ()>,
    {
        <Continuation as ReduceWith4Args<
            OpIndex,
            args_auto1,
            args_auto2,
            args_auto3,
            OpIndex,
            T,
            (),
            (),
            (),
            (),
            0,
            (),
        >>::reduce(
            <Continuation as New<
                SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            >>::new(
                (*this).this_
                    as *mut SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
            ),
            args,
            args_2,
            args_3,
            args_4,
        )
    }
}

impl<const OPCODE: u8, Continuation: Copy, Ts0: Copy, Ts1: Copy, Ts2: Copy, Ts3: Copy, Ts4: Copy, Ts5: Copy, Ts6: Copy>
    ReduceOperationClosure_4<OPCODE, Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6>
{
    #[inline]
    pub unsafe fn call<args_auto1: Copy, args_auto2: Copy, args_auto3: Copy, args_auto4: Copy, args_auto5: Copy>(
        this: *const Self,
        args: OpIndex,
        args_2: args_auto1,
        args_3: args_auto2,
        args_4: args_auto3,
        args_5: args_auto4,
        args_6: args_auto5,
        args_7: Ts6,
    ) -> OpIndex
    where
        Continuation: New<
                SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            > + ReduceWith7Args<
                OpIndex,
                args_auto1,
                args_auto2,
                args_auto3,
                args_auto4,
                args_auto5,
                Ts6,
                OpIndex,
                (),
                (),
                (),
                (),
                (),
            >,
    {
        <Continuation as ReduceWith7Args<
            OpIndex,
            args_auto1,
            args_auto2,
            args_auto3,
            args_auto4,
            args_auto5,
            Ts6,
            OpIndex,
            (),
            (),
            (),
            (),
            (),
        >>::reduce(
            <Continuation as New<
                SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            >>::new(
                (*this).this_
                    as *mut SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
            ),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
    }
}

impl ReduceOperationClosureStore {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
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
        ReduceStoreContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, (), (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11)
    }
}

impl<const OPCODE: u8, Continuation: Copy, Ts0: Copy, Ts1: Copy, Ts2: Copy, Ts3: Copy, Ts4: Copy>
    ReduceOperationClosure_3<OPCODE, Continuation, Ts0, Ts1, Ts2, Ts3, Ts4>
{
    #[inline]
    pub unsafe fn call<
        args_auto0: Copy,
        args_auto1: Copy,
        args_auto2: Copy,
        args_auto3: Copy,
        args_auto4: Copy,
        T: Copy,
    >(
        this: *const Self,
        args: args_auto0,
        args_2: args_auto1,
        args_3: args_auto2,
        args_4: args_auto3,
        args_5: args_auto4,
    ) -> OpIndex
    where
        Continuation: New<
                SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            > + ReduceWith5Args<args_auto0, args_auto1, args_auto2, args_auto3, args_auto4, OpIndex, T, (), (), (), (), ()>,
    {
        <Continuation as ReduceWith5Args<
            args_auto0,
            args_auto1,
            args_auto2,
            args_auto3,
            args_auto4,
            OpIndex,
            T,
            (),
            (),
            (),
            (),
            (),
        >>::reduce(
            <Continuation as New<
                SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            >>::new(
                (*this).this_
                    as *mut SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
            ),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }
}

impl<const OPCODE: u8, Continuation: Copy, Ts0: Copy, T: Copy, Ts2: Copy, Ts3: Copy, Ts4: Copy, Ts5: Copy>
    ReduceOperationClosureV<OPCODE, Continuation, Ts0, index::V<T>, Ts2, Ts3, Ts4, Ts5>
{
    #[inline]
    pub unsafe fn call<
        args_auto0: Copy,
        args_auto2: Copy,
        args_auto3: Copy,
        args_auto4: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
    >(
        this: *const Self,
        args: args_auto0,
        args_2: OpIndex,
        args_3: args_auto2,
        args_4: args_auto3,
        args_5: args_auto4,
        args_6: Ts5,
    ) -> OpIndex
    where
        Continuation: New<
                SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            > + ReduceWith6Args<args_auto0, OpIndex, args_auto2, args_auto3, args_auto4, Ts5, OpIndex, U, V, W, X, Y, Z>,
    {
        <Continuation as ReduceWith6Args<
            args_auto0,
            OpIndex,
            args_auto2,
            args_auto3,
            args_auto4,
            Ts5,
            OpIndex,
            U,
            V,
            W,
            X,
            Y,
            Z,
        >>::reduce(
            <Continuation as New<
                SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            >>::new(
                (*this).this_
                    as *mut SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
            ),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        )
    }
}

impl ReduceOperationClosureLoadDictionaryField {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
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
        ReduceLoadDictionaryFieldContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, _, _, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, DidntThrowOp, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl<const OPCODE: u8, Continuation: Copy, T: Copy, Ts1: Copy, Ts2: Copy>
    ReduceOperationClosure<OPCODE, Continuation, V<T>, Ts1, Ts2>
{
    #[inline]
    pub unsafe fn call_op_index<U: Copy>(this: *const Self, args: OpIndex, args_2: Ts1, args_3: Ts2) -> OpIndex
    where
        Continuation: New<
                SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            > + Reduce<Ts1, Ts2, U>,
    {
        <Continuation as Reduce<Ts1, Ts2, U>>::reduce(
            <Continuation as New<
                SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            >>::new(
                (*this).this_
                    as *mut SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
            ),
            args,
            args_2,
            args_3,
        )
        .base
    }
}

impl ReduceOperationClosureTruncateJSPrimitiveToWord32OrDeopt {
    #[inline]
    pub unsafe fn call_op_index(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        ReduceTruncateJSPrimitiveToWord32OrDeoptContinuationVariableReducer::new(
            (*this).this_
                as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
        )
        .reduce_op_index(args, args_2, args_3, args_4)
        .base
    }
}

impl ReduceOperationClosureAtomicRMW {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> OpIndex {
        ReduceAtomicRMWContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl ReduceOperationClosureChangeOrDeopt {
    #[inline]
    pub unsafe fn call_op_index(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        ReduceChangeOrDeoptContinuationVariableReducer::new(
            (*this).this_
                as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
        )
        .reduce_op_index(args, args_2, args_3, args_4, args_5)
        .base
    }
}

impl ReduceOperationClosureWordBinopDeoptOnOverflow {
    #[inline]
    pub unsafe fn call_op_index(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        ReduceWordBinopDeoptOnOverflowContinuationVariableReducer::new(
            (*this).this_
                as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
        )
        .reduce_op_index(args, args_2, args_3, args_4, args_5, args_6, args_7)
        .base
    }
}

impl ReduceOperationClosureAtomicWord32Pair {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: OptionalOpIndex,
        args_5: OptionalOpIndex,
        args_6: OptionalOpIndex,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> OpIndex {
        ReduceAtomicWord32PairContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<_, _, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, AtomicWord32PairOp, AtomicWord32PairOp, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, AssemblerSimplifiedOptimizationReducer, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

pub trait Explode_2<const N: usize, Fn_>: Sized {
    unsafe fn explode(
        this: *const FixedArityOperationT<1, FloatUnaryOp>,
        fn_: Fn_,
        mapper: *mut IdentityMapper,
    ) -> OpIndex;
}

pub trait Explode_5<const N: usize, Fn_>: Sized {
    unsafe fn explode(
        this: *const FixedArityOperationT<1, OverflowCheckedUnaryOp>,
        fn_: Fn_,
        mapper: *mut IdentityMapper,
    ) -> OpIndex;
}

pub trait Explode_3<const N: usize, Fn_>: Sized {
    unsafe fn explode(
        this: *const FixedArityOperationT<1, WordUnaryOp>,
        fn_: Fn_,
        mapper: *mut IdentityMapper,
    ) -> OpIndex;
}

pub trait Explode<T, U, Fn_>: Sized {
    unsafe fn explode(
        this: *const FixedArityOperationT<2, ComparisonOp>,
        fn_: Fn_,
        mapper: *mut IdentityMapper,
    ) -> OpIndex;
}

pub trait Explode_7<const N: usize, Fn_>: Sized {
    unsafe fn explode(
        this: *const FixedArityOperationT<2, FloatBinopOp>,
        fn_: Fn_,
        mapper: *mut IdentityMapper,
    ) -> OpIndex;
}

pub trait Explode_8<const N: usize, Fn_>: Sized {
    unsafe fn explode(
        this: *const FixedArityOperationT<2, OverflowCheckedBinopOp>,
        fn_: Fn_,
        mapper: *mut IdentityMapper,
    ) -> OpIndex;
}

pub trait Explode_4<T, Fn_>: Sized {
    unsafe fn explode(this: *const FixedArityOperationT<2, ShiftOp>, fn_: Fn_, mapper: *mut IdentityMapper) -> OpIndex;
}

pub trait Explode_6<const N: usize, Fn_>: Sized {
    unsafe fn explode(
        this: *const FixedArityOperationT<2, WordBinopOp>,
        fn_: Fn_,
        mapper: *mut IdentityMapper,
    ) -> OpIndex;
}

pub trait InputsRep_3: Sized {
    unsafe fn inputs_rep(
        this: *const Self,
        storage: *mut ZoneVector<MaybeRegisterRepresentation>,
    ) -> ConstVector<MaybeRegisterRepresentation>;
}

pub trait ExplodeAssembleOutputGraphReturnClosure<Fn_, Mapper, T, U, V, W, X, Y, Z, T2>: Sized {
    unsafe fn explode(this: *const Self, fn_: Fn_, mapper: *mut Mapper) -> OpIndex;
}

pub trait InputsRep: Sized {
    unsafe fn inputs_rep(
        this: *const Self,
        storage: *mut ZoneVector<MaybeRegisterRepresentation>,
    ) -> ConstVector<MaybeRegisterRepresentation>;
}

pub trait ExplodeAssembleOutputGraphCompareMapsClosure<Fn_, Mapper, T, U, V, W, X, Y, Z, T2, T2_2, T2_3>:
    Sized
{
    unsafe fn explode(this: *const Self, fn_: Fn_, mapper: *mut Mapper) -> T;
}

pub trait InputsRep_2: Sized {
    unsafe fn inputs_rep(
        this: *const Self,
        storage: *mut ZoneVector<MaybeRegisterRepresentation>,
    ) -> ConstVector<MaybeRegisterRepresentation>;
}

pub trait ExplodeAssembleOutputGraphCheckMapsClosure<
    Fn_,
    Mapper,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
    T2,
    T2_2,
    T2_3,
    T2_4,
    T2_5,
    T2_6,
    T2_7,
    T2_8,
    T2_9,
>: Sized
{
    unsafe fn explode(this: *const Self, fn_: Fn_, mapper: *mut Mapper) -> T;
}

pub trait CreateOperationFloat32<T, Args3, Args4, Args0>: Sized {
    unsafe fn create_operation(
        storage: *mut SmallVector<usize, 32>,
        args: Args0,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: Args3,
        args_5: Args4,
    ) -> *mut ChangeOp;
}

pub trait CreateOperationHeapObjectEagerFrameState<T, U, Args2, Args3, Args4, Args5, Op, Args0, Args1>: Sized {
    unsafe fn create_operation(
        storage: *mut SmallVector<usize, 32>,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
    ) -> *mut Op;
}

pub trait CreateOperationHeapObject<Args0, Args1, Args2, Op>: Sized {
    unsafe fn create_operation(
        storage: *mut SmallVector<usize, 32>,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
    ) -> *mut Op;
}

pub trait CreateOperationWord<Args0, Args3>: Sized {
    unsafe fn create_operation(
        storage: *mut SmallVector<usize, 32>,
        args: Args0,
        args_2: Args0,
        args_3: ComparisonOpKind,
        args_4: Args3,
    ) -> *mut ComparisonOp;
}

pub trait CreateOperation<Args1>: Sized {
    unsafe fn create_operation(
        storage: *mut SmallVector<usize, 32>,
        args: ConstantOpKind,
        args_2: Args1,
    ) -> *mut ConstantOp;
}

pub trait CreateOperationEagerFrameState<Args0, Args1, Op, const N: u8>: Sized {
    unsafe fn create_operation(storage: *mut SmallVector<usize, 32>, args: Args0, args_2: Args1) -> *mut Op;
}

pub trait CreateOperationWord32Undefined<T, U, Args1, Args2>: Sized {
    unsafe fn create_operation(
        storage: *mut SmallVector<usize, 32>,
        args: V<Word32>,
        args_2: Args1,
        args_3: Args2,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> *mut SelectOp;
}

pub trait CreateOperationWord32<T, Args0>: Sized {
    unsafe fn create_operation(
        storage: *mut SmallVector<usize, 32>,
        args: Args0,
        args_2: V<Word32>,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> *mut ShiftOp;
}

rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgs<V<String>, { Opcode::AbortCSADcheck as u8 }, ReduceAbortCSADcheckContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<String>) -> OpIndex = Self::reduce_operation_abort_csa_dcheck);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<ArgumentsLengthOpKind, i32, { Opcode::ArgumentsLength as u8 }, ReduceArgumentsLengthContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: ArgumentsLengthOpKind, args_2: i32) -> OpIndex = Self::reduce_operation_arguments_length);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith9Args<V<Any>, V<Word64>, OpIndex, OpIndex, AtomicRMWOpBinOp, RegisterRepresentation, MemoryRepresentation, MemoryAccessKind, RegisterRepresentation, { Opcode::AtomicRMW as u8 }, ReduceAtomicRMWContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Any>, args_2: V<Word64>, args_3: OpIndex, args_4: OpIndex, args_5: AtomicRMWOpBinOp, args_6: RegisterRepresentation, args_7: MemoryRepresentation, args_8: MemoryAccessKind, args_9: RegisterRepresentation) -> OpIndex = Self::reduce_operation_atomic_rmw);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith8Args<V<Word64>, OptionalV<Word64>, OptionalV<Word32>, OptionalV<Word32>, OptionalV<Word32>, OptionalV<Word32>, AtomicWord32PairOpKind, i32, { Opcode::AtomicWord32Pair as u8 }, ReduceAtomicWord32PairContinuationVariableReducer, (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word64>, args_2: OptionalV<Word64>, args_3: OptionalV<Word32>, args_4: OptionalV<Word32>, args_5: OptionalV<Word32>, args_6: OptionalV<Word32>, args_7: AtomicWord32PairOpKind, args_8: i32) -> OpIndex = Self::reduce_operation_atomic_word32_pair);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4Args<V<BigInt>, V<BigInt>, V<EagerFrameState>, BigIntBinopOpKind, { Opcode::BigIntBinop as u8 }, ReduceBigIntBinopContinuationVariableReducer, (), (), (), (), (), (), (), 0, ()>: reduce_operation(this: *mut Self, args: V<BigInt>, args_2: V<BigInt>, args_3: V<EagerFrameState>, args_4: BigIntBinopOpKind) -> OpIndex = Self::reduce_operation_bigint_binop);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<BigInt>, BigIntUnaryOpKind, { Opcode::BigIntUnary as u8 }, ReduceBigIntUnaryContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<BigInt>, args_2: BigIntUnaryOpKind) -> OpIndex = Self::reduce_operation_bigint_unary);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<Word32>, V<Word32>, { Opcode::BitcastWord32PairToFloat64 as u8 }, ReduceBitcastWord32PairToFloat64ContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: V<Word32>) -> OpIndex = Self::reduce_operation_bitcast_word32_pair_to_float64);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4Args<V<Word32>, *mut Block, *mut Block, BranchHint, { Opcode::Branch as u8 }, ReduceBranchContinuationExplicitTruncationReducer, (), (), (), (), (), (), (), 0, ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: *mut Block, args_3: *mut Block, args_4: BranchHint) -> OpIndex = Self::reduce_operation_branch);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith5Args<V<CallTarget>, OptionalV<LazyFrameState>, ConstVector<OpIndex>, *const TSCallDescriptor, OpEffects, { Opcode::Call as u8 }, ReduceCallContinuationExplicitTruncationReducer, (), (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<CallTarget>, args_2: OptionalV<LazyFrameState>, args_3: ConstVector<OpIndex>, args_4: *const TSCallDescriptor, args_5: OpEffects) -> OpIndex = Self::reduce_operation_call);
rt::forward!(ExplicitTruncationReducer as ReduceOperation_2<ReduceCatchBlockBeginContinuationVariableReducer, ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_catch_block_begin);

impl<T: Copy, Ts3: Copy, Ts4: Copy>
    ReduceOperationWith5Args<
        V<T>,
        ChangeOpKind,
        ChangeOpAssumption,
        Ts3,
        Ts4,
        { Opcode::Change as u8 },
        ReduceChangeContinuationExplicitTruncationReducer,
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
    > for ExplicitTruncationReducer
where
    *mut SmallVector<usize, 32>: CreateOperationFloat32<T, Ts3, Ts4, V<T>>,
    Graph: AddChangeOpKind<ChangeOpKind, ChangeOpAssumption, Ts3, Ts4, ChangeOp, (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<T>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: Ts3,
        args_5: Ts4,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_change::<Ts3, Ts4, T>(this, args, args_2, args_3, args_4, args_5)
    }
}

rt::forward!(ExplicitTruncationReducer as ReduceOperationWith5Args<V<Untagged>, V<EagerFrameState>, ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource, { Opcode::ChangeOrDeopt as u8 }, ReduceChangeOrDeoptContinuationVariableReducer, (), (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Untagged>, args_2: V<EagerFrameState>, args_3: ChangeOrDeoptOpKind, args_4: CheckForMinusZeroMode, args_5: FeedbackSource) -> OpIndex = Self::reduce_operation_change_or_deopt);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith7Args<V<HeapObject>, V<EagerFrameState>, NameRef, WeakHomomorphicFixedArrayRef, i32, bool, FeedbackSource, { Opcode::CheckHomomorphic as u8 }, ReduceCheckHomomorphicContinuationVariableReducer, (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<HeapObject>, args_2: V<EagerFrameState>, args_3: NameRef, args_4: WeakHomomorphicFixedArrayRef, args_5: i32, args_6: bool, args_7: FeedbackSource) -> OpIndex = Self::reduce_operation_check_homomorphic);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4Args<OpIndex, RegisterRepresentation, Type, bool, { Opcode::CheckTurboshaftTypeOf as u8 }, ReduceCheckTurboshaftTypeOfContinuationVariableReducer, (), (), (), (), (), (), (), 0, ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation, args_3: Type, args_4: bool) -> OpIndex = Self::reduce_operation_check_turboshaft_type_of);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgs<*const i8, { Opcode::Comment as u8 }, ReduceCommentContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: *const i8) -> OpIndex = Self::reduce_operation_comment);

impl<Ts0: Copy, Ts1: Copy, Ts2: Copy, const OPCODE: u8, Continuation: Copy, T: Copy, U: Copy>
    ReduceOperationWith3Args<Ts0, Ts1, Ts2, OPCODE, Continuation, T, U, (), (), (), (), (), (), (), (), (), (), ()>
    for ExplicitTruncationReducer
where
    *mut SmallVector<usize, 32>: CreateOperationHeapObject<Ts0, Ts1, Ts2, T>,
    T: InputsRep
        + ExplodeAssembleOutputGraphCompareMapsClosure<
            ReduceOperationClosure<OPCODE, Continuation, Ts0, Ts1, Ts2>,
            IdentityMapper,
            OpIndex,
            (),
            U,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >,
    Continuation: New<
            SimplifiedOptimizationReducer<
                VariableReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                >,
            >,
        > + ReduceWith3Args<Ts0, Ts1, Ts2, OpIndex, (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Ts0, args_2: Ts1, args_3: Ts2) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_graph_emitter::<OPCODE, Continuation, Ts0, Ts1, Ts2, T, U>(
            this, args, args_2, args_3,
        )
    }
}

impl<Ts0: Copy, Ts3: Copy>
    ReduceOperationWith4Args<
        Ts0,
        Ts0,
        ComparisonOpKind,
        Ts3,
        { Opcode::Comparison as u8 },
        ReduceComparisonContinuationExplicitTruncationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
        (),
    > for ExplicitTruncationReducer
where
    *mut SmallVector<usize, 32>: CreateOperationWord<Ts0, Ts3>,
    FixedArityOperationT<2, ComparisonOp>: Explode<
            Ts0,
            Ts3,
            ReduceOperationClosure_2<
                { Opcode::Comparison as u8 },
                ReduceComparisonContinuationExplicitTruncationReducer,
                Ts0,
                Ts0,
                ComparisonOpKind,
                Ts3,
            >,
        >,
    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>:
        ReduceComparison<Ts0, Ts3, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: Ts0,
        args_2: Ts0,
        args_3: ComparisonOpKind,
        args_4: Ts3,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_comparison::<Ts0, Ts3>(this, args, args_2, args_3, args_4)
    }
}

impl<Ts1: Copy>
    ReduceOperationWith2Args<
        ConstantOpKind,
        Ts1,
        { Opcode::Constant as u8 },
        ReduceConstantContinuationExplicitTruncationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
where
    *mut SmallVector<usize, 32>: CreateOperation<Ts1>,
    ReduceConstantContinuation<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>:
        ReduceWith2Args<
                ConstantOpKind,
                Ts1,
                OpIndex,
                GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                (),
                (),
                (),
                (),
                (),
            >,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: ConstantOpKind, args_2: Ts1) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_constant::<Ts1>(this, args, args_2)
    }
}

rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4Args<V<JSPrimitive>, V<Context>, V<JSGlobalProxy>, ConvertReceiverMode, { Opcode::ConvertJSPrimitiveToObject as u8 }, ReduceConvertJSPrimitiveToObjectContinuationVariableReducer, (), (), (), (), (), (), (), 0, ()>: reduce_operation(this: *mut Self, args: V<JSPrimitive>, args_2: V<Context>, args_3: V<JSGlobalProxy>, args_4: ConvertReceiverMode) -> OpIndex = Self::reduce_operation_convert_js_primitive_to_object);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith6Args<V<Object>, V<EagerFrameState>, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, CheckForMinusZeroMode, FeedbackSource, { Opcode::ConvertJSPrimitiveToUntaggedOrDeopt as u8 }, ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuationVariableReducer, (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>, args_2: V<EagerFrameState>, args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, args_5: CheckForMinusZeroMode, args_6: FeedbackSource) -> OpIndex = Self::reduce_operation_convert_js_primitive_to_untagged_or_deopt);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith5Args<V<Untagged>, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, RegisterRepresentation, ConvertUntaggedToJSPrimitiveOpInputInterpretation, CheckForMinusZeroMode, { Opcode::ConvertUntaggedToJSPrimitive as u8 }, ReduceConvertUntaggedToJSPrimitiveContinuationVariableReducer, (), (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Untagged>, args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, args_3: RegisterRepresentation, args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation, args_5: CheckForMinusZeroMode) -> OpIndex = Self::reduce_operation_convert_untagged_to_js_primitive);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith5Args<V<Word>, V<EagerFrameState>, RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource, { Opcode::ConvertWordToSmiOrDeopt as u8 }, ReduceConvertWordToSmiOrDeoptContinuationVariableReducer, (), (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word>, args_2: V<EagerFrameState>, args_3: RegisterRepresentation, args_4: ConvertWordToSmiOrDeoptOpInputInterpretation, args_5: FeedbackSource) -> OpIndex = Self::reduce_operation_convert_word_to_smi_or_deopt);
rt::forward!(ExplicitTruncationReducer as ReduceOperation<{ Opcode::DebugBreak as u8 }, ReduceDebugBreakContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_debug_break);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<EagerFrameState>, *const DeoptimizeParameters, { Opcode::Deoptimize as u8 }, ReduceDeoptimizeContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<EagerFrameState>, args_2: *const DeoptimizeParameters) -> OpIndex = Self::reduce_operation_deoptimize);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4Args<V<Word32>, V<EagerFrameState>, bool, *const DeoptimizeParameters, { Opcode::DeoptimizeIf as u8 }, ReduceDeoptimizeIfContinuationVariableReducer, (), (), (), (), (), (), (), 0, ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: V<EagerFrameState>, args_3: bool, args_4: *const DeoptimizeParameters) -> OpIndex = Self::reduce_operation_deoptimize_if);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<JSArray>, DoubleArrayMinMaxOpKind, { Opcode::DoubleArrayMinMax as u8 }, ReduceDoubleArrayMinMaxContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<JSArray>, args_2: DoubleArrayMinMaxOpKind) -> OpIndex = Self::reduce_operation_double_array_min_max);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<Object>, V<Object>, { Opcode::EnsureWritableFastElements as u8 }, ReduceEnsureWritableFastElementsContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>, args_2: V<Object>) -> OpIndex = Self::reduce_operation_ensure_writable_fast_elements);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<Float64>, V<Float64>, { Opcode::Float64SameValue as u8 }, ReduceFloat64SameValueContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Float64>, args_2: V<Float64>) -> OpIndex = Self::reduce_operation_float64_same_value);

impl<const N: usize>
    ReduceOperationWith4Args<
        V<FloatWithBits<N>>,
        V<FloatWithBits<N>>,
        FloatBinopOpKind,
        FloatRepresentation,
        { Opcode::FloatBinop as u8 },
        ReduceFloatBinopContinuationExplicitTruncationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
        (),
    > for ExplicitTruncationReducer
where
    FixedArityOperationT<2, FloatBinopOp>: Explode_7<
            N,
            ReduceOperationClosure_2<
                { Opcode::FloatBinop as u8 },
                ReduceFloatBinopContinuationExplicitTruncationReducer,
                V<FloatWithBits<N>>,
                V<FloatWithBits<N>>,
                FloatBinopOpKind,
                FloatRepresentation,
            >,
        >,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<FloatWithBits<N>>,
        args_2: V<FloatWithBits<N>>,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_float_binop::<N>(this, args, args_2, args_3, args_4)
    }
}

rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgs<FrameConstantOpKind, { Opcode::FrameConstant as u8 }, ReduceFrameConstantContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: FrameConstantOpKind) -> OpIndex = Self::reduce_operation_frame_constant);
rt::forward!(ExplicitTruncationReducer as ReduceOperation<{ Opcode::GetContinuationPreservedEmbedderData as u8 }, ReduceGetContinuationPreservedEmbedderDataContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_get_continuation_preserved_embedder_data);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<*mut Block, bool, { Opcode::Goto as u8 }, ReduceGotoContinuationExplicitTruncationReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex = Self::reduce_operation_goto);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith7Args<OpIndex, OptionalOpIndex, LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8, { Opcode::Load as u8 }, ReduceLoadContinuationExplicitTruncationReducer, (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OptionalOpIndex, args_3: LoadOpKind, args_4: MemoryRepresentation, args_5: RegisterRepresentation, args_6: i32, args_7: u8) -> OpIndex = Self::reduce_operation_load);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith5Args<V<Object>, V<Word64>, V<Word64>, V<Word32>, ExternalArrayType, { Opcode::LoadDataViewElement as u8 }, ReduceLoadDataViewElementContinuationVariableReducer, (), (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>, args_2: V<Word64>, args_3: V<Word64>, args_4: V<Word32>, args_5: ExternalArrayType) -> OpIndex = Self::reduce_operation_load_data_view_element);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith9Args<V<JSReceiver>, V<Object>, V<Context>, V<LazyFrameState>, usize, NameRef, FeedbackSource, bool, LazyDeoptOnThrow, { Opcode::LoadDictionaryField as u8 }, ReduceLoadDictionaryFieldContinuationVariableReducer, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<JSReceiver>, args_2: V<Object>, args_3: V<Context>, args_4: V<LazyFrameState>, args_5: usize, args_6: NameRef, args_7: FeedbackSource, args_8: bool, args_9: LazyDeoptOnThrow) -> OpIndex = Self::reduce_operation_load_dictionary_field);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<Word32>, ExternalPointerTag, { Opcode::LoadExternalPointer as u8 }, ReduceLoadExternalPointerContinuationExplicitTruncationReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: ExternalPointerTag) -> OpIndex = Self::reduce_operation_load_external_pointer);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<Object>, V<Word32>, { Opcode::LoadFieldByIndex as u8 }, ReduceLoadFieldByIndexContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>, args_2: V<Word32>) -> OpIndex = Self::reduce_operation_load_field_by_index);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgs<V<Word64>, { Opcode::LoadMessage as u8 }, ReduceLoadMessageContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word64>) -> OpIndex = Self::reduce_operation_load_message);
rt::forward!(ExplicitTruncationReducer as ReduceOperation<{ Opcode::LoadRootRegister as u8 }, ReduceLoadRootRegisterContinuationExplicitTruncationReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_load_root_register);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<Object>, V<Word64>, { Opcode::LoadStackArgument as u8 }, ReduceLoadStackArgumentContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>, args_2: V<Word64>) -> OpIndex = Self::reduce_operation_load_stack_argument);
rt::forward!(ExplicitTruncationReducer as ReduceOperation<{ Opcode::LoadStackPointer as u8 }, ReduceLoadStackPointerContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_load_stack_pointer);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith5Args<V<HeapObject>, V<Word64>, LoadOpKind, CppHeapPointerTagRange, i32, { Opcode::LoadTrustedPointer as u8 }, ReduceLoadTrustedPointerContinuationVariableReducer, (), (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<HeapObject>, args_2: V<Word64>, args_3: LoadOpKind, args_4: CppHeapPointerTagRange, args_5: i32) -> OpIndex = Self::reduce_operation_load_trusted_pointer);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith5Args<OpIndex, V<Object>, V<Word64>, V<Word64>, ExternalArrayType, { Opcode::LoadTypedElement as u8 }, ReduceLoadTypedElementContinuationVariableReducer, (), (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: V<Object>, args_3: V<Word64>, args_4: V<Word64>, args_5: ExternalArrayType) -> OpIndex = Self::reduce_operation_load_typed_element);
rt::forward!(ExplicitTruncationReducer as ReduceOperation<{ Opcode::MajorGCForCompilerTesting as u8 }, ReduceMajorGCForCompilerTestingContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_major_gc_for_compiler_testing);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgs<ConstVector<V<Any>>, { Opcode::MakeTuple as u8 }, ReduceMakeTupleContinuationExplicitTruncationReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: ConstVector<V<Any>>) -> OpIndex = Self::reduce_operation_make_tuple);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith7Args<V<Object>, V<Object>, V<Word32>, V<Word32>, V<EagerFrameState>, GrowFastElementsMode, FeedbackSource, { Opcode::MaybeGrowFastElements as u8 }, ReduceMaybeGrowFastElementsContinuationVariableReducer, (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>, args_2: V<Object>, args_3: V<Word32>, args_4: V<Word32>, args_5: V<EagerFrameState>, args_6: GrowFastElementsMode, args_7: FeedbackSource) -> OpIndex = Self::reduce_operation_maybe_grow_fast_elements);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgs<AtomicMemoryOrder, { Opcode::MemoryBarrier as u8 }, ReduceMemoryBarrierContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: AtomicMemoryOrder) -> OpIndex = Self::reduce_operation_memory_barrier);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgs<i32, { Opcode::OsrValue as u8 }, ReduceOsrValueContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: i32) -> OpIndex = Self::reduce_operation_osr_value);

impl<const N: usize>
    ReduceOperationWith4Args<
        V<WordWithBits<N>>,
        V<WordWithBits<N>>,
        OverflowCheckedBinopOpKind,
        WordRepresentation,
        { Opcode::OverflowCheckedBinop as u8 },
        ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
        (),
    > for ExplicitTruncationReducer
where
    FixedArityOperationT<2, OverflowCheckedBinopOp>: Explode_8<
            N,
            ReduceOperationClosure_2<
                { Opcode::OverflowCheckedBinop as u8 },
                ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
                V<WordWithBits<N>>,
                V<WordWithBits<N>>,
                OverflowCheckedBinopOpKind,
                WordRepresentation,
            >,
        >,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: V<WordWithBits<N>>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_overflow_checked_binop::<N>(this, args, args_2, args_3, args_4)
    }
}

rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<OpIndex, RegisterRepresentation, { Opcode::PendingLoopPhi as u8 }, ReducePendingLoopPhiContinuationExplicitTruncationReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex = Self::reduce_operation_pending_loop_phi);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<EagerFrameState>, FeedbackSource, { Opcode::PrepareForLoop as u8 }, ReducePrepareForLoopContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<EagerFrameState>, args_2: FeedbackSource) -> OpIndex = Self::reduce_operation_prepare_for_loop);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgs<V<Object>, { Opcode::Retain as u8 }, ReduceRetainContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>) -> OpIndex = Self::reduce_operation_retain);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<FixedArray>, ModuleTypeIndex, { Opcode::RttCanon as u8 }, ReduceRttCanonContinuationExplicitTruncationReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<FixedArray>, args_2: ModuleTypeIndex) -> OpIndex = Self::reduce_operation_rtt_canon);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgs<AbortReason, { Opcode::RuntimeAbort as u8 }, ReduceRuntimeAbortContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: AbortReason) -> OpIndex = Self::reduce_operation_runtime_abort);

impl<T: Copy, U: Copy>
    ReduceOperationWith6Args<
        V<Word32>,
        V<T>,
        V<U>,
        RegisterRepresentation,
        BranchHint,
        SelectOpImplementation,
        { Opcode::Select as u8 },
        ReduceSelectContinuationExplicitTruncationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for ExplicitTruncationReducer
where
    *mut SmallVector<usize, 32>: CreateOperationWord32Undefined<T, U, V<T>, V<U>>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<Word32>,
        args_2: V<T>,
        args_3: V<U>,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_select::<T, U>(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgs<V<Object>, { Opcode::SetContinuationPreservedEmbedderData as u8 }, ReduceSetContinuationPreservedEmbedderDataContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>) -> OpIndex = Self::reduce_operation_set_continuation_preserved_embedder_data);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgs<V<Word64>, { Opcode::SetStackPointer as u8 }, ReduceSetStackPointerContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word64>) -> OpIndex = Self::reduce_operation_set_stack_pointer);

impl<T: Copy>
    ReduceOperationWith4Args<
        V<T>,
        V<Word32>,
        ShiftOpKind,
        WordRepresentation,
        { Opcode::Shift as u8 },
        ReduceShiftContinuationExplicitTruncationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
        (),
    > for ExplicitTruncationReducer
where
    *mut SmallVector<usize, 32>: CreateOperationWord32<T, V<T>>,
    FixedArityOperationT<2, ShiftOp>: Explode_4<
            T,
            ReduceOperationClosure_2<
                { Opcode::Shift as u8 },
                ReduceShiftContinuationExplicitTruncationReducer,
                V<T>,
                V<Word32>,
                ShiftOpKind,
                WordRepresentation,
            >,
        >,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<T>,
        args_2: V<Word32>,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_shift::<T>(this, args, args_2, args_3, args_4)
    }
}

rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4Args<V<Simd128>, V<Any>, Simd128ReplaceLaneOpKind, u8, { Opcode::Simd128ReplaceLane as u8 }, ReduceSimd128ReplaceLaneContinuationVariableReducer, (), (), (), (), (), (), (), 0, ()>: reduce_operation(this: *mut Self, args: V<Simd128>, args_2: V<Any>, args_3: Simd128ReplaceLaneOpKind, args_4: u8) -> OpIndex = Self::reduce_operation_simd128_replace_lane);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<Any>, Simd128SplatOpKind, { Opcode::Simd128Splat as u8 }, ReduceSimd128SplatContinuationExplicitTruncationReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Any>, args_2: Simd128SplatOpKind) -> OpIndex = Self::reduce_operation_simd128_splat);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4Args<V<Simd128>, V<Simd128>, V<Simd128>, Simd128TernaryOpKind, { Opcode::Simd128Ternary as u8 }, ReduceSimd128TernaryContinuationVariableReducer, (), (), (), (), (), (), (), 0, ()>: reduce_operation(this: *mut Self, args: V<Simd128>, args_2: V<Simd128>, args_3: V<Simd128>, args_4: Simd128TernaryOpKind) -> OpIndex = Self::reduce_operation_simd128_ternary);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<Simd128>, Simd128TestOpKind, { Opcode::Simd128Test as u8 }, ReduceSimd128TestContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Simd128>, args_2: Simd128TestOpKind) -> OpIndex = Self::reduce_operation_simd128_test);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<Simd128>, Simd128UnaryOpKind, { Opcode::Simd128Unary as u8 }, ReduceSimd128UnaryContinuationExplicitTruncationReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Simd128>, args_2: Simd128UnaryOpKind) -> OpIndex = Self::reduce_operation_simd128_unary);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<Word64>, StackCheckKind, { Opcode::StackPointerGreaterThan as u8 }, ReduceStackPointerGreaterThanContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word64>, args_2: StackCheckKind) -> OpIndex = Self::reduce_operation_stack_pointer_greater_than);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<Word32>, *const i8, { Opcode::StaticAssert as u8 }, ReduceStaticAssertContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: *const i8) -> OpIndex = Self::reduce_operation_static_assert);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith11Args<ReduceStoreContinuationExplicitTruncationReducer, (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OptionalOpIndex, args_3: OpIndex, args_4: LoadOpKind, args_5: MemoryRepresentation, args_6: WriteBarrierKind, args_7: optional<u8>, args_8: i32, args_9: u8, args_10: bool, args_11: TrustedPointerTag) -> OpIndex = Self::reduce_operation_store);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith6Args<V<Object>, V<Word64>, V<Word64>, OpIndex, V<Word32>, ExternalArrayType, { Opcode::StoreDataViewElement as u8 }, ReduceStoreDataViewElementContinuationVariableReducer, (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Object>, args_2: V<Word64>, args_3: V<Word64>, args_4: OpIndex, args_5: V<Word32>, args_6: ExternalArrayType) -> OpIndex = Self::reduce_operation_store_data_view_element);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<Word64>, V<Object>, { Opcode::StoreMessage as u8 }, ReduceStoreMessageContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word64>, args_2: V<Object>) -> OpIndex = Self::reduce_operation_store_message);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith6Args<OpIndex, V<Object>, V<Word64>, V<Word64>, OpIndex, ExternalArrayType, { Opcode::StoreTypedElement as u8 }, ReduceStoreTypedElementContinuationVariableReducer, (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: V<Object>, args_3: V<Word64>, args_4: V<Word64>, args_5: OpIndex, args_6: ExternalArrayType) -> OpIndex = Self::reduce_operation_store_typed_element);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<String>, V<Word64>, { Opcode::StringFromCodePointAt as u8 }, ReduceStringFromCodePointAtContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<String>, args_2: V<Word64>) -> OpIndex = Self::reduce_operation_string_from_code_point_at);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWithArgs<V<String>, { Opcode::StringLength as u8 }, ReduceStringLengthContinuationExplicitTruncationReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<String>) -> OpIndex = Self::reduce_operation_string_length);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith7Args<V<JSFunction>, V<Object>, V<Object>, V<Union<String, Undefined>>, V<LazyFrameState>, V<Context>, LazyDeoptOnThrow, { Opcode::StringLocaleCompareIntl as u8 }, ReduceStringLocaleCompareIntlContinuationVariableReducer, (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<JSFunction>, args_2: V<Object>, args_3: V<Object>, args_4: V<Union<String, Undefined>>, args_5: V<LazyFrameState>, args_6: V<Context>, args_7: LazyDeoptOnThrow) -> OpIndex = Self::reduce_operation_string_locale_compare_intl);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<String>, V<String>, { Opcode::StringOrOddballStrictEqual as u8 }, ReduceStringOrOddballStrictEqualContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<String>, args_2: V<String>) -> OpIndex = Self::reduce_operation_string_or_oddball_strict_equal);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith5Args<V<String>, V<LazyFrameState>, V<Context>, StringToCaseIntlOpKind, LazyDeoptOnThrow, { Opcode::StringToCaseIntl as u8 }, ReduceStringToCaseIntlContinuationVariableReducer, (), (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<String>, args_2: V<LazyFrameState>, args_3: V<Context>, args_4: StringToCaseIntlOpKind, args_5: LazyDeoptOnThrow) -> OpIndex = Self::reduce_operation_string_to_case_intl);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4Args<V<Word32>, Vector<SwitchOpCase>, *mut Block, BranchHint, { Opcode::Switch as u8 }, ReduceSwitchContinuationExplicitTruncationReducer, (), (), (), (), (), (), (), 0, ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: Vector<SwitchOpCase>, args_3: *mut Block, args_4: BranchHint) -> OpIndex = Self::reduce_operation_switch);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4Args<OpIndex, RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind, { Opcode::TaggedBitcast as u8 }, ReduceTaggedBitcastContinuationExplicitTruncationReducer, (), (), (), (), (), (), (), 0, ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation, args_3: RegisterRepresentation, args_4: TaggedBitcastOpKind) -> OpIndex = Self::reduce_operation_tagged_bitcast);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith6Args<V<JSArray>, V<Word64>, V<Any>, TransitionAndStoreArrayElementOpKind, MaybeHandle<Map>, MaybeHandle<Map>, { Opcode::TransitionAndStoreArrayElement as u8 }, ReduceTransitionAndStoreArrayElementContinuationVariableReducer, (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<JSArray>, args_2: V<Word64>, args_3: V<Any>, args_4: TransitionAndStoreArrayElementOpKind, args_5: MaybeHandle<Map>, args_6: MaybeHandle<Map>) -> OpIndex = Self::reduce_operation_transition_and_store_array_element);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<HeapObject>, ElementsTransition, { Opcode::TransitionElementsKind as u8 }, ReduceTransitionElementsKindContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<HeapObject>, args_2: ElementsTransition) -> OpIndex = Self::reduce_operation_transition_elements_kind);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4Args<V<HeapObject>, V<Map>, V<EagerFrameState>, ElementsTransitionWithMultipleSources, { Opcode::TransitionElementsKindOrCheckMap as u8 }, ReduceTransitionElementsKindOrCheckMapContinuationVariableReducer, (), (), (), (), (), (), (), 0, ()>: reduce_operation(this: *mut Self, args: V<HeapObject>, args_2: V<Map>, args_3: V<EagerFrameState>, args_4: ElementsTransitionWithMultipleSources) -> OpIndex = Self::reduce_operation_transition_elements_kind_or_check_map);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4Args<V<Word32>, OptionalV<EagerFrameState>, bool, TrapId, { Opcode::TrapIf as u8 }, ReduceTrapIfContinuationVariableReducer, (), (), (), (), (), (), (), 0, ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: OptionalV<EagerFrameState>, args_3: bool, args_4: TrapId) -> OpIndex = Self::reduce_operation_trap_if);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4Args<V<JSPrimitive>, V<EagerFrameState>, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, FeedbackSource, { Opcode::TruncateJSPrimitiveToWord32OrDeopt as u8 }, ReduceTruncateJSPrimitiveToWord32OrDeoptContinuationVariableReducer, (), (), (), (), (), (), (), 0, ()>: reduce_operation(this: *mut Self, args: V<JSPrimitive>, args_2: V<EagerFrameState>, args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, args_4: FeedbackSource) -> OpIndex = Self::reduce_operation_truncate_js_primitive_to_word32_or_deopt);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith4Args<V<Float>, TryChangeOpKind, FloatRepresentation, WordRepresentation, { Opcode::TryChange as u8 }, ReduceTryChangeContinuationVariableReducer, (), (), (), (), (), (), (), 0, ()>: reduce_operation(this: *mut Self, args: V<Float>, args_2: TryChangeOpKind, args_3: FloatRepresentation, args_4: WordRepresentation) -> OpIndex = Self::reduce_operation_try_change);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<JSTypedArray>, ElementsKind, { Opcode::TypedArrayLength as u8 }, ReduceTypedArrayLengthContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<JSTypedArray>, args_2: ElementsKind) -> OpIndex = Self::reduce_operation_typed_array_length);
rt::forward!(ExplicitTruncationReducer as ReduceOperation<{ Opcode::Unreachable as u8 }, ReduceUnreachableContinuationExplicitTruncationReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self) -> OpIndex = Self::reduce_operation_unreachable);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith2Args<V<JSWeakCollection>, V<Object>, { Opcode::WeakCollectionGet as u8 }, ReduceWeakCollectionGetContinuationVariableReducer, (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<JSWeakCollection>, args_2: V<Object>) -> OpIndex = Self::reduce_operation_weak_collection_get);
rt::forward!(ExplicitTruncationReducer as ReduceOperationWith5Args<V<Word32>, V<Word32>, V<Word32>, V<Word32>, Word32PairBinopOpKind, { Opcode::Word32PairBinop as u8 }, ReduceWord32PairBinopContinuationVariableReducer, (), (), (), (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: V<Word32>, args_3: V<Word32>, args_4: V<Word32>, args_5: Word32PairBinopOpKind) -> OpIndex = Self::reduce_operation_word32_pair_binop);

impl<const N: usize>
    ReduceOperationWith4Args<
        V<WordWithBits<N>>,
        V<WordWithBits<N>>,
        WordBinopOpKind,
        WordRepresentation,
        { Opcode::WordBinop as u8 },
        ReduceWordBinopContinuationExplicitTruncationReducer,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
        (),
    > for ExplicitTruncationReducer
where
    FixedArityOperationT<2, WordBinopOp>: Explode_6<
            N,
            ReduceOperationClosure_2<
                { Opcode::WordBinop as u8 },
                ReduceWordBinopContinuationExplicitTruncationReducer,
                V<WordWithBits<N>>,
                V<WordWithBits<N>>,
                WordBinopOpKind,
                WordRepresentation,
            >,
        >,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: V<WordWithBits<N>>,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        ExplicitTruncationReducer::reduce_operation_word_binop::<N>(this, args, args_2, args_3, args_4)
    }
}

rt::forward!(ExplicitTruncationReducer as ReduceOperationWith7Args<V<Word>, V<Word>, V<EagerFrameState>, WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode, { Opcode::WordBinopDeoptOnOverflow as u8 }, ReduceWordBinopDeoptOnOverflowContinuationVariableReducer, (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: V<Word>, args_2: V<Word>, args_3: V<EagerFrameState>, args_4: WordBinopDeoptOnOverflowOpKind, args_5: WordRepresentation, args_6: FeedbackSource, args_7: CheckForMinusZeroMode) -> OpIndex = Self::reduce_operation_word_binop_deopt_on_overflow);

pub type ReduceOperationClosureOverflowCheckedUnaryWord32 = ReduceOperationClosure<
    { Opcode::OverflowCheckedUnary as u8 },
    ReduceOverflowCheckedUnaryContinuationVariableReducer,
    V<Word32>,
    OverflowCheckedUnaryOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureLoadFieldByIndex = ReduceOperationClosureGraphEmitter<
    { Opcode::LoadFieldByIndex as u8 },
    ReduceLoadFieldByIndexContinuationVariableReducer,
    V<Object>,
    V<Word32>,
>;

pub type ReduceOperationClosureCompareMaps = ReduceOperationClosure<
    { Opcode::CompareMaps as u8 },
    ReduceCompareMapsContinuationVariableReducer,
    V<HeapObject>,
    OptionalV<Map>,
    ZoneCompactSet<MapRef>,
>;

pub type ReduceOperationClosureFloatUnaryFloat32 = ReduceOperationClosure<
    { Opcode::FloatUnary as u8 },
    ReduceFloatUnaryContinuationVariableReducer,
    V<Float32>,
    FloatUnaryOpKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosureCall = ReduceOperationClosure_3<
    { Opcode::Call as u8 },
    ReduceCallContinuationExplicitTruncationReducer,
    V<CallTarget>,
    OptionalV<LazyFrameState>,
    ConstVector<OpIndex>,
    *const TSCallDescriptor,
    OpEffects,
>;

pub type ReduceOperationClosureDeoptimize = ReduceOperationClosureGraphEmitter<
    { Opcode::Deoptimize as u8 },
    ReduceDeoptimizeContinuationVariableReducer,
    V<EagerFrameState>,
    *const DeoptimizeParameters,
>;

pub type ReduceOperationClosureBigIntUnary = ReduceOperationClosureGraphEmitter<
    { Opcode::BigIntUnary as u8 },
    ReduceBigIntUnaryContinuationVariableReducer,
    V<BigInt>,
    BigIntUnaryOpKind,
>;

pub type ReduceOperationClosureWordBinopDeoptOnOverflow = ReduceOperationClosure_4<
    { Opcode::WordBinopDeoptOnOverflow as u8 },
    ReduceWordBinopDeoptOnOverflowContinuationVariableReducer,
    V<Word>,
    V<Word>,
    V<EagerFrameState>,
    WordBinopDeoptOnOverflowOpKind,
    WordRepresentation,
    FeedbackSource,
    CheckForMinusZeroMode,
>;

pub type ReduceOperationClosureSelectFloat32 = ReduceOperationClosureV<
    { Opcode::Select as u8 },
    ReduceSelectContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Float32>,
    V<Float32>,
    RegisterRepresentation,
    BranchHint,
    SelectOpImplementation,
>;

pub type ReduceOperationClosureComparisonFloat64 = ReduceOperationClosure_2<
    { Opcode::Comparison as u8 },
    ReduceComparisonContinuationExplicitTruncationReducer,
    V<Float64>,
    V<Float64>,
    ComparisonOpKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosureRttCanon = ReduceOperationClosureGraphEmitter<
    { Opcode::RttCanon as u8 },
    ReduceRttCanonContinuationExplicitTruncationReducer,
    V<FixedArray>,
    ModuleTypeIndex,
>;

pub type ReduceOperationClosureWordUnaryWord64 = ReduceOperationClosure<
    { Opcode::WordUnary as u8 },
    ReduceWordUnaryContinuationVariableReducer,
    V<Word64>,
    WordUnaryOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureChangeFloat32FloatRepresentation = ReduceOperationClosure_3<
    { Opcode::Change as u8 },
    ReduceChangeContinuationExplicitTruncationReducer,
    V<Float32>,
    ChangeOpKind,
    ChangeOpAssumption,
    FloatRepresentation,
    FloatRepresentation,
>;

pub type ReduceOperationClosureLoadExternalPointer = ReduceOperationClosureGraphEmitter<
    { Opcode::LoadExternalPointer as u8 },
    ReduceLoadExternalPointerContinuationExplicitTruncationReducer,
    V<Word32>,
    ExternalPointerTag,
>;

pub type ReduceOperationClosureChangeFloat32WordRepresentation = ReduceOperationClosure_3<
    { Opcode::Change as u8 },
    ReduceChangeContinuationExplicitTruncationReducer,
    V<Float32>,
    ChangeOpKind,
    ChangeOpAssumption,
    FloatRepresentation,
    WordRepresentation,
>;

pub type ReduceOperationClosureSelectAny = ReduceOperationClosureV<
    { Opcode::Select as u8 },
    ReduceSelectContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Any>,
    V<Any>,
    RegisterRepresentation,
    BranchHint,
    SelectOpImplementation,
>;

pub type ReduceOperationClosureOverflowCheckedBinopWord64 = ReduceOperationClosure_2<
    { Opcode::OverflowCheckedBinop as u8 },
    ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
    V<Word64>,
    V<Word64>,
    OverflowCheckedBinopOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureObjectIsNumericValue = ReduceOperationClosure<
    { Opcode::ObjectIsNumericValue as u8 },
    ReduceObjectIsNumericValueContinuationVariableReducer,
    V<Object>,
    NumericKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosureChangeWord32FloatRepresentation = ReduceOperationClosure_3<
    { Opcode::Change as u8 },
    ReduceChangeContinuationExplicitTruncationReducer,
    V<Word32>,
    ChangeOpKind,
    ChangeOpAssumption,
    WordRepresentation,
    FloatRepresentation,
>;

pub type ReduceOperationClosureProjection = ReduceOperationClosure<
    { Opcode::Projection as u8 },
    ReduceProjectionContinuationExplicitTruncationReducer,
    V<Any>,
    u16,
    RegisterRepresentation,
>;

pub type ReduceOperationClosureSimd128Splat = ReduceOperationClosureGraphEmitter<
    { Opcode::Simd128Splat as u8 },
    ReduceSimd128SplatContinuationExplicitTruncationReducer,
    V<Any>,
    Simd128SplatOpKind,
>;

pub type ReduceOperationClosureComparisonWord32 = ReduceOperationClosure_2<
    { Opcode::Comparison as u8 },
    ReduceComparisonContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Word32>,
    ComparisonOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureLoadDataViewElement = ReduceOperationClosure_3<
    { Opcode::LoadDataViewElement as u8 },
    ReduceLoadDataViewElementContinuationVariableReducer,
    V<Object>,
    V<Word64>,
    V<Word64>,
    V<Word32>,
    ExternalArrayType,
>;

pub type ReduceOperationClosureShiftWord = ReduceOperationClosure_2<
    { Opcode::Shift as u8 },
    ReduceShiftContinuationExplicitTruncationReducer,
    V<Word>,
    V<Word32>,
    ShiftOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureMakeTuple = ReduceOperationClosureGraphEmitter_2<
    { Opcode::MakeTuple as u8 },
    ReduceMakeTupleContinuationExplicitTruncationReducer,
    ConstVector<V<Any>>,
>;

pub type ReduceOperationClosureObjectIs = ReduceOperationClosure<
    { Opcode::ObjectIs as u8 },
    ReduceObjectIsContinuationVariableReducer,
    V<Object>,
    ObjectIsOpKind,
    ObjectIsOpInputAssumptions,
>;

pub type ReduceOperationClosureNewArray = ReduceOperationClosure<
    { Opcode::NewArray as u8 },
    ReduceNewArrayContinuationVariableReducer,
    V<Word64>,
    NewArrayOpKind,
    AllocationType,
>;

pub type ReduceOperationClosureTailCall = ReduceOperationClosure<
    { Opcode::TailCall as u8 },
    ReduceTailCallContinuationVariableReducer,
    V<CallTarget>,
    ConstVector<OpIndex>,
    *const TSCallDescriptor,
>;

pub type ReduceOperationClosureTrapIf = ReduceOperationClosure_2<
    { Opcode::TrapIf as u8 },
    ReduceTrapIfContinuationVariableReducer,
    V<Word32>,
    OptionalV<EagerFrameState>,
    bool,
    TrapId,
>;

pub type ReduceOperationClosureFrameState = ReduceOperationClosure<
    { Opcode::FrameState as u8 },
    ReduceFrameStateContinuationExplicitTruncationReducer,
    ConstVector<OpIndex>,
    bool,
    *const FrameStateData,
>;

pub type ReduceOperationClosureConvertUntaggedToJSPrimitive = ReduceOperationClosure_3<
    { Opcode::ConvertUntaggedToJSPrimitive as u8 },
    ReduceConvertUntaggedToJSPrimitiveContinuationVariableReducer,
    V<Untagged>,
    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    RegisterRepresentation,
    ConvertUntaggedToJSPrimitiveOpInputInterpretation,
    CheckForMinusZeroMode,
>;

pub type ReduceOperationClosureConvertWordToSmiOrDeopt = ReduceOperationClosure_3<
    { Opcode::ConvertWordToSmiOrDeopt as u8 },
    ReduceConvertWordToSmiOrDeoptContinuationVariableReducer,
    V<Word>,
    V<EagerFrameState>,
    RegisterRepresentation,
    ConvertWordToSmiOrDeoptOpInputInterpretation,
    FeedbackSource,
>;

pub type ReduceOperationClosureStringConcat = ReduceOperationClosure<
    { Opcode::StringConcat as u8 },
    ReduceStringConcatContinuationVariableReducer,
    V<Smi>,
    V<String>,
    V<String>,
>;

pub type ReduceOperationClosureConvertJSPrimitiveToUntaggedOrDeopt = ReduceOperationClosureV<
    { Opcode::ConvertJSPrimitiveToUntaggedOrDeopt as u8 },
    ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuationVariableReducer,
    V<Object>,
    V<EagerFrameState>,
    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
    CheckForMinusZeroMode,
    FeedbackSource,
>;

pub type ReduceOperationClosureLoadStackArgument = ReduceOperationClosureGraphEmitter<
    { Opcode::LoadStackArgument as u8 },
    ReduceLoadStackArgumentContinuationVariableReducer,
    V<Object>,
    V<Word64>,
>;

pub type ReduceOperationClosurePhi = ReduceOperationClosureGraphEmitter<
    { Opcode::Phi as u8 },
    ReducePhiContinuationExplicitTruncationReducer,
    ConstVector<OpIndex>,
    RegisterRepresentation,
>;

pub type ReduceOperationClosureStringFromCodePointAt = ReduceOperationClosureGraphEmitter<
    { Opcode::StringFromCodePointAt as u8 },
    ReduceStringFromCodePointAtContinuationVariableReducer,
    V<String>,
    V<Word64>,
>;

pub type ReduceOperationClosureJSStackCheck = ReduceOperationClosure<
    { Opcode::JSStackCheck as u8 },
    ReduceJSStackCheckContinuationExplicitTruncationReducer,
    V<Context>,
    OptionalV<LazyFrameState>,
    JSStackCheckOpKind,
>;

pub type ReduceOperationClosureBitcastWord32PairToFloat64 = ReduceOperationClosureGraphEmitter<
    { Opcode::BitcastWord32PairToFloat64 as u8 },
    ReduceBitcastWord32PairToFloat64ContinuationVariableReducer,
    V<Word32>,
    V<Word32>,
>;

pub type ReduceOperationClosureConvert = ReduceOperationClosure<
    { Opcode::Convert as u8 },
    ReduceConvertContinuationVariableReducer,
    V<Object>,
    ConvertOpKind,
    ConvertOpKind,
>;

pub type ReduceOperationClosureComparisonOpIndex = ReduceOperationClosure_2<
    { Opcode::Comparison as u8 },
    ReduceComparisonContinuationExplicitTruncationReducer,
    OpIndex,
    OpIndex,
    ComparisonOpKind,
    RegisterRepresentation,
>;

pub type ReduceOperationClosureStoreMessage = ReduceOperationClosureGraphEmitter<
    { Opcode::StoreMessage as u8 },
    ReduceStoreMessageContinuationVariableReducer,
    V<Word64>,
    V<Object>,
>;

pub type ReduceOperationClosureSelectWord32 = ReduceOperationClosureV<
    { Opcode::Select as u8 },
    ReduceSelectContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Word32>,
    V<Word32>,
    RegisterRepresentation,
    BranchHint,
    SelectOpImplementation,
>;

pub type ReduceOperationClosureStringSubstring = ReduceOperationClosure<
    { Opcode::StringSubstring as u8 },
    ReduceStringSubstringContinuationVariableReducer,
    V<String>,
    V<Word32>,
    V<Word32>,
>;

pub type ReduceOperationClosureFloatBinopFloat32 = ReduceOperationClosure_2<
    { Opcode::FloatBinop as u8 },
    ReduceFloatBinopContinuationExplicitTruncationReducer,
    V<Float32>,
    V<Float32>,
    FloatBinopOpKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosureOverflowCheckedBinopWord32 = ReduceOperationClosure_2<
    { Opcode::OverflowCheckedBinop as u8 },
    ReduceOverflowCheckedBinopContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Word32>,
    OverflowCheckedBinopOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureSimd128Binop = ReduceOperationClosure<
    { Opcode::Simd128Binop as u8 },
    ReduceSimd128BinopContinuationExplicitTruncationReducer,
    V<Simd128>,
    V<Simd128>,
    Simd128BinopOpKind,
>;

pub type ReduceOperationClosureStringToCaseIntl = ReduceOperationClosure_3<
    { Opcode::StringToCaseIntl as u8 },
    ReduceStringToCaseIntlContinuationVariableReducer,
    V<String>,
    V<LazyFrameState>,
    V<Context>,
    StringToCaseIntlOpKind,
    LazyDeoptOnThrow,
>;

pub type ReduceOperationClosureChangeWord64FloatRepresentation = ReduceOperationClosure_3<
    { Opcode::Change as u8 },
    ReduceChangeContinuationExplicitTruncationReducer,
    V<Word64>,
    ChangeOpKind,
    ChangeOpAssumption,
    WordRepresentation,
    FloatRepresentation,
>;

pub type ReduceOperationClosureCheckEqualsInternalizedString = ReduceOperationClosure<
    { Opcode::CheckEqualsInternalizedString as u8 },
    ReduceCheckEqualsInternalizedStringContinuationVariableReducer,
    V<Object>,
    V<Object>,
    V<EagerFrameState>,
>;

pub type ReduceOperationClosureSelectWord64 = ReduceOperationClosureV<
    { Opcode::Select as u8 },
    ReduceSelectContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Word64>,
    V<Word64>,
    RegisterRepresentation,
    BranchHint,
    SelectOpImplementation,
>;

pub type ReduceOperationClosureSimd128Shift = ReduceOperationClosure<
    { Opcode::Simd128Shift as u8 },
    ReduceSimd128ShiftContinuationExplicitTruncationReducer,
    V<Simd128>,
    V<Word32>,
    Simd128ShiftOpKind,
>;

pub type ReduceOperationClosureSimd128Unary = ReduceOperationClosureGraphEmitter<
    { Opcode::Simd128Unary as u8 },
    ReduceSimd128UnaryContinuationExplicitTruncationReducer,
    V<Simd128>,
    Simd128UnaryOpKind,
>;

pub type ReduceOperationClosureTransitionElementsKind = ReduceOperationClosureGraphEmitter<
    { Opcode::TransitionElementsKind as u8 },
    ReduceTransitionElementsKindContinuationVariableReducer,
    V<HeapObject>,
    ElementsTransition,
>;

pub type ReduceOperationClosureStoreTypedElement = ReduceOperationClosureV<
    { Opcode::StoreTypedElement as u8 },
    ReduceStoreTypedElementContinuationVariableReducer,
    OpIndex,
    V<Object>,
    V<Word64>,
    V<Word64>,
    OpIndex,
    ExternalArrayType,
>;

pub type ReduceOperationClosureTransitionElementsKindOrCheckMap = ReduceOperationClosure_2<
    { Opcode::TransitionElementsKindOrCheckMap as u8 },
    ReduceTransitionElementsKindOrCheckMapContinuationVariableReducer,
    V<HeapObject>,
    V<Map>,
    V<EagerFrameState>,
    ElementsTransitionWithMultipleSources,
>;

pub type ReduceOperationClosureLoadDictionaryField = ReduceOperationClosureVV<
    { Opcode::LoadDictionaryField as u8 },
    ReduceLoadDictionaryFieldContinuationVariableReducer,
    V<JSReceiver>,
    V<Object>,
    V<Context>,
    V<LazyFrameState>,
    usize,
    NameRef,
    FeedbackSource,
    bool,
    LazyDeoptOnThrow,
>;

pub type ReduceOperationClosureDoubleArrayMinMax = ReduceOperationClosureGraphEmitter<
    { Opcode::DoubleArrayMinMax as u8 },
    ReduceDoubleArrayMinMaxContinuationVariableReducer,
    V<JSArray>,
    DoubleArrayMinMaxOpKind,
>;

pub type ReduceOperationClosureComparisonWord64 = ReduceOperationClosure_2<
    { Opcode::Comparison as u8 },
    ReduceComparisonContinuationExplicitTruncationReducer,
    V<Word64>,
    V<Word64>,
    ComparisonOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureFindOrderedHashEntry = ReduceOperationClosure<
    { Opcode::FindOrderedHashEntry as u8 },
    ReduceFindOrderedHashEntryContinuationExplicitTruncationReducer,
    V<Object>,
    OpIndex,
    FindOrderedHashEntryOpKind,
>;

pub type ReduceOperationClosureNewArgumentsElements = ReduceOperationClosure<
    { Opcode::NewArgumentsElements as u8 },
    ReduceNewArgumentsElementsContinuationVariableReducer,
    V<Smi>,
    CreateArgumentsType,
    i32,
>;

pub type ReduceOperationClosureConstant = ReduceOperationClosureGraphEmitter<
    { Opcode::Constant as u8 },
    ReduceConstantContinuationExplicitTruncationReducer,
    ConstantOpKind,
    Handle<HeapObject>,
>;

pub type ReduceOperationClosureStaticAssert = ReduceOperationClosureGraphEmitter<
    { Opcode::StaticAssert as u8 },
    ReduceStaticAssertContinuationVariableReducer,
    V<Word32>,
    *const i8,
>;

pub type ReduceOperationClosureChangeFloat64FloatRepresentation = ReduceOperationClosure_3<
    { Opcode::Change as u8 },
    ReduceChangeContinuationExplicitTruncationReducer,
    V<Float64>,
    ChangeOpKind,
    ChangeOpAssumption,
    FloatRepresentation,
    FloatRepresentation,
>;

pub type ReduceOperationClosureStringOrOddballStrictEqual = ReduceOperationClosureGraphEmitter<
    { Opcode::StringOrOddballStrictEqual as u8 },
    ReduceStringOrOddballStrictEqualContinuationVariableReducer,
    V<String>,
    V<String>,
>;

pub type ReduceOperationClosureWeakCollectionGet = ReduceOperationClosureGraphEmitter<
    { Opcode::WeakCollectionGet as u8 },
    ReduceWeakCollectionGetContinuationVariableReducer,
    V<JSWeakCollection>,
    V<Object>,
>;

pub type ReduceOperationClosureStackPointerGreaterThan = ReduceOperationClosureGraphEmitter<
    { Opcode::StackPointerGreaterThan as u8 },
    ReduceStackPointerGreaterThanContinuationVariableReducer,
    V<Word64>,
    StackCheckKind,
>;

pub type ReduceOperationClosureTruncateJSPrimitiveToUntagged = ReduceOperationClosure<
    { Opcode::TruncateJSPrimitiveToUntagged as u8 },
    ReduceTruncateJSPrimitiveToUntaggedContinuationVariableReducer,
    V<JSPrimitive>,
    TruncateJSPrimitiveToUntaggedOpUntaggedKind,
    TruncateJSPrimitiveToUntaggedOpInputAssumptions,
>;

pub type ReduceOperationClosureFloatIs = ReduceOperationClosure<
    { Opcode::FloatIs as u8 },
    ReduceFloatIsContinuationVariableReducer,
    V<Float>,
    NumericKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosureStringLocaleCompareIntl = ReduceOperationClosure_4<
    { Opcode::StringLocaleCompareIntl as u8 },
    ReduceStringLocaleCompareIntlContinuationVariableReducer,
    V<JSFunction>,
    V<Object>,
    V<Object>,
    V<Union<String, Undefined>>,
    V<LazyFrameState>,
    V<Context>,
    LazyDeoptOnThrow,
>;

pub type ReduceOperationClosureEnsureWritableFastElements = ReduceOperationClosureGraphEmitter<
    { Opcode::EnsureWritableFastElements as u8 },
    ReduceEnsureWritableFastElementsContinuationVariableReducer,
    V<Object>,
    V<Object>,
>;

pub type ReduceOperationClosureStoreDataViewElement = ReduceOperationClosureV<
    { Opcode::StoreDataViewElement as u8 },
    ReduceStoreDataViewElementContinuationVariableReducer,
    V<Object>,
    V<Word64>,
    V<Word64>,
    OpIndex,
    V<Word32>,
    ExternalArrayType,
>;

pub type ReduceOperationClosureConvertJSPrimitiveToObject = ReduceOperationClosure_2<
    { Opcode::ConvertJSPrimitiveToObject as u8 },
    ReduceConvertJSPrimitiveToObjectContinuationVariableReducer,
    V<JSPrimitive>,
    V<Context>,
    V<JSGlobalProxy>,
    ConvertReceiverMode,
>;

pub type ReduceOperationClosureSameValue = ReduceOperationClosure<
    { Opcode::SameValue as u8 },
    ReduceSameValueContinuationVariableReducer,
    V<Object>,
    V<Object>,
    SameValueOpMode,
>;

pub type ReduceOperationClosureTryChange = ReduceOperationClosure_2<
    { Opcode::TryChange as u8 },
    ReduceTryChangeContinuationVariableReducer,
    V<Float>,
    TryChangeOpKind,
    FloatRepresentation,
    WordRepresentation,
>;

pub type ReduceOperationClosureTypedArrayLength = ReduceOperationClosureGraphEmitter<
    { Opcode::TypedArrayLength as u8 },
    ReduceTypedArrayLengthContinuationVariableReducer,
    V<JSTypedArray>,
    ElementsKind,
>;

pub type ReduceOperationClosureCheckTurboshaftTypeOf = ReduceOperationClosure_2<
    { Opcode::CheckTurboshaftTypeOf as u8 },
    ReduceCheckTurboshaftTypeOfContinuationVariableReducer,
    OpIndex,
    RegisterRepresentation,
    Type,
    bool,
>;

pub type ReduceOperationClosureBigIntComparison = ReduceOperationClosure<
    { Opcode::BigIntComparison as u8 },
    ReduceBigIntComparisonContinuationExplicitTruncationReducer,
    V<BigInt>,
    V<BigInt>,
    BigIntComparisonOpKind,
>;

pub type ReduceOperationClosureCheckMaps = ReduceOperationClosureV<
    { Opcode::CheckMaps as u8 },
    ReduceCheckMapsContinuationVariableReducer,
    V<HeapObject>,
    V<EagerFrameState>,
    OptionalV<Map>,
    ZoneCompactSet<MapRef>,
    CheckMapsFlags,
    FeedbackSource,
>;

pub type ReduceOperationClosureConvertJSPrimitiveToUntagged = ReduceOperationClosure<
    { Opcode::ConvertJSPrimitiveToUntagged as u8 },
    ReduceConvertJSPrimitiveToUntaggedContinuationExplicitTruncationReducer,
    V<JSPrimitive>,
    ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    ConvertJSPrimitiveToUntaggedOpInputAssumptions,
>;

pub type ReduceOperationClosureChangeFloat64WordRepresentation = ReduceOperationClosure_3<
    { Opcode::Change as u8 },
    ReduceChangeContinuationExplicitTruncationReducer,
    V<Float64>,
    ChangeOpKind,
    ChangeOpAssumption,
    FloatRepresentation,
    WordRepresentation,
>;

pub type ReduceOperationClosureTaggedBitcast = ReduceOperationClosure_2<
    { Opcode::TaggedBitcast as u8 },
    ReduceTaggedBitcastContinuationExplicitTruncationReducer,
    OpIndex,
    RegisterRepresentation,
    RegisterRepresentation,
    TaggedBitcastOpKind,
>;

pub type ReduceOperationClosureSimd128ExtractLane = ReduceOperationClosure<
    { Opcode::Simd128ExtractLane as u8 },
    ReduceSimd128ExtractLaneContinuationExplicitTruncationReducer,
    V<Simd128>,
    Simd128ExtractLaneOpKind,
    u8,
>;

pub type ReduceOperationClosureDeoptimizeIf = ReduceOperationClosure_2<
    { Opcode::DeoptimizeIf as u8 },
    ReduceDeoptimizeIfContinuationVariableReducer,
    V<Word32>,
    V<EagerFrameState>,
    bool,
    *const DeoptimizeParameters,
>;

pub type ReduceOperationClosureShiftWord32 = ReduceOperationClosure_2<
    { Opcode::Shift as u8 },
    ReduceShiftContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Word32>,
    ShiftOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosurePrepareForLoop = ReduceOperationClosureGraphEmitter<
    { Opcode::PrepareForLoop as u8 },
    ReducePrepareForLoopContinuationVariableReducer,
    V<EagerFrameState>,
    FeedbackSource,
>;

pub type ReduceOperationClosureShiftWord64 = ReduceOperationClosure_2<
    { Opcode::Shift as u8 },
    ReduceShiftContinuationExplicitTruncationReducer,
    V<Word64>,
    V<Word32>,
    ShiftOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureBigIntBinop = ReduceOperationClosure_2<
    { Opcode::BigIntBinop as u8 },
    ReduceBigIntBinopContinuationVariableReducer,
    V<BigInt>,
    V<BigInt>,
    V<EagerFrameState>,
    BigIntBinopOpKind,
>;

pub type ReduceOperationClosureTransitionAndStoreArrayElement = ReduceOperationClosureV<
    { Opcode::TransitionAndStoreArrayElement as u8 },
    ReduceTransitionAndStoreArrayElementContinuationVariableReducer,
    V<JSArray>,
    V<Word64>,
    V<Any>,
    TransitionAndStoreArrayElementOpKind,
    MaybeHandle<Map>,
    MaybeHandle<Map>,
>;

pub type ReduceOperationClosureLoadTrustedPointer = ReduceOperationClosure_3<
    { Opcode::LoadTrustedPointer as u8 },
    ReduceLoadTrustedPointerContinuationVariableReducer,
    V<HeapObject>,
    V<Word64>,
    LoadOpKind,
    CppHeapPointerTagRange,
    i32,
>;

pub type ReduceOperationClosureComparisonFloat32 = ReduceOperationClosure_2<
    { Opcode::Comparison as u8 },
    ReduceComparisonContinuationExplicitTruncationReducer,
    V<Float32>,
    V<Float32>,
    ComparisonOpKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosureStringComparison = ReduceOperationClosure<
    { Opcode::StringComparison as u8 },
    ReduceStringComparisonContinuationVariableReducer,
    V<String>,
    V<String>,
    StringComparisonOpKind,
>;

pub type ReduceOperationClosureFastApiCall = ReduceOperationClosureV<
    { Opcode::FastApiCall as u8 },
    ReduceFastApiCallContinuationVariableReducer,
    V<LazyFrameState>,
    V<Object>,
    V<Context>,
    ConstVector<OpIndex>,
    *const FastApiCallParameters,
    ConstVector<RegisterRepresentation>,
>;

pub type ReduceOperationClosureReturn = ReduceOperationClosureGraphEmitter<
    { Opcode::Return as u8 },
    ReduceReturnContinuationExplicitTruncationReducer,
    V<Word32>,
    ConstVector<OpIndex>,
>;

pub type ReduceOperationClosureChangeWord64WordRepresentation = ReduceOperationClosure_3<
    { Opcode::Change as u8 },
    ReduceChangeContinuationExplicitTruncationReducer,
    V<Word64>,
    ChangeOpKind,
    ChangeOpAssumption,
    WordRepresentation,
    WordRepresentation,
>;

pub type ReduceOperationClosureParameter = ReduceOperationClosure<
    { Opcode::Parameter as u8 },
    ReduceParameterContinuationExplicitTruncationReducer,
    i32,
    RegisterRepresentation,
    *const i8,
>;

pub type ReduceOperationClosureLoadTypedElement = ReduceOperationClosure_3<
    { Opcode::LoadTypedElement as u8 },
    ReduceLoadTypedElementContinuationVariableReducer,
    OpIndex,
    V<Object>,
    V<Word64>,
    V<Word64>,
    ExternalArrayType,
>;

pub type ReduceOperationClosureNewConsString = ReduceOperationClosure<
    { Opcode::NewConsString as u8 },
    ReduceNewConsStringContinuationVariableReducer,
    V<Word32>,
    V<String>,
    V<String>,
>;

pub type ReduceOperationClosureSelectUndefined = ReduceOperationClosureV<
    { Opcode::Select as u8 },
    ReduceSelectContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Undefined>,
    V<Object>,
    RegisterRepresentation,
    BranchHint,
    SelectOpImplementation,
>;

pub type ReduceOperationClosureBranch = ReduceOperationClosure_2<
    { Opcode::Branch as u8 },
    ReduceBranchContinuationExplicitTruncationReducer,
    V<Word32>,
    *mut Block,
    *mut Block,
    BranchHint,
>;

pub type ReduceOperationClosureOverflowCheckedUnaryWord64 = ReduceOperationClosure<
    { Opcode::OverflowCheckedUnary as u8 },
    ReduceOverflowCheckedUnaryContinuationVariableReducer,
    V<Word64>,
    OverflowCheckedUnaryOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureWordBinopWord64 = ReduceOperationClosure_2<
    { Opcode::WordBinop as u8 },
    ReduceWordBinopContinuationExplicitTruncationReducer,
    V<Word64>,
    V<Word64>,
    WordBinopOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureLoad = ReduceOperationClosure_4<
    { Opcode::Load as u8 },
    ReduceLoadContinuationExplicitTruncationReducer,
    OpIndex,
    OptionalOpIndex,
    LoadOpKind,
    MemoryRepresentation,
    RegisterRepresentation,
    i32,
    u8,
>;

pub type ReduceOperationClosureWord32PairBinop = ReduceOperationClosure_3<
    { Opcode::Word32PairBinop as u8 },
    ReduceWord32PairBinopContinuationVariableReducer,
    V<Word32>,
    V<Word32>,
    V<Word32>,
    V<Word32>,
    Word32PairBinopOpKind,
>;

pub type ReduceOperationClosureAllocate = ReduceOperationClosure<
    { Opcode::Allocate as u8 },
    ReduceAllocateContinuationExplicitTruncationReducer,
    V<Word64>,
    AllocationType,
    AllocationAlignment,
>;

pub type ReduceOperationClosureSimd128Ternary = ReduceOperationClosure_2<
    { Opcode::Simd128Ternary as u8 },
    ReduceSimd128TernaryContinuationVariableReducer,
    V<Simd128>,
    V<Simd128>,
    V<Simd128>,
    Simd128TernaryOpKind,
>;

pub type ReduceOperationClosureSwitch = ReduceOperationClosure_2<
    { Opcode::Switch as u8 },
    ReduceSwitchContinuationExplicitTruncationReducer,
    V<Word32>,
    Vector<SwitchOpCase>,
    *mut Block,
    BranchHint,
>;

pub type ReduceOperationClosureStringAt = ReduceOperationClosure<
    { Opcode::StringAt as u8 },
    ReduceStringAtContinuationVariableReducer,
    V<String>,
    V<Word64>,
    StringAtOpKind,
>;

pub type ReduceOperationClosureChangeOrDeopt = ReduceOperationClosure_3<
    { Opcode::ChangeOrDeopt as u8 },
    ReduceChangeOrDeoptContinuationVariableReducer,
    V<Untagged>,
    V<EagerFrameState>,
    ChangeOrDeoptOpKind,
    CheckForMinusZeroMode,
    FeedbackSource,
>;

pub type ReduceOperationClosureStackSlot =
    ReduceOperationClosure<{ Opcode::StackSlot as u8 }, ReduceStackSlotContinuationVariableReducer, i32, i32, bool>;

pub type ReduceOperationClosureSimd128ReplaceLane = ReduceOperationClosure_2<
    { Opcode::Simd128ReplaceLane as u8 },
    ReduceSimd128ReplaceLaneContinuationVariableReducer,
    V<Simd128>,
    V<Any>,
    Simd128ReplaceLaneOpKind,
    u8,
>;

pub type ReduceOperationClosureFloatBinopFloat64 = ReduceOperationClosure_2<
    { Opcode::FloatBinop as u8 },
    ReduceFloatBinopContinuationExplicitTruncationReducer,
    V<Float64>,
    V<Float64>,
    FloatBinopOpKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosureStringIndexOf = ReduceOperationClosure<
    { Opcode::StringIndexOf as u8 },
    ReduceStringIndexOfContinuationVariableReducer,
    V<String>,
    V<String>,
    V<Smi>,
>;

pub type ReduceOperationClosureMaybeGrowFastElements = ReduceOperationClosure_4<
    { Opcode::MaybeGrowFastElements as u8 },
    ReduceMaybeGrowFastElementsContinuationVariableReducer,
    V<Object>,
    V<Object>,
    V<Word32>,
    V<Word32>,
    V<EagerFrameState>,
    GrowFastElementsMode,
    FeedbackSource,
>;

pub type ReduceOperationClosureCheckHomomorphic = ReduceOperationClosure_4<
    { Opcode::CheckHomomorphic as u8 },
    ReduceCheckHomomorphicContinuationVariableReducer,
    V<HeapObject>,
    V<EagerFrameState>,
    NameRef,
    WeakHomomorphicFixedArrayRef,
    i32,
    bool,
    FeedbackSource,
>;

pub type ReduceOperationClosureAtomicRMW = ReduceOperationClosureVV<
    { Opcode::AtomicRMW as u8 },
    ReduceAtomicRMWContinuationVariableReducer,
    V<Any>,
    V<Word64>,
    OpIndex,
    OpIndex,
    AtomicRMWOpBinOp,
    RegisterRepresentation,
    MemoryRepresentation,
    MemoryAccessKind,
    RegisterRepresentation,
>;

pub type ReduceOperationClosureCheckedClosure = ReduceOperationClosure<
    { Opcode::CheckedClosure as u8 },
    ReduceCheckedClosureContinuationVariableReducer,
    V<Object>,
    V<EagerFrameState>,
    Handle<FeedbackCell>,
>;

pub type ReduceOperationClosureFloat64SameValue = ReduceOperationClosureGraphEmitter<
    { Opcode::Float64SameValue as u8 },
    ReduceFloat64SameValueContinuationVariableReducer,
    V<Float64>,
    V<Float64>,
>;

pub type ReduceOperationClosureTruncateJSPrimitiveToWord32OrDeopt = ReduceOperationClosure_2<
    { Opcode::TruncateJSPrimitiveToWord32OrDeopt as u8 },
    ReduceTruncateJSPrimitiveToWord32OrDeoptContinuationVariableReducer,
    V<JSPrimitive>,
    V<EagerFrameState>,
    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    FeedbackSource,
>;

pub type ReduceOperationClosureWordUnaryWord32 = ReduceOperationClosure<
    { Opcode::WordUnary as u8 },
    ReduceWordUnaryContinuationVariableReducer,
    V<Word32>,
    WordUnaryOpKind,
    WordRepresentation,
>;

pub type ReduceOperationClosureSimd128Test = ReduceOperationClosureGraphEmitter<
    { Opcode::Simd128Test as u8 },
    ReduceSimd128TestContinuationVariableReducer,
    V<Simd128>,
    Simd128TestOpKind,
>;

pub type ReduceOperationClosureChangeWord32WordRepresentation = ReduceOperationClosure_3<
    { Opcode::Change as u8 },
    ReduceChangeContinuationExplicitTruncationReducer,
    V<Word32>,
    ChangeOpKind,
    ChangeOpAssumption,
    WordRepresentation,
    WordRepresentation,
>;

pub type ReduceOperationClosureFloatUnaryFloat64 = ReduceOperationClosure<
    { Opcode::FloatUnary as u8 },
    ReduceFloatUnaryContinuationVariableReducer,
    V<Float64>,
    FloatUnaryOpKind,
    FloatRepresentation,
>;

pub type ReduceOperationClosureWordBinopWord32 = ReduceOperationClosure_2<
    { Opcode::WordBinop as u8 },
    ReduceWordBinopContinuationExplicitTruncationReducer,
    V<Word32>,
    V<Word32>,
    WordBinopOpKind,
    WordRepresentation,
>;

pub trait Reduce<Args1, Args2, T>: Sized {
    unsafe fn reduce(this: Self, args: OpIndex, args_2: Args1, args_3: Args2) -> V<T>;
}

impl<const OPCODE: u8, Continuation: Copy> Call<OpIndex, (), (), (), (), ()>
    for ReduceOperationClosureStackBottom<OPCODE, Continuation>
where
    Continuation: New<
            SimplifiedOptimizationReducer<
                VariableReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                >,
            >,
        > + assembler::Reduce<OpIndex, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> OpIndex {
        ReduceOperationClosureStackBottom::<OPCODE, Continuation>::call(this)
    }
}

impl<args_auto0: Copy, const OPCODE: u8, Continuation: Copy, Ts0: Copy, T: Copy>
    CallWithArgs<args_auto0, OpIndex, T, (), (), (), (), (), (), ()>
    for ReduceOperationClosureGraphEmitter_2<OPCODE, Continuation, Ts0>
where
    Continuation: New<
            SimplifiedOptimizationReducer<
                VariableReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                >,
            >,
        > + ReduceWithArgs<args_auto0, OpIndex, T, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: args_auto0) -> OpIndex {
        ReduceOperationClosureGraphEmitter_2::<OPCODE, Continuation, Ts0>::call::<args_auto0, T>(this, args)
    }
}

impl<
    args_auto0: Copy,
    args_auto1: Copy,
    args_auto2: Copy,
    const OPCODE: u8,
    Continuation: Copy,
    Ts0: Copy,
    Ts1: Copy,
    Ts2: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
> CallWith3Args<args_auto0, args_auto1, args_auto2, OpIndex, T, U, V, W, X, Y, Z, (), (), ()>
    for ReduceOperationClosure<OPCODE, Continuation, Ts0, Ts1, Ts2>
where
    Continuation: New<
            SimplifiedOptimizationReducer<
                VariableReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                >,
            >,
        > + ReduceWith3Args<args_auto0, args_auto1, args_auto2, OpIndex, T, U, W, X, Y, Z>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: args_auto0, args_2: args_auto1, args_3: args_auto2) -> OpIndex {
        ReduceOperationClosure::<OPCODE, Continuation, Ts0, Ts1, Ts2>::call::<
            args_auto0,
            args_auto1,
            args_auto2,
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
        >(this, args, args_2, args_3)
    }
}

impl<
    args_auto0: Copy,
    args_auto1: Copy,
    const OPCODE: u8,
    Continuation: Copy,
    Ts0: Copy,
    Ts1: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
> CallWith2Args<args_auto0, args_auto1, OpIndex, T, U, V, (), (), (), (), (), (), (), ()>
    for ReduceOperationClosureGraphEmitter<OPCODE, Continuation, Ts0, Ts1>
where
    Continuation: New<
            SimplifiedOptimizationReducer<
                VariableReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                >,
            >,
        > + ReduceWith2Args<args_auto0, args_auto1, OpIndex, T, U, V, (), (), ()>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: args_auto0, args_2: args_auto1) -> OpIndex {
        ReduceOperationClosureGraphEmitter::<OPCODE, Continuation, Ts0, Ts1>::call::<args_auto0, args_auto1, T, U, V>(
            this, args, args_2,
        )
    }
}

impl<
    args_auto1: Copy,
    args_auto2: Copy,
    args_auto3: Copy,
    const OPCODE: u8,
    Continuation: Copy,
    Ts0: Copy,
    Ts1: Copy,
    Ts2: Copy,
    Ts3: Copy,
    T: Copy,
> CallWith4Args<args_auto1, args_auto2, args_auto3, OpIndex, T, (), (), (), (), (), (), ()>
    for ReduceOperationClosure_2<OPCODE, Continuation, Ts0, Ts1, Ts2, Ts3>
where
    Continuation: New<
            SimplifiedOptimizationReducer<
                VariableReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                >,
            >,
        > + ReduceWith4Args<OpIndex, args_auto1, args_auto2, args_auto3, OpIndex, T, (), (), (), (), 0, ()>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: args_auto1,
        args_3: args_auto2,
        args_4: args_auto3,
    ) -> OpIndex {
        ReduceOperationClosure_2::<OPCODE, Continuation, Ts0, Ts1, Ts2, Ts3>::call::<
            args_auto1,
            args_auto2,
            args_auto3,
            T,
        >(this, args, args_2, args_3, args_4)
    }
}

impl<
    args_auto1: Copy,
    args_auto2: Copy,
    args_auto3: Copy,
    args_auto4: Copy,
    args_auto5: Copy,
    Ts6: Copy,
    const OPCODE: u8,
    Continuation: Copy,
    Ts0: Copy,
    Ts1: Copy,
    Ts2: Copy,
    Ts3: Copy,
    Ts4: Copy,
    Ts5: Copy,
>
    CallWith7Args<
        args_auto1,
        args_auto2,
        args_auto3,
        args_auto4,
        args_auto5,
        Ts6,
        OpIndex,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for ReduceOperationClosure_4<OPCODE, Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6>
where
    Continuation: New<
            SimplifiedOptimizationReducer<
                VariableReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                >,
            >,
        > + ReduceWith7Args<
            OpIndex,
            args_auto1,
            args_auto2,
            args_auto3,
            args_auto4,
            args_auto5,
            Ts6,
            OpIndex,
            (),
            (),
            (),
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: args_auto1,
        args_3: args_auto2,
        args_4: args_auto3,
        args_5: args_auto4,
        args_6: args_auto5,
        args_7: Ts6,
    ) -> OpIndex {
        ReduceOperationClosure_4::<OPCODE, Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6>::call::<
            args_auto1,
            args_auto2,
            args_auto3,
            args_auto4,
            args_auto5,
        >(this, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

rt::forward!(ReduceOperationClosureStore as CallWith11Args<()>: call(this: *const Self, args: OpIndex, args_2: OptionalOpIndex, args_3: OpIndex, args_4: LoadOpKind, args_5: MemoryRepresentation, args_6: WriteBarrierKind, args_7: optional<u8>, args_8: i32, args_9: u8, args_10: bool, args_11: TrustedPointerTag) -> OpIndex = Self::call);

impl<
    args_auto0: Copy,
    args_auto1: Copy,
    args_auto2: Copy,
    args_auto3: Copy,
    args_auto4: Copy,
    const OPCODE: u8,
    Continuation: Copy,
    Ts0: Copy,
    Ts1: Copy,
    Ts2: Copy,
    Ts3: Copy,
    Ts4: Copy,
    T: Copy,
>
    CallWith5Args<
        args_auto0,
        args_auto1,
        args_auto2,
        args_auto3,
        args_auto4,
        OpIndex,
        T,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for ReduceOperationClosure_3<OPCODE, Continuation, Ts0, Ts1, Ts2, Ts3, Ts4>
where
    Continuation: New<
            SimplifiedOptimizationReducer<
                VariableReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                >,
            >,
        > + ReduceWith5Args<args_auto0, args_auto1, args_auto2, args_auto3, args_auto4, OpIndex, T, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: args_auto0,
        args_2: args_auto1,
        args_3: args_auto2,
        args_4: args_auto3,
        args_5: args_auto4,
    ) -> OpIndex {
        ReduceOperationClosure_3::<OPCODE, Continuation, Ts0, Ts1, Ts2, Ts3, Ts4>::call::<
            args_auto0,
            args_auto1,
            args_auto2,
            args_auto3,
            args_auto4,
            T,
        >(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<
    args_auto0: Copy,
    args_auto2: Copy,
    args_auto3: Copy,
    args_auto4: Copy,
    Ts5: Copy,
    const OPCODE: u8,
    Continuation: Copy,
    Ts0: Copy,
    T: Copy,
    Ts2: Copy,
    Ts3: Copy,
    Ts4: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
> CallWith6Args<args_auto0, args_auto2, args_auto3, args_auto4, Ts5, OpIndex, U, V, W, X, Y, Z, (), ()>
    for ReduceOperationClosureV<OPCODE, Continuation, Ts0, index::V<T>, Ts2, Ts3, Ts4, Ts5>
where
    Continuation: New<
            SimplifiedOptimizationReducer<
                VariableReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                >,
            >,
        > + ReduceWith6Args<args_auto0, OpIndex, args_auto2, args_auto3, args_auto4, Ts5, OpIndex, U, V, W, X, Y, Z>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: args_auto0,
        args_2: OpIndex,
        args_3: args_auto2,
        args_4: args_auto3,
        args_5: args_auto4,
        args_6: Ts5,
    ) -> OpIndex {
        ReduceOperationClosureV::<OPCODE, Continuation, Ts0, index::V<T>, Ts2, Ts3, Ts4, Ts5>::call::<
            args_auto0,
            args_auto2,
            args_auto3,
            args_auto4,
            U,
            V,
            W,
            X,
            Y,
            Z,
        >(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

rt::forward!(ReduceOperationClosureLoadDictionaryField as CallWith9Args<OpIndex, (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: usize, args_6: NameRef, args_7: FeedbackSource, args_8: bool, args_9: LazyDeoptOnThrow) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureAtomicRMW as CallWith9ArgsOptionalOpIndex<(), (), (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OptionalOpIndex, args_5: AtomicRMWOpBinOp, args_6: RegisterRepresentation, args_7: MemoryRepresentation, args_8: MemoryAccessKind, args_9: RegisterRepresentation) -> OpIndex = Self::call);
rt::forward!(ReduceOperationClosureWordBinopDeoptOnOverflow as CallWith7ArgsOpIndex<OpIndex, (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: WordBinopDeoptOnOverflowOpKind, args_5: WordRepresentation, args_6: FeedbackSource, args_7: CheckForMinusZeroMode) -> OpIndex = Self::call_op_index);
rt::forward!(ReduceOperationClosureAtomicWord32Pair as CallWith8ArgsOptionalOpIndex<(), (), (), (), (), (), (), ()>: call(this: *const Self, args: OpIndex, args_2: OptionalOpIndex, args_3: OptionalOpIndex, args_4: OptionalOpIndex, args_5: OptionalOpIndex, args_6: OptionalOpIndex, args_7: AtomicWord32PairOpKind, args_8: i32) -> OpIndex = Self::call);
