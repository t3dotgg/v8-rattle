// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/value-numbering-reducer.h

use std::ptr;
use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::lib::array::array;
use crate::lib::optional::optional;
use crate::src::base::flags::CheckMapsFlags;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::base::template_meta_programming::list::List1GraphEmitter;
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
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceDuplicationOptimizationReducer, AssemblerOpInterfaceValueNumberingReducer,
    EmitProjectionReducer, GraphEmitter, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{
    Any, CallTarget, LazyFrameState, OpIndex, OptionalOpIndex, OptionalV, V, Word32,
};
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AllocateOp, AnyConvertExternOp, ArgumentsLengthOp, ArgumentsLengthOpKind, ArrayAtomicRMWOp,
    ArrayGetOp, ArrayLengthOp, ArraySetOp, ArraySetOpKind, AssertNotNullOp, AssumeMapOp, AtomicRMWOp, AtomicRMWOpBinOp,
    AtomicWord32PairOp, AtomicWord32PairOpKind, BigIntBinopOp, BigIntBinopOpKind, BigIntComparisonOp,
    BigIntComparisonOpKind, BigIntUnaryOp, BigIntUnaryOpKind, BitcastWord32PairToFloat64Op, BranchOp, CallOp,
    CatchBlockBeginOp, ChangeOp, ChangeOpAssumption, ChangeOpKind, ChangeOrDeoptOp, ChangeOrDeoptOpKind,
    CheckEqualsInternalizedStringOp, CheckHomomorphicOp, CheckMaglevTypeOp, CheckMapsOp, CheckTurboshaftTypeOfOp,
    CheckedClosureOp, CommentOp, CompareMapsOp, ComparisonOp, ComparisonOpKind, ConstantOp, ConstantOpKind,
    ConstantOpStorage, ConvertJSPrimitiveToObjectOp, ConvertJSPrimitiveToUntaggedOp,
    ConvertJSPrimitiveToUntaggedOpInputAssumptions, ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, ConvertOp, ConvertOpKind, ConvertUntaggedToJSPrimitiveOp,
    ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    ConvertWordToSmiOrDeoptOp, ConvertWordToSmiOrDeoptOpInputInterpretation, DeadOp, DebugBreakOp, DebugPrintOp,
    DeoptimizeIfOp, DeoptimizeOp, DoubleArrayMinMaxOp, DoubleArrayMinMaxOpKind, EnsureWritableFastElementsOp,
    ExternConvertAnyOp, FastApiCallOp, FastApiCallParameters, FindOrderedHashEntryOp, FindOrderedHashEntryOpKind,
    Float64SameValueOp, FloatBinopOp, FloatBinopOpKind, FloatIsOp, FloatUnaryOp, FloatUnaryOpKind, FrameConstantOp,
    FrameConstantOpKind, FrameStateOp, GenericBinopOp, GenericBinopOpKind, GenericUnopOp, GenericUnopOpKind,
    GetContinuationPreservedEmbedderDataOp, GlobalGetOp, GlobalSetOp, GotoOp, IsNullOp, IsRootConstantOp,
    JSStackCheckOp, JSStackCheckOpKind, LaneKind, LoadDataViewElementOp, LoadDictionaryFieldOp, LoadExternalPointerOp,
    LoadFieldByIndexOp, LoadMessageOp, LoadOp, LoadOpKind, LoadRootRegisterOp, LoadStackArgumentOp, LoadStackPointerOp,
    LoadTrustedPointerOp, LoadTypedElementOp, MajorGCForCompilerTestingOp, MakeTupleOp, MaybeGrowFastElementsOp,
    MemoryBarrierOp, MemoryCopyOp, MemoryFillOp, NewArgumentsElementsOp, NewArrayOp, NewArrayOpKind, NewConsStringOp,
    NullOp, NumericKind, ObjectIsNumericValueOp, ObjectIsOp, ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects,
    OperationT, OsrValueOp, OverflowCheckedBinopOp, OverflowCheckedBinopOpKind, OverflowCheckedUnaryOp,
    OverflowCheckedUnaryOpKind, ParameterOp, PauseOp, PendingLoopPhiOp, PhiOp, PrepareForLoopOp, ProcessWasmArgumentOp,
    ProjectionOp, RetainOp, ReturnOp, RootConstantOp, RttCanonOp, RuntimeAbortOp, SameValueOp, SameValueOpMode,
    SelectOp, SelectOpImplementation, SetContinuationPreservedEmbedderDataOp, SetStackPointerOp, ShiftOp, ShiftOpKind,
    Simd128BinopOp, Simd128BinopOpKind, Simd128ConstantOp, Simd128ExtractLaneOp, Simd128ExtractLaneOpKind,
    Simd128LaneMemoryOp, Simd128LaneMemoryOpMode, Simd128LoadPairDeinterleaveOp, Simd128LoadPairDeinterleaveOpKind,
    Simd128LoadTransformOp, Simd128LoadTransformOpTransformKind, Simd128MoveLaneOp, Simd128ReduceOp,
    Simd128ReduceOpKind, Simd128ReplaceLaneOp, Simd128ReplaceLaneOpKind, Simd128ShiftOp, Simd128ShiftOpKind,
    Simd128ShuffleOp, Simd128ShuffleOpKind, Simd128SplatOp, Simd128SplatOpKind, Simd128TernaryOp, Simd128TernaryOpKind,
    Simd128TestOp, Simd128TestOpKind, Simd128UnaryOp, Simd128UnaryOpKind, Simd256BinopOp, Simd256BinopOpKind,
    Simd256ConstantOp, Simd256Extract128LaneOp, Simd256LoadTransformOp, Simd256LoadTransformOpTransformKind,
    Simd256ShiftOp, Simd256ShiftOpKind, Simd256ShufdOp, Simd256ShufpsOp, Simd256SplatOp, Simd256SplatOpKind,
    Simd256TernaryOp, Simd256TernaryOpKind, Simd256UnaryOp, Simd256UnaryOpKind, Simd256UnpackOp, Simd256UnpackOpKind,
    SimdPack128To256Op, StackPointerGreaterThanOp, StackSlotOp, StaticAssertOp, StoreDataViewElementOp, StoreMessageOp,
    StoreOp, StoreTypedElementOp, StringAsWtf16Op, StringAtOp, StringAtOpKind, StringComparisonOp,
    StringComparisonOpKind, StringConcatOp, StringFromCodePointAtOp, StringIndexOfOp, StringLengthOp,
    StringLocaleCompareIntlOp, StringOrOddballStrictEqualOp, StringPrepareForGetCodeUnitOp, StringSliceOp,
    StringSubstringOp, StringToCaseIntlOp, StringToCaseIntlOpKind, StructAtomicRMWOp, StructGetOp, StructSetOp,
    StructSetOpKind, SwitchOp, SwitchOpCase, TSCallDescriptor, TaggedBitcastOp, TaggedBitcastOpKind, TailCallOp,
    ToNumberOrNumericOp, TransitionAndStoreArrayElementOp, TransitionAndStoreArrayElementOpKind,
    TransitionElementsKindOp, TransitionElementsKindOrCheckMapOp, TrapIfOp, TruncateJSPrimitiveToUntaggedOp,
    TruncateJSPrimitiveToUntaggedOpInputAssumptions, TruncateJSPrimitiveToUntaggedOpUntaggedKind,
    TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TryChangeOpKind, TypedArrayLengthOp, UnreachableOp,
    WasmAllocateArrayOp, WasmAllocateStructOp, WasmFXArgBufferOp, WasmIncCoverageCounterOp, WasmRefFuncOp,
    WasmStackCheckOp, WasmTrapOp, WasmTypeAnnotationOp, WasmTypeCastOp, WasmTypeCheckOp, WeakCollectionGetOp,
    Word32PairBinopOp, Word32PairBinopOpKind, Word64Add3Op, Word64AddSub128BinopOp, Word64AddSub128BinopOpKind,
    Word64MulWideOp, Word64MulWideOpKind, WordBinopDeoptOnOverflowOp, WordBinopDeoptOnOverflowOpKind, WordBinopOp,
    WordBinopOpKind, WordUnaryOp, WordUnaryOpKind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::{DisableValueNumbering, ValueNumberingReducer};
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::map::Map;
use crate::src::objects::objects::ObjectConversion;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_module::WasmGlobal;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerValueNumberingReducer;

impl DisableValueNumbering {
    #[inline]
    pub unsafe fn from_assembler(
        reducer: *mut DuplicationOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>,
        >,
    ) -> Self {
        Self { scopes: ptr::null_mut() }
    }
}

impl ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerValueNumberingReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerValueNumberingReducer
    }

    #[inline]
    pub unsafe fn reduce_abort_csa_dcheck_op_index(this: *mut Self, args: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_abort_csa_dcheck_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
        );
        Self::update_epoch::<AbortCSADcheckOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_6::<
            AbortCSADcheckOp,
            AssemblerValueNumberingReducer,
            { OperationT::<AbortCSADcheckOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_allocate_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_allocate_args_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<AllocateOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            AllocateOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_any_convert_extern_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: SharedFlag,
        args_3: bool,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_any_convert_extern_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<AnyConvertExternOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            AnyConvertExternOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_arguments_length_2(this: *mut Self, args: ArgumentsLengthOpKind, args_2: i32) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_arguments_length_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<ArgumentsLengthOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            ArgumentsLengthOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_array_atomic_rmw_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: ValueType,
        args_7: SharedFlag,
        args_8: AtomicMemoryOrder,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_array_atomic_rmw_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::update_epoch_2::<ArrayAtomicRMWOp, AssemblerValueNumberingReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<
            ArrayAtomicRMWOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_array_get_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
        args_4: bool,
        args_5: optional<u8>,
        args_6: SharedFlag,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_array_get_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::update_epoch_2::<ArrayGetOp, AssemblerValueNumberingReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<
            ArrayGetOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_array_length_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: SharedFlag,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_array_length_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch_2::<ArrayLengthOp, AssemblerValueNumberingReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<
            ArrayLengthOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_array_set_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ValueType,
        args_5: SharedFlag,
        args_6: optional<u8>,
        args_7: WriteBarrierKind,
        args_8: ArraySetOpKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_array_set_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::update_epoch_2::<ArraySetOp, AssemblerValueNumberingReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<
            ArraySetOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_assert_not_null_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_assert_not_null_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<AssertNotNullOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            AssertNotNullOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_assume_map_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_assume_map_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<AssumeMapOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            AssumeMapOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_atomic_rmw_op_index(
        this: *mut Self,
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
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_atomic_rmw_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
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
        Self::update_epoch_2::<AtomicRMWOp, AssemblerValueNumberingReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<
            AtomicRMWOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_atomic_word32_pair_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: OptionalOpIndex,
        args_5: OptionalOpIndex,
        args_6: OptionalOpIndex,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_atomic_word32_pair_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::update_epoch_2::<AtomicWord32PairOp, AssemblerValueNumberingReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<
            AtomicWord32PairOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_bigint_binop_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_bigint_binop_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<BigIntBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            BigIntBinopOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_bigint_comparison_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_bigint_comparison_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<BigIntComparisonOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            BigIntComparisonOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_bigint_unary_op_index(this: *mut Self, args: OpIndex, args_2: BigIntUnaryOpKind) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_bigint_unary_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<BigIntUnaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            BigIntUnaryOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_bitcast_word32_pair_to_float64_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_bitcast_word32_pair_to_float64_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<BitcastWord32PairToFloat64Op>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<
            BitcastWord32PairToFloat64Op,
            AssemblerValueNumberingReducer,
            { OperationT::<BitcastWord32PairToFloat64Op>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_branch_word32_2(
        this: *mut Self,
        args: V<Word32>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = ReducerBase::reduce_branch_3(
            this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
            args,
            args_2,
            args_3,
            args_4,
        )
        .base;
        Self::update_epoch::<BranchOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_call_3(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = ReducerBase::reduce_call_3(
            this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
            args,
            args_2,
            args_3.to_vector(),
            args_4,
            args_5,
        )
        .base;
        Self::update_epoch_2::<CallOp, AssemblerValueNumberingReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_catch_block_begin_2(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = ReducerBase::reduce_catch_block_begin_3(
            this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        )
        .base;
        Self::update_epoch::<CatchBlockBeginOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_change_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_change_args_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::update_epoch::<ChangeOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            ChangeOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_change_or_deopt_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_change_or_deopt_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::update_epoch::<ChangeOrDeoptOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            ChangeOrDeoptOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_check_equals_internalized_string_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_check_equals_internalized_string_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<CheckEqualsInternalizedStringOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_4::<
            CheckEqualsInternalizedStringOp,
            AssemblerValueNumberingReducer,
            { OperationT::<CheckEqualsInternalizedStringOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_check_homomorphic_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_check_homomorphic_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        Self::update_epoch::<CheckHomomorphicOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            CheckHomomorphicOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_check_maglev_type_op_index(this: *mut Self, args: OpIndex, args_2: NodeType) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_check_maglev_type_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<CheckMaglevTypeOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            CheckMaglevTypeOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_check_maps_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_check_maps_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::update_epoch::<CheckMapsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            CheckMapsOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_check_turboshaft_type_of_2(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_check_turboshaft_type_of_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<CheckTurboshaftTypeOfOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            CheckTurboshaftTypeOfOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_checked_closure_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Handle<FeedbackCell>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_checked_closure_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<CheckedClosureOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            CheckedClosureOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_comment_2(this: *mut Self, args: *const i8) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_comment_3(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
        );
        Self::update_epoch::<CommentOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_compare_maps_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_compare_maps_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<CompareMapsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            CompareMapsOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_comparison_op_index_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOpKind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_comparison_3(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<ComparisonOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            ComparisonOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_constant_constant_op_storage_2(
        this: *mut Self,
        args: ConstantOpKind,
        args_2: ConstantOpStorage,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_constant_4(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<ConstantOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_constant_op::<
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_convert_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_convert_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<ConvertOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            ConvertOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_object_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_convert_js_primitive_to_object_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<ConvertJSPrimitiveToObjectOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            ConvertJSPrimitiveToObjectOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_untagged_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_convert_js_primitive_to_untagged_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<ConvertJSPrimitiveToUntaggedOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            ConvertJSPrimitiveToUntaggedOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_untagged_or_deopt_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_convert_js_primitive_to_untagged_or_deopt_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::update_epoch::<ConvertJSPrimitiveToUntaggedOrDeoptOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            ConvertJSPrimitiveToUntaggedOrDeoptOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_convert_untagged_to_js_primitive_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_convert_untagged_to_js_primitive_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::update_epoch::<ConvertUntaggedToJSPrimitiveOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            ConvertUntaggedToJSPrimitiveOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_convert_word_to_smi_or_deopt_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_convert_word_to_smi_or_deopt_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::update_epoch::<ConvertWordToSmiOrDeoptOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            ConvertWordToSmiOrDeoptOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_dead_2(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_dead_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
        );
        Self::update_epoch::<DeadOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_5::<
            DeadOp,
            AssemblerValueNumberingReducer,
            { OperationT::<DeadOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_debug_break_2(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_debug_break_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
        );
        Self::update_epoch::<DebugBreakOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_5::<
            DebugBreakOp,
            AssemblerValueNumberingReducer,
            { OperationT::<DebugBreakOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_debug_print_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_debug_print_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<DebugPrintOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            DebugPrintOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: *const DeoptimizeParameters,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_deoptimize_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<DeoptimizeOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_deoptimize_if_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<DeoptimizeIfOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_deoptimize_if_op::<
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_double_array_min_max_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: DoubleArrayMinMaxOpKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_double_array_min_max_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<DoubleArrayMinMaxOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            DoubleArrayMinMaxOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_ensure_writable_fast_elements_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_ensure_writable_fast_elements_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<EnsureWritableFastElementsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<
            EnsureWritableFastElementsOp,
            AssemblerValueNumberingReducer,
            { OperationT::<EnsureWritableFastElementsOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_extern_convert_any_op_index(this: *mut Self, args: OpIndex, args_2: bool) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_extern_convert_any_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<ExternConvertAnyOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            ExternConvertAnyOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_fast_api_call_op_index(
        this: *mut Self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = ReducerBase::reduce_fast_api_call_2(
            this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
            args,
            V::from_op_index(args_2),
            args_3,
            args_4.to_vector(),
            args_5,
            args_6,
        );
        Self::update_epoch::<FastApiCallOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_find_ordered_hash_entry_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_find_ordered_hash_entry_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch_2::<FindOrderedHashEntryOp, AssemblerValueNumberingReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<
            FindOrderedHashEntryOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_float64_same_value_op_index(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_float64_same_value_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<Float64SameValueOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<
            Float64SameValueOp,
            AssemblerValueNumberingReducer,
            { OperationT::<Float64SameValueOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_float_binop_op_index_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_float_binop_args_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<FloatBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            FloatBinopOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_float_is_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_float_is_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<FloatIsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            FloatIsOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_float_unary_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_float_unary_args_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<FloatUnaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            FloatUnaryOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_frame_constant_2(this: *mut Self, args: FrameConstantOpKind) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_frame_constant_3(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
        );
        Self::update_epoch::<FrameConstantOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            FrameConstantOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_frame_state_2(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_frame_state_4(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<FrameStateOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_frame_state_op::<
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_frame_state_3(
        this: *mut Self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_frame_state_5(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<FrameStateOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_frame_state_op::<
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_generic_binop_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOpKind,
        args_6: LazyDeoptOnThrow,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = ReducerBase::reduce_generic_binop_op_index(
            this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        )
        .base;
        Self::update_epoch::<GenericBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_generic_unop_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: GenericUnopOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = ReducerBase::reduce_generic_unop_op_index(
            this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .base;
        Self::update_epoch::<GenericUnopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_get_continuation_preserved_embedder_data_2(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_get_continuation_preserved_embedder_data_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
        );
        Self::update_epoch::<GetContinuationPreservedEmbedderDataOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_5::<
            GetContinuationPreservedEmbedderDataOp,
            AssemblerValueNumberingReducer,
            { OperationT::<GetContinuationPreservedEmbedderDataOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_global_get_op_index(this: *mut Self, args: OpIndex, args_2: *const WasmGlobal) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_global_get_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<GlobalGetOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            GlobalGetOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_global_set_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const WasmGlobal,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_global_set_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<GlobalSetOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            GlobalSetOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_goto_2(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = ReducerBase::reduce_goto_3(
            this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
            args,
            args_2,
        )
        .base;
        Self::update_epoch::<GotoOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_is_null_op_index(this: *mut Self, args: OpIndex, args_2: ValueType) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_is_null_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<IsNullOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            IsNullOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_is_root_constant_2(this: *mut Self, args: OpIndex, args_2: RootIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_is_root_constant_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<IsRootConstantOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            IsRootConstantOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_js_stack_check_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_js_stack_check_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch_2::<JSStackCheckOp, AssemblerValueNumberingReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<
            JSStackCheckOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_load_3(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        Self::update_epoch_2::<LoadOp, AssemblerValueNumberingReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_load_op::<
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_data_view_element_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_load_data_view_element_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::update_epoch::<LoadDataViewElementOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            LoadDataViewElementOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_dictionary_field_op_index(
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
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = ReducerBase::reduce_load_dictionary_field_op_index(
            this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        )
        .base;
        Self::update_epoch::<LoadDictionaryFieldOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_load_external_pointer_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: CppHeapPointerTagRange,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_load_external_pointer_args_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<LoadExternalPointerOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            LoadExternalPointerOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_field_by_index_op_index(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_load_field_by_index_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<LoadFieldByIndexOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<
            LoadFieldByIndexOp,
            AssemblerValueNumberingReducer,
            { OperationT::<LoadFieldByIndexOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_message_op_index(this: *mut Self, args: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_load_message_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
        );
        Self::update_epoch::<LoadMessageOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_6::<
            LoadMessageOp,
            AssemblerValueNumberingReducer,
            { OperationT::<LoadMessageOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_root_register_2(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_load_root_register_3(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
        );
        Self::update_epoch::<LoadRootRegisterOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_5::<
            LoadRootRegisterOp,
            AssemblerValueNumberingReducer,
            { OperationT::<LoadRootRegisterOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_stack_argument_op_index(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_load_stack_argument_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<LoadStackArgumentOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<
            LoadStackArgumentOp,
            AssemblerValueNumberingReducer,
            { OperationT::<LoadStackArgumentOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_stack_pointer_2(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_load_stack_pointer_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
        );
        Self::update_epoch::<LoadStackPointerOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_5::<
            LoadStackPointerOp,
            AssemblerValueNumberingReducer,
            { OperationT::<LoadStackPointerOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_trusted_pointer_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: CppHeapPointerTagRange,
        args_5: i32,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_load_trusted_pointer_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::update_epoch_2::<LoadTrustedPointerOp, AssemblerValueNumberingReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<
            LoadTrustedPointerOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load_typed_element_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_load_typed_element_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::update_epoch::<LoadTypedElementOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            LoadTypedElementOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_major_gc_for_compiler_testing_2(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_major_gc_for_compiler_testing_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
        );
        Self::update_epoch::<MajorGCForCompilerTestingOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_5::<
            MajorGCForCompilerTestingOp,
            AssemblerValueNumberingReducer,
            { OperationT::<MajorGCForCompilerTestingOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_make_tuple_any(this: *mut Self, args: ConstVector<V<Any>>) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_make_tuple_vector_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
        );
        Self::update_epoch::<MakeTupleOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_make_tuple_op::<
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_make_tuple_op_index(this: *mut Self, args: Vector<OpIndex>) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_make_tuple_vector_op_index_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
        );
        Self::update_epoch::<MakeTupleOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_make_tuple_op::<
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_maybe_grow_fast_elements_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_maybe_grow_fast_elements_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        Self::update_epoch::<MaybeGrowFastElementsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            MaybeGrowFastElementsOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_memory_barrier_2(this: *mut Self, args: AtomicMemoryOrder) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_memory_barrier_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
        );
        Self::update_epoch::<MemoryBarrierOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            MemoryBarrierOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_memory_copy_2(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_memory_copy_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<MemoryCopyOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_4::<
            MemoryCopyOp,
            AssemblerValueNumberingReducer,
            { OperationT::<MemoryCopyOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_memory_fill_2(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_memory_fill_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<MemoryFillOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_4::<
            MemoryFillOp,
            AssemblerValueNumberingReducer,
            { OperationT::<MemoryFillOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_new_arguments_elements_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_new_arguments_elements_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<NewArgumentsElementsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            NewArgumentsElementsOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_new_array_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_new_array_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<NewArrayOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            NewArrayOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_new_cons_string_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_new_cons_string_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<NewConsStringOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_4::<
            NewConsStringOp,
            AssemblerValueNumberingReducer,
            { OperationT::<NewConsStringOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_null_2(this: *mut Self, args: ValueType) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_null_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
        );
        Self::update_epoch::<NullOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            NullOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_object_is_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_object_is_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<ObjectIsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            ObjectIsOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_object_is_numeric_value_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_object_is_numeric_value_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<ObjectIsNumericValueOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            ObjectIsNumericValueOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_osr_value_2(this: *mut Self, args: i32) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_osr_value_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
        );
        Self::update_epoch::<OsrValueOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            OsrValueOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop_op_index_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_overflow_checked_binop_args_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<OverflowCheckedBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            OverflowCheckedBinopOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_unary_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_overflow_checked_unary_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<OverflowCheckedUnaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            OverflowCheckedUnaryOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_parameter_2(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_parameter_3(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<ParameterOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            ParameterOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_pause_2(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_pause_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
        );
        Self::update_epoch::<PauseOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_5::<
            PauseOp,
            AssemblerValueNumberingReducer,
            { OperationT::<PauseOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_pending_loop_phi_2(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = ReducerBase::reduce_pending_loop_phi_3(
            this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
            args,
            args_2,
        );
        Self::update_epoch::<PendingLoopPhiOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_phi_2(this: *mut Self, args: ConstVector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = ReducerBase::reduce_phi_3(
            this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
            args,
            args_2,
        );
        Self::update_epoch::<PhiOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            PhiOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_prepare_for_loop_op_index(this: *mut Self, args: OpIndex, args_2: FeedbackSource) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_prepare_for_loop_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<PrepareForLoopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            PrepareForLoopOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_process_wasm_argument_op_index(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_process_wasm_argument_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<ProcessWasmArgumentOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<
            ProcessWasmArgumentOp,
            AssemblerValueNumberingReducer,
            { OperationT::<ProcessWasmArgumentOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_projection_any(
        this: *mut Self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_projection_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<ProjectionOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            ProjectionOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_retain_op_index(this: *mut Self, args: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_retain_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
        );
        Self::update_epoch_retain_op(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_6::<
            RetainOp,
            AssemblerValueNumberingReducer,
            { OperationT::<RetainOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_return_op_index(this: *mut Self, args: OpIndex, args_2: Vector<OpIndex>) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_return_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<ReturnOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_root_constant_2(this: *mut Self, args: RootIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_root_constant_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
        );
        Self::update_epoch::<RootConstantOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            RootConstantOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_rtt_canon_op_index(this: *mut Self, args: OpIndex, args_2: ModuleTypeIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_rtt_canon_args_op_index_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<RttCanonOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            RttCanonOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_rtt_canon_fixed_array(
        this: *mut Self,
        args: V<FixedArray>,
        args_2: ModuleTypeIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_rtt_canon_args_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<RttCanonOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            RttCanonOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_runtime_abort_2(this: *mut Self, args: AbortReason) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_runtime_abort_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
        );
        Self::update_epoch::<RuntimeAbortOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            RuntimeAbortOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_same_value_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: SameValueOpMode,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_same_value_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<SameValueOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            SameValueOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_select_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_select_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::update_epoch::<SelectOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            SelectOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_set_continuation_preserved_embedder_data_op_index(this: *mut Self, args: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_set_continuation_preserved_embedder_data_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
        );
        Self::update_epoch::<SetContinuationPreservedEmbedderDataOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_6::<
            SetContinuationPreservedEmbedderDataOp,
            AssemblerValueNumberingReducer,
            { OperationT::<SetContinuationPreservedEmbedderDataOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_set_stack_pointer_op_index(this: *mut Self, args: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_set_stack_pointer_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
        );
        Self::update_epoch::<SetStackPointerOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_6::<
            SetStackPointerOp,
            AssemblerValueNumberingReducer,
            { OperationT::<SetStackPointerOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_shift_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_shift_args_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<ShiftOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            ShiftOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_binop_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128BinopOpKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd128_binop_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Simd128BinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd128BinopOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_constant_u8(this: *mut Self, args: array<u8, 16>) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd128_constant_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
        );
        Self::update_epoch::<Simd128ConstantOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd128ConstantOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_extract_lane_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd128_extract_lane_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Simd128ExtractLaneOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd128ExtractLaneOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_lane_memory_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128LaneMemoryOpMode,
        args_5: LoadOpKind,
        args_6: LaneKind,
        args_7: u8,
        args_8: i32,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd128_lane_memory_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::update_epoch_2::<Simd128LaneMemoryOp, AssemblerValueNumberingReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<
            Simd128LaneMemoryOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_load_pair_deinterleave_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadPairDeinterleaveOpKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd128_load_pair_deinterleave_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch_2::<Simd128LoadPairDeinterleaveOp, AssemblerValueNumberingReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<
            Simd128LoadPairDeinterleaveOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_load_transform_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd128_load_transform_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::update_epoch_2::<Simd128LoadTransformOp, AssemblerValueNumberingReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<
            Simd128LoadTransformOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_move_lane_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd128_move_lane_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::update_epoch::<Simd128MoveLaneOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd128MoveLaneOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_reduce_2(this: *mut Self, args: OpIndex, args_2: Simd128ReduceOpKind) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd128_reduce_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<Simd128ReduceOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd128ReduceOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_replace_lane_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd128_replace_lane_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<Simd128ReplaceLaneOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd128ReplaceLaneOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_shift_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd128_shift_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Simd128ShiftOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd128ShiftOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_shuffle_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShuffleOpKind,
        args_4: array<u8, 16>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd128_shuffle_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<Simd128ShuffleOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd128ShuffleOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_splat_op_index(this: *mut Self, args: OpIndex, args_2: Simd128SplatOpKind) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd128_splat_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<Simd128SplatOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd128SplatOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_ternary_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd128_ternary_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<Simd128TernaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd128TernaryOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_test_op_index(this: *mut Self, args: OpIndex, args_2: Simd128TestOpKind) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd128_test_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<Simd128TestOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd128TestOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_unary_op_index(this: *mut Self, args: OpIndex, args_2: Simd128UnaryOpKind) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd128_unary_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<Simd128UnaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd128UnaryOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_binop_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256BinopOpKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd256_binop_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Simd256BinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd256BinopOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_constant_2(this: *mut Self, args: array<u8, 32>) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd256_constant_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
        );
        Self::update_epoch::<Simd256ConstantOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd256ConstantOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_extract128_lane_op_index(this: *mut Self, args: OpIndex, args_2: u8) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd256_extract128_lane_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<Simd256Extract128LaneOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd256Extract128LaneOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_load_transform_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd256_load_transform_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::update_epoch_2::<Simd256LoadTransformOp, AssemblerValueNumberingReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<
            Simd256LoadTransformOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_shift_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256ShiftOpKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd256_shift_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Simd256ShiftOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd256ShiftOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_shufd_2(this: *mut Self, args: OpIndex, args_2: u8) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd256_shufd_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<Simd256ShufdOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd256ShufdOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_shufps_2(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: u8) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd256_shufps_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Simd256ShufpsOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd256ShufpsOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_splat_2(this: *mut Self, args: OpIndex, args_2: Simd256SplatOpKind) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd256_splat_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<Simd256SplatOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd256SplatOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_ternary_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd256TernaryOpKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd256_ternary_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<Simd256TernaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd256TernaryOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_unary_2(this: *mut Self, args: OpIndex, args_2: Simd256UnaryOpKind) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd256_unary_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<Simd256UnaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd256UnaryOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_unpack_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256UnpackOpKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd256_unpack_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Simd256UnpackOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Simd256UnpackOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd_pack128_to256_2(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_simd_pack128_to256_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<SimdPack128To256Op>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<
            SimdPack128To256Op,
            AssemblerValueNumberingReducer,
            { OperationT::<SimdPack128To256Op>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_stack_pointer_greater_than_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: StackCheckKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_stack_pointer_greater_than_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<StackPointerGreaterThanOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            StackPointerGreaterThanOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_stack_slot_2(this: *mut Self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_stack_slot_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<StackSlotOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            StackSlotOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_static_assert_op_index(this: *mut Self, args: OpIndex, args_2: *const i8) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_static_assert_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<StaticAssertOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            StaticAssertOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_store_2(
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
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_store_3(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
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
        Self::update_epoch_2::<StoreOp, AssemblerValueNumberingReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<
            StoreOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_store_data_view_element_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_store_data_view_element_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::update_epoch::<StoreDataViewElementOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            StoreDataViewElementOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_store_message_op_index(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_store_message_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<StoreMessageOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<
            StoreMessageOp,
            AssemblerValueNumberingReducer,
            { OperationT::<StoreMessageOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_store_typed_element_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_store_typed_element_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::update_epoch::<StoreTypedElementOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            StoreTypedElementOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_as_wtf16_2(this: *mut Self, args: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_string_as_wtf16_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
        );
        Self::update_epoch::<StringAsWtf16Op>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_6::<
            StringAsWtf16Op,
            AssemblerValueNumberingReducer,
            { OperationT::<StringAsWtf16Op>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_at_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringAtOpKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_string_at_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<StringAtOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            StringAtOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_comparison_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringComparisonOpKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_string_comparison_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<StringComparisonOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            StringComparisonOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_concat_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_string_concat_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<StringConcatOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_4::<
            StringConcatOp,
            AssemblerValueNumberingReducer,
            { OperationT::<StringConcatOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_from_code_point_at_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_string_from_code_point_at_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<StringFromCodePointAtOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<
            StringFromCodePointAtOp,
            AssemblerValueNumberingReducer,
            { OperationT::<StringFromCodePointAtOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_index_of_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_string_index_of_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<StringIndexOfOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_4::<
            StringIndexOfOp,
            AssemblerValueNumberingReducer,
            { OperationT::<StringIndexOfOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_length_op_index(this: *mut Self, args: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_string_length_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
        );
        Self::update_epoch::<StringLengthOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_6::<
            StringLengthOp,
            AssemblerValueNumberingReducer,
            { OperationT::<StringLengthOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_locale_compare_intl_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: LazyDeoptOnThrow,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = ReducerBase::reduce_string_locale_compare_intl_op_index(
            this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
        .base;
        Self::update_epoch::<StringLocaleCompareIntlOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_string_or_oddball_strict_equal_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_string_or_oddball_strict_equal_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<StringOrOddballStrictEqualOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<
            StringOrOddballStrictEqualOp,
            AssemblerValueNumberingReducer,
            { OperationT::<StringOrOddballStrictEqualOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_prepare_for_get_code_unit_2(this: *mut Self, args: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_string_prepare_for_get_code_unit_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
        );
        Self::update_epoch::<StringPrepareForGetCodeUnitOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_string_slice_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_string_slice_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<StringSliceOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_4::<
            StringSliceOp,
            AssemblerValueNumberingReducer,
            { OperationT::<StringSliceOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_substring_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_string_substring_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<StringSubstringOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_4::<
            StringSubstringOp,
            AssemblerValueNumberingReducer,
            { OperationT::<StringSubstringOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_string_to_case_intl_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = ReducerBase::reduce_string_to_case_intl_op_index(
            this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .base;
        Self::update_epoch::<StringToCaseIntlOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_struct_atomic_rmw_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: AtomicRMWOpBinOp,
        args_5: *const StructType,
        args_6: ModuleTypeIndex,
        args_7: i32,
        args_8: CheckForNull,
        args_9: AtomicMemoryOrder,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_struct_atomic_rmw_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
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
        Self::update_epoch_2::<StructAtomicRMWOp, AssemblerValueNumberingReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<
            StructAtomicRMWOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_struct_get_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: *const StructType,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: optional<u8>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_struct_get_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::update_epoch_2::<StructGetOp, AssemblerValueNumberingReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<
            StructGetOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_struct_set_op_index(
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
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_struct_set_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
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
        );
        Self::update_epoch_2::<StructSetOp, AssemblerValueNumberingReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<
            StructSetOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_switch_word32(
        this: *mut Self,
        args: V<Word32>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = ReducerBase::reduce_switch_2(
            this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
            args,
            args_2,
            args_3,
            args_4,
        )
        .base;
        Self::update_epoch::<SwitchOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_tagged_bitcast_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_tagged_bitcast_args_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch_2::<TaggedBitcastOp, AssemblerValueNumberingReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<
            TaggedBitcastOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_tail_call_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_tail_call_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<TailCallOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_to_number_or_numeric_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ObjectConversion,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = ReducerBase::reduce_to_number_or_numeric_op_index(
            this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .base;
        Self::update_epoch::<ToNumberOrNumericOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_transition_and_store_array_element_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_transition_and_store_array_element_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::update_epoch::<TransitionAndStoreArrayElementOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            TransitionAndStoreArrayElementOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_transition_elements_kind_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: ElementsTransition,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_transition_elements_kind_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<TransitionElementsKindOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            TransitionElementsKindOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_transition_elements_kind_or_check_map_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_transition_elements_kind_or_check_map_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<TransitionElementsKindOrCheckMapOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            TransitionElementsKindOrCheckMapOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_trap_if_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_trap_if_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<TrapIfOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            TrapIfOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_untagged_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_truncate_js_primitive_to_untagged_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<TruncateJSPrimitiveToUntaggedOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            TruncateJSPrimitiveToUntaggedOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_word32_or_deopt_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_truncate_js_primitive_to_word32_or_deopt_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<TruncateJSPrimitiveToWord32OrDeoptOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            TruncateJSPrimitiveToWord32OrDeoptOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_try_change_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_try_change_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<TryChangeOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            TryChangeOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_typed_array_length_op_index(this: *mut Self, args: OpIndex, args_2: ElementsKind) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_typed_array_length_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<TypedArrayLengthOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            TypedArrayLengthOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_unreachable_2(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_unreachable_3(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
        );
        Self::update_epoch::<UnreachableOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_array_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_wasm_allocate_array_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<WasmAllocateArrayOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            WasmAllocateArrayOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_struct_2(
        this: *mut Self,
        args: OpIndex,
        args_2: *const StructType,
        args_3: ModuleTypeIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_wasm_allocate_struct_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<WasmAllocateStructOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            WasmAllocateStructOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_fx_arg_buffer_2(this: *mut Self) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_wasm_fx_arg_buffer_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
        );
        Self::update_epoch::<WasmFXArgBufferOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_5::<
            WasmFXArgBufferOp,
            AssemblerValueNumberingReducer,
            { OperationT::<WasmFXArgBufferOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_inc_coverage_counter_2(this: *mut Self, args: usize) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_wasm_inc_coverage_counter_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
        );
        Self::update_epoch::<WasmIncCoverageCounterOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            WasmIncCoverageCounterOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_ref_func_op_index(this: *mut Self, args: OpIndex, args_2: u32) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_wasm_ref_func_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<WasmRefFuncOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            WasmRefFuncOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_stack_check_2(this: *mut Self, args: JSStackCheckOpKind) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_wasm_stack_check_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
        );
        Self::update_epoch_2::<WasmStackCheckOp, AssemblerValueNumberingReducer>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_2::<
            WasmStackCheckOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_trap_optional_op_index(
        this: *mut Self,
        args: OptionalOpIndex,
        args_2: TrapId,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_wasm_trap_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<WasmTrapOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        result
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_annotation_op_index(this: *mut Self, args: OpIndex, args_2: ValueType) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_wasm_type_annotation_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<WasmTypeAnnotationOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            WasmTypeAnnotationOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_wasm_type_cast_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<WasmTypeCastOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            WasmTypeCastOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_check_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_wasm_type_check_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<WasmTypeCheckOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            WasmTypeCheckOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_weak_collection_get_op_index(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_weak_collection_get_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
        );
        Self::update_epoch::<WeakCollectionGetOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_3::<
            WeakCollectionGetOp,
            AssemblerValueNumberingReducer,
            { OperationT::<WeakCollectionGetOp>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_word32_pair_binop_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_word32_pair_binop_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::update_epoch::<Word32PairBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Word32PairBinopOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_word64_add3_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_word64_add3_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Word64Add3Op>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find_4::<
            Word64Add3Op,
            AssemblerValueNumberingReducer,
            { OperationT::<Word64Add3Op>::OPCODE as u8 },
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_word64_add_sub128_binop_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_word64_add_sub128_binop_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::update_epoch::<Word64AddSub128BinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Word64AddSub128BinopOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_word64_mul_wide_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Word64MulWideOpKind,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_word64_mul_wide_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Word64MulWideOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            Word64MulWideOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_word_binop_op_index_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_word_binop_args_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch::<WordBinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            WordBinopOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_word_binop_deopt_on_overflow_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_word_binop_deopt_on_overflow_op_index(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        Self::update_epoch::<WordBinopDeoptOnOverflowOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            WordBinopDeoptOnOverflowOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }

    #[inline]
    pub unsafe fn reduce_word_unary_op_index(
        this: *mut Self,
        args: OpIndex,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        let next_index = Graph::next_operation_index(AssemblerValueNumberingReducer::output_graph(Self::asm(this)));
        let result = GraphEmitter::reduce_word_unary_2(
            this as *mut GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<WordUnaryOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        // DCHECK_EQ(next_index, result);
        Self::add_or_find::<
            WordUnaryOp,
            AssemblerValueNumberingReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerValueNumberingReducer, List1GraphEmitter>>>,
        >(this, result)
    }
}
